//! Revisions that animate a path or a repeating gradient around a pivot.
//! Host settings are immutable for the lifetime of a kernel, so gradient
//! stop colors can be calculated once rather than on every frame.
pub(super) fn lower(key: &str, _source: &str) -> Option<String> {
    let channels = part!("rotating/channels.rs");
    let gradient = part!("rotating/gradient.rs");
    Some(match key {
        "48fae2de" => part!("rotating/spiral.rs").into(),
        "2be96336" => part!("rotating/dna.rs").into(),
        "2d634867" => part!("rotating/cloud.rs").into(),
        "6a9716b0" => [channels, part!("rotating/orbital.rs")].concat(),
        "da775870" => [channels, part!("rotating/sine.rs")].concat(),
        "35163b7c" | "9799bd80" => part!("rotating/counterflow.rs").into(),
        "a7be6982" => part!("rotating/sweep.rs").into(),
        "82e9f903" => part!("rotating/orb.rs").into(),
        "b0f4d991" => part!("rotating/pinwheel.rs").into(),
        "205ce8e4" => [channels, gradient, part!("rotating/ball.rs")].concat(),
        "ea1e27db" | "90cc027c" | "7af8816e" => {
            let continuous = key == "90cc027c";
            let throttled = key == "7af8816e";
            let line = part!("rotating/line.rs");
            format!(
                "{channels}{gradient}
                const CONTINUOUS: bool = {continuous};
                const THROTTLED: bool = {throttled};
                const ACCUMULATE: bool = !CONTINUOUS && !THROTTLED;
                {line}"
            )
        }
        _ => return None,
    })
}
