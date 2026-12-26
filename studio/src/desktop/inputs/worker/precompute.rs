//! Each job owns a private QuickJS context. Only the completed LED timeline
//! crosses back to the display worker; no simulated frame is published live.
use super::*;
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc,
};

const MAX_ACTIVE: usize = 2;
static ACTIVE: AtomicUsize = AtomicUsize::new(0);

struct Permit;
impl Permit {
    fn acquire() -> Option<Self> {
        ACTIVE
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < MAX_ACTIVE).then_some(n + 1)
            })
            .ok()
            .map(|_| Self)
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        ACTIVE.fetch_sub(1, Ordering::Release);
    }
}

pub(super) struct Job {
    cancel: Arc<AtomicBool>,
    progress: Arc<Mutex<loops::Status>>,
    result: mpsc::Receiver<loops::Cache>,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

#[derive(Clone, Copy)]
pub(super) struct Start {
    instant: Instant,
    epoch_ms: u64,
    pub base: f64,
}
impl Start {
    fn expired(self) -> bool {
        self.instant.elapsed() >= Duration::from_secs(600)
    }
    pub fn new(base: f64) -> Self {
        Self {
            instant: Instant::now(),
            epoch_ms: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
            base,
        }
    }
}

impl Job {
    pub fn launch(
        source: Arc<str>,
        c: &Control,
        weak: Weak<Mutex<Control>>,
        start: Start,
        cache: loops::Cache,
    ) -> Self {
        let cancel = Arc::new(AtomicBool::new(false));
        let progress = Arc::new(Mutex::new(cache.status));
        let (tx, result) = mpsc::channel();
        let job = Self {
            cancel: cancel.clone(),
            progress: progress.clone(),
            result,
        };
        let values = c.values.clone();
        let layout = c.layout.clone();
        let invalid = c.invalid.clone();
        // Queue before allocating a VM. Dropping the sender on spawn failure
        // or panic also returns the display worker to ordinary live rendering.
        let _ = thread::Builder::new()
            .name("RGB precompute".into())
            .stack_size(4 * 1024 * 1024)
            .spawn(move || {
                let cancelled =
                    move || cancel.load(Ordering::Acquire) || invalid.load(Ordering::Acquire);
                let stop = cancelled.clone();
                let gone = weak.clone();
                let mut slot = None;
                let mut last_update = Instant::now();
                let result = calculate(
                    &source,
                    &values,
                    layout.as_deref(),
                    cache,
                    start,
                    move || stop() || gone.strong_count() == 0 || start.expired(),
                    |status| {
                        loop {
                            if cancelled() || start.expired() {
                                return false;
                            }
                            let Some(control) = weak.upgrade() else {
                                return false;
                            };
                            let paused = control.lock().unwrap().paused;
                            drop(control);
                            if paused {
                                slot = None;
                            } else {
                                if slot.is_none() {
                                    slot = Permit::acquire();
                                }
                                if slot.is_some() {
                                    break;
                                }
                            }
                            thread::sleep(Duration::from_millis(16));
                        }
                        if last_update.elapsed() >= Duration::from_millis(50) {
                            *progress.lock().unwrap() = status;
                            last_update = Instant::now();
                        }
                        true
                    },
                );
                let _ = tx
                    .send(result.unwrap_or_else(|_| loops::Cache::direct("Précalcul interrompu")));
            });
        job
    }

