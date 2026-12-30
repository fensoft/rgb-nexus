//! The three band objects in Sound 3 colour reactor. The export also contains a
//! general-purpose editor; non-geometric widgets and sensors stay on QuickJS.
use super::*;
use std::f64::consts::{FRAC_PI_2, TAU};

pub(super) static INFO: Info = Info {
    key: "6ca2309023b6c71a8a7f59f27c627156bbe0a8036c552d5065bcd219f9f0f581",
    title: "Sound 3 colour reactor",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Reactor>::default(),
};

#[derive(Default, Clone)]
struct Reactor {
    bands: [Band; 3],
    previous: f64,
}

#[derive(Default, Clone)]
struct Band {
    history: std::collections::VecDeque<f64>,
    decay: f64,
    angle: f64,
    elapsed: f64,
}

impl Snapshot for Reactor {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}

impl Band {
    // The exported beat detector uses the current sample in both statistics;
    // audioSmoothing belongs to the editor's other widgets, not these shapes.
    fn beat(&mut self, value: f64, threshold: f64, sensitivity: f64) {
        self.decay = (self.decay - 0.1).max(0.);
        if self.history.len() == 30 {
            self.history.pop_front();
        }
        self.history.push_back(value);
        let n = self.history.len() as f64;
        let mean = self.history.iter().sum::<f64>() / n;
        let variance = self.history.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
        if value > mean + (0.5 + threshold * 0.02) * variance.sqrt() {
            self.decay = (sensitivity / 100. * 1.5).min(1.5);
        }
    }
}

fn shift([r, g, b]: [f64; 3], degrees: f64) -> [u8; 3] {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    if d == 0. || degrees == 0. {
        return [r, g, b].map(byte);
    }
    let hue = if max == r {
        (g - b) / d
    } else if max == g {
        (b - r) / d + 2.
    } else {
        (r - g) / d + 4.
    };
    [0., 8., 4.].map(|n| {
        let k = (n + 2. * hue + degrees / 30.).rem_euclid(12.);
        ((min + max - d * (k - 3.).min(9. - k).clamp(-1., 1.)) / 2.).round() as u8
    })
}

struct Object<'a> {
    shape: &'a str,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    angle: f64,
    scale: f64,
    opacity: f64,
    fill: Option<[u8; 3]>,
    gradient: Option<String>,
    stroke: Option<([u8; 3], f64)>,
}

