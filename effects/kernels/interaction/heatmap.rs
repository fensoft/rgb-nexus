#[derive(Default)]
struct Heatmap {
    // Preserve insertion order: cells that cool to zero are reused on a later tap.
    cells: Vec<HeatCell>,
}
struct HeatCell {
    key: [f64; 2],
    x: f64,
    y: f64,
    heat: f64,
}

impl Heatmap {
    fn tap(&mut self, h: &Host, x: f64, y: f64) {
        let key = [x, y].map(|v| (v / 6. + 0.5).floor());
        let index = self
            .cells
            .iter()
            .position(|p| p.key == key)
            .unwrap_or_else(|| {
                self.cells.push(HeatCell {
                    key,
                    x,
                    y,
                    heat: 0.,
                });
                self.cells.len() - 1
            });
        let cell = &mut self.cells[index];
        let gain = if PACK {
            0.12 * factor(h, "fxAmount")
        } else {
            h.num("heatGain") / 100.
        };
        cell.heat = (cell.heat + gain).min(1.);
    }

    fn render(&mut self, c: &mut Canvas, h: &Host, dt: f64) {
        let (cold, warm, cooling, base, size, thickness) = if PACK {
            (
                hex(h.text("color1")),
                hex(h.text("color2")),
                0.04 / factor(h, "fxDuration") * factor(h, "fxSpeed") * dt,
                0.1,
                14. * factor(h, "fxSize"),
                0.6 + 0.4 * factor(h, "fxThickness"),
            )
        } else {
            (
                [0., 80., 255.],
                [255., 120., 0.],
                h.num("coolDown") / 1000. * dt * 10.,
                h.num("baseGlow") / 100.,
                h.num("glowSize"),
                1.,
            )
        };
        for cell in &mut self.cells {
            cell.heat = (cell.heat - cooling).max(0.);
            let t = cell.heat;
            let alpha = (base + t * 1.2).min(1.);
            if (PACK && t < 0.005) || alpha < 0.01 {
                continue;
            }
            let col = if t < 0.5 {
                mix(cold, warm, t * 2.)
            } else {
                mix(warm, WHITE, (t - 0.5) * 2.)
            };
            glow(
                c,
                cell.x,
                cell.y,
                size * (0.7 + t * 0.6) * thickness,
                col,
                alpha,
                if PACK { TURN } else { 6.283 },
            );
        }
    }
}
