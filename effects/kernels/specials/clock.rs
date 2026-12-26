#[derive(Default)]
struct Kernel;
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use chrono::{Datelike, Local, TimeZone};
        use std::f64::consts::PI;
        // Studio runs onReady, not the four browser change callbacks.
        let text = "#ffffff";
        let accent = "#2e9cff";
        c.fill_rect(0., 0., 320., 200., "black");
        for i in 0..60 {
            let a = i as f64 / 60. * PI * 2. - PI / 2.;
            let big = i % 5 == 0;
            let inner = if big { 83. } else { 88. };
            c.width = if big { 3.5 } else { 1.75 };
            c.begin();
            c.move_to(160. + a.cos() * 92., 100. + a.sin() * 92.);
            c.line_to(160. + a.cos() * inner, 100. + a.sin() * inner);
            c.stroke(if big { text } else { "rgba(255,255,255,0.35)" });
        }
        c.width = 5.;
        c.begin();
        c.arc(
            160.,
            100.,
            78.,
            -PI / 2.,
            -PI / 2. + (h.second * 1000. + h.ms) / 60000. * PI * 2.,
        );
        c.stroke(accent);
        let time = format!("{:02}:{:02}", h.hour as u8, h.minute as u8);
        c.text(&time, 160., 96., text, "600 44px", "center");
        if let Some(date) = Local.timestamp_millis_opt(h.now as i64).single() {
            let month = [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ][date.month0() as usize];
            let line = format!("{} {} {month}", date.weekday(), date.day());
            c.text(&line, 160., 132., accent, "13px", "center");
        }
    }
}
