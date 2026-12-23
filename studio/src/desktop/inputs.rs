use super::*;
use std::io;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_sites_cannot_change_a_stateful_dense_script() {
        let src = r#"<canvas></canvas><script>
          const ctx = document.querySelector("canvas").getContext("2d");
          let count = 0;
          function draw() {
            for(let y=0;y<200;y++) for(let x=0;x<320;x++) {
              ctx.fillStyle = 'rgb('+(++count)+',0,0)';
              ctx.fillRect(x, y, 1, 1);
            }
            requestAnimationFrame(draw);
          }
          requestAnimationFrame(draw);
        </script>"#;
        let sites = vec![[50, 50], [200, 150]];
        let render = native::Renderer::load_at(src, &Value::Null, Some(&sites)).unwrap();
        let mut points = sites.clone();
        points.push([49, 50]);
        workspace::append_backdrop(&mut points);
        let preview = ScriptLayout::new(Arc::new(points), sites.clone());
        let hidden = ScriptLayout::new(Arc::new(sites.clone()), sites);
        for (frame, layout) in [&hidden, &preview, &hidden].into_iter().enumerate() {
            let colors = render
                .tick_at(frame as f64, &Value::Null, None, layout.sites(&render))
                .unwrap();
            let samples = layout.expand(colors);
            let start = 1 + frame as u8 * 2;
            assert_eq!(samples[..2], [[start, 0, 0], [start + 1, 0, 0]]);
            if frame == 1 {
                assert_eq!(samples[2], [start, 0, 0]);
                assert_eq!(samples[802], [start + 1, 0, 0]);
            }
        }
    }

    #[test]
    fn a_script_frame_cannot_be_reused_after_a_same_length_move() {
        let before = Arc::new(vec![[5, 6]]);
        let after = Arc::new(vec![[20, 6]]);
        let feed = Feed {
            render: Default::default(),
            control: Default::default(),
            latest: Arc::new(Mutex::new(Some(Sampled {
                points: Some(before.clone()),
                colors: vec![[200, 0, 0]],
            }))),
        };
        assert_eq!(feed.read_at(&before), Some(vec![[200, 0, 0]]));
        assert_eq!(feed.read_at(&after), None);
    }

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

pub(super) struct ScriptLayout {
    points: Arc<models::Points>,
    pub output: models::Points,
    nearest: std::sync::OnceLock<Vec<usize>>,
}
impl ScriptLayout {
    pub fn new(points: Arc<models::Points>, output: models::Points) -> Self {
        Self {
            points,
            output,
            nearest: Default::default(),
        }
    }
    fn sites(&self, render: &native::Renderer) -> &models::Points {
        if render.dense() {
            &self.output
        } else {
            &self.points
        }
    }
    fn expand(&self, colors: models::Preview) -> models::Preview {
        if colors.len() == self.points.len() {
            return colors;
        }
        // Only sparse JS kernels need interpolation. Flood once per layout
        // from the actual output sites (including the legacy keyboard).
        let nearest = self.nearest.get_or_init(|| {
            let mut owners = vec![usize::MAX; 320 * 200];
            let mut queue = std::collections::VecDeque::new();
            let pixel = |[x, y]: [u16; 2]| y as usize * 320 + x as usize;
            for (i, &point) in self.output.iter().enumerate() {
                let p = pixel(point);
                if owners[p] == usize::MAX {
                    owners[p] = i;
                    queue.push_back(p);
                }
            }
            while let Some(p) = queue.pop_front() {
                let mut visit = |q: usize| {
                    if owners[q] == usize::MAX {
                        owners[q] = owners[p];
                        queue.push_back(q);
                    }
                };
                if p % 320 != 0 {
                    visit(p - 1);
                }
                if p % 320 != 319 {
                    visit(p + 1);
                }
                if p >= 320 {
                    visit(p - 320);
                }
                if p < 320 * 199 {
                    visit(p + 320);
                }
            }
            self.points.iter().map(|&p| owners[pixel(p)]).collect()
        });
        nearest.iter().map(|&i| colors[i]).collect()
    }
}

