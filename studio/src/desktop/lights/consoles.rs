//! LED interpretation: moving palette halos replace the source's embedded
//! logos. Button glyphs and glossy caps use analytic masks, not images.
use super::*;
use std::f64::consts::TAU;

pub(super) static INFO: Info = Info {
    key: "19c69c74346cadfaa556e02f5935b99681a3783beba75c9140493511c37054ec",
    title: "Console Wars",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Consoles>::default(),
};

struct Scheme {
    bg: u32,
    caps: &'static [u32],
    accents: &'static [u32],
    icons: &'static [u8],
    halo: u32,
    aspect: f64,
}

fn scheme(name: &str) -> Option<Scheme> {
    let ps = &[0x3ee3a1, 0xff69f8, 0xff6666, 0x7db3e9];
    let (bg, caps, accents, icons, halo, aspect): (u32, &[u32], &[u32], &[u8], u32, f64) =
        match name {
            "PS1" => (0xa0a0a0, &[0x303030], ps, b"TSOX", 0xee3030, 1.316),
            "PS2" => (0, &[0x303030], ps, b"TSOX", 0xee3030, 1.316),
            "PS3" => (0x0172d0, &[0x303030], ps, b"TSOX", 0xee3030, 1.316),
            "PS4" => (0x0172d0, &[0x151515], ps, b"TSOX", 0xffffff, 1.296),
            "PS5" => (0x151515, &[0xffffff], &[0xa0a0a0], b"TSOX", 0xffffff, 1.296),
            "Xbox" | "Xbox 360" => (
                if name == "Xbox" { 0 } else { 0xe6e6e6 },
                &[0xcc8020, 0x314582, 0x902918, 0x536d11],
                &[0xf1c53f, 0x6c81ad, 0xdb3f2d, 0x8ba92a],
                b"YXBA",
                0x6bc600,
                if name == "Xbox" { 1.23 } else { 1. },
            ),
            "Xbox One" | "Xbox Series X" => (
                if name == "Xbox One" { 0x107c10 } else { 0 },
                &[0x151515],
                &[0xe7cc1a, 0x01a7dd, 0xd1252d, 0x61b844],
                b"YXBA",
                0xffffff,
                1.,
            ),
            "Famicom" => (0xa90003, &[0xa90003], &[0], b".", 0xffe6bc, 8.15),
            "NES" => (0x9a989b, &[0xcecdd3], &[0xe03c3a], b".", 0xe03c3a, 2.36),
            "Super Famicom" => (
                0x9a989b,
                &[0xd4d0cd],
                &[0x0056b9, 0x009d4e, 0xe31d1a, 0xffc524],
                b"....",
                0x009d4e,
                1.394,
            ),
            "SNES" => (
                0x908a99,
                &[0xd4d0cd],
                &[0xa7a4e0, 0x514689],
                b"..",
                0x514689,
                4.06,
            ),
            "Nintendo 64" => (
                0x3d3d3d,
                &[0x07a335, 0xe0232a, 0xffe73f, 0x0046a6],
                &[0x008f3b, 0xbf0000, 0xbfa700, 0x003b8f],
                b"B-TA",
                0x07a335,
                1.001,
            ),
            "GameCube" => (
                0x4c3f83,
                &[0xc0c0c0, 0xfe0000, 0xc0c0c0, 0x01bc8f, 0xffff20],
                &[0x8f8f8f, 0xba1d10, 0x8f8f8f, 0x009b77, 0xbfbf17],
                b"YBXAC",
                0xb6aaff,
                0.868,
            ),
            "Wii" => (
                0xffffff,
                &[0xffffff],
                &[0xa1a0a4],
                b"A-H+12P",
                0xa1a0a4,
                2.299,
            ),
            "Wii U" | "Switch" => (
                if name == "Switch" { 0xe7000a } else { 0 },
                &[0x151515],
                &[0xc0c0c0],
                b"XYAB",
                if name == "Switch" { 0xffffff } else { 0x009ac7 },
                if name == "Switch" { 1.019 } else { 3.363 },
            ),
            _ => return None,
        };
    Some(Scheme {
        bg,
        caps,
        accents,
        icons,
        halo,
        aspect,
    })
}

