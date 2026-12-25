use super::*;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rustfft::{num_complex::Complex32, FftPlanner};
use std::sync::{mpsc, Weak};
const N: usize = 4096;

// CPAL streams stay on their owning thread. Renderers share only the last
// spectrum and a sender whose final drop stops the capture thread.
static ACTIVE: Mutex<Weak<Capture>> = Mutex::new(Weak::new());
pub struct Capture {
    _restart: mpsc::Sender<()>,
    data: Arc<Mutex<(Instant, Value)>>,
}

#[test]
fn shared_capture_lives_only_while_subscribed() {
    let active = Mutex::new(Weak::new());
    let (tx, rx) = mpsc::channel();
    let first = Capture::subscribe(&active, move |_, commands| {
        tx.send(commands).unwrap();
    })
    .unwrap();
    let second = Capture::subscribe(&active, |_, _| panic!("duplicate stream")).unwrap();
    let commands = rx.recv_timeout(Duration::from_secs(2)).unwrap();
    *first.data.lock().unwrap() = (Instant::now(), json!({"level":-7}));
    assert_eq!(second.snapshot()["level"], -7);
    drop(first);
    assert_eq!(commands.try_recv(), Err(mpsc::TryRecvError::Empty));
    drop(second);
    assert_eq!(commands.try_recv(), Err(mpsc::TryRecvError::Disconnected));
}
pub fn silence() -> Value {
    json!({"level":-100,"freq":vec![0;200],"density":0,"status":"off"})
}
#[cfg(target_os = "macos")]
#[test]
fn loopback_requires_an_explicit_unambiguous_name() {
    let devices = [
        ("Built-in Mic", 0),
        ("BlackHole 2ch", 1),
        ("USB", 2),
        ("USB", 3),
    ];
    let select = |name| select_loopback(name, devices.into_iter());
    assert_eq!(select("BlackHole 2ch"), Some(1));
    assert_eq!(select("BlackHole"), None);
    assert_eq!(select("USB"), None);
    assert_eq!(select(""), None);
}

#[cfg(target_os = "macos")]
fn select_loopback<T, N: AsRef<str>>(
    name: &str,
    devices: impl Iterator<Item = (N, T)>,
) -> Option<T> {
    if name.trim().is_empty() {
        return None;
    }
    let mut matches = devices.filter(|(candidate, _)| candidate.as_ref() == name);
    let (_, device) = matches.next()?;
    matches.next().is_none().then_some(device)
}

#[cfg(target_os = "macos")]
pub fn selection() -> Option<String> {
    fs::read_to_string(keyboards::settings_path().with_file_name("audio-input.txt"))
        .or_else(|_| std::env::var("RGB_NEXUS_LOOPBACK_DEVICE"))
        .ok()
}

#[cfg(target_os = "macos")]
pub fn has_signal() -> bool {
    let Some(capture) = ACTIVE.lock().unwrap().upgrade() else {
        return false;
    };
    let data = capture.data.lock().unwrap();
    data.0.elapsed() <= Duration::from_millis(300)
        && data.1["level"].as_f64().is_some_and(|db| db > -90.)
}
#[cfg(target_os = "macos")]
pub const SYSTEM: &str = "System audio";

#[cfg(target_os = "macos")]
#[derive(Debug, PartialEq)]
enum Input<'a> {
    Off,
    System,
    Device(&'a str),
}

#[cfg(target_os = "macos")]
fn input_kind(name: &str, supported: bool) -> Input<'_> {
    match name {
        SYSTEM if supported => Input::System,
        "" | SYSTEM => Input::Off,
        name => Input::Device(name),
    }
}

#[cfg(target_os = "macos")]
extern "C" {
    fn studio_audio_supported() -> bool;
    fn studio_audio_open(rate: &mut f64) -> *mut std::ffi::c_void;
    fn studio_audio_read(handle: *mut std::ffi::c_void, pcm: *mut f32, capacity: usize) -> usize;
    fn studio_audio_close(handle: *mut std::ffi::c_void);
}

#[cfg(target_os = "macos")]
pub fn system_supported() -> bool {
    unsafe { studio_audio_supported() }
}

