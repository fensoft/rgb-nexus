//! Native kernels for the reviewed, digest-checked organic effects.
pub(super) fn lower(key: &str, source: &str) -> Option<String> {
    let code = match key {
        "99ebc0a7" => return ambient(source),
        "d436936c" => return music(source),
        "786e5182" => concat!(part!("organic/pigment.rs"), part!("organic/smear.rs")),
        "40f6bc09" => concat!(part!("organic/pigment.rs"), part!("organic/ink.rs")),
        "d08970ea" => return voronoi(source),
        _ => return None,
    };
    Some(code.to_owned())
}

fn voronoi(source: &str) -> Option<String> {
    use std::fmt::Write;
    let schemes = source
        .split_once("const COLOR_SCHEMES = [")?
        .1
        .split_once("];")?
        .0;
    let mut out = String::from("fn scheme(mode:&str)->[[u16;3];6]{match mode {\n");
    for row in schemes.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let name = row.split('\'').nth(1)?;
        let colors: [[u16; 3]; 6] =
            serde_json::from_str(row.split_once("colors:")?.1.split_once('}')?.0.trim()).ok()?;
        writeln!(out, "{name:?}=>{colors:?},").ok()?;
    }
    out.push_str("_=>[[0;3];6]}}\n");
    out.push_str(part!("organic/voronoi.rs"));
    Some(out)
}

fn music(source: &str) -> Option<String> {
    use std::fmt::Write;
    let tracks: Vec<serde_json::Value> = serde_json::from_str(
        source
            .split_once("var musicTracks = ")?
            .1
            .split_once(';')?
            .0,
    )
    .ok()?;
    let palettes: std::collections::BTreeMap<String, [String; 3]> = serde_json::from_str(
        source
            .split_once("var musicPalettes = ")?
            .1
            .split_once(';')?
            .0,
    )
    .ok()?;
    let mut out = String::from("const TRACKS:[Track;24]=[\n");
    for track in tracks {
        let name = track["name"].as_str()?;
        let colors: [String; 3] = serde_json::from_value(track["colors"].clone()).ok()?;
        let rate = track["rate"].as_f64()?;
        let release = track["release"].as_f64()?;
        let threshold = track["threshold"].as_f64()?;
        writeln!(out,"Track{{name:{name:?},colors:{colors:?},rate:{rate:?},release:{release:?},threshold:{threshold:?}}},").ok()?;
    }
    out.push_str("];\nfn palette(name:&str)->Option<Palette<'static>>{match name{\n");
    for (name, colors) in palettes {
        writeln!(out, "{name:?}=>Some({colors:?}),").ok()?;
    }
    out.push_str("_=>None}}\n");
    out.push_str(part!("organic/music.rs"));
    out.push_str(part!("organic/scenes.rs"));
    Some(out)
}

fn ambient(source: &str) -> Option<String> {
    use std::fmt::Write;
    let palettes = source.split_once("var PALETTES = {")?.1.split_once("};")?.0;
    let mut out = String::from("fn palette(name:&str)->[[u8;3];4]{match name{\n");
    let mut fallback = None;
    for row in palettes.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let name = row.split('\'').nth(1)?;
        let values = row
            .split_once('[')?
            .1
            .split(|c: char| !c.is_ascii_digit())
            .filter(|v| !v.is_empty())
            .map(str::parse::<u8>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        if values.len() != 12 {
            return None;
        }
        let colors = values.chunks_exact(3).collect::<Vec<_>>();
        let literal = format!("{colors:?}");
        if name == "Cosmic Twilight" {
            fallback = Some(literal.clone());
        }
        writeln!(out, "{name:?}=>{literal},").ok()?;
    }
    writeln!(out, "_=>{} }}}}", fallback?).ok()?;
    out.push_str(part!("organic/ambient.rs"));
    Some(out)
}
