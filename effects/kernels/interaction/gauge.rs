// The compatibility canvas is 320x200, selecting the wide layout. All
// active sensors yield numeric zero without units in the current host.
#[derive(Default)]
struct Kernel {
    last: Option<(u8, u8)>,
}

fn label(name: &str) -> String {
    match name {
        "CPU TDie/TCtrl Temperature" | "CPU/TDie/TCtrl Temperature" => "CPU TEMP",
        "CPU Package Power" => "CPU PKG POWER",
        "GPU Hot Spot Temperature" | "GPU Hotspot Temperature" => "GPU HS TEMP",
        "GPU Memory Junction Temperature" => "GPU MJ TEMP",
        "GPU Core Voltage" => "GPU CORE VOLT",
        "GPU Memory Clock" => "GPU MEM CLOCK",
        "GPU VRAM Usage" => "GPU VRAM",
        "Disk Read Speed" => "DISK READ",
        "Disk Write Speed" => "DISK WRITE",
        "Upload Speed" => "UL SPEED",
        "Download Speed" => "DL SPEED",
        _ => {
            if let Some((device, code)) = name.rsplit_once(" - ") {
                if code.len() == 8 && code.bytes().all(|v| v.is_ascii_hexdigit()) {
                    let suffix = code.trim_start_matches('0');
                    return format!(
                        "{} {}",
                        device,
                        if suffix.is_empty() { "0" } else { suffix }
                    )
                    .to_uppercase();
                }
            }
            return name.to_uppercase().replace("TEMPERATURE", "TEMP");
        }
    }
    .into()
}

fn gauge_arc(c: &mut Canvas, h: &Host, x: f64, y: f64, r: f64) {
    let palette = ["arcColor1", "arcColor2", "arcColor3"].map(|k| hex(h.text(k)));
    let color = |deg: f64| {
        let t = (deg - 120.) / 300. * 2.;
        let i = if t < 1. { 0 } else { 1 };
        let [r, g, b] = std::array::from_fn(|j| {
            let a = palette[i][j];
            (a + (palette[i + 1][j] - a) * (t - i as f64)).round()
        });
        rgb(r, g, b)
    };
    let rad = |d: f64| d * std::f64::consts::PI / 180.;
    let radius = r * 0.875;
    c.width = r * 0.1125 * (h.num("gaugeThickness") / 100.).max(0.1);
    // The dot is at 120 degrees (value=0). Leave a 12-degree gap,
    // with 86 overlapping strokes covering the remaining 288 degrees.
    for i in 0..86 {
        let start = 132. + f64::from(i) / 86. * 288.;
        let end = if i == 85 {
            420.
        } else {
            start + 288. / 86. * 1.5
        };
        c.begin();
        c.arc(x, y, radius, rad(start), rad(end));
        c.stroke(&color(start));
    }
    let half = c.width * 0.5;
    for (angle, size) in [
        (120., half),
        (132., half),
        (420., half),
        (120., r * 0.1125 * 0.675),
    ] {
        c.begin();
        c.arc(
            x + rad(angle).cos() * radius,
            y + rad(angle).sin() * radius,
            size,
            0.,
            std::f64::consts::TAU,
        );
        c.fill(&color(angle));
    }
}

fn reading(c: &mut Canvas, h: &Host, x: f64, y: f64, r: f64, name: &str) {
    let text_only = h.flag("textOnly");
    let scale = if text_only { 1.35 } else { 1. };
    if !text_only {
        gauge_arc(c, h, x, y, r);
    }
    let diameter = r * 2.;
    let mut font = diameter * 0.072 * scale;
    let small = diameter * 0.040 * scale;
    let row = diameter * 0.095 * scale * 0.94 + diameter * 0.022 + small;
    let height = 2. * row + small * 0.25;
    let top = y - height / 2.;
    let bottom = y + height / 2.;
    let size = (bottom - top - font - font * 0.20) * 0.92;
    let color = h.text("textColor");
    // Runtime measureText is 7 px per UTF-16 code unit, regardless of font.
    c.text(
        "0",
        x - 3.5,
        top + size / 2.,
        color,
        &format!("{size}px"),
        "left",
    );
    let name = label(name);
    let span = 2.
        * if text_only {
            r * 0.87
        } else {
            r * 0.819 - r * 0.075
        };
    if name.encode_utf16().count() as f64 * 7. > span * 0.9 {
        for _ in 0..8 {
            font *= 0.87;
        }
    }
    c.text(&name, x, bottom, color, &format!("{font}px"), "center");
}

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let mode = h.text("clockMode");
        let stamp = if mode == "OFF" {
            (0, 0)
        } else {
            (h.hour as u8, h.minute as u8)
        };
        if self.last == Some(stamp) {
            return;
        }
        self.last = Some(stamp);
        c.clear_rect(0., 0., 320., 200.);
        let heading = match mode {
            "24 Hour" => format!("{:02}:{:02}", stamp.0, stamp.1),
            "12 Hour" => format!(
                "{}:{:02} {}",
                (stamp.0 + 11) % 12 + 1,
                stamp.1,
                if stamp.0 < 12 { "AM" } else { "PM" }
            ),
            _ => h.text("myText").chars().take(13).collect(),
        };
        let shown = mode != "OFF" || !h.text("myText").trim().is_empty();
        let sensors: Vec<_> = ["primarySensor", "secondarySensor", "tertiarySensor"]
            .into_iter()
            .map(|k| h.text(k).trim())
            .filter(|v| !v.is_empty() && !v.eq_ignore_ascii_case("none"))
            .collect();
        if sensors.is_empty() {
            if shown {
                c.text(&heading, 160., 100., h.text("textColor"), "28px", "center");
            }
            return;
        }
        let width = 320. / sensors.len() as f64;
        let base = width.min(200.) / 2.;
        let (r, y) = if shown {
            let top = base * 0.3;
            let r = width.min(200. - top) / 2.;
            let y = top + (200. - top) / 2.;
            let gap = y - r;
            c.text(
                &heading,
                160.,
                gap * 0.6,
                h.text("textColor"),
                &format!("{}px", gap * 0.65),
                "center",
            );
            (r, y)
        } else {
            (base * 0.92, 100.)
        };
        let center = |i: usize| width * (i as f64 + 0.5);
        if h.text("borderStyle") == "Default" && !h.flag("transparentBg") && h.num("bgOpacity") > 0.
        {
            let [red, green, blue] = hex(h.text("bgColor"));
            let disc = rgba(red, green, blue, h.num("bgOpacity") / 100.);
            for i in 0..sensors.len() {
                c.begin();
                c.arc(center(i), y, r, 0., std::f64::consts::TAU);
                c.fill(&disc);
            }
        }
        for (i, name) in sensors.into_iter().enumerate() {
            reading(c, h, center(i), y, r, name);
        }
    }
}
