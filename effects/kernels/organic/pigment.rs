type Color = [f64; 3];

#[derive(Default)]
struct Mulberry(u32);
impl Mulberry {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let x = self.0;
        let t = (x ^ (x >> 15)).wrapping_mul(1 | x);
        let t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4294967296.
    }
}
fn cubic(t: f64) -> f64 {
    t * t * (3. - 2. * t)
}
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    cubic(((x - a) / (b - a)).clamp(0., 1.))
}
