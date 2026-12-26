// The source quantizes hue to whole degrees and saturation/lightness to
// tenths of a percent before building its gradient. Keep that color step.
fn foreground(h: &Host) -> [f64; 3] {
    let [angle, saturation, lightness] = channels(h.text("fg"));
    let hue = (angle + 0.5).floor().rem_euclid(360.);
    let percent = |p: f64| {
        // JS toFixed(1) chooses the higher digit on an exact tie.
        if (p * 4.).fract() == 0. {
            (p * 10.).round() / 10.
        } else {
            format!("{p:.1}").parse::<f64>().unwrap()
        }
    };
    [hue, percent(saturation), percent(lightness)]
}

fn glow_stops(h: &Host, positions: &[(f64, f64)]) -> Vec<(f64, String)> {
    let [h, s, l] = foreground(h);
    positions
        .iter()
        .map(|&(pos, alpha)| (pos, format!("hsla({h}, {s}%, {l}%, {alpha})")))
        .collect()
}
