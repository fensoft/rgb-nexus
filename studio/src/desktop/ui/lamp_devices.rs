use super::*;

const X51: &str = "tkl:smk-x51";

pub(super) fn display_name(t: &scene::Topology) -> &str {
    if t.model.as_deref() == Some(X51) {
        "ZUOYA X51"
    } else {
        t.name.split(" · ").next().unwrap_or(&t.name)
    }
}

struct Lamp {
    device: u64,
    keyboard: Option<u64>,
    binding: String,
    name: String,
    count: usize,
    x51: bool,
    local: bool,
}

// Surface IDs address live output; keyboard IDs address calibration. Neither
// survives hotplug. Only the bridge's binding is persisted with the profile.
fn lamps(s: &State) -> Vec<Lamp> {
    if !s.bridge_online || s.suspended {
        return vec![];
    }
    let mut rows: Vec<_> = s
        .surfaces
        .iter()
        .filter(|d| d.family == "hid")
        .map(|d| {
            let board = d
                .keyboard
                .and_then(|id| s.rig.boards.iter().find(|b| b.t.device == id));
            let name = board
                .map(|b| display_name(&b.t))
                .filter(|name| !name.is_empty() && *name != "hid")
                .unwrap_or("LampArray HID");
            Lamp {
                device: d.device,
                keyboard: board.map(|b| b.t.device),
                binding: d.binding.clone(),
                name: name.into(),
                count: d.count,
                x51: board.is_some_and(|b| b.t.model.as_deref() == Some(X51)),
                local: s
                    .autonomous_hid
                    .as_ref()
                    .is_some_and(|v| v.contains(&d.binding)),
            }
        })
        .collect();
    rows.sort_by_key(|r| !r.x51);
    rows
}

pub(super) fn card(s: &State) -> Option<(String, String)> {
    let rows = lamps(s);
    let first = rows.first()?;
    let name = if rows.len() == 1 {
        first.name.clone()
    } else {
        format!("{}  +{}", first.name, rows.len() - 1)
    };
    let total: usize = rows.iter().map(|r| r.count).sum();
    let mode = if rows.iter().all(|r| r.local) {
        format!(" · {}", tr("Autonome"))
    } else {
        String::new()
    };
    Some((name, format!("LampArray HID · {total} LED{mode}")))
}

fn hit(x: i32, y: i32, left: i32, top: i32, width: i32) -> bool {
    (left..left + width).contains(&x) && (top..top + 36).contains(&y)
}

pub(super) fn mapping_hit(x: i32, y: i32) -> bool {
    hit(x, y, 235, 570, 240)
}

impl App {
    pub(super) fn open_lamps(&mut self) -> bool {
        self.lamp_device = lamps(&self.shared.lock().unwrap())
            .first()
            .map(|r| r.device);
        self.lamp_device.is_some()
    }

