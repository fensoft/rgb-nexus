use super::*;
use std::sync::mpsc::{self, Receiver};

// SMK sends one press (no release) on the vendor collection, not LampArray.
fn decode(report: &[u8], last: &mut Option<u8>) -> Option<u8> {
    let &[0x0e, command @ 1..=15, sequence, ..] = report else {
        return None;
    };
    (last.replace(sequence) != Some(sequence)).then_some(command)
}

fn open() -> Vec<hidapi::HidDevice> {
    let Ok(api) = hidapi::HidApi::new() else {
        return vec![];
    };
    #[cfg(target_os = "macos")]
    api.set_open_exclusive(false);
    api.device_list()
        .filter(|d| {
            (d.vendor_id(), d.product_id(), d.usage_page(), d.usage())
                == (0x258a, 0x0016, 0xff51, 1)
        })
        .filter_map(|d| d.open_device(&api).ok())
        .collect()
}

fn attached(shared: &Shared) -> usize {
    let s = shared.lock().unwrap();
    if !s.bridge_online || s.suspended || s.firmware_released == Some((0x258a,0x0016)) {
        return 0;
    }
    s.rig
        .boards
        .iter()
        .filter(|b| b.t.model.as_deref() == Some("tkl:smk-x51"))
        .count()
}

pub(super) fn listen(shared: Shared) -> Receiver<u8> {
    let (tx, rx) = mpsc::sync_channel(32);
    thread::spawn(move || loop {
        let count = attached(&shared);
        if count == 0 {
            thread::sleep(Duration::from_secs(1));
            continue;
        }
        let devices = open();
        if devices.is_empty() {
            // Older X51 firmware advertises LampArray without the Fn collection.
            thread::sleep(Duration::from_secs(10));
            continue;
        }
        shared.lock().unwrap().x51_inputs = devices.len();
        // Each keyboard owns its own sequence counter and blocking read.
        // A hotplug invalidates the group; enumerate again outside the UI.
        let retry = std::sync::atomic::AtomicBool::new(false);
        thread::scope(|scope| {
            for device in devices {
                let (shared, tx, retry) = (&shared, &tx, &retry);
                scope.spawn(move || {
                    use std::sync::atomic::Ordering::Relaxed;
                    let mut last = None;
                    let mut buf = [0; 64];
                    while let Ok(n) = device.read_timeout(&mut buf, 1000) {
                        if retry.load(Relaxed) || attached(shared) != count {
                            break;
                        }
                        if let Some(command) = decode(&buf[..n], &mut last) {
                            if tx.send(command).is_err()
                                || slint::invoke_from_event_loop(wake_platform_events).is_err()
                            {
                                break;
                            }
                        }
                    }
                    retry.store(true, Relaxed);
                });
            }
        });
        shared.lock().unwrap().x51_inputs = 0;
        thread::sleep(Duration::from_secs(1));
    });
    rx
}

impl App {
    pub(super) fn x51_command(&mut self, id: u8) -> bool {
        self.rgb_command(self.automation.config.fn_action(id))
    }

