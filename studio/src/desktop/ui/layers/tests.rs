use super::*;
use slint::platform::Key as K;

fn editor() -> App {
    let mut p = Profile::default();
    workspace::reconcile(&mut p.scene, &[workspace::fixture("hid", 87, 1)]);
    let mut app = App::with_state(initial(p));
    app.layers.open = true;
    app
}

#[test]
fn top_row_and_move_buttons_follow_the_same_layer_across_reorders() {
    let mut app = editor();
    let y = app.layout.bar();
    app.layers_click(744, y + 18, false);
    assert_eq!(app.layers.selected, 1);
    app.layers_click(232, y + 72, false);
    app.layers_click(481, y + 18, false);
    assert_eq!(app.layers.selected, 0);
    let mix = app.shared.lock().unwrap().p.mix.clone();
    assert!(matches!(mix.layers[0].source, Source::Solid(_)));
    assert!(!mix.layers[0].visible);
    assert!(mix.layers[1].visible);
    app.layers_click(442, y + 18, false);
    app.layers_click(552, y + 18, false);
    assert_eq!(app.layers.selected, 2);
    let mix = app.shared.lock().unwrap().p.mix.clone();
    assert!(matches!(mix.layers[0].source, Source::Base));
    assert_eq!(mix.layers[1], mix.layers[2]);
    app.layers_click(360, y + 172, false);
    assert_eq!(app.layers.selected, 0);
}

#[test]
fn full_stack_remains_editable_and_the_last_layer_is_retained() {
    let mut app = editor();
    let y = app.layout.bar() + 18;
    for _ in 0..20 {
        app.layers_click(744, y, false);
    }
    app.layers_click(552, y, false);
    assert_eq!(app.shared.lock().unwrap().p.mix.layers.len(), 16);
    assert_eq!(app.layers.selected, 15);
    for _ in 0..20 {
        app.layers_click(645, y, false);
    }
    assert_eq!(app.shared.lock().unwrap().p.mix.layers.len(), 1);
    assert_eq!(app.layers.selected, 0);
}

#[test]
fn zone_creation_assigns_physical_addresses_without_replacing_existing_groups() {
    let mut app = editor();
    let name = |app: &mut App, text: &str| {
        app.layers_click(350, 671, false);
        for ch in text.chars().chain([char::from(K::Return)]) {
            assert!(app.layers_key(ch));
        }
    };
    app.layers.selection = [(0, 3), (0, 7)].into();
    name(&mut app, " Équipe ");
    let p = app.shared.lock().unwrap().p.clone();
    assert_eq!(p.scene.zones.named["Équipe"], [(0, 3), (0, 7)].into());
    assert_eq!(p.mix.layers[0].zone.as_deref(), Some("Équipe"));
    app.layers.selection = [(0, 17)].into();
    name(&mut app, "Équipe");
    assert_eq!(app.shared.lock().unwrap().p.scene, p.scene);
    assert_eq!(app.layers.selection, [(0, 17)].into());
    app.layers_click(940, 411, false);
    app.layers_click(300, app.layout.bar() + 72, false);
    assert!(app.shared.lock().unwrap().p.mix.layers[0].zone.is_none());
}

#[test]
fn source_and_slider_edits_are_local_except_for_fade_and_output() {
    let mut app = editor();
    let before = app.shared.lock().unwrap().p.clone();
    app.layers_click(744, app.layout.bar() + 18, false);
    app.layers_click(964, 186, false);
    app.layers_click(940, 232, false);
    app.layers_click(300, app.layout.bar() + 72, false);
    app.layers_click(946, 548, false);
    app.layers_click(944, 479, false);
    app.layers_move(780, 650);
    app.layers_click(1064, 651, false);
    app.layers_click(940, 100, false);
    let p = app.shared.lock().unwrap().p.clone();
    assert_eq!(p.scene.enabled, !before.scene.enabled);
    assert_eq!(p.mix.fade_ms, 5000);
    assert_eq!(p.mix.layers[0], before.mix.layers[0]);
    assert_eq!(p.mix.layers[1].source, Source::Native(EFFECTS[0].id.into()));
    assert_eq!(p.mix.layers[1].blend, Blend::Add);
    assert_eq!(p.mix.layers[1].opacity, 0);
    app.layers_click(1032, 186, false);
    let p = app.shared.lock().unwrap().p.clone();
    assert_eq!(p.mix.layers[1].source, Source::Gradient);
    assert!(p.mix.layers[1].palette.is_some());
    assert!(p.mix.valid());
}

#[test]
fn short_wide_window_never_edits_an_off_page_layer() {
    let mut app = editor();
    app.layout = Layout { w: 1550, h: 720 };
    let top = app.layout.bar();
    let right = 212 + app.layout.width();
    for _ in 0..5 {
        app.layers_click(right - 46, top + 18, false);
    }
    app.layers_click(212 + app.layout.width() / 2 + 68, 590, false);
    // Two rows fit. Page two shows layer four, then layer three.
    assert_eq!(app.layers.selected, 3);
    app.layers_click(360, top + 122, false);
    assert_eq!(app.layers.selected, 2);
    app.layout.w = 1100;
    app.layers_click(360, app.layout.bar() + 72, false);
    assert_eq!(app.layers.selected, 5);
}

#[test]
fn solid_accepts_hex_and_swatches_but_not_partial_edits() {
    let mut app = editor();
    app.layers_click(910, 186, false);
    app.layers_click(850, 224, false);
    let source = || app.shared.lock().unwrap().p.mix.layers[0].source.clone();
    assert_eq!(source(), Source::Solid([255; 3]));
    app.layers_click(930, 285, false);
    for ch in "#01a".chars().chain([char::from(K::Return)]) {
        assert!(app.layers_key(ch));
    }
    assert_eq!(
        app.shared.lock().unwrap().p.mix.layers[0].source,
        Source::Solid([255; 3])
    );
    for ch in "F05".chars().chain([char::from(K::Return)]) {
        assert!(app.layers_key(ch));
    }
    assert_eq!(
        app.shared.lock().unwrap().p.mix.layers[0].source,
        Source::Solid([1, 175, 5])
    );
}