    pub(super) fn draw_lamp(&self, c: &Canvas) {
        let s = self.shared.lock().unwrap();
        let rows = lamps(&s);
        let can_select_mode = s.autonomous_hid.is_some();
        let inputs = s.x51_inputs;
        let identify = s.owns_output() && !s.wled_active;
        let identifying = s.identify.map(|(device, _)| device);
        let pending = rows
            .iter()
            .find(|r| Some(r.device) == self.lamp_device)
            .is_some_and(|r| {
                r.local
                    != s.p.outputs["autonomousHid"]
                        .as_array()
                        .is_some_and(|list| list.iter().any(|binding| binding == &r.binding))
            });
        drop(s);
        let w = self.layout.w - 240;
        c.button(215, 83, 140, "‹  Sorties", false);
        let pos = rows.iter().position(|r| Some(r.device) == self.lamp_device);
        if rows.len() > 1 || pos.is_none() && !rows.is_empty() {
            c.button(900, 83, 44, "‹", false);
            c.text(
                944,
                83,
                72,
                36,
                15,
                WHITE,
                &format!("{} / {}", pos.map_or(0, |i| i + 1), rows.len()),
                true,
            );
            c.button(1016, 83, 44, "›", false);
        }
        c.rect(215, 548, w, 82, 16, PANEL);
        c.button(235, 570, 240, "Réglages LampArray HID", false);
        c.label(
            495,
            572,
            w - 295,
            14,
            DIM,
            "Réglages communs à tous les appareils LampArray HID.",
        );
        let Some(i) = pos else {
            c.label(235, 160, w - 40, 18, DIM, "Appareil déconnecté");
            return;
        };
        let r = &rows[i];
        c.label(377, 85, 510, 20, WHITE, &r.name);
        c.rect(215, 138, w, 129, 16, PANEL);
        let suffix = if r.x51 { "  ·  258A:0016" } else { "" };
        c.label(
            235,
            152,
            480,
            17,
            WHITE,
            &format!("LampArray HID  ·  {} LED{suffix}", r.count),
        );
        if can_select_mode && !r.binding.is_empty() {
            c.button(742, 154, 146, "Studio", !r.local);
            c.button(898, 154, 157, "Autonome", r.local);
        }
        c.label(235,202,w-40,15,DIM,if self.error {
            "Échec de sauvegarde"
        } else if !can_select_mode {
            "Mets à jour RGB Bridge pour changer de mode."
        } else if pending {
            "En attente de RGB Bridge…"
        } else if r.local {
            "Le firmware gère l’éclairage. Studio et les jeux ne transmettent plus de couleurs à cet appareil."
        } else {
            "Studio et les jeux pilotent cet appareil. Le mode autonome rend la main au firmware."
        });
        c.rect(215, 281, w, 132, 16, PANEL);
        if r.x51 {
            c.button(235, 310, 240, "Raccourcis Fn / HID", false);
            let label = if r.local {
                "Commandes Fn locales"
            } else if inputs == 0 {
                "Entrée Fn non détectée"
            } else if rows.iter().filter(|d| d.x51).count() > 1 {
                "Raccourcis partagés entre les X51"
            } else {
                "Entrée Fn connectée"
            };
            c.label(
                495,
                312,
                w - 305,
                16,
                if r.local || inputs > 0 { MINT } else { DIM },
                label,
            );
            c.label(235,362,w-40,14,DIM,"Les raccourcis Studio agissent sur toutes les sorties. Ils ne modifient pas la mémoire du clavier.");
        } else {
            c.label(235, 310, w - 40, 17, WHITE, "LampArray HID");
            c.label(
                235,
                352,
                w - 40,
                15,
                DIM,
                "Aucun raccourci spécifique à ce modèle.",
            );
        }
        c.rect(215, 427, w, 107, 16, PANEL);
        if r.keyboard.is_some() {
            c.button(235, 446, 240, "Disposition et calibration", false);
        }
        if !r.local && identify {
            let testing = identifying == Some(r.device);
            c.button(
                495,
                446,
                184,
                if testing {
                    "Test en cours…"
                } else {
                    "Identifier"
                },
                testing,
            );
        }
        if r.keyboard.is_some() {
            c.button(699, 446, 240, "Réglages du canevas", false);
        }
        c.label(
            235,
            492,
            w - 40,
            14,
            DIM,
            if r.local {
                "Repasse en mode Studio pour tester les LED."
            } else {
                "L’identification et la calibration nécessitent Studio comme source active."
            },
        );
    }