impl Band {
    fn object<'a>(&mut self, h: &'a Host, id: usize, dt: f64) -> Object<'a> {
        let prefix = format!("obj{id}_");
        let num = |key: &str| h.num(&format!("{prefix}{key}"));
        let flag = |key: &str| h.flag(&format!("{prefix}{key}"));
        let text = |key: &str| h.text(&format!("{prefix}{key}"));
        let target = if flag("enableAudioReactivity") {
            text("audioTarget")
        } else {
            "none"
        };
        if target != "none" {
            let value = if !h.flag("enableSound") {
                0.
            } else {
                let signal = h.audio();
                let avg = |bins: &[f64]| bins.iter().sum::<f64>() / bins.len() as f64;
                match text("audioMetric") {
                    "bass" => avg(&signal.freq[..20]),
                    "mids" => avg(&signal.freq[20..80]),
                    "highs" => avg(&signal.freq[80..]),
                    _ if signal.level != 0. => (signal.level + 100.) / 100.,
                    _ => 0.,
                }
            };
            self.beat(value, num("beatThreshold"), num("audioSensitivity"));
        }
        if target == "Rotation" {
            self.angle = self.decay * if h.random() < 0.5 { -30. } else { 30. };
        }
        self.angle += num("rotationSpeed") * dt * 0.06;
        self.elapsed += dt;
        let flash = target == "Flash" && self.decay > 0.;
        let global = h.flag("enablePalette");
        let cycle = |stroke: bool| {
            let speed = if h.flag("enableGlobalCycle") {
                h.num("globalCycleSpeed") / 50.
            } else if stroke && flag("strokeCycleColors") {
                num("strokeCycleSpeed")
            } else if !stroke && flag("cycleColors") {
                num("cycleSpeed")
            } else {
                0.
            };
            self.elapsed * 20. * speed
        };
        let w = num("width");
        let height = num("height");
        let kind = text("gradType");
        let mut stops: Vec<(f64, [u8; 3])> = (1..=3)
            .map(|i| {
                let p = if global {
                    "global".to_owned()
                } else {
                    format!("{prefix}grad")
                };
                (
                    h.num(&format!("{p}Position_{i}")) / 100.,
                    shift(hex(h.text(&format!("{p}Color_{i}"))), cycle(false)),
                )
            })
            .collect();
        stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        let color = if flash { [255; 3] } else { stops[0].1 };
        let stroke = flag("enableStroke").then(|| {
            let col = if flash {
                [255; 3]
            } else if global {
                color
            } else {
                shift(hex(text("strokeColor_1")), cycle(true))
            };
            (col, num("strokeWidth"))
        });
        let gradient =
            if !flash && matches!(kind, "linear" | "rainbow" | "radial" | "rainbow-radial") {
                if kind.starts_with("rainbow") {
                    stops = (0..12)
                        .map(|i| {
                            let t = i as f64 / 11.;
                            (t, shift([255., 0., 0.], 360. * t))
                        })
                        .collect();
                }
                let dir = text("scrollDir");
                let speed = num("animationSpeed");
                let sign = if matches!(dir, "left" | "up") {
                    -1.
                } else {
                    1.
                };
                let t = (sign * self.elapsed * speed * 0.025).rem_euclid(1.);
                let progress = if text("animationMode").starts_with("bounce") {
                    (1. - (t * TAU).cos()) / 2.
                } else {
                    t
                };
                let radial_fill = kind.ends_with("radial");
                let mut colors = vec![];
                let sharp = flag("useSharpGradient");
                let offsets: &[f64] = if radial_fill { &[0.] } else { &[-1., 0., 1.] };
                for offset in offsets {
                    let mut prev = None;
                    for (pos, [r, g, b]) in &stops {
                        let p = if radial_fill {
                            if speed == 0. {
                                *pos
                            } else {
                                pos * progress
                            }
                        } else {
                            pos + progress + offset
                        };
                        if sharp {
                            if let Some(c) = prev {
                                colors.push(((p - 0.0001).clamp(0., 1.), c));
                            }
                        }
                        let c = format!("rgb({r},{g},{b})");
                        prev = Some(c.clone());
                        colors.push((p.clamp(0., 1.), c));
                    }
                }
                let refs = colors
                    .iter()
                    .map(|(p, c)| (*p, c.as_str()))
                    .collect::<Vec<_>>();
                Some(if radial_fill {
                    radial(0., 0., 0., 0., 0., (w.hypot(height) / 2.).ceil(), &refs)
                } else {
                    let (x, y) = if matches!(dir, "up" | "down") {
                        (0., sign * height / 2.)
                    } else {
                        (sign * w / 2., 0.)
                    };
                    linear(-x, -y, x, y, &refs)
                })
            } else {
                None
            };
        Object {
            shape: text("shape"),
            x: num("x"),
            y: num("y"),
            w,
            h: height,
            angle: num("rotation").to_radians() + self.angle,
            scale: if target == "Size" {
                1. + self.decay
            } else {
                1.
            },
            opacity: if flash { self.decay.min(1.) } else { 1. },
            fill: (kind != "none").then_some(color),
            gradient,
            stroke,
        }
    }
}

impl Object<'_> {
    fn paint(&self, c: &mut Canvas, h: &Host) {
        let (w, b) = (self.w / 2., self.h / 2.);
        // Most frames are simple integer-aligned colour bands.
        if self.shape == "rectangle"
            && self.angle == 0.
            && self.scale == 1.
            && self.gradient.is_none()
            && self.stroke.is_none()
        {
            if let Some(mut color) = self.fill {
                // A flash is white over an opaque black background or a prior band.
                for &[x, y] in h.points {
                    let (x, y) = (x as f64, y as f64);
                    if x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h {
                        if self.opacity < 1. {
                            let a = (self.opacity as f32 * 255.) as u16;
                            color = c.get(x, y).map(|v| {
                                (a + (u16::from(v) * (255 - a) + 255) / 256).min(255) as u8
                            });
                        }
                        c.put(x, y, color);
                    }
                }
            }
            return;
        }
        c.save();
        c.translate(self.x + w, self.y + b);
        c.rotate(self.angle);
        c.scale(self.scale, self.scale);
        c.alpha = self.opacity;
        c.begin();
        match self.shape {
            "circle" => c.ellipse(0., 0., w, b, 0., 0., TAU),
            "star" | "polygon" => {
                let n = if self.shape == "star" { 10 } else { 6 };
                for i in 0..n {
                    let t = TAU * i as f64 / n as f64 - FRAC_PI_2;
                    let k = if n == 10 && i % 2 == 1 { 0.5 } else { 1. };
                    let (x, y) = (k * w * t.cos(), k * b * t.sin());
                    if i == 0 {
                        c.move_to(x, y);
                    } else {
                        c.line_to(x, y);
                    }
                }
                c.close();
            }
            _ => {
                c.move_to(-w, -b);
                c.line_to(w, -b);
                c.line_to(w, b);
                c.line_to(-w, b);
                c.close();
            }
        }
        let css = |[r, g, b]: [u8; 3]| format!("rgb({r},{g},{b})");
        if let Some(g) = &self.gradient {
            c.fill(g);
        } else if let Some(color) = self.fill {
            c.fill(&css(color));
        }
        if let Some((color, width)) = self.stroke {
            c.width = 2. * width;
            c.stroke(&css(color));
        }
        c.restore();
    }
}

