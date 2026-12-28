use super::*;
use slint::platform::Key;

fn type_text(app: &mut App, text: &str) {
    for ch in text.chars() {
        assert!(app.routines_key(ch));
    }
}

#[test]
fn profile_switches_only_belong_to_profiles() {
    let mut app = App::with_state(initial(Profile::default()));
    for tab in [Tab::Apps, Tab::Schedule, Tab::Startup, Tab::Shortcuts] {
        app.routines.tab = tab;
        for x in [830, 980] {
            assert!(!matches!(
                app.routine_controls(None, Some((x, 148)), 0),
                Some(Command::Run(Action::Use(_) | Action::Auto))
            ));
        }
    }
    app.routines.tab = Tab::Profiles;
    app.routines_click(830, 148);
    assert!(app.automation.manual);
    app.routines_click(980, 148);
    assert!(!app.automation.manual);
}

#[test]
fn replacement_uses_the_lighting_at_the_time_of_the_request() {
    let mut app = App::with_state(initial(Profile::default()));
    app.automate(Action::Save("Desk".into()));
    app.shared.lock().unwrap().p.level = 42;
    app.routines_click(895, 332);
    app.shared.lock().unwrap().p.level = 85;
    app.routines_click(980, 250);
    assert_eq!(app.automation.config.profiles["Desk"].active.level, 42);
}

#[test]
fn profile_replacement_and_removal_require_separate_confirmation() {
    let mut app = App::with_state(initial(Profile::default()));
    app.routines_click(310, 250);
    type_text(&mut app, " Été bleu ");
    assert!(app.routines_key(char::from(Key::Return)));
    let level = app.automation.config.profiles["Été bleu"].active.level;
    app.shared.lock().unwrap().p.level = 19;
    app.routines_click(310, 250);
    type_text(&mut app, "Été bleu");
    app.routines_click(980, 250);
    assert_eq!(
        app.automation.config.profiles["Été bleu"].active.level,
        level
    );
    assert!(app.routines_key(char::from(Key::Escape)));
    app.routines_click(895, 332);
    assert_eq!(
        app.automation.config.profiles["Été bleu"].active.level,
        level
    );
    app.routines_click(980, 250);
    assert_eq!(app.automation.config.profiles["Été bleu"].active.level, 19);
    app.routines_click(1010, 332);
    app.routines_click(768, 332); // the underlying Use button must be inert
    assert!(app.automation.config.profiles.contains_key("Été bleu"));
    app.routines_click(980, 250);
    assert!(app.automation.config.profiles.is_empty());
}

#[test]
fn rule_editor_copies_the_last_application_only_on_request() {
    let mut app = App::with_state(initial(Profile::default()));
    app.automation.observe_app(Some("org.example.game".into()));
    app.automation.observe_app(None);
    app.routines_click(471, 94);
    app.routines_click(983, 188);
    assert!(app.automation.config.apps.is_empty());
    app.routines_click(691, 144);
    app.automation.observe_app(Some("org.example.mail".into()));
    app.routines_click(983, 188);
    assert_eq!(app.automation.config.apps["org.example.game"], "");
    app.routines_click(1010, 270);
    assert!(app.automation.config.apps.is_empty());
}

#[test]
fn typed_rule_and_clock_choose_the_saved_profile_not_the_current_one() {
    let mut app = App::with_state(initial(Profile::default()));
    app.routines_click(310, 250);
    type_text(&mut app, "Bureau");
    app.routines_click(980, 250);
    app.routines_click(830, 148); // pin the default
    app.routines_click(471, 94);
    app.routines_click(310, 188);
    type_text(&mut app, "Demo.exe");
    app.routines_click(887, 188);
    app.routines_click(983, 188);
    assert_eq!(app.automation.config.apps["demo.exe"], "Bureau");
    app.routines_click(645, 94);
    app.routines_click(622, 254); // wrap backwards from disabled
    assert_eq!(app.automation.config.night.as_deref(), Some("Bureau"));
    assert!(app.automation.manual);
    assert!(app.automation.current.is_none());
}

