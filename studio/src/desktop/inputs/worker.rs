mod precompute;
use super::*;
use std::sync::Weak;

pub(super) fn elapsed_ms(delta: Duration, paused: bool, speed: u16) -> f64 {
    if paused {
        0.
    } else {
        delta.as_secs_f64() * 1000. * f64::from(speed.clamp(10, 300)) / 100.
    }
}

// A worker owns one native instance or one live QuickJS context. A parameter
// edit replaces the instance, not the thread; a remap only changes sampling.
#[derive(Default)]
pub(super) struct Script {
    pub(super) cache: loops::Cache,
    pub(super) replaying: bool,
    started: Option<precompute::Start>,
    job: Option<precompute::Job>,
    token: Option<Arc<std::sync::atomic::AtomicBool>>,
    eligibility: Option<Result<&'static str, &'static str>>,
    source: Option<(u64, Result<Arc<str>, String>)>,
    renderer: Option<(Arc<Value>, native::Renderer)>,
    wasm: Option<(u64, Arc<Value>, market::plugins::Instance)>,
    light: Option<(Arc<Value>, lights::Instance)>,
    media: Option<(Arc<Value>, media_effects::Instance)>,
    screen: Option<(Arc<Value>, screen_effects::Instance)>,
    #[cfg(windows)]
    iracing: Option<(Arc<Value>, iracing::Instance)>,
    compiled: Option<(Arc<Value>, compiled::Instance)>,
    capture: Option<Arc<audio::Capture>>,
    pub(super) t: f64,
}

fn audio_input(capture: &mut Option<Arc<audio::Capture>>, needed: bool) -> Value {
    if !needed {
        *capture = None;
        return Value::Null;
    }
    if capture.is_none() {
        *capture = audio::Capture::open();
    }
    capture
        .as_ref()
        .map_or_else(audio::silence, |a| a.snapshot())
}

impl Script {
    fn has_native(&self) -> bool {
        #[cfg(windows)]
        if self.iracing.is_some() {
            return true;
        }
        self.media.is_some()
            || self.compiled.is_some()
            || self.light.is_some()
            || self.screen.is_some()
    }

    #[cfg(test)]
    pub(super) fn is_native_only(&self) -> bool {
        self.has_native()
            && self.renderer.is_none()
            && self.job.is_none()
            && self.eligibility.is_none()
    }

    fn reuses_native(&self, values: &Arc<Value>) -> bool {
        #[cfg(windows)]
        if let Some((previous, _)) = &self.iracing {
            return Arc::ptr_eq(previous, values);
        }
        if let Some((prev, _)) = &self.media {
            return Arc::ptr_eq(prev, values);
        }
        self.screen
            .as_ref()
            .is_some_and(|(v, _)| Arc::ptr_eq(v, values))
            || self
                .light
                .as_ref()
                .is_some_and(|(v, _)| Arc::ptr_eq(v, values))
            || self
                .compiled
                .as_ref()
                .is_some_and(|(v, _)| Arc::ptr_eq(v, values))
    }

