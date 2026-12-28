use super::*;

#[derive(Default)]
pub(super) struct Calibration {
    pub(super) target: Option<u64>,
    pub editing: bool,
    choice: Option<(usize, usize)>,
    reset: bool,
    message: &'static str,
}

fn autonomous(s: &State, target: Option<u64>) -> bool {
    s.autonomous_hid.as_ref().is_some_and(|local| {
        s.surfaces.iter().any(|d| d.family == "hid" && d.keyboard == target && local.contains(&d.binding))
    })
}

fn ready(s: &State, target: Option<u64>) -> bool {
    s.connected
        && !autonomous(s, target)
        && s.native_channel
        && s.rig.v2
        && !s.suspended
        && !s.wled_active
        && (s.active == "rust" || (cfg!(target_os = "macos") && s.active == "desktop"))
}
impl App {
    pub(super) fn end_calibration(&mut self) {
        if self.cal.editing {
            self.shared.lock().unwrap().rig.probe = None;
            self.selected.clear();
            self.cal = Calibration {
                target: self.cal.target,
                ..Default::default()
            };
        }
    }

    pub(super) fn sync_hardware(&mut self) {
        let shared = self.shared.clone();
        let mut s = shared.lock().unwrap();
        let boards = s.rig.boards.clone();
        if !boards.iter().any(|b| Some(b.t.device) == self.cal.target) {
            self.cal = Calibration {
                target: boards.first().map(|b| b.t.device),
                ..Default::default()
            };
            s.rig.probe = None;
        }
        if self.cal.editing && (!ready(&s, self.cal.target) || !s.visible) {
            drop(s);
            self.end_calibration();
            return;
        }
        if !self.cal.editing && self.drag < 0 && s.p.auto_model && boards.len() == 1 {
            if let Some(id) = boards[0].t.model.as_ref().filter(|id| **id != s.p.model) {
                if models::items().iter().any(|r| r.0 == *id) {
                    s.p.switch_model(id.clone());
                    self.keys = models::shape(id, legends(&s.p.keyboard));
                    self.selected.clear();
                }
            }
        }
    }
    pub(super) fn hardware_panel(&self, c: &Canvas) {
        let s = self.shared.lock().unwrap();
        let Some((pos, b)) = s
            .rig
            .boards
            .iter()
            .enumerate()
            .find(|(_, b)| Some(b.t.device) == self.cal.target)
        else {
            c.label(
                218,
                612,
                848,
                15,
                DIM,
                if !s.rig.v2 && s.bridge_online {
                    "Pont v1 · 87 touches uniquement"
                } else {
                    "Aucun clavier compatible détecté"
                },
            );
            return;
        };
        let t = &b.t;
        if !self.cal.editing {
            let count = if t.zones > 0 {
                format!("{} zones", t.zones)
            } else {
                format!("{} LED", t.leds.len())
            };
            let prefix = if s.rig.boards.len() > 1 {
                format!("{}/{}  ›  ", pos + 1, s.rig.boards.len())
            } else {
                String::new()
            };
            c.rect(233, 618, 8, 8, 8, MINT);
            let name = lamp_devices::display_name(t);
            c.text(
                254,
                602,
                394,
                22,
                15,
                WHITE,
                &format!("{prefix}{name}"),
                false,
            );
            c.text(254, 624, 394, 18, 13, DIM, &count, false);
            if t.model.is_some() {
                let auto = s.p.auto_model && s.rig.boards.len() == 1;
                layout_art::action(
                    c,
                    656,
                    604,
                    185,
                    if auto { "Auto" } else { "Utiliser le modèle" },
                    auto,
                );
            } else {
                c.label(666, 606, 170, 14, DIM, "Modèle manuel");
            }
            if t.zones > 0 {
                c.label(860, 606, 210, 14, DIM, "Zones uniquement");
            } else if autonomous(&s, self.cal.target) {
                c.label(860, 606, 210, 14, DIM, "Autonome");
            } else if ready(&s, self.cal.target) {
                c.button(851, 604, 208, "Calibrer les LED", true);
            } else {
                c.label(851, 606, 214, 14, DIM, "Source Studio requise");
            }
            return;
        }
        c.rect(215, 378, 860, 271, 17, PANEL);
        c.label(
            235,
            390,
            630,
            19,
            WHITE,
            &format!("{}   ·   {}", tr("Calibration"), lamp_devices::display_name(t)),
        );
        c.button(910, 390, 145, "Fermer", false);
        c.label(
            235,
            434,
            818,
            15,
            DIM,
            "Clique sur une touche puis vérifie la LED qui clignote pendant 5 s.",
        );
        if let Some((key, index)) = self.cal.choice {
            let addr = t.leds[index].0;
            c.label(
                235,
                482,
                235,
                19,
                MINT,
                &format!("{}   →   LED {addr}", self.keys[key].name),
            );
            c.button(475, 480, 44, "‹", false);
            c.text(
                519,
                480,
                100,
                36,
                15,
                WHITE,
                &format!("{} / {}", index + 1, t.leds.len()),
                true,
            );
            c.button(619, 480, 44, "›", false);
            c.button(680, 480, 136, "Tester", false);
            let owner = b.keys[index].filter(|&k| k != key);
            let swap = b.keys.contains(&Some(key));
            c.button(
                830,
                480,
                225,
                if owner.is_none() {
                    "Confirmer"
                } else if swap {
                    "Permuter"
                } else {
                    "Réaffecter"
                },
                true,
            );
            if let Some(k) = owner {
                let name = self
                    .keys
                    .get(k)
                    .map(|k| k.name.clone())
                    .unwrap_or_else(|| format!("#{}", k + 1));
                c.label(
                    235,
                    528,
                    790,
                    15,
                    0xffbb73,
                    &format!("{} : {name}", tr("Déjà associée")),
                );
            }
        } else {
            c.label(235, 485, 800, 17, MINT, self.cal.message);
        }
        if self.error {
            c.label(235, 529, 760, 15, 0xff9868, "Échec de sauvegarde");
        }
        c.label(
            235,
            585,
            395,
            14,
            DIM,
            if b.persistent {
                "Enregistrement local par appareil"
            } else {
                "Réassociation manuelle après reconnexion"
            },
        );
        if !b.persistent {
            if let Some((n, _)) = s.rig.next_saved(b) {
                c.button(636, 584, 172, &format!("{} #{n}", tr("Réassocier")), false);
            }
        }
        c.button(
            820,
            584,
            235,
            if self.cal.reset {
                "Confirmer le reset"
            } else {
                "Réinitialiser les LED"
            },
            self.cal.reset,
        );
    }