impl Light for Reactor {
    fn supports(&self, v: &Value) -> bool {
        (1..=3).all(|i| {
            let get = |k: &str| &v[format!("obj{i}_{k}")];
            matches!(
                get("shape").as_str(),
                Some("rectangle" | "circle" | "star" | "polygon")
            ) && get("enableSensorReactivity") != true
                && !matches!(get("gradType").as_str(), Some("conic" | "rainbow-conic"))
                && !(matches!(get("gradType").as_str(), Some("radial" | "rainbow-radial"))
                    && get("animationMode") == "loop")
                && (get("enableStroke") != true || get("strokeGradType") == "solid")
        })
    }
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        // DOMContentLoaded calls animate(0) before the first audio injection.
        for (i, b) in self.bands.iter_mut().enumerate() {
            b.object(h, i + 1, 0.);
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        if h.flag("enableSound") {
            h.audio();
        }
        let dt = if self.previous > 0. && h.flag("enableAnimation") {
            ((h.time - self.previous) / 1000.).min(0.1)
        } else {
            0.
        };
        self.previous = h.time;
        for &[x, y] in h.points {
            c.put(x.into(), y.into(), [0; 3]);
        }
        for (i, b) in self.bands.iter_mut().enumerate() {
            b.object(h, i + 1, dt).paint(c, h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bass_beat_flashes_only_the_assigned_band_including_paused_remaps() {
        let mut v = serde_json::json!({"enableSound":true});
        for (i, (metric, color)) in [
            ("bass", "#ff0000"),
            ("mids", "#00ff00"),
            ("highs", "#0000ff"),
        ]
        .into_iter()
        .enumerate()
        {
            let prefix = format!("obj{}_", i + 1);
            for (key, value) in serde_json::json!({
                "shape":"rectangle","x":10,"y":i*30,"width":200,"height":30,
                "enableAudioReactivity":true,"audioTarget":"Flash","audioMetric":metric,
                "audioSensitivity":50,"beatThreshold":30,"gradType":"solid","gradColor_1":color
            })
            .as_object()
            .unwrap()
            {
                v[format!("{prefix}{key}")] = value.clone();
            }
        }
        let fields = v
            .as_object()
            .unwrap()
            .iter()
            .map(|(key, value)| serde_json::json!({"property":key,"initial":value}))
            .collect::<Vec<_>>();
        let mut fx = Instance::from_fields(&INFO, &fields, &Value::Null).unwrap();
        let points = vec![[11, 1], [11, 31], [11, 61]];
        assert_eq!(
            fx.frame(0., &Value::Null, None, &points, false),
            [[255, 0, 0], [0, 255, 0], [0, 0, 255]]
        );
        let audio = serde_json::json!({"freq":vec![255;20]});
        let frame = fx.frame(33., &audio, None, &points, false);
        assert_eq!(frame, [[191; 3], [0, 255, 0], [0, 0, 255]]);
        assert_eq!(
            fx.frame(33., &Value::Null, None, &vec![[88, 13], [9, 0]], true),
            [[191; 3], [0; 3]]
        );
    }

    #[test]
    fn detector_includes_current_bin_and_releases_per_frame() {
        let mut b = Band::default();
        for v in [0., 0., 255.] {
            b.beat(v, 30., 50.);
        }
        assert_eq!(b.decay, 0.75);
        b.beat(0., 30., 50.);
        assert_eq!(b.decay, 0.65);
        for _ in 0..35 {
            b.beat(0., 30., 50.);
        }
        assert_eq!(b.decay, 0.);
        assert_eq!(b.history.len(), 30);
    }
    #[test]
    fn hue_cycle_preserves_luminance() {
        assert_eq!(shift([255., 0., 0.], 120.), [0, 255, 0]);
        assert_eq!(shift([35., 35., 35.], 88.), [35; 3]);
    }
}
