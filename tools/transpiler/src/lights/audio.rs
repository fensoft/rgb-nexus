//! Native kernels for the reviewed, digest-checked audio effects.
pub(super) fn lower(key: &str, source: &str) -> Option<String> {
    let code = match key {
        "310da05b" => {
            let (_, array) = source.split_once("this.p = [")?;
            let (array, _) = array.split_once("];")?;
            let permutation: [u8; 256] = array
                .split(',')
                .map(|value| u8::from_str_radix(value.trim().strip_prefix("0x")?, 16).ok())
                .collect::<Option<Vec<_>>>()?
                .try_into()
                .ok()?;
            let code = with_palette(source, "palettes", part!("audio/swarm.rs"))?;
            return Some(format!(
                "const PERMUTATION: [u8; 256] = {permutation:?};\n{code}"
            ));
        }
        "32d8c37a" => part!("audio/sine_studio.rs"),
        "70a7c11e" => concat!(part!("audio/studio.rs"), part!("audio/kinetic.rs")),
        "00fa7fa6" => concat!(part!("audio/studio.rs"), part!("audio/liquid.rs")),
        "71b3fed5" => concat!(part!("audio/studio.rs"), part!("audio/cosmic.rs")),
        "4a67f869" => part!("audio/drift.rs"),
        "4bbbb6e3" => part!("audio/orrery.rs"),
        "e233fe23" => part!("audio/rocket.rs"),
        "6104829a" => return with_palette(source, "presets", part!("audio/bubbles.rs")),
        "8bd0a5c3" => return with_palette(source, "palettes", part!("audio/neon_hex.rs")),
        "4ca051f8" => return with_palette(source, "wledPalettes", part!("audio/lasers.rs")),
        "423603e3" => return with_palette(source, "wledPalettes", part!("audio/fractal.rs")),
        "9b8691fd" => return with_palette(source, "wledPalettes", part!("audio/spiral.rs")),
        "35a49302" => return with_palette(source, "predefinedPalettes", part!("audio/retro.rs")),
        "28135c72" => return with_palette(source, "PALETTES", part!("audio/keyboard.rs")),
        "7b9824ff" => part!("audio/nexus.rs"),
        "412a2ef9" => part!("audio/pulse.rs"),
        "dbeb074e" => part!("audio/neon_tunnel.rs"),
        "684458b3" => part!("audio/spectrum.rs"),
        "4d3ae7ba" => part!("audio/bars.rs"),
        "0dea2ee2" => part!("audio/gradient.rs"),
        "b20e548f" | "479d49c1" | "92c5b8c9" | "d2fd1f38" => {
            // Audio Pack reuses the same three kernels as the individual effects.
            let mode = match key {
                "b20e548f" => "Spectrum",
                "479d49c1" => "Circle",
                "92c5b8c9" => "Shockwave",
                _ => "Pack",
            };
            let tap = if matches!(mode, "Pack" | "Shockwave") {
                r#"fn tap(&mut self, _c: &mut Canvas, h: &Host, x: f64, y: f64) {
                    if (MODE == "Shockwave" || h.text("audioMode") == "Shockwave") && h.flag("keyWaves") {
                        self.ring(x, y, 45.0, 0.7);
                    }
                }"#
            } else {
                ""
            };
            return Some(format!(
                "const MODE: &str = {mode:?};\n{}\nimpl Light for Kernel {{ {tap}
                 fn draw(&mut self,c:&mut Canvas,h:&Host){{self.render(c,h);}} }}",
                part!("audio/pack.rs")
            ));
        }
        "eefbf788" => concat!(part!("audio/hsv.rs"), part!("audio/star.rs")),
        "1c882da5" => concat!(part!("audio/hsv.rs"), part!("audio/sine.rs")),
        _ => return None,
    };
    Some(code.to_owned())
}

// These revisions use different stops even for identically named palettes.
// Only lower the palette data, never splice script expressions into the output.
pub(super) fn with_palette(source: &str, table: &str, kernel: &str) -> Option<String> {
    use std::fmt::Write;
    let (_, entries) = source.split_once(&format!("const {table} = {{"))?;
    let (entries, _) = entries.split_once("};")?;
    let dims = if table == "palettes" { 2 } else { 3 };
    let mut out = format!("fn palette(name: &str) -> &'static [[f64;{dims}]] {{ match name {{\n");
    for line in entries.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let (name, row) = line.split_once(':')?;
        let name = name.trim().trim_matches('"');
        let row = row
            .trim()
            .trim_end_matches(',')
            .strip_prefix('[')?
            .strip_suffix(']')?;
        write!(out, "{name:?} => &[").ok()?;
        if table == "palettes" {
            // NeonHex and Particle Swarm use hue/saturation pairs rather than RGB stops.
            for entry in row.split('{').skip(1) {
                let (hue, saturation) = entry.split_once('}')?.0.split_once(',')?;
                let h: u16 = hue.trim().strip_prefix("h:")?.trim().parse().ok()?;
                let s: u8 = saturation.trim().strip_prefix("s:")?.trim().parse().ok()?;
                write!(out, "[{h}.,{s}.],").ok()?;
            }
        } else if table == "PALETTES" {
            let channels: Vec<u8> = row
                .split(',')
                .map(|v| v.trim_matches(&['[', ']'][..]).parse())
                .collect::<Result<_, _>>()
                .ok()?;
            if channels.len() != 15 {
                return None;
            }
            for rgb in channels.chunks_exact(3) {
                write!(out, "[{}.,{}.,{}.],", rgb[0], rgb[1], rgb[2]).ok()?;
            }
        } else {
            for color in row.split(',') {
                let hex = color.trim().trim_matches('"').strip_prefix('#')?;
                // Fairy Light uses 8-digit literals, but the effect ignores alpha.
                let rgb = u32::from_str_radix(hex.get(..6)?, 16).ok()?;
                write!(
                    out,
                    "[{}.,{}.,{}.],",
                    rgb >> 16,
                    (rgb >> 8) & 255,
                    rgb & 255
                )
                .ok()?;
            }
        }
        out.push_str("],\n");
    }
    writeln!(out, "_ => &[[0.;{dims}]; 2] }} }}").ok()?;
    if table == "wledPalettes" {
        out.push_str(part!("audio/palette.rs"));
    }
    out.push_str(kernel);
    Some(out)
}