    pub fn poll(&self, cache: &mut loops::Cache) -> bool {
        match self.result.try_recv() {
            Ok(done) => *cache = done,
            Err(mpsc::TryRecvError::Disconnected) => {
                *cache = loops::Cache::direct("Précalcul indisponible")
            }
            Err(mpsc::TryRecvError::Empty) => {
                cache.status = *self.progress.lock().unwrap();
                return false;
            }
        }
        true
    }
}

// Use integer frame numbers to avoid accumulating floating-point drift at
// 300/600 seconds. The existing matcher can stop the run much earlier.
pub(super) fn calculate(
    source: &str,
    values: &Value,
    layout: Option<&ScriptLayout>,
    mut cache: loops::Cache,
    start: Start,
    cancelled: impl Fn() -> bool + 'static,
    mut ready: impl FnMut(loops::Status) -> bool,
) -> Result<loops::Cache, String> {
    if !ready(cache.status) {
        return Err("cancelled".into());
    }
    let output = layout.map(|l| &l.output);
    let begun = Instant::now();
    let mut verifying = false;
    let limit = Duration::from_secs(300);
    let deadline = std::rc::Rc::new(std::cell::Cell::new(start.instant + 2 * limit));
    let guard = deadline.clone();
    let renderer =
        native::Renderer::simulated(source, values, output, start.epoch_ms, move || {
            cancelled() || Instant::now() >= guard.get()
        })?;
    let mut frames = 0u32;
    while cache.searching() {
        let t = f64::from(frames) * 1000. / 30.;
        cache.advance(t, t);
        if !cache.searching() {
            break;
        }
        if !ready(cache.status) {
            if start.expired() {
                cache.finish(t);
                break;
            }
            return Err("cancelled".into());
        }
        // The simulated limits normally win, but a very expensive script
        // must also obey the original wall-time limits.
        if cache.status.phase == loops::Phase::Capture && start.instant.elapsed() >= limit {
            cache.end_capture(t);
        }
        if !verifying && cache.status.phase == loops::Phase::Checking {
            verifying = true;
            deadline.set(deadline.get().min(Instant::now() + limit));
        }
        if Instant::now() >= deadline.get() {
            cache.finish(t);
            break;
        }
        let frame = match output {
            Some(points) => renderer.tick_at(t, &Value::Null, None, points),
            None => renderer
                .tick(t, &Value::Null, None)
                .map(|frame| frame.to_vec()),
        };
        if Instant::now() >= deadline.get() {
            cache.finish(t);
            break;
        }
        let colors = frame?;
        if renderer.audio.get() {
            return Ok(loops::Cache::direct("Audio ou capteurs"));
        }
        cache.observe(t, t, &colors);
        frames += 1;
        let elapsed = begun.elapsed().as_secs_f64();
        cache.status.compute_ms = elapsed * 1000.;
        cache.status.simulation_fps = f64::from(frames) / elapsed.max(0.000001);
    }
    Ok(cache)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn precompute_is_cancelled_between_ticks_and_interrupts_js() {
        let mut ticks = 0;
        let result = calculate(
            "<script>requestAnimationFrame(function f(){requestAnimationFrame(f)})</script>",
            &Value::Null,
            None,
            loops::Cache::new(87, loops::LIMIT),
            Start::new(0.),
            || false,
            |_| {
                ticks += 1;
                ticks < 9
            },
        );
        assert!(result.is_err());
        assert_eq!(ticks, 9);
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let r = native::Renderer::simulated(
            "<script>requestAnimationFrame(()=>{while(true){}})</script>",
            &Value::Null,
            None,
            0,
            move || flag.load(Ordering::Acquire),
        )
        .unwrap();
        stop.store(true, Ordering::Release);
        let start = Instant::now();
        assert!(r.tick(33., &Value::Null, None).is_err());
        assert!(start.elapsed() < Duration::from_millis(250));
    }

    #[test]
    #[ignore = "run alone: exercises process-wide precompute limit and cancellation"]
    fn multiple_layers_share_slots_and_pause_releases_them() {
        fn random(_: &str) -> Result<String, String> {
            Ok(r#"<canvas></canvas><script>const ctx=document.querySelector('canvas').getContext('2d');
            function draw(){
                ctx.fillStyle='rgb('+Math.floor(Math.random()*256)+',34,64)';
                ctx.fillRect(0,0,320,200);requestAnimationFrame(draw);
            } requestAnimationFrame(draw)</script>"#.into())
        }
        let feeds: Vec<_> = (0..4)
            .map(|_| {
                Feed::script(
                    "test",
                    random,
                    Control {
                        speed: 100,
                        ..Default::default()
                    },
                )
                .unwrap()
            })
            .collect();
        let wait = |expected| {
            let since = Instant::now();
            while ACTIVE.load(Ordering::Acquire) != expected {
                assert!(since.elapsed() < Duration::from_secs(3));
                thread::sleep(Duration::from_millis(5));
            }
        };
        wait(2);
        thread::sleep(Duration::from_millis(220));
        let progress: Vec<_> = feeds.iter().map(|f| f.status().elapsed_ms).collect();
        println!("simulated ms after 220ms: {progress:?}");
        assert_eq!(progress.iter().filter(|&&ms| ms > 0.).count(), 2);
        assert!(feeds.iter().all(|f| f.read().is_some()));
        for feed in &feeds {
            feed.control.lock().unwrap().paused = true;
        }
        wait(0);
        let frozen = feeds[0].read();
        thread::sleep(Duration::from_millis(70));
        assert_eq!(feeds[0].read(), frozen);
        for feed in &feeds {
            feed.control.lock().unwrap().paused = false;
        }
        wait(2);
        for feed in &feeds {
            let mut c = feed.control.lock().unwrap();
            let old = c.invalid.clone();
            c.configure(&json!({"red":2}), None, true, 100, 0);
            assert!(old.load(Ordering::Acquire));
            assert!(c.latest.is_none());
        }
        wait(0);
        drop(feeds);
    }
}