    // Resolve immutable, compiled catalog revisions before touching the
    // Marketplace cache. Imported scripts and unsupported parameter sets
    // still require a verified source and the regular admission checks.
    fn resolve(&mut self, id: &str, load: Loader, c: &Control) -> Result<(), String> {
        if let Some(card) = builtin::by_id(id) {
            self.compiled = None;
            self.light = None;
            self.screen = None;
            self.media = None;
            #[cfg(windows)]
            {
                self.iracing = None;
            }
            match card.renderer {
                #[cfg(windows)]
                builtin::Renderer::IRacing => {
                    self.iracing = Some((c.values.clone(), iracing::Instance::new(&c.values)));
                }
                builtin::Renderer::Media(kind) => {
                    // Large temporary image surfaces are shared in time across layers.
                    static DECODE: Mutex<()> = Mutex::new(());
                    let _permit = DECODE.lock().unwrap_or_else(|e| e.into_inner());
                    let cancelled = || c.invalid.load(std::sync::atomic::Ordering::Acquire);
                    if cancelled() {
                        return Err("Décodage annulé".into());
                    }
                    let bytes = store::media::load(&c.values)?;
                    self.media =
                        Some((c.values.clone(), kind.decode(&c.values, &bytes, cancelled)?));
                }
                builtin::Renderer::Screen(kind) => {
                    self.screen = Some((c.values.clone(), kind.instance(&c.values)));
                }
                builtin::Renderer::Compiled(info) => {
                    self.compiled =
                        compiled::Instance::new(info, &c.values).map(|fx| (c.values.clone(), fx));
                }
                builtin::Renderer::Canvas(info) => {
                    self.light = lights::Instance::from_fields(info, &card.fields, &c.values)
                        .map(|fx| (c.values.clone(), fx));
                }
            }
            if self.has_native() {
                self.source = None;
                return Ok(());
            }
        }
        if self
            .source
            .as_ref()
            .is_none_or(|(rev, _)| *rev != c.revision)
        {
            let source = load(id).map(Arc::<str>::from);
            if self.source.as_ref().is_some_and(|(_, old)| *old != source) {
                self.renderer = None;
                self.compiled = None;
                self.light = None;
                self.t = 0.;
            }
            self.eligibility = None;
            self.source = Some((c.revision, source));
        }
        let source = self
            .source
            .as_ref()
            .unwrap()
            .1
            .as_ref()
            .map_err(Clone::clone)?;
        // An unrelated catalog change need not restart an unchanged import.
        if self.reuses_native(&c.values) {
            return Ok(());
        }
        self.compiled = compiled::for_source(source)
            .and_then(|info| compiled::Instance::new(info, &c.values))
            .map(|fx| (c.values.clone(), fx));
        self.light = lights::Instance::new(source, &c.values).map(|fx| (c.values.clone(), fx));
        Ok(())
    }