    pub(super) fn rgb_command(&mut self, command: automation::FnAction) -> bool {
        use automation::FnAction::*;
        let mut s = self.shared.lock().unwrap();
        let p = &mut s.p;
        match command {
            Next | Previous | Radial | Horizontal | Vertical | Solid | Preset(_) => {
                let target = match &command {
                    Next | Previous => None,
                    Solid => Some(EFFECTS.len()),
                    _ => {
                        let name = match &command {
                            Radial => "rainbow-radial",
                            Horizontal => "rainbow",
                            Vertical => "rainbow-vertical",
                            Preset(key) => key,
                            _ => unreachable!(),
                        };
                        let Some(index) = preset_index(&self.market, name) else {
                            self.automation.message = tr("Effet indisponible").into();
                            return false;
                        };
                        Some(index)
                    }
                };
                let was_manual = p.is_manual();
                p.launch_effect();
                let switched = was_manual != p.is_manual();
                if p.level == 0 && p.motion.restore_level != 0 {
                    p.level = p.motion.restore_level.min(100) as i32;
                }
                p.motion.restore_level = 0;
                if let Some(id) = target {
                    self.choose(p, id);
                    if let Preset(key) = command {
                        if p.mode == 2 {
                            // Keep the exact installed variant, even after catalog regrouping.
                            p.script = key;
                        }
                    }
                    s.paused = false;
                    drop(s);
                    self.search_effects("");
                    self.reset_lighting_editor();
                } else {
                    drop(s);
                    if switched {
                        self.reset_lighting_editor();
                    }
                    self.step_effect(command == Previous);
                }
            }
            Brighter | Dimmer => {
                p.level = (p.level + if command == Brighter { 10 } else { -10 }).clamp(0, 100);
                if p.level > 0 {
                    p.motion.restore_level = 0;
                }
            }
            Slower | Faster => {
                p.speed = (p.speed + if command == Slower { -10 } else { 10 }).clamp(10, 300)
            }
            ColorForward | ColorBack if p.mode == 1 => {
                let index = COLORS.iter().position(|&c| c == p.fixed).unwrap_or(0);
                let step = if command == ColorForward {
                    1
                } else {
                    COLORS.len() - 1
                };
                p.fixed = COLORS[(index + step) % COLORS.len()];
            }
            ColorForward | ColorBack => {
                p.motion.hue = (p.motion.hue % 8 + if command == ColorForward { 1 } else { 7 }) % 8
            }
            Left | Right => p.motion.left = command == Left,
            Reverse => p.motion.left = !p.motion.left,
            Off => {
                if p.level > 0 {
                    p.motion.restore_level = p.level as u8;
                    p.level = 0;
                }
            }
            ResetLight => {
                let defaults = Profile::default();
                p.level = defaults.level;
                p.speed = defaults.speed;
                p.motion = defaults.motion;
                p.fixed = defaults.fixed;
            }
            SavedProfile(name) => {
                drop(s);
                self.automate(automation::Action::Use(name));
                self.shared.lock().unwrap().paused = false;
                return true;
            }
            Disabled => return false,
        }
        self.automation.manual = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires an attached SMK X51 with the vendor Fn collection"]
    fn x51_read_only_collection() {
        let device = open().pop().expect("missing X51 HID FF51:01");
        let mut buf = [0; 64];
        let n = device.read_timeout(&mut buf, 150).unwrap();
        assert!(n == 0 || (n >= 3 && buf[0] == 14));
    }

    #[test]
    fn x51_rainbow_motion() {
        let fx = |name| EFFECTS.iter().find(|e| e.id == name).unwrap();
        let h = fx("rainbow");
        let v = fx("rainbow-vertical");
        let r = fx("rainbow-radial");
        assert_eq!(h.at(0., 0, 0.25, 0.), h.at(0., 0, 0.25, 0.5));
        assert_eq!(v.at(0., 0, 0., 0.25), v.at(0., 0, 0.5, 0.25));
        assert_eq!(r.at(0., 0, 0.25, 0.5), r.at(0., 0, 0.75, 0.5));
        let mut motion = Motion::default();
        let red = h.at(0., 0, 0., 0.);
        assert_eq!(red, h.at(motion.advance(1.), 0, 0.125, 0.));
        motion.left = true;
        assert_eq!(red, h.at(motion.advance(1.), 0, -0.125, 0.));
        motion.hue = 1;
        let mut frame = [red, [64; 3]];
        motion.recolor(&mut frame);
        assert_ne!(frame[0], red);
        assert_eq!(frame[1], [64; 3]);
    }

    #[test]
    fn x51_wire_reports() {
        let mut seq = None;
        for bad in [&[14, 1][..], &[13, 1, 7], &[14, 0, 7], &[14, 16, 7]] {
            assert_eq!(decode(bad, &mut seq), None);
        }
        assert_eq!(decode(&[14, 1, 255, 0], &mut seq), Some(1));
        assert_eq!(decode(&[14, 1, 255], &mut seq), None);
        for id in 1..=15 {
            assert_eq!(decode(&[14, id, id - 1], &mut seq), Some(id));
        }
    }

    #[test]
    fn x51_reset_only_restores_light_controls() {
        let mut app = App::with_state(initial(Profile::default()));
        for id in [11, 2, 4, 6, 8, 14, 15] {
            assert!(app.x51_command(id));
        }
        let s = app.shared.lock().unwrap();
        let p = &s.p;
        assert_eq!(EFFECTS[p.effect].id, "rainbow");
        assert_eq!(
            (p.level, p.speed, p.motion.hue, p.motion.restore_level),
            (55, 100, 0, 0)
        );
        assert!(!p.motion.left);
    }

    #[test]
    fn x51_limits_and_off_survive_reload() {
        let mut app = App::with_state(initial(Profile::default()));
        for _ in 0..32 {
            app.x51_command(2);
            app.x51_command(5);
            app.x51_command(7);
        }
        app.x51_command(14);
        let mut p = Profile::parse(&app.shared.lock().unwrap().p.encode());
        assert_eq!((p.level, p.speed, p.motion.hue), (0, 300, 0));
        p.set_manual(true);
        p.set_manual(false);
        let mut restored = App::with_state(initial(p));
        restored.x51_command(1);
        assert_eq!(restored.shared.lock().unwrap().p.level, 100);
        for _ in 0..32 {
            restored.x51_command(3);
            restored.x51_command(4);
        }
        let state = restored.shared.lock().unwrap();
        assert_eq!((state.p.level, state.p.speed), (0, 10));
    }

    #[test]
    fn x51_effects_and_controls() {
        let mut app = App::with_state(initial(Profile::default()));
        let shared = app.shared.clone();
        let profile = || shared.lock().unwrap().p.clone();
        for (command, name) in [
            (10, "rainbow-radial"),
            (11, "rainbow"),
            (12, "rainbow-vertical"),
        ] {
            app.x51_command(command);
            assert_eq!(profile().mode, 0);
            assert_eq!(EFFECTS[profile().effect].id, name);
        }
        app.x51_command(2);
        app.x51_command(4);
        assert_eq!((profile().level, profile().speed), (65, 90));
        app.x51_command(3);
        app.x51_command(5);
        assert_eq!((profile().level, profile().speed), (55, 100));
        app.x51_command(6);
        app.x51_command(8);
        let saved = Profile::parse(&profile().encode());
        assert_eq!(saved.motion.hue, 1);
        assert!(saved.motion.left);
        app.x51_command(7);
        app.x51_command(9);
        assert_eq!(profile().motion.hue, 0);
        assert!(!profile().motion.left);
        app.x51_command(13);
        assert_eq!(profile().mode, 1);
        app.x51_command(6);
        assert_eq!(profile().fixed, COLORS[1]);
        app.x51_command(7);
        assert_eq!(profile().fixed, COLORS[0]);
        app.x51_command(14);
        app.x51_command(14);
        assert_eq!(profile().level, 0);
        app.x51_command(11);
        assert_eq!(profile().level, 55);
        app.x51_command(1);
        assert_eq!(profile().effect, 1);
    }
}