// Only the capture worker owns the handle. A failed authorization must
// wait for another explicit selection rather than retrying the prompt.
#[cfg(target_os = "macos")]
fn system_capture(data: &Arc<Mutex<(Instant, Value)>>, commands: &mpsc::Receiver<()>) -> bool {
    let mut rate = 0.;
    let handle = unsafe { studio_audio_open(&mut rate) };
    if handle.is_null() {
        return commands.recv().is_ok();
    }
    let mut analyze = analyzer(data.clone(), rate as f32, 2);
    let mut pcm = [0.; N * 2];
    let restart = loop {
        match commands.recv_timeout(Duration::from_millis(16)) {
            Ok(()) => break true,
            Err(mpsc::RecvTimeoutError::Disconnected) => break false,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let n = unsafe { studio_audio_read(handle, pcm.as_mut_ptr(), pcm.len()) };
                if n > 0 {
                    analyze(&pcm[..n]);
                }
            }
        }
    };
    unsafe { studio_audio_close(handle) };
    restart
}

#[cfg(target_os = "macos")]
pub fn choices() -> Vec<String> {
    cpal::default_host()
        .input_devices()
        .into_iter()
        .flatten()
        .filter_map(|d| d.name().ok())
        .filter(|name| name != SYSTEM && name != "RGB Nexus Playback")
        .collect()
}
#[cfg(target_os = "macos")]
pub fn choose(name: &str) -> Result<(), String> {
    let path = keyboards::settings_path().with_file_name("audio-input.txt");
    fs::create_dir_all(path.parent().unwrap())
        .and_then(|_| fs::write(path, name))
        .map_err(|e| e.to_string())?;
    if let Some(active) = ACTIVE.lock().unwrap().upgrade() {
        let _ = active._restart.send(());
    }
    Ok(())
}
#[cfg(target_os = "macos")]
fn source(name: &str) -> Option<(cpal::Device, cpal::SupportedStreamConfig)> {
    let devices = cpal::default_host().input_devices().ok()?;
    let device = select_loopback(
        name,
        devices.filter_map(|device| Some((device.name().ok()?, device))),
    )?;
    let config = device.default_input_config().ok()?;
    Some((device, config))
}

#[cfg(not(target_os = "macos"))]
fn source() -> Option<(cpal::Device, cpal::SupportedStreamConfig)> {
    let device = cpal::default_host().default_output_device()?;
    let config = device.default_output_config().ok()?;
    Some((device, config))
}

