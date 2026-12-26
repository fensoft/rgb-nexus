#[derive(Default)]
struct Kernel;

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        let bg = hex(h.text("bg_color"));
        let shift = |delta: f64| {
            let [r, g, b] = bg.map(|v| (v + delta).clamp(0., 255.));
            rgb(r, g, b)
        };
        let light = bg[0] * 0.2126 + bg[1] * 0.7152 + bg[2] * 0.0722 > 155.;
        let (text, ring, track) = if light {
            ("rgba(18,23,33,0.96)", "rgba(0,0,0,0.2)", "rgba(0,0,0,0.22)")
        } else {
            (
                "rgba(241,245,255,0.95)",
                "rgba(255,255,255,0.08)",
                "rgba(255,255,255,0.12)",
            )
        };
        c.clear_rect(0., 0., 320., 200.);
        c.save();
        c.translate(160., 100.);
        c.scale(1.53, 1.53);
        c.translate(-160., -100.);
        let face = radial(
            130.,
            55.,
            35.,
            160.,
            100.,
            190.,
            &[(0., &shift(22.)), (0.58, &shift(8.)), (1., &shift(-15.))],
        );
        c.begin();
        c.arc(160., 100., 170., 0., TAU);
        c.fill(&face);
        c.width = 3.;
        c.stroke(ring);

        // A named sensor returns {value:0}; an empty name retains its initial reading.
        let mut values = [35_f64, 39.];
        let accents = [h.text("left_color"), h.text("right_color")];
        for (i, key) in ["sensor_left", "sensor_right"].into_iter().enumerate() {
            if !h.text(key).is_empty() {
                values[i] = 0.;
            }
            let center = if i == 0 { PI } else { 0. };
            let t = ((values[i] - 15.) / 80.).clamp(0., 1.);
            let active = 0.24 + (2.7 - 0.24) * t;
            for (sweep, width, color) in [(2.7, 22., track), (active, 20., accents[i])] {
                c.width = width;
                c.begin();
                c.arc(160., 100., 146., center - sweep * 0.5, center + sweep * 0.5);
                c.stroke(color);
            }
        }
        let hour = h.hour as u32;
        let time = format!(
            "{:02}:{:02} {}",
            (hour + 11) % 12 + 1,
            h.minute as u32,
            if hour >= 12 { "PM" } else { "AM" }
        );
        // Canvas text ignores transforms; strokeText aliases fillText and is
        // overwritten by the identical, immediately following fill.
        c.text(&time, 160., 54., text, "32px", "center");
        c.text(&values[0].to_string(), 146., 124., text, "62px", "right");
        c.text(&values[1].to_string(), 178., 124., text, "62px", "left");
        let label = |k, d| if h.text(k).is_empty() { d } else { h.text(k) };
        c.text(
            label("label_left", "CPU"),
            144.,
            173.,
            accents[0],
            "34px",
            "right",
        );
        c.text(
            label("label_right", "GPU"),
            178.,
            173.,
            accents[1],
            "34px",
            "left",
        );
        c.restore();
    }
}
