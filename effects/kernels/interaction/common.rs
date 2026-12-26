type Color = [f64; 3];
const WHITE: Color = [255.; 3];
const TURN: f64 = std::f64::consts::TAU;

fn factor(h: &Host, key: &str) -> f64 {
    (h.num(key) / 50.).max(0.02)
}
fn mix(from: Color, to: Color, t: f64) -> Color {
    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t.clamp(0., 1.))
}
fn css([r, g, b]: Color, a: f64) -> String {
    rgba(r.round(), g.round(), b.round(), a.clamp(0., 1.))
}
fn background(c: &mut Canvas, color: Color) {
    c.op = "source-over".into();
    c.fill_rect(0., 0., 320., 200., &css(color, 1.));
    c.op = "lighter".into();
}
fn glow(c: &mut Canvas, x: f64, y: f64, r: f64, color: Color, alpha: f64, arc: f64) {
    let gradient = radial(
        x,
        y,
        0.,
        x,
        y,
        r,
        &[(0., &css(color, alpha)), (1., &css(color, 0.))],
    );
    c.begin();
    c.arc(x, y, r, 0., arc);
    c.fill(&gradient);
}
fn push_bounded<T>(items: &mut Vec<T>, item: T, max: usize) {
    if items.len() == max {
        items.remove(0);
    }
    items.push(item);
}