#[test]
fn day_and_night_can_select_the_default_or_disable_independently() {
    let mut app = App::with_state(initial(Profile::default()));
    app.routines_click(645, 94);
    app.routines_click(1040, 190);
    assert_eq!(app.automation.config.day.as_deref(), Some(""));
    assert_eq!(app.automation.config.night, None);
    app.routines_click(1040, 254);
    app.routines_click(1040, 190);
    assert_eq!(app.automation.config.day, None);
    assert_eq!(app.automation.config.night.as_deref(), Some(""));
    app.routines_click(482, 190);
    type_text(&mut app, "23:59");
    app.routines_key(char::from(Key::Return));
    assert_eq!(app.automation.config.day_start, 1439);
    app.routines_click(482, 190);
    type_text(&mut app, "24:60");
    app.routines_key(char::from(Key::Return));
    assert_eq!(app.automation.config.day_start, 1439);
}

#[test]
fn idle_fields_preserve_other_settings_and_refuse_inverted_thresholds() {
    let mut app = App::with_state(initial(Profile::default()));
    app.routines_click(645, 94);
    for (y, value) in [(387, "12"), (490, "30"), (439, "17"), (387, "40")] {
        app.routines_click(911, y);
        type_text(&mut app, value);
        app.routines_key(char::from(Key::Return));
    }
    let policy = app.automation.config.idle;
    assert_eq!(
        (policy.dim_minutes, policy.dim_percent, policy.off_minutes),
        (12, 17, 30)
    );
}

#[test]
fn shortcut_grid_stages_a_valid_chord_before_binding_its_selected_slot() {
    let mut app = App::with_state(initial(Profile::default()));
    app.routines_click(993, 94);
    app.routines_click(302, 307);
    app.routines_click(1030, 338); // F12
    app.routines_click(960, 570);
    assert_eq!(app.automation.config.shortcuts[2].key, 0);
    app.routines_click(625, 277); // Ctrl
    assert_eq!(app.automation.config.shortcuts[2].key, 0);
    app.routines_click(960, 570);
    let bound = app.automation.config.shortcuts[2];
    assert_eq!((bound.modifiers, bound.key), (1, 123));
    assert_eq!(app.automation.config.shortcuts[0].key, 0);
    app.routines_click(645, 570);
    assert_eq!(app.automation.config.shortcuts[2].key, 0);
}

#[test]
fn installer_managed_login_does_not_lock_unrelated_tray_options() {
    let mut app = App::with_state(initial(Profile::default()));
    app.automation.managed = true;
    let initial = (
        app.automation.login,
        app.automation.config.hidden,
        app.automation.config.close_to_tray,
    );
    app.routines_click(818, 94);
    app.routines_click(1010, 185);
    app.routines_click(1010, 266);
    app.routines_click(1010, 347);
    assert_eq!(app.automation.login, initial.0);
    assert_eq!(app.automation.config.hidden, initial.1);
    assert_ne!(app.automation.config.close_to_tray, initial.2);
}

#[test]
fn new_profile_on_later_page_can_be_selected_then_returned_to_auto() {
    let mut app = App::with_state(initial(Profile::default()));
    for i in 1..=6 {
        app.routines_click(310, 250);
        type_text(&mut app, &format!("Night {i}"));
        app.routines_key(char::from(Key::Return));
    }
    app.routines_click(768, 332);
    assert_eq!(app.automation.current.as_deref(), Some("Night 6"));
    assert!(app.automation.manual);
    app.routines_click(980, 148);
    assert!(!app.automation.manual);
    app.layout = Layout { w: 1440, h: 900 };
    app.routines_click(1108, 332);
    assert_eq!(app.automation.current.as_deref(), Some("Night 1"));
}
