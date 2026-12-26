// The same seeded gradient lattice as Studio's noise API.
fn noise(seed: u32, x: f64, y: f64, z: f64) -> f64 {
    let [a, b, c] = [x, y, z].map(|v| v.floor() as i32 as u32);
    let [x, y, z] = [x, y, z].map(|v| v - v.floor());
    let fade = |v: f64| v * v * v * (v * (v * 6. - 15.) + 10.);
    let mix = |a: f64, b: f64, v: f64| a + (b - a) * v;
    let grad = |i: u32, j: u32, k: u32| {
        let mut h = a.wrapping_add(i).wrapping_mul(73856093)
            ^ b.wrapping_add(j).wrapping_mul(19349663)
            ^ c.wrapping_add(k).wrapping_mul(83492791)
            ^ seed;
        h = (h ^ (h >> 16)).wrapping_mul(0x45d9f3b);
        h = (h ^ (h >> 16)) & 15;
        let u = if h < 8 { x - i as f64 } else { y - j as f64 };
        let v = if h < 4 {
            y - j as f64
        } else if matches!(h, 12 | 14) {
            x - i as f64
        } else {
            z - k as f64
        };
        (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
    };
    let row = |j, k| mix(grad(0, j, k), grad(1, j, k), fade(x));
    let layer = |k| mix(row(0, k), row(1, k), fade(y));
    (0.5 + 0.5 * mix(layer(0), layer(1), fade(z))).clamp(0., 1.)
}
