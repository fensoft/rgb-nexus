//! Both native event loops and all registrations run on the Slint thread.
use super::{native_shortcut, tr};
use std::cell::RefCell;

thread_local! {
    static KEYS: RefCell<Shortcuts> = RefCell::new(Shortcuts::default());
}

pub fn set_shortcut(slot: usize, modifiers: u8, key: u8) -> Result<(), String> {
    KEYS.with_borrow_mut(|keys| keys.set(slot, modifiers, key, native_shortcut))
}

pub(super) fn action(id: i32) -> i32 {
    KEYS.with_borrow(|keys| keys.action(id))
}

pub(super) fn cleanup() {
    for slot in 0..8 {
        let _ = set_shortcut(slot, 0, 0);
    }
}

#[derive(Default)]
struct Shortcuts([Option<(i32, u8, u8)>; 8]);

impl Shortcuts {
    fn set(
        &mut self,
        slot: usize,
        modifiers: u8,
        key: u8,
        mut native: impl FnMut(i32, u8, u8) -> bool,
    ) -> Result<(), String> {
        if slot >= self.0.len()
            || (key != 0
                && (modifiers > 15
                    || modifiers & (1 | 2 | 8) == 0
                    || !matches!(key, b'A'..=b'Z' | b'0'..=b'9' | 112..=123)))
        {
            return Err(tr("Raccourci invalide").into());
        }
        let old = self.0[slot];
        let conflict = || tr("Raccourci déjà utilisé ou indisponible").to_owned();
        let mut next = None;
        if key != 0 {
            if old.is_some_and(|(_, m, k)| (m, k) == (modifiers, key)) {
                return Ok(());
            }
            if self
                .0
                .iter()
                .flatten()
                .any(|&(_, m, k)| (m, k) == (modifiers, key))
            {
                return Err(conflict());
            }
            // Two IDs per slot: reserve the new chord *before* retiring the
            // old one, so another process cannot claim our fallback on failure.
            let first = 1 + slot as i32;
            let id = if old.is_some_and(|(id, _, _)| id == first) {
                first + 8
            } else {
                first
            };
            if !native(id, modifiers, key) {
                return Err(conflict());
            }
            next = Some((id, modifiers, key));
        }
        if let Some((id, _, _)) = old {
            if !native(id, 0, 0) {
                if let Some((new_id, _, _)) = next {
                    native(new_id, 0, 0);
                }
                return Err(tr("Impossible de modifier le raccourci").into());
            }
        }
        self.0[slot] = next;
        Ok(())
    }

    fn action(&self, id: i32) -> i32 {
        self.0
            .iter()
            .position(|binding| binding.is_some_and(|(registered, _, _)| registered == id))
            .map_or(0, |slot| 100 + slot as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_replacement_keeps_the_old_shortcut_live() {
        let mut keys = Shortcuts::default();
        let mut id = 0;
        keys.set(7, 1, b'K', |new, _, _| {
            id = new;
            true
        })
        .unwrap();
        assert!(keys
            .set(7, 2, b'A', |_, _, key| {
                assert_ne!(key, 0, "old key must not be released first");
                false
            })
            .is_err());
        assert_eq!(keys.action(id), 107);
        assert!(keys.set(1, 1, b'K', |_, _, _| panic!("duplicate")).is_err());
        keys.set(7, 1, b'K', |_, _, _| panic!("unchanged")).unwrap();
    }

    #[test]
    fn obsolete_events_are_ignored_after_rebinding_or_releasing() {
        let mut keys = Shortcuts::default();
        let mut ids = Vec::new();
        let mut released = Vec::new();
        for key in [112, 123] {
            keys.set(0, 15, key, |id, mods, k| {
                if k != 0 {
                    assert_eq!((mods, k), (15, key));
                    ids.push(id);
                } else {
                    released.push(id);
                }
                true
            })
            .unwrap();
        }
        assert_eq!(ids.len(), 2);
        assert_eq!(released, [ids[0]]);
        assert_eq!(keys.action(ids[0]), 0);
        assert_eq!(keys.action(ids[1]), 100);
        keys.set(0, 0, 0, |id, _, key| {
            assert_eq!(key, 0);
            released.push(id);
            true
        })
        .unwrap();
        assert_eq!(released, ids);
        assert_eq!(keys.action(ids[1]), 0);
    }

    #[test]
    fn release_failure_rolls_back_the_candidate_chord() {
        let mut keys = Shortcuts::default();
        let mut original = 0;
        keys.set(2, 8, b'1', |id, _, _| {
            original = id;
            true
        })
        .unwrap();
        let mut candidate = 0;
        let mut retired = Vec::new();
        assert!(keys
            .set(2, 8, b'0', |id, _, key| {
                if key != 0 {
                    candidate = id;
                } else if id == original {
                    return false;
                } else {
                    retired.push(id);
                }
                true
            })
            .is_err());
        assert_eq!(retired, [candidate]);
        assert_eq!(keys.action(original), 102);
        assert_eq!(keys.action(candidate), 0);
    }

    #[test]
    fn invalid_bindings_never_reach_the_os() {
        for (slot, mods, key) in [
            (8, 2, b'K'),
            (1, 17, b'A'),
            (0, 1, 124),
            (2, 1, b'a'),
            (1, 0, b'K'),
            (0, 4, b'K'),
        ] {
            assert!(Shortcuts::default()
                .set(slot, mods, key, |_, _, _| panic!())
                .is_err());
        }
    }
}
