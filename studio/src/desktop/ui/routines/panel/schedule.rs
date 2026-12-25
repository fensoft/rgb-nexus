use super::*;
use Field::*;

fn schedule(cfg: &Config) -> Action {
    Action::Schedule {
        day: cfg.day.clone(),
        night: cfg.night.clone(),
        day_start: cfg.day_start,
        night_start: cfg.night_start,
    }
}

impl Field {
    pub(in crate::desktop::ui::routines) fn parse(
        self,
        cfg: &Config,
        text: &str,
    ) -> Option<Action> {
        let value = if matches!(self, Day | Night) {
            let (h, m) = if let Some(pair) = text.split_once(':') {
                pair
            } else if (3..=4).contains(&text.len()) && text.is_ascii() {
                text.split_at(text.len() - 2)
            } else {
                return None;
            };
            let (hour, min) = (h.parse::<u16>().ok()?, m.parse::<u16>().ok()?);
            if hour >= 24 || min >= 60 || m.len() != 2 {
                return None;
            }
            hour * 60 + min
        } else {
            text.parse().ok()?
        };
        self.action(cfg, value)
    }

    fn action(self, cfg: &Config, value: u16) -> Option<Action> {
        let mut idle = cfg.idle;
        match self {
            Day | Night => {
                let mut result = schedule(cfg);
                if let Action::Schedule {
                    day_start,
                    night_start,
                    ..
                } = &mut result
                {
                    if self == Day {
                        *day_start = value;
                    } else {
                        *night_start = value;
                    }
                }
                return Some(result);
            }
            Dim => idle.dim_minutes = value,
            Level => idle.dim_percent = value.try_into().ok()?,
            Off => idle.off_minutes = value,
            _ => return None,
        }
        idle.valid().then_some(Action::Idle(idle))
    }
}

impl Panel<'_> {
    // A schedule can be off (None), explicitly restore the default (Some("")),
    // or select a snapshot. An app rule always has a target.
    pub(super) fn selector(
        &mut self,
        (x, y, w, h): Rect,
        period: Option<Field>,
        current: Option<&str>,
    ) {
        let cfg = &self.a.config;
        let choices: Vec<_> = period
            .map(|_| None)
            .into_iter()
            .chain([Some("")])
            .chain(cfg.profiles.keys().map(|name| Some(name.as_str())))
            .collect();
        let n = choices.len();
        let index = choices
            .iter()
            .position(|&s| s == current)
            .unwrap_or_default();
        if let Some(c) = self.c {
            let label = current.map_or_else(|| tr("Désactivé").into(), profile);
            c.rect(x + 40, y, w - 80, h, 10, BG);
            c.text(
                x + 45,
                y,
                w - 90,
                h,
                15,
                if current.is_none() { DIM } else { WHITE },
                &label,
                true,
            );
        }
        for (left, label, i) in [
            (x, "‹", (index + n - 1) % n),
            (x + w - 36, "›", (index + 1) % n),
        ] {
            let target = choices[i].map(str::to_owned);
            let cmd = if let Some(period) = period {
                let mut action = schedule(cfg);
                if let Action::Schedule { day, night, .. } = &mut action {
                    if period == Day {
                        *day = target;
                    } else {
                        *night = target;
                    }
                }
                Command::Run(action)
            } else {
                Command::Target(target.unwrap_or_default())
            };
            self.button(
                (left, y, 36, h),
                label,
                cmd,
                if n > 1 { Plain } else { Disabled },
            );
        }
    }

    fn number(&mut self, x: i32, y: i32, field: Field, value: u16) {
        let cfg = &self.a.config;
        let time = matches!(field, Day | Night);
        let label = match field {
            Day | Night => format!("{:02}:{:02}", value / 60, value % 60),
            Level => format!("{value}%"),
            _ => format!("{value} min"),
        };
        self.field((x + 44, y, 106, 38), field, &label);
        if self.editor.focus == Some(field) {
            let valid = field.parse(cfg, &self.editor.text).is_some();
            self.button((x, y, 38, 38), "×", Command::Cancel, Plain);
            self.button(
                (x + 156, y, 38, 38),
                "OK",
                Command::Submit,
                if valid { Primary } else { Disabled },
            );
        } else {
            for (left, sign, step) in [(x, "−", -1), (x + 156, "+", 1)] {
                let next = if time {
                    (i32::from(value) + 15 * step).rem_euclid(1440) as u16
                } else {
                    (i32::from(value) + step) as u16
                };
                let action = field.action(cfg, next);
                let style = if action.is_some() { Plain } else { Disabled };
                self.button(
                    (left, y, 38, 38),
                    sign,
                    action.map_or(Command::Cancel, Command::Run),
                    style,
                );
            }
        }
    }

    pub(super) fn schedule(&mut self) {
        let cfg = &self.a.config;
        let w = self.right - 212;
        if let Some(c) = self.c {
            c.rect(212, 184, w, 176, 16, PANEL);
            c.label(233, 192, w - 42, 16, DIM, "Heure locale");
            c.rect(212, 372, w, 232, 16, PANEL);
            c.label(
                233,
                383,
                w - 354,
                17,
                WHITE,
                &format!("{}   ·   {}%", tr("Inactivité"), self.a.idle_percent),
            );
            c.label(self.right - 304, 383, 282, 14, DIM, "0 min pour désactiver");
        }
        for (y, field, label, value, name, color) in [
            (233, Day, "Jour", cfg.day_start, &cfg.day, 0xffcf88),
            (297, Night, "Nuit", cfg.night_start, &cfg.night, 0xb7acff),
        ] {
            if let Some(c) = self.c {
                c.rect(234, y + 6, 4, 26, 2, color);
                c.label(252, y + 3, 122, 17, color, label);
            }
            self.number(385, y, field, value);
            self.selector((606, y, self.right - 626, 38), Some(field), name.as_deref());
        }
        for (y, field, label, value) in [
            (430, Dim, "Atténuer après", cfg.idle.dim_minutes),
            (
                482,
                Level,
                "Luminosité réduite",
                cfg.idle.dim_percent.into(),
            ),
            (534, Off, "Éteindre après", cfg.idle.off_minutes),
        ] {
            if let Some(c) = self.c {
                c.label(235, y + 3, w - 342, 16, WHITE, label);
            }
            self.number(self.right - 258, y, field, value);
        }
    }
}
