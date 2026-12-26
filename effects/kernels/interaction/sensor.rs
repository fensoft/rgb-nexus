#[derive(Default)]
struct Kernel;

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, _: &Host) {
        // The compatibility runtime invokes onReady but not on*Changed.
        // The script keeps its own initial colors and name, and accepts
        // the getSensorValue stub's numeric zero even when unavailable.
        let start = std::f64::consts::PI * 0.75;
        let sweep = std::f64::consts::PI * 1.5;
        c.fill_rect(0., 0., 320., 200., "#000");
        c.width = 10.;
        for (t, color) in [(1., "rgba(255,255,255,0.12)"), (0.001, "#00c8ff")] {
            c.begin();
            c.arc(160., 100., 80., start, start + sweep * t);
            c.stroke(color);
        }
        c.text("0", 160., 96., "#fff", "50px", "center");
        c.text(
            "CPU Temperature",
            160.,
            162.,
            "rgba(255,255,255,0.7)",
            "11px",
            "center",
        );
    }
}
