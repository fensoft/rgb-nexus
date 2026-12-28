//! The renderer sees only the active lighting. The other mode is a single,
//! shared snapshot, not another Profile with its own device/layout settings.
use super::*;
use compositor::{Blend, Layer, Mix, Source};
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Lighting {
    pub(super) effect: String,
    pub(super) mode: usize,
    pub level: i32,
    speed: i32,
    #[serde(default)]
    motion: Motion,
    pub(super) fixed: u32,
    pub(super) solo: bool,
    pub(super) mix: Arc<Mix>,
    pub(super) script: String,
    pub(super) params: Value,
}

impl Lighting {
    pub(super) fn capture(p: &Profile) -> Self {
        Self {
            effect: EFFECTS[p.effect].id.into(),
            mode: p.mode,
            level: p.level,
            speed: p.speed,
            motion: p.motion,
            fixed: p.fixed,
            solo: p.solo,
            mix: p.mix.clone(),
            script: p.script.clone(),
            params: p.params.clone(),
        }
    }

    pub(super) fn apply(&self, p: &mut Profile) {
        p.effect = EFFECTS
            .iter()
            .position(|e| e.id == self.effect)
            .unwrap_or_default();
        p.mode = self.mode;
        p.level = self.level;
        p.speed = self.speed;
        p.motion = self.motion;
        p.fixed = self.fixed;
        p.solo = self.solo;
        p.mix = self.mix.clone();
        p.script.clone_from(&self.script);
        p.params.clone_from(&self.params);
    }

