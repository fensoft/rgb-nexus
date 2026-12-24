use super::*;
use Reaction::*;

fn render(
    engine: &mut Engine,
    requests: &[(usize, Reaction, u16)],
    ms: u64,
    points: &Arc<models::Points>,
    pulses: &[[u16; 2]],
) -> Vec<Vec<u8>> {
    let mut frames = LayerFrames {
        colors: vec![None; 4],
        ..Default::default()
    };
    engine.update(
        requests,
        Duration::from_millis(ms),
        points,
        pulses,
        &mut frames,
    );
    frames
        .colors
        .iter()
        .map(|frame| match frame {
            None => Vec::new(),
            Some(rgb) => rgb.iter().map(|c| *c.iter().max().unwrap()).collect(),
        })
        .collect()
}

#[test]
fn backdrop_visibility_preserves_heat_and_delayed_pulses_use_their_real_age() {
    let mut engine = Engine::default();
    let mut frames = LayerFrames {
        colors: vec![None; 2],
        ..Default::default()
    };
    let points = Arc::new(vec![[0, 0], [20, 0]]);
    let active = [(0, Heatmap, 100), (1, Ripple, 100)];
    engine.update_timed(
        &active,
        Duration::ZERO,
        &points,
        &[([0, 0], 0.1)],
        &mut frames,
    );
    assert!(frames.colors[1].as_ref().unwrap()[1][2] > 230);
    let mut expanded = points.as_ref().clone();
    crate::desktop::workspace::append_backdrop(&mut expanded);
    engine.update_timed(
        &active,
        Duration::from_millis(55),
        &Arc::new(expanded),
        &[],
        &mut frames,
    );
    assert!(frames.colors[0].as_ref().unwrap()[0][0] > 50);
    engine.update_timed(
        &active,
        Duration::from_millis(110),
        &points,
        &[],
        &mut frames,
    );
    assert!(frames.colors[0].as_ref().unwrap()[0][0] > 50);
}

#[test]
fn simultaneous_flashes_decay_independently_and_pause_with_the_clock() {
    let mut engine = Engine::default();
    let points = Arc::new(vec![[0, 0], [30, 70], [319, 199], [0, 0]]);
    let requests = &[(2, Typing, 100)];
    let first = render(&mut engine, requests, 0, &points, &[[0, 0], [319, 199]]);
    assert!(first[0].is_empty());
    assert_eq!(first[2], [255, 0, 255, 255]);
    let next = render(&mut engine, requests, 200, &points, &[[319, 199]]);
    assert!((1..255).contains(&next[2][0]));
    assert_eq!(next[2][2], 255);
    assert_eq!(render(&mut engine, requests, 200, &points, &[]), next);
    assert_eq!(render(&mut engine, requests, 2000, &points, &[])[2], [0; 4]);
}

#[test]
fn rings_propagate_by_scene_distance_and_layer_speed_not_sample_order() {
    let mut engine = Engine::default();
    let points = Arc::new(vec![[140, 50], [40, 50], [100, 130], [240, 50]]);
    let requests = &[(0, Ripple, 100), (3, Ripple, 200)];
    let first = render(&mut engine, requests, 0, &points, &[[40, 50]]);
    assert_eq!(first[0], [0, 255, 0, 0]);
    let spread = render(&mut engine, requests, 500, &points, &[]);
    assert!(spread[0][0] > 0);
    assert_eq!(spread[0][0], spread[0][2]);
    assert_eq!(spread[0][1], 0);
    assert_eq!(spread[0][3], 0);
    assert!(spread[3][3] > 0);
    assert_eq!(spread[3][0], 0);
    assert_eq!(render(&mut engine, requests, 2500, &points, &[])[0], [0; 4]);
}

#[test]
fn heat_builds_on_repeated_hits_and_outlasts_a_flash() {
    let mut engine = Engine::default();
    let points = Arc::new(vec![[100, 10], [10, 10]]);
    let requests = &[(0, Heatmap, 100), (1, Typing, 100)];
    let once = render(&mut engine, requests, 0, &points, &points);
    let twice = render(&mut engine, requests, 100, &points, &[[10, 10]]);
    assert!(once[0][0] > 0);
    assert!(twice[0][1] > once[0][1]);
    let later = render(&mut engine, requests, 2100, &points, &[]);
    assert!(later[0][1] > later[0][0]);
    assert!(later[0][1] < twice[0][1]);
    assert_eq!(later[1], [0, 0]);
    assert_eq!(
        render(&mut engine, requests, 120_000, &points, &[])[0],
        [0, 0]
    );
}

