use super::*;
use crate::platform;
use std::io::{self, ErrorKind};

const MAX_BYTES: usize = 16 * 1024 * 1024;

fn read(path: &std::path::Path) -> io::Result<Config> {
    let file = match fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Config::default()),
        Err(e) => return Err(e),
    };
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        return Err(ErrorKind::InvalidData.into());
    }
    let cfg: Config = serde_json::from_slice(&bytes)?;
    cfg.validate().map_err(|_| ErrorKind::InvalidData)?;
    Ok(cfg)
}

fn write(path: &std::path::Path, cfg: &Config) -> io::Result<()> {
    let bytes = serde_json::to_vec(cfg)?;
    if bytes.len() > MAX_BYTES {
        return Err(ErrorKind::InvalidData.into());
    }
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&tmp)?;
    let result = (|| {
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub struct Automation {
    pub config: Config,
    pub status: String,
    pub message: String,
    pub current: Option<String>,
    pub manual: bool,
    pub foreground: String,
    pub last_app: String,
    pub login: bool,
    pub managed: bool,
    pub shortcut_errors: [String; SHORTCUT_COUNT],
    pub idle_percent: u8,
    pub live: bool,
    pub minute: u16,
    pub last_poll: Option<Instant>,
    locked: bool,
    baseline: Option<Look>,
    applied: Option<Look>,
}

impl Default for Automation {
    fn default() -> Self {
        Self {
            config: Config::default(),
            status: String::new(),
            message: String::new(),
            current: None,
            manual: false,
            foreground: String::new(),
            last_app: String::new(),
            login: false,
            managed: false,
            shortcut_errors: Default::default(),
            idle_percent: 100,
            live: false,
            minute: 0,
            last_poll: None,
            locked: false,
            baseline: None,
            applied: None,
        }
    }
}

impl Automation {
    pub fn load() -> Self {
        let mut a = Self {
            live: true,
            ..Self::default()
        };
        match read(&path()) {
            Ok(c) => a.config = c,
            Err(_) => {
                a.locked = true;
                a.message = tr("Automatisation illisible · modifications bloquées").into();
                return a;
            }
        }
        for i in 0..SHORTCUT_COUNT {
            let key = a.config.shortcut(i);
            if key.key != 0 {
                if let Err(e) = platform::set_shortcut(i, key.modifiers, key.key) {
                    a.shortcut_errors[i] = e;
                }
            }
        }
        a
    }

    pub fn refresh_login(&mut self) {
        if !self.live || self.locked {
            return;
        }
        match platform::login_state() {
            Ok((login, managed)) => {
                self.login = login;
                self.managed = managed;
            }
            Err(e) => {
                self.managed = true;
                self.message = e;
            }
        }
    }

    pub fn restore_default(&mut self) {
        self.current = None;
        self.baseline = None;
        self.applied = None;
        self.manual = true;
    }

    pub fn observe_app(&mut self, app: Option<String>) {
        self.foreground = app.unwrap_or_default().to_lowercase();
        if !self.foreground.is_empty() {
            self.last_app.clone_from(&self.foreground);
        }
    }

    pub fn remember(&mut self, p: &Profile) {
        self.applied = Some(Look::capture(p));
    }

    // A settings save during an override must not turn it into tomorrow's
    // default. Only lighting is temporary; device and layout edits persist.
    pub fn for_disk(&mut self, mut p: Profile) -> Profile {
        let lit = Look::capture(&p);
        let rules = !self.config.apps.is_empty()
            || self.config.day.is_some()
            || self.config.night.is_some();
        if rules && self.applied.as_ref().is_some_and(|look| *look != lit) {
            self.manual = true;
        }
        self.applied = Some(lit);
        if let Some(base) = &self.baseline {
            base.apply(&mut p);
        }
        p
    }

    pub fn cycle(&self, delta: i32) -> Action {
        let names = &self.config.profiles;
        let index = self
            .current
            .as_ref()
            .and_then(|current| names.keys().position(|k| k == current))
            .map_or(0, |i| i + 1);
        let next = (index as i32 + delta).rem_euclid(names.len() as i32 + 1) as usize;
        Action::Use(
            next.checked_sub(1)
                .and_then(|i| names.keys().nth(i))
                .cloned()
                .unwrap_or_default(),
        )
    }

    pub fn change(&mut self, action: Action, p: &Profile) -> Result<Option<String>, String> {
        use Action::*;
        let invalid = || tr("Réglages invalides").to_owned();
        if self.locked {
            return Err(tr("Automatisation illisible · modifications bloquées").into());
        }
        match action {
            Use(name) if self.config.known(&name) => {
                self.manual = true;
                return Ok(Some(name));
            }
            Auto => {
                self.manual = false;
                return Ok(None);
            }
            Login(on) => {
                if self.managed {
                    return Err(tr("Démarrage géré par une autre installation").into());
                }
                if self.live {
                    platform::set_login(on, self.config.hidden)?;
                }
                self.login = on;
                return Ok(None);
            }
            _ => {}
        }
        let mut next = self.config.clone();
        let mut update = None;
        match action {
            Save(name) => {
                next.profiles.insert(name, Look::named(p));
            }
            Delete(name) => {
                if next.profiles.remove(&name).is_none() {
                    return Err(invalid());
                }
                next.apps.retain(|_, v| v != &name);
                next.x51
                    .retain(|_, action| !matches!(action, FnAction::SavedProfile(n) if n == &name));
                for slot in [&mut next.day, &mut next.night] {
                    if slot.as_ref() == Some(&name) {
                        *slot = None;
                    }
                }
            }
            Bind(id, name) => {
                next.apps.insert(id.to_lowercase(), name);
            }
            Unbind(id) => {
                next.apps.remove(&id);
            }
            Schedule {
                day,
                night,
                day_start,
                night_start,
            } => {
                next.day = day;
                next.night = night;
                next.day_start = day_start;
                next.night_start = night_start;
            }
            Idle(policy) => next.idle = policy,
            Hidden(on) => {
                if self.managed {
                    return Err(tr("Démarrage géré par une autre installation").into());
                }
                next.hidden = on;
            }
            CloseToTray(on) => next.close_to_tray = on,
            MinimizeToTray(on) => next.minimize_to_tray = on,
            Shortcut(slot, key) => {
                *next
                    .shortcuts
                    .iter_mut()
                    .chain(&mut next.rgb_shortcuts)
                    .nth(slot)
                    .ok_or_else(invalid)? = key;
                update = Some(slot);
            }
            X51(id, binding) => {
                if x51_default(id).ok_or_else(invalid)? == binding {
                    next.x51.remove(&id);
                } else {
                    next.x51.insert(id, binding);
                }
            }
            _ => return Err(invalid()),
        }
        next.validate()?;
        if self.live {
            let login = self.login && next.hidden != self.config.hidden;
            let apply = |cfg: &Config| -> Result<(), String> {
                if login {
                    platform::set_login(true, cfg.hidden)?;
                }
                if let Some(i) = update {
                    let key = cfg.shortcut(i);
                    platform::set_shortcut(i, key.modifiers, key.key)?;
                }
                Ok(())
            };
            apply(&next)?;
            if write(&path(), &next).is_err() {
                apply(&self.config)?;
                return Err(tr("Échec de sauvegarde").into());
            }
        }
        if let Some(i) = update {
            self.shortcut_errors[i].clear();
        }
        self.config = next;
        if self
            .current
            .as_ref()
            .is_some_and(|name| !self.config.known(name))
        {
            self.manual = false;
        }
        Ok(None)
    }

    pub fn resolve(&mut self, state: &mut State, request: Option<&str>, force: bool) -> bool {
        let manual = self
            .manual
            .then(|| request.or(self.current.as_deref()).unwrap_or(""));
        let (target, reason) = self.config.resolve(self.minute, &self.foreground, manual);
        let name = target.unwrap_or_else(|| tr("Par défaut"));
        self.status = if reason == "Applications" {
            format!("{}  ·  {}", name, self.foreground)
        } else {
            format!("{}  ·  {}", name, tr(reason))
        };
        self.idle_percent = if state.suspended {
            0
        } else {
            state.idle_percent
        };
        let source = if state.suspended {
            tr("En veille")
        } else if self.idle_percent == 0 {
            tr("Inactivité")
        } else if !matches!(state.active.as_str(), "" | "desktop" | "rust") {
            "SDK"
        } else if state.wled_active {
            "WLED"
        } else {
            ""
        };
        if !source.is_empty() {
            self.status.push_str(&format!("  ·  {source}"));
        }
        if self.idle_percent < 100 {
            self.status
                .push_str(&format!("  ·  {}%", self.idle_percent));
        }
        if self.applied.is_none() {
            self.applied = Some(Look::capture(&state.p));
        }
        if !force && self.current.as_deref() == target {
            return false;
        }
        let next = target.map(str::to_owned);
        let p = &mut state.p;
        if let Some(look) = next.as_ref().and_then(|n| self.config.profiles.get(n)) {
            let base = self.baseline.get_or_insert_with(|| Look::capture(p));
            look.apply_named(p, base);
            self.applied = Some(Look::capture(p));
        } else if let Some(base) = self.baseline.take() {
            base.apply(p);
            self.applied = Some(base);
        } else {
            return false;
        }
        self.current = next;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_round_trip_and_corruption_is_not_accepted_as_defaults() {
        let path = std::env::temp_dir().join(format!("rgb-auto-{}.json", std::process::id()));
        let mut c = Config::default();
        c.hidden = true;
        write(&path, &c).unwrap();
        assert!(read(&path).unwrap().hidden);
        c.hidden = false;
        write(&path, &c).unwrap();
        assert!(!read(&path).unwrap().hidden);
        fs::write(&path, b"{").unwrap();
        assert!(read(&path).is_err());
        fs::remove_file(path).unwrap();
    }
}
