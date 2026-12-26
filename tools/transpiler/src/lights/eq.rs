//! Native kernels for reviewed equalizers and audio shapes.
pub(super) fn lower(key: &str, source: &str) -> Option<String> {
    match key {
        "78a2c97f" | "0ed6d2d4" | "18e2660a" | "f60a99fd" => {
            let modern = matches!(key, "78a2c97f" | "0ed6d2d4");
            Some(format!(
                "const MODERN: bool = {modern};\n{}",
                part!("eq/omni.rs")
            ))
        }
        "6eeceae6" => super::audio::with_palette(
            source,
            "wledPalettes",
            concat!(part!("audio/hsv.rs"), part!("eq/eclipse.rs")),
        ),
        "baa7eae2" => Some(concat!(part!("orgb/math.rs"), part!("eq/party.rs")).to_owned()),
        "ff14c08c" => {
            // The compact WLED table is all on one line. Its strict six-digit
            // parser treats Fairy Light's eight-digit stops as black.
            let normalized = source.replace("], \"", "],\n\"");
            let normalized = regex::Regex::new(r"#[a-fA-F0-9]{8}")
                .ok()?
                .replace_all(&normalized, "#000000");
            super::audio::with_palette(
                &normalized,
                "wledPalettes",
                concat!(part!("orgb/math.rs"), part!("eq/vortex.rs")),
            )
        }
        "d2e2bf1e" => {
            let mut kernel = String::new();
            // Read only numeric point pairs from the five fixed outlines.
            let pair = regex::Regex::new(r"\{ x: ([-.0-9]+), y: ([-.0-9]+) \}").ok()?;
            for name in ["star", "heart", "club", "diamond", "spade"] {
                let (_, tail) = source.split_once(&format!("const {name}Points = ["))?;
                let (literal, _) = tail.split_once("];")?;
                let points: Vec<(f64, f64)> = pair
                    .captures_iter(literal)
                    .map(|p| Some((p[1].parse().ok()?, p[2].parse().ok()?)))
                    .collect::<Option<_>>()?;
                if points.len() < 2 {
                    return None;
                }
                kernel.push_str(&format!(
                    "const {}: &[Point] = &{points:?};\n",
                    name.to_uppercase()
                ));
            }
            kernel.push_str(part!("eq/laser.rs"));
            super::audio::with_palette(source, "wledPalettes", &kernel)
        }
        "82e23cf3" => Some(part!("eq/particles.rs").to_owned()),
        _ => None,
    }
}
