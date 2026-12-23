use super::*;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rustfft::{num_complex::Complex32, FftPlanner};
const N: usize = 4096;
pub struct Capture {
    _stream: cpal::Stream,
    data: Arc<Mutex<(Instant, Value)>>,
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
pub fn selection() -> String {
    fs::read_to_string(keyboards::settings_path().with_file_name("audio-input.txt"))
        .or_else(|_| std::env::var("RGB_NEXUS_LOOPBACK_DEVICE"))
        .unwrap_or_default()
}
#[cfg(target_os = "macos")]
pub fn choices() -> Vec<String> {
    cpal::default_host()
        .input_devices()
        .into_iter()
        .flatten()
        .filter_map(|d| d.name().ok())
        .collect()
}
#[cfg(target_os = "macos")]
pub fn choose(name: &str) -> Result<(), String> {
    let path = keyboards::settings_path().with_file_name("audio-input.txt");
    fs::create_dir_all(path.parent().unwrap())
        .and_then(|_| fs::write(path, name))
        .map_err(|e| e.to_string())
}
#[cfg(target_os = "macos")]
fn source() -> Option<(cpal::Device, cpal::SupportedStreamConfig)> {
    // CoreAudio does not expose WASAPI-style loopback. A user can route
    // playback to a virtual device; never fall back to the default input.
    let name = selection();
    if name.is_empty() {
        return None;
    }
    let devices = cpal::default_host().input_devices().ok()?;
    let device = select_loopback(
        &name,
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
    pub fn open() -> Option<Self> {
        let (device, supported) = source()?;
        let cfg = supported.config();
        let rate = cfg.sample_rate.0 as f32;
        let channels = cfg.channels as usize;
        let data = Arc::new(Mutex::new((Instant::now(), silence())));
        let result = data.clone();
        let fft = FftPlanner::new().plan_fft_forward(N);
        let mut samples = vec![0f32; N * channels];
        let mut block = vec![Complex32::default(); N];
        let mut count = 0;
        let window: Vec<_> = (0..N)
            .map(|i| 0.5 - 0.5 * (i as f32 * std::f32::consts::TAU / (N - 1) as f32).cos())
            .collect();
        let stream=device.build_input_stream(&cfg,move|pcm:&[f32],_|{
 let len=pcm.len().min(samples.len());samples.rotate_left(len);samples[N*channels-len..].copy_from_slice(&pcm[pcm.len()-len..]);
 count+=len/channels;if count<1024{return} count=0;
 let mut peaks=[0f32;N/2+1];
 for ch in 0..channels{
 for(i,b)in block.iter_mut().enumerate(){*b=Complex32::new(samples[i*channels+ch]*window[i],0.)}
 fft.process(&mut block);
 for(v,c)in peaks.iter_mut().zip(&block){*v=v.max(c.norm()*4./N as f32)}
 }
 let edge=|i:usize|((30.*((rate/2.).min(18000.)/30.).powf(i as f32/200.)*N as f32/rate)as usize).clamp(1,N/2);
 let freq:Vec<u8>=(0..200).map(|i|{let a=edge(i);let b=edge(i+1).max(a+1);
 let peak=peaks[a..b].iter().copied().fold(0f32,f32::max);
 ((20.*peak.max(1e-6).log10()+80.)*255./70.)as u8}).collect();
 let density=freq.iter().map(|&v|v as f32).sum::<f32>()/51000.;
 let rms=(samples.iter().map(|x|x*x).sum::<f32>()/samples.len()as f32).sqrt();
 *result.lock().unwrap()=(Instant::now(),json!({"freq":freq,"level":20.*rms.max(1e-5).log10(),"density":density,"status":"live"}));
 }, |_|{},None).ok()?;
        stream.play().ok()?;
        Some(Self {
            _stream: stream,
            data,
        })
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
