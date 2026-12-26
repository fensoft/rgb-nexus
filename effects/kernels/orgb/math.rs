fn mix(a: [f64; 3], b: [f64; 3], amount: f64) -> [f64; 3] {
    let t = amount.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] * (1.0 - t) + b[i] * t)
}

fn random_rgb(h: &Host) -> [f64; 3] {
    std::array::from_fn(|_| h.random() * 255.0)
}

fn css([r, g, b]: [f64; 3]) -> String {
    rgb(r.round(), g.round(), b.round())
}

fn angle_rgb(hue: f64, s: f64, l: f64) -> [f64; 3] {
    let hi = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let lo = 2.0 * l - hi;
    [1.0 / 3.0, 0.0, -1.0 / 3.0].map(|shift| {
        let mut t = hue + shift;
        if t < 0.0 {
            t += 1.0
        }
        if t > 1.0 {
            t -= 1.0
        }
        let channel = if t < 1.0 / 6.0 {
            lo + (hi - lo) * 6.0 * t
        } else if t < 0.5 {
            hi
        } else if t < 2.0 / 3.0 {
            lo + (hi - lo) * (2.0 / 3.0 - t) * 6.0
        } else {
            lo
        };
        (channel * 255.0).round()
    })
}

fn hsv_rgb(hue: f64, s: f64, v: f64) -> [f64; 3] {
    let sector = hue * 6.0;
    let f = sector - sector.floor();
    let a = v * (1.0 - s);
    let b = v * (1.0 - f * s);
    let d = v * (1.0 - (1.0 - f) * s);
    match sector.floor() as i32 % 6 {
        0 => [v, d, a],
        1 => [b, v, a],
        2 => [a, v, d],
        3 => [a, b, v],
        4 => [d, a, v],
        5 => [v, a, b],
        _ => [0.0; 3],
    }
    .map(|v| v * 255.0)
}

fn hue_space(color: &str, lightness: bool) -> [f64; 3] {
    let [r, g, b] = hex(color).map(|v| v / 255.0);
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    let diff = high - low;
    let l = (high + low) * 0.5;
    let value = if lightness { l } else { high };
    if diff == 0.0 {
        return [0.0, 0.0, value];
    }
    let divisor = if !lightness {
        high
    } else if l > 0.5 {
        2.0 - high - low
    } else {
        high + low
    };
    let hue = if high == r {
        (g - b) / diff + if g < b { 6.0 } else { 0.0 }
    } else if high == g {
        (b - r) / diff + 2.0
    } else {
        (r - g) / diff + 4.0
    };
    [hue / 6.0, diff / divisor, value]
}

fn signed_amp(value: f64) -> f64 {
    (value as i32 as i8 as f64).abs() / 128.0
}

fn colors(h: &Host, count: usize) -> Vec<[f64; 3]> {
    let mut list = Vec::new();
    for i in 1..=count {
        let color = h.text(&format!("color{i}"));
        if !color.is_empty() {
            list.push(hex(color));
        }
    }
    if list.is_empty() {
        list.push([0.0; 3])
    }
    list
}

fn screen(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| 255.0 - (255.0 - a[i]) * (255.0 - b[i]) / 255.0)
}

fn hsl_digits(angle: f64, saturation: f64, lightness: f64) -> [u8; 3] {
    // Compatibility canvas stores fillStyle verbatim. These two scripts take
    // the first three runs of decimal digits, not the parsed CSS channels.
    let mut result = [0; 3];
    let mut next = 0;
    for value in [angle, saturation, lightness] {
        let text = if value != 0.0 && value.abs() < 1e-6 {
            format!("{value:e}")
        } else {
            value.to_string()
        };
        for part in text
            .split(|c: char| !c.is_ascii_digit())
            .filter(|v| !v.is_empty())
        {
            result[next] = part.parse::<u32>().unwrap_or(u32::MAX).min(255) as u8;
            next += 1;
            if next == 3 {
                return result;
            }
        }
    }
    result
}

fn sample_ramp(stops: &[(f64, &str)]) -> Vec<[u8; 3]> {
    let mut surface = Canvas::new(256, 1);
    surface.fill_rect(0.0, 0.0, 256.0, 1.0, &linear(0.0, 0.0, 256.0, 0.0, stops));
    (0..256).map(|i| surface.get(i as f64, 0.0)).collect()
}

fn simplex(table: &[usize], input: [f64; 3]) -> f64 {
    // Match the source's overlapping (not stride-three) gradient lookups.
    let g = [
        1.0, 1.0, 0.0, -1.0, 1.0, 0.0, 1.0, -1.0, 0.0, -1.0, -1.0, 0.0, 1.0, 0.0,
    ];
    let skew = input.iter().sum::<f64>() * (1.0 / 3.0);
    let cell = input.map(|v| (v + skew).floor());
    let unskew = cell.iter().sum::<f64>() * (1.0 / 6.0);
    let local: [f64; 3] = std::array::from_fn(|i| input[i] - (cell[i] - unskew));
    let mut axes = [0, 1, 2];
    axes.sort_by(|&a, &b| local[b].total_cmp(&local[a]));
    let mut offset = [0usize; 3];
    let mut sum = 0.0;
    for corner in 0..4 {
        if corner > 0 {
            offset[axes[corner - 1]] = 1;
        }
        let [x, y, z]: [f64; 3] =
            std::array::from_fn(|i| local[i] - offset[i] as f64 + corner as f64 * (1.0 / 6.0));
        let falloff = 0.6 - x * x - y * y - z * z;
        if falloff > 0.0 {
            let mut k = 0;
            for i in (0..3).rev() {
                k = table[((cell[i] as i64 as usize & 255) + offset[i] + k) & 255];
            }
            let i = k % 12;
            let f = falloff * falloff;
            sum += f * f * (g[i] * x + g[i + 1] * y + g[i + 2] * z);
        }
    }
    sum * 32.0
}

fn normalized_screen(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| (1.0 - (1.0 - a[i] / 255.0) * (1.0 - b[i] / 255.0)) * 255.0)
}