#[test]
fn disabling_or_remapping_drops_all_pressure_and_pending_waves() {
    let mut engine = Engine::default();
    let points = Arc::new(vec![[8, 8], [28, 8]]);
    let requests = &[(0, Typing, 100), (1, Heatmap, 100), (2, Ripple, 100)];
    for disable in [true, false] {
        let lit = render(&mut engine, requests, 0, &points, &[[8, 8]]);
        assert!(lit[..3].iter().all(|layer| layer[0] > 0));
        let layout = if disable {
            render(&mut engine, &[], 50, &points, &[[8, 8]]);
            points.clone()
        } else {
            Arc::new(vec![[28, 8], [8, 8]])
        };
        let dark = render(&mut engine, requests, 100, &layout, &[]);
        assert!(dark[..3].iter().all(|layer| layer == &[0, 0]));
    }
}

#[test]
fn duplicated_heat_layers_share_one_hit_and_dont_resurrect_after_removal() {
    let points = Arc::new(vec![[5, 5]]);
    let mut engine = Engine::default();
    let mut solo = Engine::default();
    let one = &[(1, Heatmap, 100)];
    let two = &[(0, Heatmap, 100), (1, Heatmap, 100), (3, Typing, 100)];
    let once = render(&mut solo, one, 0, &points, &points);
    let duplicated = render(&mut engine, two, 0, &points, &points);
    assert_eq!(duplicated[0], once[1]);
    assert_eq!(duplicated[1], once[1]);
    render(&mut engine, &[(3, Typing, 100)], 50, &points, &[]);
    let resumed = render(&mut engine, two, 100, &points, &[]);
    assert_eq!(resumed[0], [0]);
    assert!(resumed[3][0] > 0);
}

#[test]
fn overloaded_ripple_queue_favors_fresh_pulses_at_both_scene_edges() {
    let points = Arc::new(vec![[160, 100], [319, 199], [0, 0]]);
    let mut engine = Engine::default();
    let requests = &[(0, Ripple, 100)];
    render(&mut engine, requests, 0, &points, &[[160, 100]]);
    let mut flood = vec![[319, 199]; 10_000];
    flood.push([0, 0]);
    let fresh = render(&mut engine, requests, 10, &points, &flood);
    assert_eq!(fresh[0], [0, 255, 255]);
}

#[test]
fn animated_hits_move_across_the_keyboard_then_return_to_black() {
    let points = Arc::new(
        rgb_hub::CELLS
            .iter()
            .map(|&cell| [16 * (cell % 22) as u16, 16 + 32 * (cell / 22) as u16])
            .collect::<models::Points>(),
    );
    let origin = [144, 112];
    let center = points.iter().position(|&p| p == origin).unwrap();
    let mut patterns = Vec::new();
    for kind in Reaction::ALL
        .into_iter()
        .filter(|kind| !matches!(kind, Typing | Ripple | Heatmap))
    {
        let mut engine = Engine::default();
        let requests = &[(0, kind, 100), (1, kind, 200)];
        let onset = render(&mut engine, requests, 0, &points, &[origin]);
        assert!(onset[0][center] >= 180, "{kind:?} misses its source");
        assert_eq!(onset[0][0], 0, "{kind:?} lights distant keys at onset");
        let early = render(&mut engine, requests, 125, &points, &[]);
        let later = render(&mut engine, requests, 250, &points, &[]);
        assert_ne!(early[0], later[0], "{kind:?} is stationary");
        assert_eq!(early[1], later[0], "{kind:?} ignores speed");
        assert!(
            later[0]
                .iter()
                .enumerate()
                .any(|(i, &v)| i != center && v > 30),
            "{kind:?} never reaches other keys"
        );
        assert!(
            !patterns.contains(&later[0]),
            "{kind:?} duplicates another shape"
        );
        patterns.push(later[0].clone());

        let mut delayed = Engine::default();
        let mut frames = LayerFrames {
            colors: vec![None; 2],
            ..Default::default()
        };
        delayed.update_timed(
            requests,
            Duration::ZERO,
            &points,
            &[(origin, 0.25)],
            &mut frames,
        );
        let mut replay = LayerFrames {
            colors: vec![None; 2],
            ..Default::default()
        };
        engine.update(
            requests,
            Duration::from_millis(250),
            &points,
            &[],
            &mut replay,
        );
        assert_eq!(
            replay.colors, frames.colors,
            "{kind:?} depends on frame history"
        );
        let dark = render(&mut engine, requests, 6000, &points, &[]);
        assert!(
            dark.iter().flatten().all(|&v| v == 0),
            "{kind:?} never fades"
        );
    }
}

