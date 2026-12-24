use super::*;

fn editor(source: Source) -> App {
    let mut profile = Profile::default();
    Arc::make_mut(&mut profile.mix).layers[0].source = source;
    let mut app = App::with_state(initial(profile));
    app.palette.open(&app.shared.lock().unwrap().p.mix, 0);
    app
}

#[test]
fn dragging_and_hex_are_drafts_until_explicit_conversion() {
    let mut app = editor(Source::Solid([50, 80, 110]));
    app.palette_click(496, 202);
    app.palette_move(626, 205);
    app.drag = -1;
    app.palette_click(690, 377);
    for ch in "#c800".chars() {
        app.palette_key(ch);
    }
    app.palette_click(693, 662);
    assert!(app.palette.active);
    assert!(matches!(
        app.shared.lock().unwrap().p.mix.layers[0].source,
        Source::Solid(_)
    ));
    app.palette_key('0');
    app.palette_key('9');
    app.palette_click(693, 662);
    assert!(!app.palette.active);
    let s = app.shared.lock().unwrap();
    let layer = &s.p.mix.layers[0];
    assert!(matches!(layer.source, Source::Gradient));
    let gradient = layer.palette.as_ref().unwrap();
    assert_eq!(gradient.at(750), [200, 0, 9]);
    assert_eq!(gradient.at(0), [50, 80, 110]);
    assert!(s.p.mix.valid());
}

#[test]
fn library_is_reusable_but_independent_of_layer_copies() {
    let mut app = editor(Source::Base);
    app.palette_click(900, 160);
    for ch in "Aube".chars() {
        app.palette_key(ch);
    }
    app.palette_click(989, 208);
    app.palette_click(550, 662);
    let shared = app.shared.clone();
    let saved = shared.lock().unwrap().p.mix.clone();
    assert!(saved.layers[0].palette.is_none());
    assert_eq!(saved.palettes[0].name, "Aube");
    app.palette.open(&saved, 0);
    app.palette_click(900, 278);
    app.palette_click(693, 662);
    let applied = shared.lock().unwrap().p.mix.clone();
    assert!(matches!(applied.layers[0].source, Source::Base));
    assert_eq!(applied.layers[0].palette.as_ref(), Some(&saved.palettes[0]));
    app.palette.open(&applied, 0);
    app.palette_click(1040, 278);
    assert_eq!(shared.lock().unwrap().p.mix.palettes.len(), 1);
    app.palette_click(875, 290);
    let after = shared.lock().unwrap().p.mix.clone();
    assert!(after.palettes.is_empty());
    assert_eq!(after.layers[0].palette, applied.layers[0].palette);
    app.palette_click(320, 662);
    assert!(shared.lock().unwrap().p.mix.layers[0].palette.is_none());
}

#[test]
fn coincident_stops_remain_selectable_and_the_last_one_wins() {
    let mut app = editor(Source::Solid([71, 72, 73]));
    app.palette_click(236, 238);
    app.palette_move(1300, 238);
    app.drag = -1;
    app.palette_click(250, 320);
    app.palette_click(250, 567);
    app.palette_click(312, 320);
    app.palette_click(277, 433);
    app.palette_move(0, 433);
    app.drag = -1;
    app.palette_click(693, 662);
    let s = app.shared.lock().unwrap();
    let p = s.p.mix.layers[0].palette.as_ref().unwrap();
    assert_eq!(p.stops[0].at, 1000);
    assert_eq!(p.stops[1].at, 1000);
    assert_eq!(p.at(999), [255, 255, 255]);
    assert_eq!(p.at(1000), [0, 72, 73]);
    assert!(s.p.mix.valid());
}

#[test]
fn stop_buttons_keep_valid_limits_and_insert_without_changing_the_ramp() {
    let mut app = editor(Source::Gradient);
    let before = app.palette.draft.at(500);
    app.palette_click(700, 281);
    assert_eq!(
        app.palette.draft.stops[1],
        Stop {
            at: 500,
            color: before
        }
    );
    for _ in 0..20 {
        app.palette_click(700, 281);
    }
    assert_eq!(app.palette.draft.stops.len(), MAX_STOPS);
    app.palette_click(496, 202);
    assert_eq!(app.drag, -1);
    for _ in 0..20 {
        app.palette_click(582, 281);
    }
    app.palette_click(693, 662);
    let s = app.shared.lock().unwrap();
    assert_eq!(s.p.mix.layers[0].palette.as_ref().unwrap().stops.len(), 2);
    assert!(s.p.mix.valid());
}

#[test]
fn full_library_can_replace_a_palette_and_return_to_the_first_page() {
    let mut app = editor(Source::Base);
    for i in 0..=MAX_PALETTES {
        app.palette_click(900, 160);
        for ch in format!("Nuance {i}").chars() {
            app.palette_key(ch);
        }
        app.palette_click(989, 208);
    }
    let saved = app.shared.lock().unwrap().p.mix.clone();
    assert_eq!(saved.palettes.len(), MAX_PALETTES);
    assert!(saved.valid());
    app.palette_click(1040, 527);
    app.palette_click(900, 278);
    app.palette_click(250, 567);
    app.palette_click(989, 208);
    let s = app.shared.lock().unwrap();
    assert_eq!(s.p.mix.palettes.len(), MAX_PALETTES);
    assert_eq!(s.p.mix.palettes[0].name, "Nuance 0");
    assert_eq!(s.p.mix.palettes[0].at(0), [255; 3]);
    assert!(s.p.mix.valid());
}

#[test]
fn pressing_near_a_handle_keeps_its_exact_position_until_drag() {
    let mut app = editor(Source::Base);
    app.layers.open = true;
    app.click(246, 238, false);
    app.moving(246, 238);
    assert_eq!(app.palette.draft.stops[0].at, 0);
    app.moving(506, 238);
    assert_eq!(app.palette.draft.stops[0].at, 500);
}

#[test]
fn a_starter_is_a_draft_not_a_change_to_the_layer_or_library() {
    let mut app = editor(Source::Base);
    app.palette_click(937, 627);
    assert_eq!(app.palette.draft.name, "Mango");
    app.palette_click(550, 662);
    assert!(!app.palette.active);
    let s = app.shared.lock().unwrap();
    assert!(s.p.mix.layers[0].palette.is_none());
    assert!(s.p.mix.palettes.is_empty());
}

#[test]
fn malformed_drafts_do_not_open_and_incomplete_hex_can_be_replaced_by_a_swatch() {
    let mut invalid = Mix::default();
    invalid.layers[0].palette = Some(Palette {
        name: "Bad".into(),
        stops: vec![],
    });
    let mut app = editor(Source::Base);
    app.palette.open(&invalid, 0);
    assert!(!app.palette.active);
    app.palette.open(&Mix::default(), 0);
    app.palette_click(690, 377);
    app.palette_key('f');
    app.palette_click(989, 208);
    assert!(app.shared.lock().unwrap().p.mix.palettes.is_empty());
    app.palette_click(250, 567);
    app.palette_click(693, 662);
    let s = app.shared.lock().unwrap();
    assert_eq!(s.p.mix.layers[0].palette.as_ref().unwrap().at(0), [255; 3]);
}
