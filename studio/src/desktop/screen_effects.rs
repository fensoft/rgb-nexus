//! Native adapters for primary-display effects. The metadata files contain
//! only the upstream controls, never executable code or captured pixels.
//!
//! Cuttlefish Bot · MIT · https://github.com/Coral-coder/Cuttlefish/blob/4dbc9f12bf7afe4d6144cd1fba13adc7e25aa177/effects/Screen_Ambience.html
//! Gabriele Russo · CC0-1.0 (file; repository GPL-3.0) · https://github.com/MrMoraleDev/Lightloom/blob/b8b482b6597fc03782ab4f804cede7dcf654c673/effects/screen-ambience.html
//! Fefedu973 · NOASSERTION · https://github.com/Fefedu973/Better-SignalRGB-Screen-Capture/blob/604be8116b1a71c3c745d597113b5729e01639bd/Better-SignalRGB-Screen-Capture-Effect.html
use super::{capture, interaction::Grant, models, native, Frame, Value};
use capture::{HEIGHT, WIDTH};
use std::sync::Arc;
mod ambient;
mod better;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Ambient,
    Cuttlefish,
    Lightloom,
    Better,
}

pub(super) fn registered() -> impl Iterator<Item = (&'static str, Kind)> {
    [
        (
            "dd2019ec15f7371502bf73ecd30cead816a401614671e3ad3f630fa076f7820b",
            Kind::Ambient,
        ),
        (
            "34ea351b3f98f7e9abde6355f1fad96f86a94790b28462169386b7b5df24fa35",
            Kind::Cuttlefish,
        ),
        (
            "0945f2fe2801857bfea1dc0b261521da9d96e5e3bb4b66d7422c384b2f2276cb",
            Kind::Lightloom,
        ),
        (
            "7f136bb0acea15dcde874cb755571d0093f34455c7b9a07ffa4ebcd21de277fb",
            Kind::Better,
        ),
    ]
    .into_iter()
}

pub(super) fn is_screen(id: &str) -> bool {
    id.strip_prefix("market:")
        .is_some_and(|key| registered().any(|(k, _)| k == key))
}

#[derive(Default, Clone)]
pub(super) enum Input {
    #[default]
    Off,
    Paused,
    Failed(&'static str),
    Ready(Arc<Vec<[u8; 4]>>),
}

#[derive(Default)]
pub(super) struct Source(Option<Arc<capture::Worker>>);

impl Source {
    pub fn update(&mut self, needed: bool, access: Grant, blocked: bool, paused: bool) -> Input {
        if !needed || access != Grant::Allowed || blocked || paused {
            self.0 = None;
            if !needed || blocked {
                return Input::Off;
            }
            if access == Grant::Denied {
                return Input::Failed("Accès à l’écran refusé");
            }
            return if access == Grant::Allowed {
                Input::Paused
            } else {
                Input::Off
            };
        }
        if self.0.is_none() {
            match capture::Worker::subscribe("", 30) {
                Ok(reader) => self.0 = Some(reader),
                Err(error) => return Input::Failed(error),
            }
        }
        match self.0.as_ref().unwrap().image() {
            Ok(Some(image)) => Input::Ready(image),
            Ok(None) => Input::Off,
            Err(error) => Input::Failed(error),
        }
    }
}

impl Kind {
    pub fn fields(self) -> Vec<Value> {
        let metadata = match self {
            Self::Ambient => include_str!("screen_effects/ambient.meta"),
            Self::Cuttlefish => include_str!("screen_effects/cuttlefish.meta"),
            Self::Lightloom => include_str!("screen_effects/lightloom.meta"),
            Self::Better => include_str!("screen_effects/better.meta"),
        };
        native::metadata(metadata, &Value::Null).0
    }

    pub fn instance(self, params: &Value) -> Instance {
        let mut settings = serde_json::json!({});
        for field in self.fields() {
            let key = field["property"].as_str().unwrap();
            let default = &field["initial"];
            let v = &params[key];
            settings[key] = match field["type"].as_str() {
                Some("number") => {
                    let bound = |name: &str| field[name].as_str().unwrap().parse::<f64>().unwrap();
                    v.as_f64()
                        .unwrap_or_else(|| default.as_f64().unwrap())
                        .clamp(bound("min"), bound("max"))
                        .into()
                }
                Some("boolean") if v.is_boolean() => v.clone(),
                Some("combobox")
                    if field["values"]
                        .as_str()
                        .unwrap()
                        .split(',')
                        .any(|entry| v == entry) =>
                {
                    v.clone()
                }
                _ => default.clone(),
            };
        }
        match self {
            Self::Ambient => Instance::Ambient(ambient::Ambient::new(settings)),
            Self::Lightloom => Instance::Mirror {
                gain: number(&settings, "brightness") / 100.,
                smooth: settings["smooth"] == true,
            },
            Self::Cuttlefish => Instance::Zones {
                saturation: 1. + number(&settings, "saturationBoost") / 50.,
                retain: number(&settings, "smoothing") / 100.,
                previous: vec![[0.; 3]; 28 * 20],
            },
            Self::Better => Instance::Picture(better::Picture::new(settings)),
        }
    }