fn icon(g: u8, x: f64, y: f64) -> bool {
    let (a, b) = (x.abs(), y.abs());
    let r = x * x + y * y;
    match g {
        b'.' => r < 0.85 * 0.85,
        b'O' => (0.525 * 0.525..0.725 * 0.725).contains(&r),
        b'S' => (0.4..0.6).contains(&a.max(b)),
        b'T' => {
            (a < 0.59 && (y - 0.308).abs() < 0.1)
                || ((y + 0.558 - 1.732 * a).abs() < 0.2 && (-0.7..0.4).contains(&y))
        }
        b'X' => (a - b).abs() < 0.1415 && a + b < 1.,
        b'Y' => {
            (y >= 0. && a < 0.1 && y < 0.6) || (y < 0. && (a + y * 0.8).abs() < 0.12 && y > -0.6)
        }
        b'A' => {
            b < 0.6 && ((a - 0.45 * (y + 0.6)).abs() < 0.1 || (a < 0.3 && (y - 0.15).abs() < 0.1))
        }
        b'B' => {
            b < 0.6
                && ((x + 0.36).abs() < 0.1
                    || (x > -0.36 && x < 0.4 && ((b - 0.27).abs() > 0.17 || x > 0.22)))
        }
        b'-' => a < 0.55 && b < 0.12,
        b'+' => a.max(b) < 0.55 && a.min(b) < 0.12,
        b'1' => a < 0.12 && b < 0.55,
        b'2' => a < 0.4 && b < 0.6 && (b < 0.1 || b > 0.4 || (x + 0.8 * y).abs() < 0.15),
        b'H' => a < 0.52 && y < 0.5 && y > a - 0.6,
        b'P' => {
            ((0.16..0.36).contains(&r) && (a > 0.2 || y > 0.))
                || (a < 0.09 && (-0.65..0.).contains(&y))
        }
        _ => (0.16..0.36).contains(&r) && (x < 0. || b > 0.2),
    }
}

#[derive(Clone)]
struct Button {
    i: usize,
    x: f64,
    y: f64,
    dy: f64,
    theta: f64,
    spin: f64,
}
impl Button {
    fn new(h: &Host, n: usize, r: f64, speed: f64) -> Self {
        Self {
            i: (h.random() * n as f64) as usize,
            x: h.random() * 320.,
            y: -r - h.random() * 400.,
            dy: speed * (0.5 + h.random() / 8.),
            theta: h.random() * TAU,
            spin: h.random() * TAU / 120. * if h.random() < 0.5 { 1. } else { -1. },
        }
    }
}