impl Capture {
    fn subscribe(
        active: &Mutex<Weak<Self>>,
        run: impl FnOnce(Arc<Mutex<(Instant, Value)>>, mpsc::Receiver<()>) + Send + 'static,
    ) -> Option<Arc<Self>> {
        let mut current = active.lock().unwrap();
        if let Some(capture) = current.upgrade() {
            return Some(capture);
        }
        let (restart, commands) = mpsc::channel();
        let data = Arc::new(Mutex::new((Instant::now(), silence())));
        let capture = Arc::new(Self {
            _restart: restart,
            data: data.clone(),
        });
        thread::Builder::new()
            .name("RGB Audio".into())
            .spawn(move || run(data, commands))
            .ok()?;
        *current = Arc::downgrade(&capture);
        Some(capture)
    }
    pub fn open() -> Option<Arc<Self>> {
        Self::subscribe(&ACTIVE, |data, commands| loop {
            #[cfg(target_os = "macos")]
            let name = selection().unwrap_or_default();
            #[cfg(target_os = "macos")]
            let device = match input_kind(&name, system_supported()) {
                Input::Off => {
                    if commands.recv().is_err() {
                        break;
                    }
                    continue;
                }
                Input::System => {
                    if !system_capture(&data, &commands) {
                        break;
                    }
                    *data.lock().unwrap() = (Instant::now(), silence());
                    continue;
                }
                Input::Device(name) => source(name),
            };
            #[cfg(not(target_os = "macos"))]
            let device = source();
            let failed = Arc::new(std::sync::atomic::AtomicBool::new(false));
            if let Some(_stream) = Self::start(device, data.clone(), failed.clone()) {
                loop {
                    match commands.recv_timeout(Duration::from_millis(500)) {
                        Err(mpsc::RecvTimeoutError::Disconnected) => return,
                        Err(mpsc::RecvTimeoutError::Timeout)
                            if !failed.load(std::sync::atomic::Ordering::Relaxed) =>
                        {
                            continue
                        }
                        _ => break,
                    }
                }
                drop(_stream);
                *data.lock().unwrap() = (Instant::now(), silence());
            } else if matches!(
                commands.recv_timeout(Duration::from_secs(3)),
                Err(mpsc::RecvTimeoutError::Disconnected)
            ) {
                break;
            }
        })
    }
    fn start(
        device: Option<(cpal::Device, cpal::SupportedStreamConfig)>,
        result: Arc<Mutex<(Instant, Value)>>,
        failed: Arc<std::sync::atomic::AtomicBool>,
    ) -> Option<cpal::Stream> {
        let (device, supported) = device?;
        let cfg = supported.config();
        let rate = cfg.sample_rate.0 as f32;
        let channels = cfg.channels as usize;
        let mut analyze = analyzer(result, rate, channels);
        let stream = device
            .build_input_stream(
                &cfg,
                move |pcm: &[f32], _| analyze(pcm),
                move |_| failed.store(true, std::sync::atomic::Ordering::Relaxed),
                None,
            )
            .ok()?;
        stream.play().ok()?;
        Some(stream)
    }
    pub fn snapshot(&self) -> Value {
        let s = self.data.lock().unwrap();
        if s.0.elapsed() > Duration::from_millis(300) {
            silence()
        } else {
            s.1.clone()
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
fn system_audio_is_distinct_from_off_and_microphone() {
    assert_eq!(input_kind("", true), Input::Off);
    assert_eq!(
        input_kind("Built-in Mic", true),
        Input::Device("Built-in Mic")
    );
    assert_eq!(input_kind("System audio", true), Input::System);
    assert_eq!(input_kind("System audio", false), Input::Off);
}

#[test]
fn stereo_playback_reaches_the_effect_spectrum() {
    let result = Arc::new(Mutex::new((Instant::now(), silence())));
    let mut analyze = analyzer(result.clone(), 48000., 2);
    let tone: Vec<f32> = (0..N)
        .flat_map(|i| {
            let v = (i as f32 * std::f32::consts::TAU * 440. / 48000.).sin();
            [v, -v]
        })
        .collect();
    for chunk in tone.chunks(512) {
        analyze(chunk);
    }
    let data = &result.lock().unwrap().1;
    assert_eq!(data["status"], "live");
    assert!(data["level"].as_f64().unwrap() > -4.);
    assert!(data["freq"].as_array().unwrap()[80..90]
        .iter()
        .any(|v| v == 255));
    let renderer = native::Renderer::load(
        include_str!("../../../assets/AudioSpectrum.html"),
        &Value::Null,
    )
    .unwrap();
    let quiet = renderer.tick(0., &silence(), None).unwrap();
    let playing = renderer.tick(33., data, None).unwrap();
    assert_ne!(quiet, playing);
}

fn analyzer(
    result: Arc<Mutex<(Instant, Value)>>,
    rate: f32,
    channels: usize,
) -> impl FnMut(&[f32]) {
    let fft = FftPlanner::new().plan_fft_forward(N);
    let mut samples = vec![0f32; N * channels];
    let mut block = vec![Complex32::default(); N];
    let mut count = 0;
    let window: Vec<_> = (0..N)
        .map(|i| 0.5 - 0.5 * (i as f32 * std::f32::consts::TAU / (N - 1) as f32).cos())
        .collect();
    move |pcm: &[f32]| {
        let len = pcm.len().min(samples.len());
        samples.rotate_left(len);
        samples[N * channels - len..].copy_from_slice(&pcm[pcm.len() - len..]);
        count += len / channels;
        if count < 1024 {
            return;
        }
        count = 0;
        let mut peaks = [0f32; N / 2 + 1];
        for ch in 0..channels {
            for (i, b) in block.iter_mut().enumerate() {
                *b = Complex32::new(samples[i * channels + ch] * window[i], 0.)
            }
            fft.process(&mut block);
            for (v, c) in peaks.iter_mut().zip(&block) {
                *v = v.max(c.norm() * 4. / N as f32)
            }
        }
        let edge = |i: usize| {
            ((30. * ((rate / 2.).min(18000.) / 30.).powf(i as f32 / 200.) * N as f32 / rate)
                as usize)
                .clamp(1, N / 2)
        };
        let freq: Vec<u8> = (0..200)
            .map(|i| {
                let a = edge(i);
                let b = edge(i + 1).max(a + 1);
                let peak = peaks[a..b].iter().copied().fold(0f32, f32::max);
                ((20. * peak.max(1e-6).log10() + 80.) * 255. / 70.) as u8
            })
            .collect();
        let density = freq.iter().map(|&v| v as f32).sum::<f32>() / 51000.;
        let rms = (samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32).sqrt();
        *result.lock().unwrap() = (
            Instant::now(),
            json!({"freq":freq,"level":20.*rms.max(1e-5).log10(),"density":density,"status":"live"}),
        );
    }
}
