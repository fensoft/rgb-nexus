fn hsv_channels(hue: f64, saturation: f64, value: f64) -> [f64; 3] {
    let h = hue * 6.0;
    let f = h - h.floor();
    let low = value * (1.0 - saturation);
    let down = value * (1.0 - f * saturation);
    let up = value * (1.0 - (1.0 - f) * saturation);
    let channels = match h.floor() as i32 % 6 {
        0 => [value, up, low],
        1 => [down, value, low],
        2 => [low, value, up],
        3 => [low, down, value],
        4 => [up, low, value],
        _ => [value, low, down],
    };
    channels.map(|v| v * 255.0)
}
