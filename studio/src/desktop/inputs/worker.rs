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
struct Script {
    source: Option<(u64, Result<String, String>)>,
    renderer: Option<(Arc<Value>, native::Renderer)>,
    capture: Option<Arc<audio::Capture>>,
    t: f64,
}

impl Script {
    fn frame(&mut self, id: &str, load: Loader, c: &Control) -> Result<models::Preview, String> {
        if self
            .source
            .as_ref()
            .is_none_or(|(rev, _)| *rev != c.revision)
        {
            let source = load(id);
            if self.source.as_ref().is_some_and(|(_, old)| *old != source) {
                self.renderer = None;
                self.t = 0.;
            }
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
            && c.paused
            && !c.layout.as_ref().is_some_and(|l| render.needs_sites(l.sites(render)))
        {
            if let Some(layout) = &c.layout {
                return Ok(layout.expand(render.resample(layout.sites(render))));
            }
        }
        if render.audio && self.capture.is_none() {
            self.capture = audio::Capture::open();
        }
        let audio = if render.audio {
            self.capture
                .as_ref()
                .map_or_else(audio::silence, |a| a.snapshot())
        } else {
            self.capture = None;
            Value::Null
        };
        Ok(match &c.layout {
            Some(l) => l.expand(render.tick_at(self.t, &audio, c.tap, l.sites(render))?),
            None => models::expand(render.tick(self.t, &audio, c.tap)?),
        })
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
            script.renderer = None;
            script.capture = None;
        } else {
            let finished = Instant::now();
            meter.lock().unwrap().record(finished, Some(finished - now));
        }
        let Some(slot) = weak.upgrade() else { break };
        slot.lock().unwrap().publish(c.generation, result);
        drop(slot);
        thread::sleep(FRAME_INTERVAL.saturating_sub(now.elapsed()));
    }
}
