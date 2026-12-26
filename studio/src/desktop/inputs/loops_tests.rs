use super::*;
fn frame(i: usize) -> [[u8; 3]; 1] {
    [[(i % 40) as u8, 0, 0]]
}
#[test]
fn only_two_complete_passes_enable_replay() {
    let mut c = Cache::new(1, LIMIT);
    for i in 0..79 {
        c.observe(i as f64 * 40., i as f64 * 40., &frame(i));
        assert!(c.play(0.).is_none());
    }
    c.observe(3160., 3160., &frame(79));
    assert_eq!(c.status.phase, Phase::Verified);
    assert_eq!(c.play(3200.).unwrap(), frame(0));
    assert_eq!(c.play(3200.).unwrap(), frame(0));
    assert_eq!(c.play(3280.).unwrap(), frame(2));
}
#[test]
fn isolated_matches_stills_and_bad_cadence_do_not_validate() {
    for kind in 0..4 {
        let mut c = Cache::new(1, LIMIT);
        for i in 0..80 {
            let t = 40. * i as f64
                + if kind == 3 && i >= 40 {
                    90000.
                } else if kind == 2 && i >= 60 {
                    90.
                } else {
                    0.
                };
            let f = match kind {
                0 if i == 79 => frame(2),
                1 => frame(0),
                _ => frame(i),
            };
            c.observe(t, t, &f);
        }
        assert!(c.play(4000.).is_none());
    }
}
#[test]
fn fallback_favors_dark_close_positions_and_stops_at_deadline() {
    let mut c = Cache::new(2, LIMIT);
    for i in 0..301 {
        let rgb = match i {
            0 | 210 => [[240, 0, 0], [0; 3]],
            1 | 240 => [[0; 3], [1, 0, 0]],
            _ => [[i as u8, 19, 17], [(i / 256) as u8, 7, 5]],
        };
        c.observe(i as f64 * 1000., i as f64 * 1000., &rgb);
    }
    assert_eq!(c.status.phase, Phase::Checking);
    assert!(difference(&[[255, 0, 0], [0; 3]], &[[0; 3], [255, 0, 0]]) > 0);
    c.observe(600000., 600000., &[[0; 3]; 2]);
    assert_eq!(c.status.phase, Phase::Approximate);
    assert_eq!(c.play(600000.).unwrap(), [[0; 3], [1, 0, 0]]);
    assert!(c.status.loop_ms >= 10000.);
}
#[test]
fn random_capture_is_bounded_and_can_verify_beyond_storage() {
    let mut c = Cache::new(1, 40 * cost(1));
    for i in 0..80 {
        c.observe(i as f64 * 40., i as f64 * 40., &frame(i));
    }
    assert!(c.status.limited);
    assert!(c.status.bytes <= 40 * cost(1));
    assert_eq!(c.status.phase, Phase::Verified);
    let mut c = Cache::new(1, 300 * cost(1));
    let mut seed = 42u32;
    for i in 0..600 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        c.observe(
            i as f64 * 100.,
            i as f64 * 100.,
            &[[(seed >> 24) as u8, 0, 0]],
        );
    }
    assert_eq!(c.status.phase, Phase::Checking);
    c.observe(330000., 330000., &frame(1));
    assert_eq!(c.status.phase, Phase::Approximate);
}
#[test]
fn fallback_prefers_a_long_loop_over_a_brief_black_flash() {
    let mut c = Cache::new(1, LIMIT);
    for i in 0..400 {
        let v = if i == 0 || i == 30 {
            0
        } else {
            (i % 240 + 10) as u8
        };
        c.observe(i as f64 * 40., i as f64 * 40., &[[v, 0, 0]]);
    }
    c.observe(600000., 600000., &[[0; 3]]);
    assert_eq!(c.status.phase, Phase::Approximate);
    assert!(c.status.loop_ms >= 10000.);
}

#[test]
fn accelerated_seam_scan_matches_exhaustive_rgb_ranking() {
    let mut c = Cache::new(4, LIMIT);
    let mut seed = 31u32;
    let frames: Vec<[[u8; 3]; 4]> = (0..180)
        .map(|_| {
            std::array::from_fn(|_| {
                std::array::from_fn(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (seed >> 24) as u8
                })
            })
        })
        .collect();
    for (i, f) in frames.iter().enumerate() {
        c.observe(i as f64 * 100., i as f64 * 100., f);
    }
    let mut exhaustive = None;
    c.best = None;
    for b in 0..frames.len() {
        for a in 0..b {
            c.seam(a, b);
            if b - a + 1 < MIN_FRAMES {
                continue;
            }
            let error = frames[a]
                .iter()
                .flatten()
                .zip(frames[b].iter().flatten())
                .map(|(&x, &y)| u64::from(x.abs_diff(y)).pow(2))
                .sum::<u64>()
                / 12;
            let light = frames[a]
                .iter()
                .chain(frames[b].iter())
                .flatten()
                .map(|&x| u64::from(x))
                .sum::<u64>();
            let score = (b - a < 100, error, light, std::cmp::Reverse(b - a), a, b);
            if exhaustive.is_none_or(|old| score < old) {
                exhaustive = Some(score);
            }
        }
    }
    let (_, _, _, _, a, b) = exhaustive.unwrap();
    let result = c.best.unwrap();
    assert_eq!((result.first, result.last), (a, b));
}