#[test]
fn trailing_and_axis_effects_respect_the_direction_of_the_pulse() {
    let points = Arc::new(vec![
        [160, 100],
        [192, 100],
        [128, 100],
        [160, 148],
        [160, 52],
        [192, 148],
    ]);
    for (kind, lit, dark) in [
        (Comet, 1, 2),
        (Rain, 3, 4),
        (Embers, 4, 3),
        (Cross, 3, 5),
        (Cross, 1, 5),
        (Sweep, 2, 3),
        (Sweep, 1, 4),
    ] {
        let mut engine = Engine::default();
        let request = &[(0, kind, 100)];
        render(&mut engine, request, 0, &points, &[points[0]]);
        let frame = render(&mut engine, request, 200, &points, &[]);
        assert!(frame[0][lit] > 45, "{kind:?} missed point {lit}");
        assert_eq!(frame[0][dark], 0, "{kind:?} leaked into point {dark}");
    }
}

#[test]
fn each_reaction_has_a_distinct_visible_thumbnail() {
    let mut thumbnails = Vec::new();
    for kind in Reaction::ALL {
        let grid = preview(kind);
        assert!(
            grid.iter()
                .filter(|rgb| rgb.iter().any(|&v| v > 40))
                .count()
                >= 3,
            "{kind:?}"
        );
        assert_eq!(grid, preview(kind));
        assert!(
            !thumbnails.contains(&grid),
            "{kind:?} duplicates another preview"
        );
        thumbnails.push(grid);
    }
    let grid = preview(Prism);
    for channel in 0..3 {
        assert!(grid.iter().any(|c| c[channel] > 100
            && c[channel] > c[(channel + 1) % 3]
            && c[channel] > c[(channel + 2) % 3]));
    }
}

#[test]
fn lightning_keeps_a_continuous_spine_between_its_forks() {
    let points = Arc::new(vec![[96, 100], [160, 100], [160, 60], [160, 140]]);
    let mut engine = Engine::default();
    let request = &[(0, Lightning, 100)];
    render(&mut engine, request, 0, &points, &[points[0]]);
    let branches = render(&mut engine, request, 300, &points, &[]);
    assert!(branches[0].iter().all(|&v| v > 100), "{branches:?}");
}

#[test]
fn circular_echoes_and_diamonds_have_different_wavefronts() {
    let points = Arc::new(vec![
        [100, 100],
        [112, 100],
        [130, 100],
        [148, 100],
        [185, 100],
        [145, 167],
        [160, 190],
    ]);
    let mut engine = Engine::default();
    let requests = &[(0, Echo, 100), (1, Diamond, 100), (2, Prism, 100)];
    render(&mut engine, requests, 0, &points, &[points[0]]);
    let frame = render(&mut engine, requests, 500, &points, &[]);
    let echo = &frame[0];
    assert!(echo[4] > echo[3] && echo[3] > echo[1] && echo[1] > 40);
    assert_eq!(echo[2], 0, "missing gap between echoes");
    // Along the diagonal the diamond falls inside the circular wave.
    assert!(frame[1][5] > 180 && frame[1][6] == 0);
    assert!(frame[2][6] > 180 && frame[2][5] < 60);
}

#[test]
fn satellites_rotate_while_frost_outlasts_the_burst() {
    let points = Arc::new(vec![[160, 100], [160, 151], [119, 100]]);
    let mut engine = Engine::default();
    let requests = &[(0, Orbit, 100), (1, Frost, 100), (2, Nova, 100)];
    render(&mut engine, requests, 0, &points, &[points[0]]);
    let vertical = render(&mut engine, requests, 260, &points, &[]);
    let horizontal = render(&mut engine, requests, 525, &points, &[]);
    assert!(vertical[0][1] > 180 && vertical[0][2] == 0);
    assert!(horizontal[0][2] > 150 && horizontal[0][1] == 0);
    let later = render(&mut engine, requests, 1500, &points, &[]);
    assert!(later[1][1] > 90);
    assert_eq!(later[2], [0; 3]);
}
