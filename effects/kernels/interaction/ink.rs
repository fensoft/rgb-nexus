#[derive(Default)]
struct Ink {
    blobs: Vec<Blob>,
    color: usize,
}
struct Blob {
    x: f64,
    y: f64,
    age: f64,
    color: usize,
    phase: f64,
}

impl Ink {
    fn tap(&mut self, h: &Host, x: f64, y: f64) {
        let blob = Blob {
            x,
            y,
            age: 0.,
            color: self.color,
            phase: h.random() * 6.28,
        };
        self.color = (self.color + 1) % 3;
        push_bounded(&mut self.blobs, blob, 40);
    }

    fn render(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let (lifetime, size, speed) = if PACK {
            (
                4. * factor(h, "fxDuration"),
                45. * factor(h, "fxSize"),
                factor(h, "fxSpeed"),
            )
        } else {
            (h.num("lifeTime"), h.num("blobSize"), 1.)
        };
        let colors = ["color1", "color2", "color3"].map(|k| hex(h.text(k)));
        for blob in self.blobs.iter_mut().rev() {
            blob.age += dt;
            let age = blob.age;
            if age >= lifetime {
                continue;
            }
            let r = size * (1. - (-age * 1.6 * speed).exp());
            let alpha = (1. - age / lifetime).powf(1.3) * 0.45;
            for j in 0..6 {
                let j = f64::from(j);
                let angle = blob.phase + j * 1.047 + (age * 1.3 + j).sin() * 0.5;
                let offset = r * 0.45 * (0.6 + 0.4 * (age * 1.8 + j * 2.).sin());
                glow(
                    c,
                    blob.x + angle.cos() * offset,
                    blob.y + angle.sin() * offset,
                    (r * 0.65).max(1.),
                    colors[blob.color],
                    alpha,
                    if PACK { TURN } else { 6.283 },
                );
            }
        }
        self.blobs.retain(|b| b.age < lifetime);
    }
}