    pub(super) fn valid(&self) -> bool {
        EFFECTS.iter().any(|e| e.id == self.effect)
            && self.mode <= 2
            && (0..=100).contains(&self.level)
            && (10..=300).contains(&self.speed)
            && self.fixed <= 0xffffff
            && self.mix.valid()
            && self.params.is_object()
            && (self.mode != 2 || compositor::script_id(&self.script))
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Modes {
    pub(super) manual: bool,
    pub(super) other: Option<Arc<Lighting>>,
}

fn auto_mix(mix: &Mix) -> bool {
    let Some((base, overlays)) = mix.layers.split_first() else {
        return false;
    };
    *base == Layer::default()
        && match overlays {
            [] => true,
            [layer] => {
                matches!(layer.source, Source::Reactive(_))
                    && layer.blend == Blend::Add
                    && layer.zone.is_none()
            }
            _ => false,
        }
}

impl Modes {
    pub(super) fn valid(&self, active: &Mix) -> bool {
        (self.manual || auto_mix(active))
            && self
                .other
                .as_ref()
                .is_none_or(|other| other.valid() && (!self.manual || auto_mix(&other.mix)))
    }
}

impl Profile {
    // A direct launch must never leave the manual editor showing a stack
    // which is silently bypassed. Use the independent Auto setup instead.
    pub(super) fn launch_effect(&mut self) {
        if self.is_manual() && !self.base_visible() {
            self.set_manual(false);
        }
        self.solo = false;
    }

    pub(super) fn is_manual(&self) -> bool {
        self.composition.manual
    }

    pub(super) fn set_manual(&mut self, manual: bool) {
        if self.is_manual() == manual {
            return;
        }
        let current = Arc::new(Lighting::capture(self));
        if let Some(other) = self.composition.other.replace(current) {
            other.apply(self);
        } else if !manual {
            self.seed_auto(self.solo);
            self.solo = false;
        }
        self.composition.manual = manual;
    }

    // First Auto visit from an old custom stack. Keep the topmost visible
    // reaction if possible, otherwise its disabled preset.
    fn seed_auto(&mut self, muted: bool) {
        let mut reactions = self
            .mix
            .layers
            .iter()
            .rev()
            .filter(|layer| matches!(layer.source, Source::Reactive(_)));
        let reaction = reactions
            .clone()
            .find(|l| l.visible && l.opacity > 0)
            .or_else(|| reactions.next())
            .cloned();
        let mix = Arc::make_mut(&mut self.mix);
        mix.layers = vec![Layer::default()];
        if let Some(mut layer) = reaction {
            layer.visible &= !muted;
            layer.zone = None;
            layer.blend = Blend::Add;
            mix.layers.push(layer);
        }
    }

    pub(super) fn restore_composition(&mut self, saved: Option<Modes>) {
        if let Some(modes) = saved {
            self.composition = modes;
        } else if self.solo {
            // Legacy Solo bypassed the entire stack. Keep playback identical,
            // but make that stack editable (not bypassed) on the first switch.
            self.solo = false;
            self.composition = Modes {
                manual: false,
                other: Some(Arc::new(Lighting::capture(self))),
            };
            self.seed_auto(true);
        } else {
            self.composition = Modes {
                manual: !auto_mix(&self.mix),
                other: None,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use compositor::{Blend, Layer, Mix, Reaction, Source};

    #[test]
    fn play_effect_launch_never_bypasses_the_manual_editor() {
        let mut p = legacy(
            vec![Layer {
                source: Source::Solid([1, 2, 3]),
                ..Default::default()
            }],
            false,
        );
        assert!(p.is_manual());
        p.launch_effect();
        assert!(!p.is_manual() && !p.solo);
        p.set_manual(true);
        assert!(!p.solo);
        assert_eq!(p.playback_mix().layers[0].source, Source::Solid([1, 2, 3]));
    }

    fn reaction() -> Layer {
        Layer {
            source: Source::Reactive(Reaction::Echo),
            blend: Blend::Add,
            opacity: 77,
            speed: 115,
            palette: Some(Default::default()),
            ..Default::default()
        }
    }

    fn legacy(layers: Vec<Layer>, solo: bool) -> Profile {
        let mix = Mix {
            layers,
            ..Default::default()
        };
        Profile::parse(&json!({"version":2, "mix":mix, "solo":solo, "effect":"aurora"}).to_string())
    }

    #[test]
    fn first_manual_is_a_copy_then_each_mode_retains_its_own_lighting() {
        let mut p = Profile::default();
        assert!(!p.is_manual());
        p.mode = 2;
        p.script = "AudioSpectrum.html".into();
        p.params = json!({"AudioSpectrum.html":{"gain":8}});
        Arc::make_mut(&mut p.mix).layers.push(reaction());
        let auto = p.clone();
        p.set_manual(true);
        assert_eq!(p.mix, auto.mix);
        assert_eq!(p.params, auto.params);
        p.mode = 1;
        p.fixed = 0xffaa11;
        p.speed = 133;
        p.effect = 7;
        p.level = 21;
        p.params["AudioSpectrum.html"]["gain"] = json!(5);
        p.outputs = json!({"lamp":true});
        Arc::make_mut(&mut p.mix).layers.truncate(1);
        p.set_manual(true);
        let mut p = Profile::parse(&p.encode());
        assert!(p.is_manual());
        p.set_manual(false);
        assert_eq!(p.mix, auto.mix);
        assert_eq!(p.params, auto.params);
        assert_eq!(p.script, "AudioSpectrum.html");
        assert_eq!((p.mode, p.speed, p.level), (2, 100, 55));
        assert_eq!(p.outputs, json!({"lamp":true}));
        let mut p = Profile::parse(&p.encode());
        p.set_manual(true);
        assert_eq!(
            (p.mode, p.fixed, p.effect, p.speed, p.level),
            (1, 0xffaa11, 7, 133, 21)
        );
        assert_eq!(p.params["AudioSpectrum.html"]["gain"], 5);
        assert_eq!(p.mix.layers, [Layer::default()]);
    }

    #[test]
    fn legacy_auto_only_accepts_an_unmodified_base_and_optional_additive_reaction() {
        assert!(!legacy(vec![Layer::default(), reaction()], false).is_manual());
        let mut masked = reaction();
        masked.zone = Some("Desk".into());
        let layers = vec![Layer::default(), masked];
        let mut p = legacy(layers.clone(), false);
        assert!(p.is_manual());
        p.set_manual(false);
        assert_eq!(p.mix.layers, [Layer::default(), reaction()]);
        assert_eq!(EFFECTS[p.effect].id, "aurora");
        p.set_manual(true);
        assert_eq!(p.mix.layers, layers);
        assert!(legacy(
            vec![Layer {
                opacity: 40,
                ..Default::default()
            }],
            false
        )
        .is_manual());
    }

    #[test]
    fn legacy_solo_keeps_base_playing_and_recovers_original_stack_in_manual() {
        let mut masked = reaction();
        masked.zone = Some("Desk".into());
        masked.blend = Blend::Multiply;
        let p = legacy(vec![masked.clone()], true);
        assert!(!p.is_manual());
        assert!(!p.solo);
        assert_eq!(
            p.playback_mix().layers,
            [
                Layer::default(),
                Layer {
                    visible: false,
                    ..reaction()
                }
            ]
        );
        let mut p = Profile::parse(&p.encode());
        p.set_manual(true);
        assert!(!p.solo);
        assert_eq!(p.playback_mix().layers, [masked]);
    }
}
