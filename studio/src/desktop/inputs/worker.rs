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

// Each worker owns a QuickJS context and clock. A parameter edit replaces the
// context, never the thread; only an installation revision reopens the file.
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
    capture: Option<Arc<audio::Capture>>,
    pub(super) t: f64,
}

impl Script {
    pub(super) fn frame(
        &mut self,
        id: &str,
        load: Loader,
        c: &Control,
    ) -> Result<models::Preview, String> {
        let was_replaying = self.replaying;
        self.replaying = false;
        let revised = self
            .source
            .as_ref()
            .is_some_and(|(rev, _)| *rev != c.revision);
        if self
            .source
            .as_ref()
            .is_none_or(|(rev, _)| *rev != c.revision)
        {
            let source = load(id).map(Arc::<str>::from);
            if self.source.as_ref().is_some_and(|(_, old)| *old != source) {
                self.renderer = None;
                self.t = 0.;
            }
            self.eligibility = source.as_deref().ok().map(native::admission);
            self.source = Some((c.revision, source));
        }
        let source = self
            .source
            .as_ref()
            .unwrap()
            .1
            .as_ref()
            .map_err(Clone::clone)?;
        let output = c.layout.as_ref().map(|l| &l.output);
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
            self.cache = match self.eligibility {
                Some(Ok(admission)) => {
                    let mut cache = loops::Cache::new(output.map_or(87, Vec::len), loops::LIMIT);
                    if cache.status.reason.is_empty() {
                        cache.status.reason = if reason.is_empty() { admission } else { reason };
                    }
                    cache
                }
                Some(Err(reason)) => loops::Cache::direct(reason),
                None => loops::Cache::direct("Script indisponible"),
            };
            self.started =
                (!c.paused && self.cache.searching()).then(|| precompute::Start::new(self.t));
            self.token = Some(c.invalid.clone());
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
        if render.audio.get() && self.capture.is_none() {
            self.capture = audio::Capture::open();
        }
        let audio = if render.audio.get() {
            self.capture
                .as_ref()
                .map_or_else(audio::silence, |a| a.snapshot())
        } else {
            self.capture = None;
            Value::Null
        };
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
            if attempted == Some(c.generation) && (c.paused || c.error.is_some()) {
                None
            } else {
                let request = c.clone();
                c.tap = None;
                Some(request)
            }
        };
        let Some(c) = request else {
            thread::sleep(Duration::from_millis(32));
            continue;
        };
        attempted = Some(c.generation);
        let result = script.frame(id, load, &c);
        if result.is_err() {
            script.job = None;
            script.cache = loops::Cache::direct("Erreur QuickJS");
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
