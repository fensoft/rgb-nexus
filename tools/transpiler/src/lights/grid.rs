//! Grid, strip and multi-zone Lightscript revisions.
pub(super) fn lower(key: &str, source: &str) -> Option<String> {
    let clock = part!("grid/clock.rs");
    let mix = part!("grid/mix.rs");
    Some(match key {
        "2ce3d728" => [mix, part!("grid/zones.rs")].concat(),
        "59b160cc" | "5e7cb0bd" => part!("grid/solar.rs").into(),
        "a45a92ed" => [clock, part!("grid/chase.rs")].concat(),
        "c2b81141" => [clock, mix, part!("grid/wipe.rs")].concat(),
        "f8dc5ae7" | "657c2378" => {
            let (_, rest) = source.split_once("var p = [")?;
            let (table, _) = rest.split_once("];")?;
            let perm: [u8; 256] = table
                .trim()
                .trim_end_matches(',')
                .split(',')
                .map(|s| s.trim().parse::<u8>().ok())
                .collect::<Option<Vec<_>>>()?
                .try_into()
                .ok()?;
            // Dominance reads the fixed #001d4e meta default rather than
            // the host's particleColor global. Advantage always uses red.
            let hue = if key == "657c2378" { 218 } else { 0 };
            let body = part!("grid/gamer.rs");
            format!("const PERM:[u8;256]={perm:?};\nconst HUE:u32={hue};\n{body}")
        }
        _ => return None,
    })
}
