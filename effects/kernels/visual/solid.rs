#[derive(Default)]
struct Kernel;
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        c.fill_rect(0., 0., 320., 200., h.text("color"));
    }
    fn draw(&mut self, _: &mut Canvas, _: &Host) {}
}
