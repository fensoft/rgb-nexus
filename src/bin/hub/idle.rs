//! The Bridge enforces idle even when a game is the sole source.
use super::*;
use rgb_hub::power::Policy;
use std::{path::Path, time::SystemTime};

#[derive(Default)]
pub(super) struct Idle {
    policy: Policy,
    generation: u64,
    pub(super) seconds: u64,
}

impl State {
    pub(super) fn idle_percent(&self) -> u8 {
        // A network worker may wake before discovery has sampled this session.
        if self.suspended || (self.idle.generation != self.resumes && self.idle.policy.enabled()) {
            0
        } else {
            self.idle.policy.level(self.idle.seconds)
        }
    }

    fn update_idle(&mut self, policy: Policy, seconds: u64) {
        let before = self.idle_percent();
        self.idle = Idle {
            policy,
            generation: self.resumes,
            seconds,
        };
        if self.idle_percent() != before {
            if self.winner().is_some() {
                self.received = Some(Instant::now());
                self.revision += 1;
            }
            self.output_changed();
        }
    }

    pub(super) fn attenuate(&self, pixels: &mut [[u8; 3]]) {
        match self.idle_percent() {
            100 => (),
            0 => pixels.fill([0; 3]),
            percent => {
                for v in pixels.as_flattened_mut() {
                    *v = ((u16::from(*v) * u16::from(percent) + 50) / 100) as u8;
                }
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Settings {
    stamp: Option<(SystemTime, u64)>,
    policy: Policy,
}

impl Settings {
    fn refresh(&mut self, path: &Path) -> Policy {
        // Ignore all other Studio data without constructing its profile tree.
        #[derive(serde::Deserialize)]
        struct Preferences {
            idle: Policy,
        }
        const LIMIT: u64 = 16 * 1024 * 1024;
        let stamp = std::fs::metadata(path)
            .ok()
            .filter(|m| m.is_file() && m.len() <= LIMIT)
            .and_then(|m| Some((m.modified().ok()?, m.len())));
        if stamp != self.stamp {
            self.stamp = stamp;
            self.policy = Policy::default();
            if let Some((_, len)) = stamp {
                let mut bytes = Vec::with_capacity(len as usize);
                let read = std::fs::File::open(path)
                    .and_then(|file| file.take(LIMIT + 1).read_to_end(&mut bytes));
                if read.is_err() || bytes.len() as u64 != len {
                    // Retry transient access failures and concurrent replacements.
                    self.stamp = None;
                } else if let Ok(prefs) = serde_json::from_slice::<Preferences>(&bytes) {
                    if prefs.idle.valid() {
                        self.policy = prefs.idle;
                    }
                }
            }
        }
        self.policy
    }

    pub(super) fn poll(&mut self) {
        let generation = {
            let hub = state();
            if hub.suspended {
                return;
            }
            hub.resumes
        };
        // File I/O and OS calls must never hold the output/power callback lock.
        let path = rgb_hub::keyboards::settings_path().with_file_name("automation.json");
        let policy = self.refresh(&path);
        let seconds = if policy.enabled() {
            idle_seconds().unwrap_or_default()
        } else {
            0
        };
        let mut hub = state();
        if !hub.suspended && generation == hub.resumes {
            hub.update_idle(policy, seconds);
        }
    }
}

#[cfg(windows)]
fn idle_seconds() -> Option<u64> {
    use win::Win32::{
        System::SystemInformation::GetTickCount,
        UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
    };
    let mut last = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // Both timestamps use the same wrapping millisecond clock.
    unsafe {
        (GetLastInputInfo(&mut last) != 0)
            .then(|| u64::from(GetTickCount().wrapping_sub(last.dwTime)) / 1000)
    }
}

#[cfg(target_os = "macos")]
fn idle_seconds() -> Option<u64> {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state: i32, event: u32) -> f64;
    }
    // Combined session state, kCGAnyInputEventType. No event tap or key data.
    let elapsed = unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) };
    (0.0..u64::MAX as f64)
        .contains(&elapsed)
        .then_some(elapsed as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> Policy {
        Policy {
            dim_minutes: 1,
            off_minutes: 2,
            dim_percent: 25,
        }
    }

    #[test]
    fn live_reload_uses_only_top_level_idle_and_fails_open() {
        let dir = std::env::temp_dir().join(format!("rgb-power-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("automation.json");
        let mut prefs = Settings::default();
        let mut read = || prefs.refresh(&path);
        assert_eq!(read(), Policy::default());
        std::fs::write(&path, json!({"profiles":[{"idle":policy()}]}).to_string()).unwrap();
        assert_eq!(read(), Policy::default());
        std::fs::write(
            &path,
            json!({"idle":policy(),"profiles":"ignored"}).to_string(),
        )
        .unwrap();
        assert_eq!(read(), policy());
        assert_eq!(read(), policy());
        std::fs::write(
            &path,
            r#"{"idle":{"dim_minutes":2,"off_minutes":1,"dim_percent":1}}"#,
        )
        .unwrap();
        assert_eq!(read(), Policy::default());
        std::fs::write(&path, "{").unwrap();
        assert_eq!(read(), Policy::default());
        std::fs::remove_file(&path).unwrap();
        assert_eq!(read(), Policy::default());
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn idle_darkens_the_winner_without_mutating_sources() {
        let mut hub = State::default();
        let key = ("wled", 0);
        hub.diagnostics.open(key);
        hub.set("desktop", Some([[20; 3]; 132]));
        hub.set("sdk", Some([[200; 3]; 132]));
        let sample = |hub: &mut State, seconds| {
            hub.update_idle(policy(), seconds);
            hub.read_frame(key).unwrap().0[0]
        };
        assert_eq!(sample(&mut hub, 59), [200; 3]);
        assert_eq!(sample(&mut hub, 60), [50; 3]);
        assert_eq!(hub.status()["idlePercent"], 25);
        assert_eq!(hub.status()["idleSeconds"], 60);
        hub.set("desktop", Some([[80; 3]; 132]));
        assert_eq!(sample(&mut hub, 120), [0; 3]);
        hub.set("sdk", Some([[144; 3]; 132]));
        assert_eq!(sample(&mut hub, 121), [0; 3]);
        assert_eq!(hub.status()["active"], "sdk");
        hub.suspended = true;
        assert!(hub.read_frame(key).is_none());
        hub.suspended = false;
        assert_eq!(sample(&mut hub, 0), [144; 3]);
        hub.set("sdk", None);
        assert_eq!(sample(&mut hub, 60), [20; 3]);
        assert_eq!(sample(&mut hub, 0), [80; 3]);
        hub.set("desktop", None);
        assert_eq!(sample(&mut hub, 120), [0; 3]);
        hub.update_idle(Policy::default(), 0);
        assert!(hub.read_frame(key).is_none());
    }

    #[test]
    fn waking_never_replays_a_pre_sleep_full_brightness_sample() {
        let mut hub = State::default();
        let key = ("mqtt", 0);
        hub.set("sdk", Some([[240; 3]; 132]));
        hub.update_idle(policy(), 0);
        assert_eq!(hub.read_frame(key).unwrap().0[0], [240; 3]);
        hub.suspended = true;
        assert!(hub.read_frame(key).is_none());
        hub.suspended = false;
        hub.resumes += 1;
        assert_eq!(hub.read_frame(key).unwrap().0, BLACK);
        hub.update_idle(policy(), 70);
        assert_eq!(hub.read_frame(key).unwrap().0[0], [60; 3]);
        hub.update_idle(policy(), 0);
        assert_eq!(hub.read_frame(key).unwrap().0[0], [240; 3]);
    }

    #[test]
    fn native_and_calibration_cannot_bypass_idle_or_sleep() {
        let mut hub = State::default();
        hub.keyboards.push(Topology {
            device: 42,
            revision: 1,
            name: "test".into(),
            stable: None,
            model: None,
            leds: vec![(0, 1), (1, 3)],
            zones: 0,
        });
        hub.submit(Batch {
            legacy: [[120; 3]; 87],
            devices: vec![DeviceFrame {
                device: 42,
                revision: 1,
                colors: vec![[20; 3], [40; 3]],
                probe: Some(1),
            }],
        });
        let now = hub.probe.unwrap().2;
        for (seconds, a, b, flash) in [(60, 5, 10, 64), (120, 0, 0, 0), (0, 20, 40, 255)] {
            hub.update_idle(policy(), seconds);
            assert_eq!(
                hub.native_colors(42, now),
                (Some(vec![[a; 3], [b; 3]]), Some((1, [flash; 3])))
            );
        }
        hub.suspended = true;
        assert_eq!(hub.native_colors(42, now), (None, None));
    }
}
