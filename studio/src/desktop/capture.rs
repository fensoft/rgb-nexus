//! An opted-in screen source has one background reader per display/rate.
//! Only the latest downscaled BGRA image crosses into the render loop.
use super::{inputs::LayerFrames, models};
use rgb_hub::compositor::Screen;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::{mpsc, Arc, Mutex, Weak},
    thread,
    time::{Duration, Instant},
};

#[cfg(windows)]
#[path = "capture/windows.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "capture/mac.rs"]
mod platform;
#[cfg(target_os = "macos")]
pub(super) use platform::cancelled;
pub(super) use platform::{displays, request_access};

const MISSING: &str = "Écran déconnecté";
const FAILED: &str = "Capture indisponible";
#[cfg(any(test, target_os = "macos"))]
const DENIED: &str = "Accès à l’écran refusé";
pub(super) const WIDTH: usize = 160;
pub(super) const HEIGHT: usize = 100;
type Image = Vec<[u8; 4]>;
enum Update {
    Pixels(Image),
    #[cfg(any(test, target_os = "macos"))]
    Idle,
    Waiting,
}
type Capture = Result<Update, &'static str>;

// Keep OS device paths and hardware identifiers out of portable profiles.
fn display_id(raw: &[u8]) -> String {
    format!("{:x}", Sha256::digest(raw))
}

fn index(point: [u16; 2], region: [u8; 4], edges: bool) -> usize {
    let [mut x, mut y] = point.map(usize::from);
    if edges {
        // Compare distances in normalized scene space, then project onto
        // the nearest side of the crop (not of the full monitor).
        if x.min(319 - x) * 199 < y.min(199 - y) * 319 {
            x = if x < 160 { 0 } else { 319 };
        } else {
            y = if y < 100 { 0 } else { 199 };
        }
    }
    let [left, top, w, h] = region.map(usize::from);
    let x0 = left * WIDTH / 100;
    let y0 = top * HEIGHT / 100;
    let col = x0 + x * ((left + w) * WIDTH / 100 - x0) / 320;
    let row = y0 + y * ((top + h) * HEIGHT / 100 - y0) / 200;
    row * WIDTH + col
}

fn smooth(old: u8, new: u8, amount: u8) -> u8 {
    // At 100% still admit 1% of the new color. Round movement away from
    // zero so even single-level differences eventually disappear.
    let step = (u16::from(old.abs_diff(new)) * u16::from(100 - amount.min(99))).div_ceil(100) as u8;
    if old < new {
        old + step
    } else {
        old - step
    }
}

#[derive(Default, Clone)]
struct Latest {
    generation: u64,
    stream: u64,
    reset_image: bool,
    result: Option<Result<Arc<Image>, &'static str>>,
}

impl Latest {
    fn publish(&mut self, capture: Capture) {
        self.generation = self.generation.wrapping_add(1);
        match capture {
            Ok(Update::Pixels(image)) => self.result = Some(Ok(Arc::new(image))),
            // ScreenCaptureKit can skip unchanged frames. Continue smoothing
            // at capture cadence even when there are no new pixels.
            #[cfg(any(test, target_os = "macos"))]
            Ok(Update::Idle) => (),
            Ok(Update::Waiting) | Err(_) => {
                if matches!(self.result, Some(Ok(_))) {
                    self.stream = self.stream.wrapping_add(1);
                    self.reset_image = true;
                }
                self.result = capture.err().map(Err);
            }
        }
    }
}

pub(super) struct Worker {
    // Disconnect wakes recv_timeout immediately, even during error backoff.
    _stop: mpsc::Sender<()>,
    latest: Arc<Mutex<Latest>>,
}

impl Worker {
    pub(super) fn image(&self) -> Result<Option<Arc<Image>>, &'static str> {
        let mut latest = self.latest.lock().unwrap();
        // Even if the engine skipped the entire startup interval, the raw
        // screen-effect consumer must discard its previous display history.
        if std::mem::take(&mut latest.reset_image) && matches!(latest.result, Some(Ok(_))) {
            return Ok(None);
        }
        latest.result.clone().transpose()
    }

    // Both the layer pool and native display effects can request primary
    // at 30 Hz. A weak slot cannot keep a reader alive after either opts out.
    pub(super) fn subscribe(display: &str, fps: u8) -> Result<Arc<Self>, &'static str> {
        static PRIMARY: Mutex<Weak<Worker>> = Mutex::new(Weak::new());
        if display.is_empty() && fps == 30 {
            Self::share(&PRIMARY, || Self::start(display, fps))
        } else {
            Self::start(display, fps).map(Arc::new)
        }
    }

    fn share(
        slot: &Mutex<Weak<Self>>,
        start: impl FnOnce() -> Result<Self, &'static str>,
    ) -> Result<Arc<Self>, &'static str> {
        let mut slot = slot.lock().unwrap();
        if let Some(reader) = slot.upgrade() {
            return Ok(reader);
        }
        let reader = Arc::new(start()?);
        *slot = Arc::downgrade(&reader);
        Ok(reader)
    }

    fn start(display: &str, fps: u8) -> Result<Self, &'static str> {
        let display = display.to_owned();
        let (stop, signal) = mpsc::channel();
        let latest = Arc::new(Mutex::new(Latest::default()));
        let slot = latest.clone();
        thread::Builder::new()
            .name("RGB Ambilight".into())
            .spawn(move || {
                let mut stream = platform::Stream::default();
                run(fps, signal, &slot, || stream.read(&display, fps));
            })
            .map_err(|_| FAILED)?;
        Ok(Self {
            _stop: stop,
            latest,
        })
    }
}

