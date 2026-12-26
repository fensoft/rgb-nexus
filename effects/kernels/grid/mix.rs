fn mix(a: &str, b: &str, t: f64) -> String {
    let a = hex(a);
    let b = hex(b);
    let [r, g, b] = std::array::from_fn(|i| (a[i] + (b[i] - a[i]) * t).round());
    rgb(r, g, b)
}
