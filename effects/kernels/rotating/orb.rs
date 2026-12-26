#[derive(Default)]
struct Kernel {
    frame: u64,
    rings: Vec<[f64; 3]>,
    colors: Vec<String>,
}

impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        c.fill_rect(0., 0., 320., 200., "black");
        let mut angle = 0_f64;
        for i in 0..50 {
            self.rings.push([angle.cos(), angle.sin(), 0.]);
            angle += std::f64::consts::TAU / 50.;
            let hue = (f64::from(i) / 50. * 360.) as i32;
            self.colors.push(format!("hsla({hue},70%,60%,0.15)"));
        }
        for i in 0..50 {
            let [x, y, _] = self.rings[i];
            self.rings.push([0., x, y]);
        }
        for i in 0..50 {
            let [x, y, _] = self.rings[i];
            self.rings.push([y, 0., x]);
        }
        self.draw(c, h);
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let [r, g, b] = hex(h.text("bg"));
        c.op = "source-over".into();
        c.fill_rect(0., 0., 320., 200., &rgba(r, g, b, 0.03));
        c.op = "lighter".into();
        let zoom = h.num("zoom") * 0.1;
        let mut t = self.frame as f64 / 5.;
        for layer in 0..3 {
            t *= 1.7;
            let size = 1. - f64::from(layer) / 3.;
            let (sy, cy) = (t / 59.).sin_cos();
            let (sx, cx) = (t / 23.).sin_cos();
            for ring in self.rings.chunks_exact(50) {
                let mut projected = [[0.; 3]; 50];
                for (p, &[x, y, z]) in projected.iter_mut().zip(ring) {
                    let v = y * cy + z * sy;
                    let depth = y * sy - z * cy;
                    let u = x * cx + depth * sx;
                    let z = x * sx - depth * cx;
                    let perspective = 2_f64.powf(z * size);
                    let scale = size * 120.;
                    *p = [
                        u * perspective * scale * zoom + 155.,
                        v * perspective * scale * zoom + 100.,
                        z,
                    ];
                }
                for (i, &[x, y, z]) in projected.iter().enumerate() {
                    let [u, v, _] = projected[(i + 1) % 50];
                    c.width = 6_f64.powf(z);
                    c.begin();
                    // Both vertices use lineTo, including the first one.
                    c.line_to(x, y);
                    c.line_to(u, v);
                    c.stroke(&self.colors[i]);
                }
            }
        }
        self.frame += 1;
    }
}
