use super::*;
use std::io;

mod layers;
pub(super) use layers::{LayerFeeds, LayerFrames};
pub(super) mod loops;
pub(super) mod reactive;
mod worker;

#[cfg(test)]
mod pack_tests;
#[cfg(test)]
mod pixel_tests;
#[cfg(test)]
mod tests;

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

// Configuration and latest sample share a lock. A render can only publish
// into the generation it sampled, even if a slider or remap raced the JS.
pub(super) struct Feed {
    pub(super) render: Arc<Mutex<diagnostics::Meter>>,
    control: Arc<Mutex<Control>>,
}
type Loader = fn(&str) -> Result<String, String>;

#[derive(Clone, Default)]
struct Control {
    screen: screen_effects::Input,
    layout: Option<Arc<ScriptLayout>>,
    tap: Option<[u16; 2]>,
    values: Arc<Value>,
    paused: bool,
    speed: u16,
    revision: u64,
    generation: u64,
    // Invalidates speculative work immediately, even inside a long JS tick.
    invalid: Arc<std::sync::atomic::AtomicBool>,
    error: Option<String>,
    status: loops::Status,
    fps: u64,
    latest: Option<Arc<models::Preview>>,
}

impl Control {
    fn set_screen(&mut self, id: &str, input: &screen_effects::Input) {
        use screen_effects::Input;
        if !screen_effects::is_screen(id) {
            return;
        }
        // A new frame must not invalidate an in-flight render. Revocation,
        // pause and capture failure must, even if the script was asleep.
        if std::mem::discriminant(&self.screen) != std::mem::discriminant(input) {
            // A worker can miss an entire revoke/re-enable cycle.
            self.invalid
                .store(true, std::sync::atomic::Ordering::Release);
            self.invalid = Default::default();
            self.generation = self.generation.wrapping_add(1);
            self.error = None;
            if !matches!(input, Input::Paused) {
                self.latest = None;
            }
        }
        self.screen = input.clone();
    }

    fn configure(
        &mut self,
        values: &Value,
        layout: Option<&Arc<ScriptLayout>>,
        paused: bool,
        speed: u16,
        revision: u64,
    ) {
        self.paused = paused;
        self.speed = speed;
        let same_layout = match (&self.layout, layout) {
            (Some(old), Some(new)) => Arc::ptr_eq(old, new),
            (None, None) => true,
            _ => false,
        };
        let changed = self.values.as_ref() != values;
        if changed || !same_layout || self.revision != revision {
            if changed
                || self.revision != revision
                || self.layout.as_ref().map(|l| &l.output) != layout.map(|l| &l.output)
            {
                self.invalid
                    .store(true, std::sync::atomic::Ordering::Release);
                self.invalid = Default::default();
            }
            if changed {
                self.values = Arc::new(values.clone());
            }
            self.tap = None;
            self.revision = revision;
            self.layout = layout.cloned();
            self.latest = None;
            self.error = None;
            self.status = Default::default();
            self.generation = self.generation.wrapping_add(1);
        }
    }

    fn interact(&mut self, point: [u16; 2]) {
        // Preview taps are broadcast to all layers. Only live scripts can
        // register a handler; never evict their autonomous neighbours.
        if self.status.phase != loops::Phase::Direct && !self.status.accepts_taps {
            return;
        }
        self.tap = Some(point);
        self.generation = self.generation.wrapping_add(1);
        self.latest = None;
    }

    fn publish(&mut self, generation: u64, result: Result<models::Preview, String>) {
        if self.generation == generation {
            match result {
                Ok(colors) => {
                    self.latest = Some(Arc::new(colors));
                    self.error = None;
                }
                Err(error) => {
                    self.error = Some(error);
                    self.latest = None;
                }
            }
        }
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        if let Ok(c) = self.control.lock() {
            c.invalid.store(true, std::sync::atomic::Ordering::Release);
        }
    }
}

impl Feed {
    pub fn tap(&self, point: [u16; 2]) {
        self.control.lock().unwrap().interact(point);
    }
    pub fn status(&self) -> loops::Status {
        let c = self.control.lock().unwrap();
        let mut status = c.status;
        if c.paused {
            status.calculated = 0.;
            status.replayed = 0.;
        }
        status
    }
    pub fn update(
        &self,
        p: &Profile,
        paused: bool,
        layout: Option<Arc<ScriptLayout>>,
        revision: u64,
        screen: &screen_effects::Input,
    ) -> Option<String> {
        let mut c = self.control.lock().unwrap();
        c.set_screen(&p.script, screen);
        c.fps = playback_fps(p);
        c.configure(
            &p.params[&p.script],
            layout.as_ref(),
            paused,
            p.speed as u16,
            revision,
        );
        c.error.clone()
    }
    pub fn read(&self) -> Option<models::Preview> {
        self.control.lock().unwrap().latest.as_deref().cloned()
    }
    pub fn read_at(&self, points: &Arc<models::Points>) -> Option<models::Preview> {
        let c = self.control.lock().unwrap();
        if Arc::ptr_eq(&c.layout.as_ref()?.points, points) {
            c.latest.as_deref().cloned()
        } else {
            None
        }
    }
    pub fn open(mode: usize, script: &str) -> io::Result<Self> {
        Self::configured(mode, script, Value::Null, None, false)
    }
    pub fn configured(
        mode: usize,
        script: &str,
        values: Value,
        layout: Option<Arc<ScriptLayout>>,
        paused: bool,
    ) -> io::Result<Self> {
        if mode != 2 {
            return Self::listen(std::net::UdpSocket::bind("127.0.0.1:21324")?);
        }
        Self::script(
            script,
            store::load,
            Control {
                values: Arc::new(values),
                paused,
                layout,
                speed: 100,
                ..Control::default()
            },
        )
    }
    fn script(script: &str, load: Loader, initial: Control) -> io::Result<Self> {
        let control = Arc::new(Mutex::new(initial));
        let weak = Arc::downgrade(&control);
        let render = Arc::new(Mutex::new(diagnostics::Meter::default()));
        let meter = render.clone();
        let id = script.to_owned();
        thread::Builder::new()
            .name("RGB Canvas".into())
            .stack_size(4 * 1024 * 1024)
            .spawn(move || worker::run(&id, load, weak, meter))?;
        Ok(Self { render, control })
    }
    pub(super) fn listen(socket: std::net::UdpSocket) -> io::Result<Self> {
        let control = Arc::new(Mutex::new(Control::default()));
        let weak = Arc::downgrade(&control);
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
                        slot.lock().unwrap().latest = Some(Arc::new(models::expand(frame)));
                    } else if n >= 2 && buf[..2] == [2, 0] {
                        expires = Instant::now();
                    }
                }
                if Instant::now() >= expires {
                    slot.lock().unwrap().latest = None;
                }
            }
        });
        Ok(Self {
            control,
            render: Default::default(),
        })
    }
}

pub(super) fn playback_fps(p: &Profile) -> u64 {
    p.outputs["mapping"]["fps"]
        .as_u64()
        .unwrap_or(30)
        .clamp(1, 30)
}
