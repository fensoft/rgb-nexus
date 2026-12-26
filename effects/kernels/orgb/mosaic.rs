const DENSE: bool = true;
#[derive(Default, Clone)]
struct Kernel {
    last: f64,
    tiles: Vec<[f64; 4]>,
    started: bool,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let now = h.time;
        let dt = (now - self.last) / 1000.0;
        self.last = now;
        let n = |key: &str| h.num(key);
        let random = h.flag("random_colors");
        let speed = n("speed");
        {
            let count = h.points.len();
            let spawn = || [0.0, 1.0, 0.0, h.random() * 0.5 + 0.75];
            if !self.started {
                self.tiles.resize_with(count, spawn);
                self.started = true;
            }
            if self.tiles.len() != 64000 {
                self.tiles.clear();
                self.tiles.resize_with(count, spawn);
            }
            let choices =
                ["color1", "color2", "color3", "color4"].map(|k| hue_space(h.text(k), true));
            let chance = 1.0 / n("rarity").max(10.0);
            let fade = 50.0 * (speed / 50.0) * dt;
            for tile in &mut self.tiles {
                if tile[2] > 0.0 {
                    tile[2] = (tile[2] - fade * tile[3]).max(0.0);
                } else if h.random() < chance {
                    let rate = h.random() * 0.5 + 0.75;
                    let [hue, s, _] = if random {
                        [h.random(), 1.0, 0.5]
                    } else {
                        choices[(h.random() * 4.0) as usize]
                    };
                    *tile = [hue, s, 50.0, rate];
                }
            }
            for &[x, y] in h.points {
                let i = y as usize * 320 + x as usize;
                let [hue, s, l, _] = self.tiles.get(i).copied().unwrap_or_default();
                c.put(x.into(), y.into(), angle_rgb(hue, s, l / 100.0).map(byte));
            }
        }
    }
}