    pub(super) fn frame(
        &mut self,
        id: &str,
        load: Loader,
        c: &Control,
    ) -> Result<models::Preview, String> {
        let was_replaying = self.replaying;
        self.replaying = false;
        if id.starts_with("wasm:") {
            self.cache = loops::Cache::direct("WASM");
            if self.wasm.as_ref().is_none_or(|(rev, params, _)| {
                *rev != c.revision || !Arc::ptr_eq(params, &c.values)
            }) {
                self.wasm = Some((
                    c.revision,
                    c.values.clone(),
                    market::plugins::Instance::load(id, &c.values)?,
                ));
            }
            let fx = &mut self.wasm.as_mut().unwrap().2;
            if let Some(l) = &c.layout {
                return fx.frame(self.t, &l.points);
            }
            let points = models::centers(&layout(), &Profile::default());
            return Ok(models::expand(
                fx.frame(self.t, &points[..87])?.try_into().unwrap(),
            ));
        }
        let revised = self
            .source
            .as_ref()
            .is_some_and(|(rev, _)| *rev != c.revision);
        let output = c.layout.as_ref().map(|l| &l.output);
        let reuse_native = self.reuses_native(&c.values)
            && (self.screen.is_none()
                || self
                    .token
                    .as_ref()
                    .is_some_and(|t| Arc::ptr_eq(t, &c.invalid)));
        if self
            .token
            .as_ref()
            .is_none_or(|old| !Arc::ptr_eq(old, &c.invalid))
            || c.tap.is_some()
        {
            let params_changed = self
                .renderer
                .as_ref()
                .is_some_and(|(v, _)| !Arc::ptr_eq(v, &c.values));
            let reason = if self.token.is_none() {
                ""
            } else if c.tap.is_some() {
                "Interaction"
            } else if revised {
                "Révision modifiée"
            } else if params_changed {
                "Paramètres modifiés"
            } else {
                "Points LED modifiés"
            };
            self.job = None;
            if !reuse_native || revised {
                self.resolve(id, load, c)?;
            }
            if self.has_native() {
                self.renderer = None;
                self.eligibility = None;
                self.cache = loops::Cache::default();
                self.cache.status.phase = loops::Phase::Native;
                self.cache.status.accepts_taps =
                    self.light.as_ref().is_some_and(|(_, l)| l.info.taps)
                        || id
                            .strip_prefix("market:")
                            .is_some_and(store::button_pattern);
                self.started = None;
            } else {
                let source = self
                    .source
                    .as_ref()
                    .unwrap()
                    .1
                    .as_ref()
                    .map_err(Clone::clone)?;
                self.cache = match *self
                    .eligibility
                    .get_or_insert_with(|| native::admission(source))
                {
                    Ok(admission) => {
                        let mut cache =
                            loops::Cache::new(output.map_or(87, Vec::len), loops::LIMIT);
                        if cache.status.reason.is_empty() {
                            cache.status.reason =
                                if reason.is_empty() { admission } else { reason };
                        }
                        cache
                    }
                    Err(reason) => loops::Cache::direct(reason),
                };
                self.started =
                    (!c.paused && self.cache.searching()).then(|| precompute::Start::new(self.t));
            }
            self.token = Some(c.invalid.clone());
        }
        #[cfg(windows)]
        if let Some((_, effect)) = &mut self.iracing {
            let default_points;
            let points = if let Some(layout) = &c.layout {
                layout.points.as_slice()
            } else {
                default_points = models::centers(&layout(), &Profile::default());
                &default_points[..87]
            };
            return Ok(effect.frame(points, c.paused));
        }
        if let Some((_, effect)) = &mut self.media {
            let signal = audio_input(&mut self.capture, !c.paused && effect.needs_audio());
            if !c.paused {
                effect.set_audio(&signal);
            }
            return Ok(if let Some(l) = &c.layout {
                effect.frame(self.t, &l.points)
            } else {
                let points = models::centers(&layout(), &Profile::default());
                models::expand(effect.frame(self.t, &points[..87]).try_into().unwrap())
            });
        }
        if let Some((_, effect)) = &mut self.screen {
            use screen_effects::Input;
            let default_points;
            let points = if let Some(layout) = &c.layout {
                layout.points.as_slice()
            } else {
                default_points = models::centers(&layout(), &Profile::default());
                &default_points[..87]
            };
            if let Input::Ready(image) = &c.screen {
                let audio = audio_input(&mut self.capture, !c.paused && effect.needs_audio());
                return Ok(effect.frame(self.t, &audio, image, points));
            }
            // Drop history and intermediate surfaces as well as the raw frame.
            self.screen = None;
            self.token = None;
            self.capture = None;
            if let Input::Failed(error) = c.screen {
                return Err(error.into());
            }
            if matches!(c.screen, Input::Paused) {
                if let Some(colors) = &c.latest {
                    return Ok(colors.as_ref().clone());
                }
            }
            return Ok(vec![[0; 3]; points.len()]);
        }
        if let Some((_, effect)) = &mut self.light {
            let audio = audio_input(&mut self.capture, !c.paused && effect.needs_audio());
            return Ok(if let Some(l) = &c.layout {
                let points = if effect.info.dense {
                    &l.output
                } else {
                    &l.points
                };
                l.expand(effect.frame(self.t, &audio, c.tap, points, c.paused))
            } else {
                let points = models::centers(&layout(), &Profile::default());
                models::expand(
                    effect.frame(self.t, &audio, c.tap, &points, c.paused)[..87]
                        .try_into()
                        .unwrap(),
                )
            });
        }
        if let Some((_, effect)) = &mut self.compiled {
            let default_points;
            let points = if let Some(layout) = &c.layout {
                layout.points.as_slice()
            } else {
                default_points = models::centers(&layout(), &Profile::default());
                &default_points[..87]
            };
            if c.tap.is_some() {
                effect.tap(self.t);
            }
            if c.paused && reuse_native {
                return Ok(effect.sample(points));
            }
            let audio = audio_input(&mut self.capture, !c.paused && effect.info.audio);
            if effect.info.clock && effect.info.source != "Pixelblaze" {
                use chrono::{Datelike, Timelike};
                let now = chrono::Local::now();
                effect.set_calendar(now.hour() as u8, now.weekday().number_from_sunday() as u8);
            }
            return Ok(effect.frame(self.t, &audio, native::pack_clock(effect.info), points));
        }
        if self
            .job
            .as_ref()
            .is_some_and(|job| job.poll(&mut self.cache))
        {
            self.job = None;
            self.cache.align(self.started.unwrap().base, self.t);
        }
        if let Some(frame) = self.cache.play(self.t) {
            self.replaying = true;
            return Ok(match &c.layout {
                Some(l) => l.expand(frame.to_vec()),
                None => frame.to_vec(),
            });
        }
        let source = self
            .source
            .as_ref()
            .unwrap()
            .1
            .as_ref()
            .map_err(Clone::clone)?;
        let reload = self.renderer.as_ref().is_none_or(|(values, render)| {
            !Arc::ptr_eq(values, &c.values) || output.is_some_and(|p| render.needs_reload(p))
        });
        if reload {
            self.renderer = Some((
                c.values.clone(),
                native::Renderer::load_at(source, &c.values, output)?,
            ));
        }
        let render = &self.renderer.as_ref().unwrap().1;
        if !reload
            && !was_replaying
            && !revised
            && c.paused
            && c.tap.is_none()
            && !c
                .layout
                .as_ref()
                .is_some_and(|l| render.needs_sites(l.sites(render)))
        {
            if let Some(layout) = &c.layout {
                return Ok(layout.expand(render.resample(layout.sites(render))));
            }
        }
        let audio = audio_input(&mut self.capture, !c.paused && render.audio.get());
        let colors = match &c.layout {
            Some(l) => l.expand(render.tick_at(self.t, &audio, c.tap, l.sites(render))?),
            None => models::expand(render.tick(self.t, &audio, c.tap)?),
        };
        if render.audio.get() && self.cache.status.phase != loops::Phase::Direct {
            self.job = None;
            self.cache = loops::Cache::direct("Audio ou capteurs");
        }
        Ok(colors)
    }