#[derive(Default, Clone)]
struct Consoles {
    buttons: Vec<Button>,
}
impl Snapshot for Consoles {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
fn color(n: u32) -> [u8; 3] {
    [(n >> 16) as u8, (n >> 8) as u8, n as u8]
}
impl Light for Consoles {
    fn supports(&self, v: &Value) -> bool {
        v["gameConsole"].as_str().and_then(scheme).is_some()
            && [
                "backgroundColor",
                "logoColor",
                "buttonBackgroundColor",
                "iconColor",
            ]
            .iter()
            .all(|&k| {
                v[k].as_str()
                    .and_then(|s| s.parse::<csscolorparser::Color>().ok())
                    .is_some_and(|c| c.a == 1.)
            })
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let name = h.text("gameConsole");
        let s = scheme(name).unwrap();
        let speed = h.num("speed");
        let r = h.num("buttonScale") * 10.;
        self.buttons.resize_with(h.num("buttonCount") as usize, || {
            Button::new(h, s.icons.len(), r, speed)
        });
        let custom = |flag, key| h.flag(flag).then(|| hex(h.text(key)).map(byte));
        let bg = custom("overrideBackground", "backgroundColor").unwrap_or(color(s.bg));
        let cap = custom("overrideButtonBackground", "buttonBackgroundColor");
        let ink = custom("overrideIcon", "iconColor");
        let lamp = if matches!(name, "Xbox" | "Xbox One" | "Xbox 360" | "NES") {
            None
        } else {
            custom("overrideLogo", "logoColor")
        }
        .unwrap_or(color(s.halo));
        let glow = h.flag("drawLogo");
        let ry = h.num("logoScale") * (160. / s.aspect).min(100.) / 10.;
        let rx = ry * s.aspect;
        let y0 = 100.
            + if h.flag("logoMovement") {
                (h.time * speed * 0.001).sin() * 0.066 * ry
            } else {
                0.
            };
        for &[x, y] in h.points {
            let (x, y) = (f64::from(x), f64::from(y));
            let out = if glow {
                let d = ((x + 0.5 - 160.) / rx).hypot((y + 0.5 - y0) / ry);
                let a = (1. - (d - 0.65).abs() * 3.).max(0.).max(0.55 - d);
                std::array::from_fn(|i| byte(f64::from(bg[i]) * (1. - a) + f64::from(lamp[i]) * a))
            } else {
                bg
            };
            c.put(x, y, out);
        }
        // Sites are sorted by scanline. Restrict each mask to its covered rows.
        for button in &mut self.buttons {
            button.y += button.dy;
            button.theta += button.spin;
            if button.y > 200. + r {
                *button = Button::new(h, s.icons.len(), r, speed);
            }
            let i = button.i;
            let glyph = s.icons[i];
            let radius = r * match (name, i) {
                ("Wii", 4 | 5) => 0.6,
                ("Wii", 1 | 2 | 3 | 6) => 0.5,
                ("Nintendo 64", 2) => 0.75,
                _ => 1.,
            };
            let (sn, cs) = button.theta.sin_cos();
            let outer = radius * 1.42;
            let start = h
                .points
                .partition_point(|p| f64::from(p[1]) + 0.5 < button.y - outer);
            let base = cap.unwrap_or(color(s.caps[i % s.caps.len()]));
            let accent = ink.unwrap_or(color(s.accents[i % s.accents.len()]));
            for &[x, y] in &h.points[start..] {
                let (x, y) = (f64::from(x), f64::from(y));
                let (dx, dy) = (x + 0.5 - button.x, y + 0.5 - button.y);
                if dy > outer {
                    break;
                }
                if dx.abs() > outer {
                    continue;
                }
                let (u, v) = ((dx * cs + dy * sn) / radius, (dy * cs - dx * sn) / radius);
                let d = u * u + v * v;
                let inside = match (name, i) {
                    ("NES", _) => {
                        u.abs().max(v.abs()) < 1.
                            && (u.abs() - 0.75).max(0.).hypot((v.abs() - 0.75).max(0.)) <= 0.25
                    }
                    ("GameCube", 0) => u * u + v * v * 2.5 < 1.,
                    ("GameCube", 2) => u * u * 2.5 + v * v < 1.,
                    _ => d <= 1.,
                };
                if inside {
                    let out = if icon(glyph, u, v) || (name == "Wii" && d > 0.87) {
                        accent
                    } else if cap.is_none() && matches!(name, "Xbox" | "Xbox 360") {
                        base.map(|k| {
                            byte(
                                (1. + 0.3 * v) * f64::from(k)
                                    + 70. * (1. - (v + 0.55).abs() * 3.).max(0.),
                            )
                        })
                    } else {
                        base
                    };
                    c.put(x, y, out);
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overrides_render_and_transparent_colors_are_rejected() {
        let mut v = serde_json::json!({
            "gameConsole":"PS1","backgroundColor":"#1199ee","logoColor":"#ffffff",
            "buttonBackgroundColor":"#dddddd","iconColor":"#000000",
            "overrideBackground":true,"drawLogo":false,"buttonCount":0,
            "buttonScale":2,"logoScale":7,"speed":3
        });
        let mut fx = Consoles::default();
        assert!(fx.supports(&v));
        let mut c = Canvas::default();
        let h = Host {
            values: &v,
            points: &[[160, 100]],
            seed: &Cell::new(0),
            time: 0.,
            now: 0.,
            hour: 0.,
            minute: 0.,
            second: 0.,
            ms: 0.,
            signal: Signal {
                level: 0.,
                density: 0.,
                freq: [0.; 200],
            },
            read: &Cell::new(false),
        };
        fx.draw(&mut c, &h);
        assert_eq!(c.get(160., 100.), [17, 153, 238]);
        v["backgroundColor"] = serde_json::json!("transparent");
        assert!(!fx.supports(&v));
    }

    #[test]
    fn backgrounds_and_button_masks() {
        assert_eq!(scheme("PS3").unwrap().bg, 0x0172d0);
        assert_eq!(scheme("Wii").unwrap().icons.len(), 7);
        assert!(scheme("other").is_none());
        assert!(icon(b'O', 0.625, 0.));
        assert!(!icon(b'O', 0., 0.));
        assert!(icon(b'X', 0.4, -0.4));
        assert!(!icon(b'X', 0.4, 0.));
    }
}
