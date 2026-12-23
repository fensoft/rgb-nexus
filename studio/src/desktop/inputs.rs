use super::*;
use std::io;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires local audio"]
    fn audio_stream() {
        check_stream("AudioSpectrum.html");
    }
    #[test]
    #[ignore = "requires installed marketplace cache"]
    fn marketplace_streams() {
        let market = super::super::market::Market::new();
        for title in ["Perlin Hue", "Audio Bubbles"] {
            let item = market.rows.iter().find(|r| r.title == title).unwrap();
            check_stream(item.local.as_deref().unwrap());
        }
    }
    #[test]
    #[ignore = "requires installed community packs"]
    fn community_streams() {
        let market = super::super::market::Market::new();
        for (repo, title) in [
            ("Pixelblaze", "KITT"),
            ("WLED", "Rainbow"),
            ("LedFx", "Bands"),
            ("OpenRGB", "Comet"),
            ("FastLED", "Pacifica"),
        ] {
            let row = market
                .rows
                .iter()
                .find(|r| r.variants().any(|v| v.repo == repo && v.title == title))
                .unwrap();
            println!("{repo}: {title}");
            check_stream(row.local.as_deref().unwrap());
        }
    }
    fn check_stream(script: &str) {
        let start = Instant::now();
        let feed = Feed::open(2, script).unwrap();
        for _ in 0..3000 {
            if let Some(frame) = feed.read() {
                println!("first frame {script}: {:?}", start.elapsed());
                assert!(
                    frame.iter().any(|c| *c != [16, 24, 40]),
                    "renderer fallback"
                );
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("no frame");
    }
}

// One-slot mailbox: never queue stale frames behind a slow device.
pub(super) struct Feed {
    pub(super) render: Arc<Mutex<diagnostics::Meter>>,
    latest: Arc<Mutex<Option<models::Preview>>>,
    control: Arc<Mutex<Control>>,
}
#[derive(Default)]
struct Control {
    points: Option<Arc<models::Points>>,
    tap: Option<[u16; 2]>,
    values: Value,
    paused: bool,
    error: Option<String>,
}
impl Feed {
    pub fn tap(&self, point: [u16; 2]) {
        self.control.lock().unwrap().tap = Some(point)
    }
    pub fn update(&self, p: &Profile, paused: bool, points: Arc<models::Points>) -> Option<String> {
        let mut c = self.control.lock().unwrap();
        c.paused = paused;
        c.points = Some(points);
        let values = &p.params[&p.script];
        if &c.values != values {
            c.values = values.clone();
        }
        c.error.clone()
    }
    pub fn read(&self) -> Option<models::Preview> {
        self.latest.lock().unwrap().clone()
    }
    pub fn open(mode: usize, script: &str) -> io::Result<Self> {
        Self::configured(mode, script, Value::Null)
    }
    pub fn configured(mode: usize, script: &str, values: Value) -> io::Result<Self> {
        let latest = Arc::new(Mutex::new(None));
        let weak = Arc::downgrade(&latest);
        let control = Arc::new(Mutex::new(Control {
            values,
            ..Control::default()
        }));
        if mode == 2 {
            let render = Arc::new(Mutex::new(diagnostics::Meter::default()));
            let meter = render.clone();
            let ctl = control.clone();
            let id = script.to_owned();
            thread::Builder::new()
                .name("RGB Canvas".into())
                .stack_size(4 * 1024 * 1024)
                .spawn(move || {
                    let run = || -> Result<(), String> {
                        let source = store::load(&id)?;
                        let mut capture = None;
                        let mut values = ctl.lock().unwrap().values.clone();
                        let mut render = native::Renderer::load(&source, &values)?;
                        let mut t = 0.;
                        let mut last = Instant::now();
                        let mut retry = last;
                        while weak.strong_count() > 0 {
                            let now = Instant::now();
                            let (tap, paused, changes, points) = {
                                let mut c = ctl.lock().unwrap();
                                (
                                    c.tap.take(),
                                    c.paused,
                                    (values != c.values).then(|| c.values.clone()),
                                    c.points.clone(),
                                )
                            };
                            if let Some(new) = changes {
                                values = new;
                                render = native::Renderer::load(&source, &values)?;
                            }
                            if paused && t > 0. {
                                if let (Some(slot), Some(points)) = (weak.upgrade(), points) {
                                    *slot.lock().unwrap() = Some(render.resample(&points));
                                }
                                last = now;
                                thread::sleep(Duration::from_millis(32));
                                continue;
                            }
                            t += now.duration_since(last).as_secs_f64() * 1000.;
                            last = now;
                            let audio = if render.audio {
                                if capture.is_none() && now >= retry {
                                    capture = audio::Capture::open();
                                    retry = now + Duration::from_secs(3)
                                }
                                capture
                                    .as_ref()
                                    .map_or_else(audio::silence, audio::Capture::snapshot)
                            } else {
                                Value::Null
                            };
                            let frame = match points {
                                Some(points) => render.tick_at(t, &audio, tap, &points)?,
                                None => models::expand(render.tick(t, &audio, tap)?),
                            };
                            if let Some(slot) = weak.upgrade() {
                                *slot.lock().unwrap() = Some(frame);
                                let finished = Instant::now();
                                meter.lock().unwrap().record(finished, Some(finished - now));
                            }
                            thread::sleep(
                                Duration::from_micros(16667).saturating_sub(now.elapsed()),
                            );
                        }
                        Ok(())
                    };
                    if let Err(e) = run() {
                        ctl.lock().unwrap().error = Some(e);
                    }
                })?;
            return Ok(Self {
                latest,
                control,
                render,
            });
        }
        Self::listen(std::net::UdpSocket::bind("127.0.0.1:21324")?)
    }
    pub(super) fn listen(socket: std::net::UdpSocket) -> io::Result<Self> {
        let latest = Arc::new(Mutex::new(None));
        let weak = Arc::downgrade(&latest);
        let control = Arc::new(Mutex::new(Control::default()));
        socket.set_read_timeout(Some(Duration::from_millis(5)))?;
        thread::spawn(move || {
            let mut buf = [0; 512];
            let mut expires = Instant::now();
            while weak.strong_count() > 0 {
                let result = socket.recv(&mut buf);
                let Some(slot) = weak.upgrade() else { break };
                if let Ok(n) = result {
                    if let Some(frame) = decode(&buf[..n]) {
                        expires = Instant::now() + Duration::from_secs(buf[1] as u64);
                        *slot.lock().unwrap() = Some(models::expand(frame));
                    } else if n >= 2 && buf[..2] == [2, 0] {
                        expires = Instant::now();
                    }
                }
                if Instant::now() >= expires {
                    *slot.lock().unwrap() = None;
                }
            }
        });
        Ok(Self {
            latest,
            control,
            render: Default::default(),
        })
    }
}