    fn after_publish(&mut self, c: &Control, weak: &Weak<Mutex<Control>>) {
        if !c.paused && self.job.is_none() && self.cache.searching() {
            let src = self.source.as_ref().unwrap().1.as_ref().unwrap().clone();
            self.job = Some(precompute::Job::launch(
                src,
                c,
                weak.clone(),
                *self
                    .started
                    .get_or_insert_with(|| precompute::Start::new(self.t)),
                self.cache.pending(),
            ));
        }
    }

    #[cfg(test)]
    pub(super) fn calculate_now(&mut self, c: &Control) {
        let start = self.started.unwrap();
        self.cache = precompute::calculate(
            self.source.as_ref().unwrap().1.as_ref().unwrap(),
            &c.values,
            c.layout.as_deref(),
            self.cache.pending(),
            start,
            || false,
            |_| true,
        )
        .unwrap();
        self.cache.align(start.base, self.t);
    }
}

pub(super) fn run(
    id: &str,
    load: Loader,
    weak: Weak<Mutex<Control>>,
    meter: Arc<Mutex<diagnostics::Meter>>,
) {
    let mut script = Script::default();
    let mut last = Instant::now();
    let mut attempted = None;
    let mut calculation = diagnostics::Meter::default();
    let mut playback = diagnostics::Meter::default();
    loop {
        let now = Instant::now();
        let request = {
            let Some(slot) = weak.upgrade() else { break };
            let mut c = slot.lock().unwrap();
            script.t += elapsed_ms(now - last, c.paused, c.speed);
            last = now;
            if attempted == Some(c.generation)
                && (c.paused
                    || c.error.is_some()
                    || screen_effects::is_screen(id)
                        && !matches!(c.screen, screen_effects::Input::Ready(_)))
            {
                None
            } else {
                let request = c.clone();
                c.tap = None;
                Some(request)
            }
        };
        let Some(c) = request else {
            script.capture = None;
            thread::sleep(Duration::from_millis(32));
            continue;
        };
        attempted = Some(c.generation);
        let result = script.frame(id, load, &c);
        if result.is_err() {
            script.job = None;
            if id.starts_with("wasm:") {
                script.wasm = None;
                script.cache = loops::Cache::direct("WASM");
            } else if builtin::by_id(id).is_some() {
                script.cache = loops::Cache::default();
                script.cache.status.phase = loops::Phase::Native;
            } else {
                script.cache = loops::Cache::direct("Erreur QuickJS");
            }
            script.renderer = None;
            script.capture = None;
        } else {
            let finished = Instant::now();
            if script.replaying {
                playback.record(finished, None)
            } else {
                calculation.record(finished, None)
            }
            script.cache.status.calculated = calculation.fps(finished);
            script.cache.status.replayed = playback.fps(finished);
            meter.lock().unwrap().record(finished, Some(finished - now));
        }
        let Some(slot) = weak.upgrade() else { break };
        {
            let mut active = slot.lock().unwrap();
            if active.generation != c.generation {
                continue;
            }
            active.status = script.cache.status;
            active.publish(c.generation, result);
        }
        drop(slot);
        if !c.invalid.load(std::sync::atomic::Ordering::Acquire) {
            script.after_publish(&c, &weak);
        }
        let interval = if script.replaying && c.fps > 0 {
            Duration::from_nanos(1_000_000_000u64.div_ceil(c.fps.min(30)))
        } else {
            FRAME_INTERVAL
        };
        thread::sleep(interval.saturating_sub(now.elapsed()));
    }
}