// One-slot mailbox: never queue stale frames behind a slow device.
struct Sampled {
    points: Option<Arc<models::Points>>,
    colors: models::Preview,
}
pub(super) struct Feed {
    pub(super) render: Arc<Mutex<diagnostics::Meter>>,
    latest: Arc<Mutex<Option<Sampled>>>,
    control: Arc<Mutex<Control>>,
}
#[derive(Default)]
struct Control {
    layout: Option<Arc<ScriptLayout>>,
    tap: Option<[u16; 2]>,
    values: Value,
    paused: bool,
    error: Option<String>,
}
impl Feed {
    pub fn tap(&self, point: [u16; 2]) {
        self.control.lock().unwrap().tap = Some(point)
    }
    pub fn update(
        &self,
        p: &Profile,
        paused: bool,
        layout: Option<Arc<ScriptLayout>>,
    ) -> Option<String> {
        let mut c = self.control.lock().unwrap();
        c.paused = paused;
        c.layout = layout;
        let values = &p.params[&p.script];
        if &c.values != values {
            c.values = values.clone();
        }
        c.error.clone()
    }
    pub fn read(&self) -> Option<models::Preview> {
        self.latest
            .lock()
            .unwrap()
            .as_ref()
            .map(|f| f.colors.clone())
    }
    /// A frame in flight when the editor moved a device can have the right
    /// length but sample completely different positions. Match its layout.
    pub fn read_at(&self, points: &Arc<models::Points>) -> Option<models::Preview> {
        let frame = self.latest.lock().unwrap();
        let frame = frame.as_ref()?;
        Arc::ptr_eq(frame.points.as_ref()?, points).then(|| frame.colors.clone())
    }
    pub fn open(mode: usize, script: &str) -> io::Result<Self> {
        Self::configured(mode, script, Value::Null, None)
    }
    pub fn configured(
        mode: usize,
        script: &str,
        values: Value,
        layout: Option<Arc<ScriptLayout>>,
    ) -> io::Result<Self> {
        let latest = Arc::new(Mutex::new(None));
        let weak = Arc::downgrade(&latest);
        let control = Arc::new(Mutex::new(Control {
            values,
            layout,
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
                        let (mut values, initial) = {
                            let c = ctl.lock().unwrap();
                            (c.values.clone(), c.layout.clone())
                        };
                        let mut render = native::Renderer::load_at(
                            &source,
                            &values,
                            initial.as_ref().map(|l| &l.output),
                        )?;
                        drop(initial);
                        let mut t = 0.;
                        let mut last = Instant::now();
                        let mut retry = last;
                        while weak.strong_count() > 0 {
                            let now = Instant::now();
                            let (tap, paused, changes, layout) = {
                                let mut c = ctl.lock().unwrap();
                                (
                                    c.tap.take(),
                                    c.paused,
                                    (values != c.values).then(|| c.values.clone()),
                                    c.layout.clone(),
                                )
                            };
                            let output = layout.as_ref().map(|l| &l.output);
                            if changes.is_some() || output.is_some_and(|p| render.needs_reload(p)) {
                                if let Some(new) = changes {
                                    values = new;
                                }
                                render = native::Renderer::load_at(&source, &values, output)?;
                            } else if paused
                                && t > 0.
                                && !output.is_some_and(|p| render.needs_sites(p))
                            {
                                if let (Some(slot), Some(layout)) = (weak.upgrade(), &layout) {
                                    let colors =
                                        layout.expand(render.resample(layout.sites(&render)));
                                    *slot.lock().unwrap() = Some(Sampled {
                                        colors,
                                        points: Some(layout.points.clone()),
                                    });
                                }
                                last = now;
                                thread::sleep(Duration::from_millis(32));
                                continue;
                            }
                            if !paused || t == 0. {
                                t += now.duration_since(last).as_secs_f64() * 1000.;
                            }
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
                            let colors = match &layout {
                                Some(l) => {
                                    l.expand(render.tick_at(t, &audio, tap, l.sites(&render))?)
                                }
                                None => models::expand(render.tick(t, &audio, tap)?),
                            };
                            if let Some(slot) = weak.upgrade() {
                                *slot.lock().unwrap() = Some(Sampled {
                                    points: layout.map(|l| l.points.clone()),
                                    colors,
                                });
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
                        *slot.lock().unwrap() = Some(Sampled {
                            points: None,
                            colors: models::expand(frame),
                        });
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