    // Render a fixed color chart, not the desktop, even in an authorized session.
    pub fn preview(self) -> Frame {
        let image: Vec<_> = (0..WIDTH * HEIGHT)
            .map(|i| {
                let x = i % WIDTH;
                let y = i / WIDTH;
                [(250 - x) as u8, (35 + y * 2) as u8, (40 + x) as u8, 255]
            })
            .collect();
        let points = models::centers(&super::layout(), &super::Profile::default());
        let mut effect = self.instance(&Value::Null);
        let mut frame = [[0; 3]; 87];
        for i in 0..if matches!(self, Kind::Cuttlefish | Kind::Ambient) {
            12
        } else {
            1
        } {
            frame.copy_from_slice(&effect.frame(
                i as f64 * 34.,
                &Value::Null,
                &image,
                &points[..87],
            ));
        }
        frame
    }
}

fn number(settings: &Value, k: &str) -> f32 {
    settings[k].as_f64().unwrap() as f32
}

type Color = [f32; 3];
fn bytes(c: Color) -> [u8; 3] {
    c.map(|v| v.round() as u8)
}
fn blend(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn sample(x: f32, y: f32, smooth: bool, at: impl Fn(usize) -> Color) -> Color {
    let x = x.clamp(0., (WIDTH - 1) as f32);
    let y = y.clamp(0., (HEIGHT - 1) as f32);
    if !smooth {
        return at(y.round() as usize * WIDTH + x.round() as usize);
    }
    let row = |j| blend(at(j + x as usize), at(j + x.ceil() as usize), x.fract());
    blend(
        row(y as usize * WIDTH),
        row(y.ceil() as usize * WIDTH),
        y.fract(),
    )
}

pub(super) enum Instance {
    Ambient(ambient::Ambient),
    Mirror {
        gain: f32,
        smooth: bool,
    },
    Zones {
        saturation: f32,
        retain: f32,
        previous: Vec<Color>,
    },
    Picture(better::Picture),
}

impl Instance {
    pub fn needs_audio(&self) -> bool {
        matches!(self, Self::Picture(p) if p.beat_pulse())
    }

    pub fn frame(
        &mut self,
        time_ms: f64,
        audio: &Value,
        image: &[[u8; 4]],
        points: &[[u16; 2]],
    ) -> models::Preview {
        if image.len() != WIDTH * HEIGHT {
            return vec![[0; 3]; points.len()];
        }
        match self {
            Self::Ambient(effect) => effect.render(image, points),
            Self::Mirror { gain, smooth } => {
                let at = |i: usize| {
                    let [b, g, r, _] = image[i];
                    [r, g, b].map(|v| (v as f32 * *gain).round_ties_even().min(255.))
                };
                points
                    .iter()
                    .map(|&[x, y]| {
                        bytes(sample(
                            x as f32 / 2. - 0.25,
                            y as f32 / 2. - 0.25,
                            *smooth,
                            at,
                        ))
                    })
                    .collect()
            }
            Self::Zones {
                saturation,
                retain,
                previous,
            } => {
                let mut sums = [[0u32; 4]; 28 * 20];
                for (i, &[b, g, r, _]) in image.iter().enumerate() {
                    let zone = (i / WIDTH * 20 / HEIGHT) * 28 + (i % WIDTH * 28 / WIDTH);
                    for (dst, v) in sums[zone].iter_mut().zip([r, g, b, 1]) {
                        *dst += u32::from(v);
                    }
                }
                let mut palette = [[0; 3]; 28 * 20];
                for (i, [r, g, b, count]) in sums.into_iter().enumerate() {
                    let [h, s, l] = hsl([r, g, b].map(|n| n as f32 / (255 * count) as f32));
                    previous[i] = blend([h, (s * *saturation).min(1.), l], previous[i], *retain);
                    palette[i] = rgb(previous[i]);
                }
                points
                    .iter()
                    .map(|&[x, y]| palette[(usize::from(y) / 10) * 28 + usize::from(x) * 28 / 320])
                    .collect()
            }
            Self::Picture(p) => p.render(time_ms, audio, image, points),
        }
    }
}

fn hsl([r, g, b]: Color) -> Color {
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    let delta = high - low;
    let light = (high + low) * 0.5;
    if delta == 0. {
        return [0., 0., light];
    }
    let hue = if high == r {
        ((g - b) / delta).rem_euclid(6.)
    } else if high == g {
        2. + (b - r) / delta
    } else {
        4. + (r - g) / delta
    };
    [hue, delta / (1. - (2. * light - 1.).abs()), light]
}
fn rgb([h, s, l]: Color) -> [u8; 3] {
    let chroma = (1. - (2. * l - 1.).abs()) * s;
    bytes([0., 4., 2.].map(|phase| {
        let ramp = (((h + phase) % 6. - 3.).abs() - 1.).clamp(0., 1.);
        (l + (ramp - 0.5) * chroma) * 255.
    }))
}