    pub(super) fn hardware_click(&mut self, x: i32, y: i32) -> bool {
        if !self.cal.editing && !(604..640).contains(&y) {
            return false;
        }
        let shared = self.shared.clone();
        let mut s = shared.lock().unwrap();
        let boards = s.rig.boards.clone();
        let Some((pos, b)) = boards
            .iter()
            .enumerate()
            .find(|(_, b)| Some(b.t.device) == self.cal.target)
        else {
            return true;
        };
        let id = b.t.device;
        if !self.cal.editing {
            if (218..649).contains(&x) {
                self.cal.target = Some(boards[(pos + 1) % boards.len()].t.device);
            } else if (656..841).contains(&x) {
                if let Some(model) = &b.t.model {
                    if models::items().iter().any(|r| r.0 == *model) {
                        s.p.auto_model = boards.len() == 1;
                        s.p.switch_model(model.clone());
                        self.keys = models::shape(model, legends(&s.p.keyboard));
                        self.selected.clear();
                    }
                }
            } else if (851..1059).contains(&x) && b.t.zones == 0 && ready(&s, self.cal.target) {
                self.cal.editing = true;
                self.selected.clear();
                self.drag = -1;
            }
            return true;
        }
        if !ready(&s, self.cal.target) || ((910..1055).contains(&x) && (390..426).contains(&y)) {
            drop(s);
            self.end_calibration();
            return true;
        }
        let reset = self.cal.reset;
        self.cal.reset = false;
        if (584..620).contains(&y) {
            s.rig.probe = None;
            self.cal.choice = None;
            self.selected.clear();
            if (820..1055).contains(&x) {
                if reset {
                    self.error = s.rig.reset(id).is_err();
                    self.cal.message = if self.error {
                        ""
                    } else {
                        "Calibration réinitialisée"
                    };
                } else {
                    self.cal.reset = true;
                    self.cal.message = "Effacer les associations de ce clavier ?";
                }
            } else if (636..808).contains(&x) && !b.persistent && s.rig.recall(id) {
                self.cal.message = "Calibration restaurée";
            }
            return true;
        }
        if y < 365 {
            let Some(k) = self.keys.iter().enumerate().rev().find_map(|(i, k)| {
                let (dx, dy) = s.p.offsets[i];
                ((0..k.w).contains(&(x - 226 - k.x - dx))
                    && (0..k.h).contains(&(y - 92 - k.y - dy)))
                .then_some(i)
            }) else {
                return true;
            };
            self.selected = vec![k];
            self.cal.choice = Some((k, b.keys.iter().position(|v| *v == Some(k)).unwrap_or(0)));
        } else if (480..516).contains(&y) {
            let Some((k, i)) = self.cal.choice else {
                return true;
            };
            let n = b.t.leds.len();
            match x {
                475..519 => self.cal.choice = Some((k, (i + n - 1) % n)),
                619..663 => self.cal.choice = Some((k, (i + 1) % n)),
                680..816 => {}
                830..1055 => {
                    self.error = s.rig.assign(id, k, i).is_err();
                    if !self.error {
                        self.cal.choice = None;
                        self.cal.message = "Association enregistrée";
                        self.selected.clear();
                    }
                    return true;
                }
                _ => return true,
            }
        } else {
            return true;
        }
        s.rig.probe = self.cal.choice.map(|(_, i)| (id, i, Instant::now()));
        true
    }
}
