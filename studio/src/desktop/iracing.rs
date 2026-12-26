//! iRacing Shift Lights · Copyright (c) 2026 Ziye Mei (UniqueMax2005) · MIT
//! https://github.com/UniqueMax2005/iracing-shift-rgb/tree/40dee732d831eda086751de157f559dd39c16839
//! Port of the companion's default 16-segment model and the canvas display.
//! Read the simulator's published iRSDK v2 telemetry instead of requiring
//! a companion service, SignalRGB, or a local HTTP endpoint.
//! Layout: https://svappslab.com/iRacing/IRacingTelemetrySDK/irsdk-data-format/
use super::{models, Value};
use std::time::Duration;
#[cfg(test)]
mod tests;
#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub(super) const KEY: &str = "5ad36d1d4b74238edafc8a2dde14705a01c0950dbf4ac1c0687a9aaee1ae71ce";

#[cfg(windows)]
pub(super) fn fields() -> Vec<Value> {
    super::native::metadata(r#"<meta property="barBrightness" label="Brightness" type="number" min="10" max="100" default="100">"#,&Value::Null).0
}

#[cfg(windows)]
pub(super) fn preview() -> super::Frame {
    let sites = models::centers(&super::layout(), &super::Profile::default());
    let sample = Sample {
        tick: 1,
        rpm: 7200.,
        range: DEFAULT_RANGE,
    };
    Instance::new(&Value::Null)
        .render(Some(sample), Duration::ZERO, &sites[..87])
        .try_into()
        .unwrap()
}

const DEFAULT_RANGE: [f32; 4] = [6000., 7000., 7200., 7500.];
type Range = [f32; 4];

#[derive(Clone, Copy)]
struct Sample {
    tick: u32,
    rpm: f32,
    range: Range,
}

fn ordered([first, shift, last, blink]: Range) -> Option<Range> {
    if !first.is_finite() || first <= 0. || !blink.is_finite() || blink <= 0. {
        return None;
    }
    let shift = if shift.is_finite() {
        shift.max(first)
    } else {
        first
    };
    let last = if last.is_finite() {
        last.max(shift)
    } else {
        shift
    };
    let blink = blink.max(last);
    (blink > first).then_some([first, shift, last, blink])
}

// Only numeric DriverInfo scalars are needed. Do not retain driver identities,
// session text, or any of the other telemetry variables.
fn session_range(yaml: &[u8]) -> Option<Range> {
    let yaml = String::from_utf8_lossy(yaml.split(|&v| v == 0).next()?);
    let mut values = [0.; 5];
    let mut driver = false;
    for line in yaml.lines() {
        if !line.starts_with(' ') {
            if driver && !line.trim().is_empty() {
                break;
            }
            driver = line.trim() == "DriverInfo:";
        } else if driver {
            let Some((key, value)) = line.trim().split_once(':') else {
                continue;
            };
            let index = match key {
                "DriverCarSLFirstRPM" => 0,
                "DriverCarSLShiftRPM" => 1,
                "DriverCarSLLastRPM" => 2,
                "DriverCarSLBlinkRPM" => 3,
                "DriverCarRedLine" => 4,
                _ => continue,
            };
            values[index] = value.trim().parse::<f32>().unwrap_or_default();
        }
    }
    let [first, shift, last, blink, red] = values;
    ordered([first, shift, last, blink])
        .or_else(|| ordered([red * 0.8, red * 0.93, red * 0.97, red]))
}

#[derive(Default)]
struct Decoder {
    revision: Option<[usize; 6]>,
    fields: [Option<usize>; 6],
    fallback: Option<Range>,
}

fn word(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}

impl Decoder {
    // All reads copy into private storage. Offsets in the SDK header are
    // untrusted; the platform reader checks each range against the view.
    fn sample(&mut self, read: impl Fn(usize, &mut [u8]) -> Option<()>) -> Option<Sample> {
        let mut header = [0; 112];
        read(0, &mut header)?;
        let h = |i| word(&header, i);
        let count = h(24);
        let len = h(36);
        let slot = usize::from(header[44]);
        if h(0) != 2
            || h(4) & 1 == 0
            || !(1..=4).contains(&h(32))
            || slot >= h(32)
            || !(1..=4096).contains(&count)
            || !(1..=65536).contains(&len)
        {
            self.revision = None;
            return None;
        }
        let revision = [h(12), h(16), h(20), count, h(28), len];
        if self.revision != Some(revision) {
            let mut offsets = [None; 6];
            for i in 0..count {
                let mut descriptor = [0; 48];
                read(h(28).checked_add(i * 144)?, &mut descriptor)?;
                let name = descriptor[16..].split(|&v| v == 0).next()?;
                let index = match name {
                    b"IsOnTrack" => 0,
                    b"RPM" => 1,
                    b"PlayerCarSLFirstRPM" => 2,
                    b"PlayerCarSLShiftRPM" => 3,
                    b"PlayerCarSLLastRPM" => 4,
                    b"PlayerCarSLBlinkRPM" => 5,
                    _ => continue,
                };
                let expected = if index == 0 { 1 } else { 4 };
                let offset = word(&descriptor, 4);
                if word(&descriptor, 0) != expected
                    || word(&descriptor, 8) != 1
                    || offset.checked_add(expected)? > len
                {
                    return None;
                }
                offsets[index] = Some(offset);
            }
            self.fields = offsets;
            self.revision = Some(revision);
            self.fallback = None;
        }
        let desc = 48 + slot * 16;
        let tick = h(desc) as u32;
        let start = h(desc + 4);
        std::sync::atomic::fence(std::sync::atomic::Ordering::Acquire);
        let mut on_track = [0];
        read(start.checked_add(self.fields[0]?)?, &mut on_track)?;
        if on_track[0] != 1 {
            return None;
        }
        let mut values = [0.; 5];
        for (i, dst) in values.iter_mut().enumerate() {
            let Some(offset) = self.fields[i + 1] else {
                continue;
            };
            let mut bytes = [0; 4];
            read(start.checked_add(offset)?, &mut bytes)?;
            *dst = f32::from_le_bytes(bytes);
        }
        // iRSDK sets tickCountBegin before overwriting a slot, tickCount
        // after finishing. Reject reads spanning a producer update.
        std::sync::atomic::fence(std::sync::atomic::Ordering::SeqCst);
        let mut begin = [0; 4];
        read(desc + 8, &mut begin)?;
        let [rpm, first, shift, last, blink] = values;
        if u32::from_le_bytes(begin) != tick
            || !rpm.is_finite()
            || rpm < 0.
            || self.fields[1].is_none()
        {
            return None;
        }
        let range = if let Some(live) = ordered([first, shift, last, blink]) {
            live
        } else if let Some(cached) = self.fallback {
            cached
        } else {
            if h(16) > 512 * 1024 {
                return None;
            }
            let mut yaml = vec![0; h(16)];
            read(h(20), &mut yaml)?;
            let fallback = session_range(&yaml).unwrap_or(DEFAULT_RANGE);
            self.fallback = Some(fallback);
            fallback
        };
        Some(Sample { tick, rpm, range })
    }
}

pub(super) struct Instance {
    brightness: f32,
    last_tick: Option<(u32, Duration)>,
    #[cfg(windows)]
    decoder: Decoder,
    #[cfg(windows)]
    epoch: std::time::Instant,
}
impl Instance {
    pub fn new(params: &Value) -> Self {
        Self {
            brightness: params["barBrightness"]
                .as_f64()
                .unwrap_or(100.)
                .clamp(10., 100.) as f32
                / 100.,
            last_tick: None,
            #[cfg(windows)]
            decoder: Decoder::default(),
            #[cfg(windows)]
            epoch: std::time::Instant::now(),
        }
    }

    #[cfg(windows)]
    pub fn frame(&mut self, points: &[[u16; 2]], paused: bool) -> models::Preview {
        let sample = if paused {
            None
        } else {
            windows::poll(&mut self.decoder)
        };
        self.render(sample, self.epoch.elapsed(), points)
    }

    fn render(
        &mut self,
        sample: Option<Sample>,
        now: Duration,
        points: &[[u16; 2]],
    ) -> models::Preview {
        let blank = || vec![[0; 3]; points.len()];
        let Some(Sample {
            tick,
            rpm,
            range: [first, shift, last, blink],
        }) = sample
        else {
            return blank();
        };
        match self.last_tick {
            Some((prior, at)) if prior == tick => {
                if now.saturating_sub(at) > Duration::from_secs(2) {
                    return blank();
                }
            }
            _ => self.last_tick = Some((tick, now)),
        }
        if rpm >= blink {
            let red = if (now.as_millis() / 75) % 2 == 0 {
                (255. * self.brightness).round() as u8
            } else {
                0
            };
            return vec![[red, 0, 0]; points.len()];
        }
        let lit = if rpm <= first {
            0.
        } else if rpm >= last {
            16.
        } else if rpm < shift {
            11. * (rpm - first) / (shift - first)
        } else {
            11. + 5. * (rpm - shift) / (last - shift)
        };
        points
            .iter()
            .map(|&[x, _]| {
                let segment = x / 20;
                let color = match segment {
                    0..=4 => [0., 255., 0.],
                    5..=10 => [255., 200., 0.],
                    _ => [255., 0., 0.],
                };
                let strength = (lit - segment as f32).clamp(0., 1.) * self.brightness;
                color.map(|v| (v * strength).round() as u8)
            })
            .collect()
    }
}