fn run(
    fps: u8,
    signal: mpsc::Receiver<()>,
    slot: &Mutex<Latest>,
    mut read: impl FnMut() -> Capture,
) {
    let period = Duration::from_secs_f64(1.0 / f64::from(fps.clamp(1, 60)));
    while signal.try_recv() == Err(mpsc::TryRecvError::Empty) {
        let start = Instant::now();
        let image = read();
        let delay = if image.is_err() {
            Duration::from_secs(1)
        } else {
            period
        };
        slot.lock().unwrap().publish(image);
        if signal.recv_timeout(delay.saturating_sub(start.elapsed()))
            != Err(mpsc::RecvTimeoutError::Timeout)
        {
            break;
        }
    }
}

struct Output {
    stream: u64,
    screen: Screen,
    sites: Arc<models::Points>,
    offsets: Vec<usize>,
    generation: u64,
    colors: Option<Arc<models::Preview>>,
}

impl Output {
    fn sample(&mut self, generation: u64, image: &Image) -> Arc<models::Preview> {
        if let Some(colors) = &self.colors {
            if self.generation == generation {
                return colors.clone();
            }
        }
        let previous = self.colors.as_deref();
        let colors: models::Preview = self
            .offsets
            .iter()
            .enumerate()
            .map(|(i, &offset)| {
                let [b, g, r, _] = image[offset];
                let rgb = [r, g, b];
                match previous {
                    Some(prev) if self.screen.smoothing > 0 => {
                        std::array::from_fn(|c| smooth(prev[i][c], rgb[c], self.screen.smoothing))
                    }
                    _ => rgb,
                }
            })
            .collect();
        self.generation = generation;
        self.colors.insert(Arc::new(colors)).clone()
    }
}

#[derive(Default)]
pub(super) struct Pool {
    workers: Vec<(String, u8, Arc<Worker>)>,
    outputs: HashMap<usize, Output>,
}

impl Pool {
    pub fn update(
        &mut self,
        requests: &[(usize, Screen)],
        points: &Arc<models::Points>,
        frames: &mut LayerFrames,
    ) {
        self.update_with(requests, points, frames, Worker::subscribe);
    }

    fn update_with(
        &mut self,
        requests: &[(usize, Screen)],
        points: &Arc<models::Points>,
        frames: &mut LayerFrames,
        mut start: impl FnMut(&str, u8) -> Result<Arc<Worker>, &'static str>,
    ) {
        self.workers.retain(|(id, fps, _)| {
            requests
                .iter()
                .any(|(_, s)| s.display == *id && s.fps == *fps)
        });
        self.outputs.retain(|i, out| {
            Arc::ptr_eq(&out.sites, points)
                && requests.iter().any(|(j, s)| i == j && out.screen == *s)
        });
        for (i, screen) in requests {
            frames.colors[*i] = None;
            frames.errors[*i] = None;
            let worker = match self
                .workers
                .iter()
                .find(|(id, fps, _)| *id == screen.display && *fps == screen.fps)
            {
                Some((_, _, worker)) => worker,
                None => match start(&screen.display, screen.fps) {
                    Ok(worker) => {
                        self.workers
                            .push((screen.display.clone(), screen.fps, worker));
                        &self.workers.last().unwrap().2
                    }
                    Err(error) => {
                        frames.errors[*i] = Some(error.into());
                        continue;
                    }
                },
            };
            let latest = worker.latest.lock().unwrap().clone();
            match latest.result {
                Some(Ok(image)) => {
                    let output = self.outputs.entry(*i).or_insert_with(|| Output {
                        stream: latest.stream,
                        screen: screen.clone(),
                        sites: points.clone(),
                        offsets: points
                            .iter()
                            .map(|&p| index(p, screen.region, screen.edges))
                            .collect(),
                        generation: 0,
                        colors: None,
                    });
                    if output.stream != latest.stream {
                        output.stream = latest.stream;
                        output.colors = None;
                    }
                    frames.colors[*i] = Some(output.sample(latest.generation, &image));
                }
                Some(Err(error)) => {
                    self.outputs.remove(i);
                    frames.errors[*i] = Some(error.into());
                }
                None => {
                    self.outputs.remove(i);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