    pub(super) fn lamp_click(&mut self, x: i32, y: i32) {
        if hit(x, y, 215, 83, 140) {
            self.lamp_device = None;
            return;
        }
        let shared = self.shared.clone();
        let mut s = shared.lock().unwrap();
        let rows = lamps(&s);
        let pos = rows.iter().position(|r| Some(r.device) == self.lamp_device);
        if !rows.is_empty() && (hit(x, y, 900, 83, 44) || hit(x, y, 1016, 83, 44)) {
            let step = if x < 944 { rows.len() - 1 } else { 1 };
            self.lamp_device = Some(rows[pos.map_or(0, |i| (i + step) % rows.len())].device);
            return;
        }
        let Some(r) = pos.map(|i| &rows[i]) else {
            return;
        };
        if r.x51 && hit(x, y, 235, 310, 240) {
            self.lamp_device = None;
            self.open_x51_shortcuts();
        } else if hit(x, y, 235, 446, 240) && r.keyboard.is_some() {
            self.lamp_device = None;
            self.cal.target = r.keyboard;
            self.stage.open = false;
            self.tab = 1;
            self.selected.clear();
        } else if hit(x, y, 495, 446, 184) && !r.local && s.owns_output() && !s.wled_active {
            s.identify = Some((r.device, Instant::now()));
        } else if hit(x, y, 699, 446, 240) && r.keyboard.is_some() {
            if let Some(i) = s.p.scene.items.iter().position(|item| {
                workspace::connected(item, &s.surfaces).is_some_and(|d| d.device == r.device)
            }) {
                self.stage.focus_device(&s.p.scene, i);
                s.preview_scene = true;
                self.lamp_device = None;
                self.tab = 1;
            }
        } else if s.autonomous_hid.is_some()
            && !r.binding.is_empty()
            && (hit(x, y, 742, 154, 146) || hit(x, y, 898, 154, 157))
        {
            let mut selected: Vec<String> =
                serde_json::from_value(s.p.outputs["autonomousHid"].clone()).unwrap_or_default();
            selected.retain(|v| v != &r.binding);
            if x >= 898 {
                selected.push(r.binding.clone());
                s.identify = None;
            }
            s.p.outputs["autonomousHid"] = json!(selected);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> App {
        let mut app = App::with_state(initial(Profile::default()));
        app.tab = 5;
        let leds: Vec<_> = CELLS.iter().enumerate().map(|(i, c)| (i, *c)).collect();
        let mut s = app.shared.lock().unwrap();
        s.apply_status(json!({"active":"rust","effectsVersion":2,"detected":["hid"],
            "autonomousHid":[], "outputs":{"hid":2},
            "surfaces":[workspace::fixture("hid",87,2),workspace::fixture("hid",87,1)],
            "keyboards":[
                {"device":2,"revision":7,"name":"Other · 1234:5678","stable":null,"model":null,"leds":leds,"zones":0},
                {"device":1,"revision":7,"name":"SMK Keyboard · 258A:0016","stable":null,"model":"tkl:smk-x51","leds":leds,"zones":0}
            ]}));
        drop(s);
        app
    }

    #[test]
    fn lamp_devices_canvas_selects_the_right_keyboard() {
        let mut app = setup();
        assert!(app.open_lamps());
        app.lamp_click(1030, 95);
        app.lamp_click(755, 459);
        assert_eq!(app.tab, 1);
        assert!(app.stage.open);
        assert!(app.shared.lock().unwrap().preview_scene);
    }

    #[test]
    fn lamp_devices_mode_and_calibration_follow_selected_surface() {
        let mut app = setup();
        assert!(app.open_lamps());
        app.lamp_click(1030, 95);
        app.lamp_click(945, 165);
        let p = Profile::parse(&app.shared.lock().unwrap().p.encode());
        assert_eq!(p.outputs["autonomousHid"], json!(["local-2"]));
        assert!(keyboards::enabled(&p.outputs, "hid"));
        app.lamp_click(300, 330);
        assert_eq!(app.tab, 5);
        app.lamp_click(300, 460);
        assert_eq!(app.tab, 1);
        assert_eq!(app.cal.target, Some(2));
    }

    #[test]
    fn lamp_devices_use_live_topology_not_count_or_profile() {
        let app = setup();
        let s = app.shared.lock().unwrap();
        let rows = lamps(&s);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].name, "ZUOYA X51");
        assert_eq!(rows[1].name, "Other");
        assert!(!rows[1].x51);
        assert_eq!(rows[0].keyboard, Some(1));
    }

    #[test]
    fn lamp_devices_navigation_and_disconnect_are_scoped() {
        let mut app = setup();
        assert!(app.open_lamps());
        app.lamp_click(300, 330);
        assert_eq!(app.tab, 6);
        assert!(app.capture_x51(4));
        app.tab = 5;
        assert!(app.open_lamps());
        app.shared.lock().unwrap().apply_status(Value::Null);
        app.lamp_click(300, 330);
        assert_eq!(app.tab, 5);
        assert!(!app.open_lamps());
    }
}
