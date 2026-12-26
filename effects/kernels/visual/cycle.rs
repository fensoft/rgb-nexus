#[derive(Default)]
struct Kernel {
    index: usize,
    start: f64,
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.start = h.now;
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let colors = [
            "color1", "color2", "color3", "color4", "color5", "color6", "color7",
        ];
        let count = (h.num("colorCount") as usize).clamp(1, colors.len());
        let index = (h.num("speed") as usize)
            .saturating_sub(1)
            .min(MILLISECONDS.len() - 1);
        let duration = MILLISECONDS[index];
        if h.now - self.start > duration {
            self.index = (self.index + 1) % count;
            self.start = h.now;
        }
        let color = h.text(colors[self.index]);
        if h.flag("interpolateColors") {
            let ratio = (h.now - self.start) / duration;
            let a = hex(color);
            let b = hex(h.text(colors[(self.index + 1) % count]));
            let [r, g, b] = [0, 1, 2].map(|i| (a[i] + (b[i] - a[i]) * ratio).round());
            c.fill_rect(0., 0., 320., 200., &rgb(r, g, b));
        } else {
            c.fill_rect(0., 0., 320., 200., color);
        }
    }
}
