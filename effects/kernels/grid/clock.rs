// Startup calls onEngineReady once directly and once on the first RAF.
// The first tick has one update; subsequent ticks have two.
#[derive(Default)]
struct LoopClock {
    start: Option<f64>,
    index: usize,
}
impl LoopClock {
    fn step(&mut self, h: &Host, count: usize) -> (f64, usize) {
        const DURATION: [f64; 10] = [
            7500., 5000., 4000., 3000., 2500., 2000., 1500., 1000., 750., 500.,
        ];
        let duration = DURATION[h.num("speed") as usize - 1];
        let passes = if self.start.is_some() { 2 } else { 1 };
        let start = self.start.get_or_insert(h.time);
        if h.time - *start > duration {
            *start = h.time;
            self.index = (self.index + 1) % count;
        }
        ((h.time - *start) / duration, passes)
    }
}
fn disk(c: &mut Canvas, r: f64, style: &str) {
    c.begin();
    c.arc(0., 0., r, 0., std::f64::consts::TAU);
    c.close();
    c.fill(style);
}
