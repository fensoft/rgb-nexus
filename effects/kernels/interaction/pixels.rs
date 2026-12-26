const DENSE: bool = true;

// The compatibility backend stores offscreen canvases in 320x200 surfaces,
// irrespective of their logical size. drawImage(...,320,200) is an identity
// copy; pixels outside the 160x100 ImageData stay transparent.
fn pixels(c: &mut Canvas, h: &Host, eval: impl Fn(f64, f64) -> Color) {
    c.op = "source-over".into();
    for &[x, y] in h.points {
        if x < 160 && y < 100 {
            let (x, y) = (f64::from(x), f64::from(y));
            c.put(x, y, eval(x / 160., y / 100.).map(byte));
        }
    }
}
