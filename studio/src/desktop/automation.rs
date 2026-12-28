//! Rules are evaluated from the current local clock, never from elapsed
//! timers. A clock change or a missed wake-up needs no event replay.
use super::composition_modes::{Lighting, Modes};
use super::ui::lang::tr;
use super::*;
use power::Policy;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
mod runtime;
pub use runtime::Automation;

pub fn path() -> PathBuf {
    Profile::path().with_file_name("automation.json")
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Look {
    // Keep the original flat format readable for existing named profiles.
    #[serde(flatten)]
    pub active: Lighting,
    #[serde(skip_serializing_if = "Option::is_none")]
    composition: Option<Modes>,
}

impl Lighting {
    fn for_named_profile(&mut self) {
        // Never save settings of unrelated plug-ins, even in the inactive mode.
        let all = std::mem::replace(&mut self.params, json!({}));
        if self.mode == 2 {
            self.params[&self.script] = compositor::script_params(&all[&self.script]);
        } else {
            self.script.clear();
        }
    }

    fn valid_named_script(&self) -> bool {
        if self.mode == 2 {
            compositor::valid_params(&self.params[&self.script])
        } else {
            self.script.is_empty()
        }
    }
}

impl Look {
    pub(super) fn capture(p: &Profile) -> Self {
        Self {
            active: Lighting::capture(p),
            composition: Some(p.composition.clone()),
        }
    }

    fn named(p: &Profile) -> Self {
        let mut look = Self::capture(p);
        look.active.for_named_profile();
        if let Some(other) = look.composition.as_mut().and_then(|c| c.other.as_mut()) {
            Arc::make_mut(other).for_named_profile();
        }
        look
    }

    fn apply(&self, p: &mut Profile) {
        self.active.apply(p);
        p.restore_composition(self.composition.clone());
    }

    fn apply_named(&self, p: &mut Profile, baseline: &Look) {
        self.apply(p);
        // A named profile supplies only its selected plug-in's settings. Keep
        // all unrelated settings from the matching mode of the live default.
        let merge = |manual, mode, script: &str, params: &mut Value| {
            let base = baseline
                .composition
                .as_ref()
                .filter(|modes| modes.manual != manual)
                .and_then(|modes| modes.other.as_deref())
                .unwrap_or(&baseline.active);
            let named = std::mem::replace(params, base.params.clone());
            if mode == 2 {
                params[script] = named[script].clone();
            }
        };
        let manual = p.is_manual();
        merge(manual, p.mode, &p.script, &mut p.params);
        if let Some(other) = &mut p.composition.other {
            let other = Arc::make_mut(other);
            merge(!manual, other.mode, &other.script, &mut other.params);
        }
    }

    fn valid(&self) -> bool {
        self.active.valid()
            && self.active.valid_named_script()
            && self.composition.as_ref().is_none_or(|modes| {
                modes.valid(&self.active.mix)
                    && modes
                        .other
                        .as_ref()
                        .is_none_or(|other| other.valid_named_script())
            })
    }
    pub fn title(&self) -> String {
        let active = &self.active;
        if !active.solo && active.mix.layers != [compositor::Layer::default()] {
            format!("{} · {}", tr("Calques"), active.mix.layers.len())
        } else {
            match active.mode {
                1 => format!("#{:06X}", active.fixed),
                2 => "Lightscripts".into(),
                _ => active.effect.clone(),
            }
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Hotkey {
    pub modifiers: u8,
    pub key: u8,
}

pub(crate) const SHORTCUT_COUNT: usize = 21;

fn read_rgb_shortcuts<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<[Hotkey; SHORTCUT_COUNT - 8], D::Error> {
    let mut keys = Vec::<Hotkey>::deserialize(d)?;
    // Older versions lack Previous and/or Reverse. Keep every existing slot.
    if matches!(keys.len(), 11 | 12) {
        keys.resize(SHORTCUT_COUNT - 8, Hotkey::default());
    }
    keys.try_into()
        .map_err(|_| serde::de::Error::custom("invalid RGB shortcut count"))
}

pub(crate) fn shortcut_key(key: u8) -> bool {
    matches!(key, b'A'..=b'Z' | b'0'..=b'9' | 112..=123 | 33 | 34 | 37..=40 | 187 | 189)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FnAction {
    Next,
    Previous,
    Reverse,
    Preset(String),
    SavedProfile(String),
    Brighter,
    Dimmer,
    Slower,
    Faster,
    ColorForward,
    ColorBack,
    Left,
    Right,
    Radial,
    Horizontal,
    Vertical,
    Solid,
    Off,
    ResetLight,
    Disabled,
}

// Wire order (0x01..0x0e). The first three actions already have global slots.
pub const RGB: [(FnAction, &str, usize); 14] = {
    use FnAction::*;
    [
        (Next, "F9", 2),
        (Brighter, "PgUp", 7),
        (Dimmer, "PgDn", 6),
        (Slower, "−", 8),
        (Faster, "=", 9),
        (ColorForward, "↑", 10),
        (ColorBack, "↓", 11),
        (Left, "←", 12),
        (Right, "→", 13),
        (Radial, "1", 14),
        (Horizontal, "2", 15),
        (Vertical, "3", 16),
        (Solid, "4", 17),
        (Off, "5", 18),
    ]
};

pub const EXTRA_RGB: [(FnAction, &str, usize); 2] =
    [(FnAction::Previous, "", 19), (FnAction::Reverse, "", 20)];

pub fn rgb_shortcuts() -> impl Iterator<Item = (FnAction, &'static str, usize)> {
    RGB.into_iter().chain(EXTRA_RGB)
}

// Fn+Delete is a firmware-only input. It has no global hotkey slot.
pub fn x51_default(id: u8) -> Option<FnAction> {
    if id == 15 {
        Some(FnAction::ResetLight)
    } else {
        RGB.get(id.checked_sub(1)? as usize)
            .map(|row| row.0.clone())
    }
}

impl FnAction {
    pub fn label(&self) -> &'static str {
        use FnAction::*;
        tr(match self {
            Next => "Effet suivant",
            Previous => "Effet précédent",
            Reverse => "Inverser le sens",
            Preset(_) => "Préréglages",
            SavedProfile(_) => "Profils",
            Brighter => "Luminosité +",
            Dimmer => "Luminosité −",
            Slower => "Vitesse −",
            Faster => "Vitesse +",
            ColorForward => "Couleur +",
            ColorBack => "Couleur −",
            Left => "Vers la gauche",
            Right => "Vers la droite",
            Radial => "Radial",
            Horizontal => "Horizontal",
            Vertical => "Vertical",
            Solid => "Couleur fixe",
            Off => "Éteindre",
            ResetLight => "Réinitialiser la lumière",
            Disabled => "Désactivé",
        })
    }
}

pub fn shortcut_label(slot: usize) -> &'static str {
    tr([
        "Ouvrir RGB Nexus",
        "Pause / Reprendre",
        "Effet suivant",
        "Profil suivant",
        "Profil précédent",
        "Retour en automatique",
        "Baisser la luminosité",
        "Augmenter la luminosité",
    ][slot])
}

pub enum Action {
    Save(String),
    Delete(String),
    Use(String),
    Auto,
    Bind(String, String),
    Unbind(String),
    Schedule {
        day: Option<String>,
        night: Option<String>,
        day_start: u16,
        night_start: u16,
    },
    Idle(Policy),
    Login(bool),
    Hidden(bool),
    CloseToTray(bool),
    MinimizeToTray(bool),
    Shortcut(usize, Hotkey),
    X51(u8, FnAction),
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    version: u8,
    pub profiles: BTreeMap<String, Look>,
    pub apps: BTreeMap<String, String>,
    pub day: Option<String>,
    pub night: Option<String>,
    pub day_start: u16,
    pub night_start: u16,
    pub idle: Policy,
    pub hidden: bool,
    pub close_to_tray: bool,
    pub minimize_to_tray: bool,
    pub shortcuts: [Hotkey; 8],
    #[serde(deserialize_with = "read_rgb_shortcuts")]
    pub rgb_shortcuts: [Hotkey; SHORTCUT_COUNT - 8],
    pub x51: BTreeMap<u8, FnAction>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            profiles: Default::default(),
            apps: Default::default(),
            day: None,
            night: None,
            day_start: 480,
            night_start: 1320,
            idle: Policy::default(),
            hidden: false,
            close_to_tray: true,
            minimize_to_tray: false,
            shortcuts: Default::default(),
            rgb_shortcuts: Default::default(),
            x51: Default::default(),
        }
    }
}

fn text_ok(id: &str, limit: usize) -> bool {
    !id.is_empty()
        && id.trim() == id
        && id.chars().count() <= limit
        && !id.chars().any(char::is_control)
}

impl Config {
    pub fn shortcut(&self, slot: usize) -> Hotkey {
        self.shortcuts
            .iter()
            .chain(&self.rgb_shortcuts)
            .nth(slot)
            .copied()
            .unwrap_or_default()
    }

    pub fn fn_action(&self, id: u8) -> FnAction {
        self.x51
            .get(&id)
            .cloned()
            .or_else(|| x51_default(id))
            .unwrap_or(FnAction::Disabled)
    }

    fn known(&self, name: &str) -> bool {
        name.is_empty() || self.profiles.contains_key(name)
    }

    fn validate(&self) -> Result<(), String> {
        if self.version != 1
            || self.x51.iter().any(|(id, action)| match action {
                FnAction::Preset(key) => {
                    !(10..=14).contains(id)
                        || !(EFFECTS.iter().any(|fx| fx.id == key) || compositor::script_id(key))
                }
                FnAction::SavedProfile(name) => {
                    !(10..=14).contains(id) || !self.profiles.contains_key(name)
                }
                _ => x51_default(*id).is_none(),
            })
            || !self.idle.valid()
            || self.day_start >= 1440
            || self.night_start >= 1440
            || self.day_start == self.night_start
            || self.profiles.len() > 32
            || self.apps.len() > 64
            || self
                .profiles
                .iter()
                .any(|(name, look)| !text_ok(name, 40) || !look.valid())
            || self.apps.keys().any(|app| {
                !text_ok(app, 255) || app.contains(['/', '\\', ':']) || *app != app.to_lowercase()
            })
            || self
                .apps
                .values()
                .chain(&self.day)
                .chain(&self.night)
                .any(|s| !self.known(s))
        {
            return Err(tr("Réglages invalides").into());
        }
        for (i, key) in self.shortcuts.iter().chain(&self.rgb_shortcuts).enumerate() {
            if *key == Hotkey::default() {
                continue;
            }
            if key.modifiers > 15 || key.modifiers & 11 == 0 || !shortcut_key(key.key) {
                return Err(tr("Raccourci invalide").into());
            }
            if (0..i).any(|j| self.shortcut(j) == *key) {
                return Err(tr("Raccourci déjà utilisé ou indisponible").into());
            }
        }
        Ok(())
    }

    // An empty target explicitly selects Default, even over an active schedule.
    fn resolve<'a>(
        &'a self,
        minute: u16,
        app: &str,
        manual: Option<&'a str>,
    ) -> (Option<&'a str>, &'static str) {
        let day = if self.day_start < self.night_start {
            (self.day_start..self.night_start).contains(&minute)
        } else {
            minute >= self.day_start || minute < self.night_start
        };
        let (target, reason) = if let Some(name) = manual {
            (name, "Manuel")
        } else if let Some(name) = self.apps.get(app) {
            (name.as_str(), "Applications")
        } else if let Some(name) = if day { &self.day } else { &self.night } {
            (name.as_str(), if day { "Jour" } else { "Nuit" })
        } else {
            ("", "Automatique")
        };
        ((!target.is_empty()).then_some(target), reason)
    }
}
#[cfg(test)]
mod tests;
