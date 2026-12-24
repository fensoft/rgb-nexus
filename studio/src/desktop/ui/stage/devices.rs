use super::*;
#[test]
fn deleting_an_offline_device_reindexes_paint_and_preserves_live_devices() {
    let shared = initial(Profile::default());
    let a = workspace::fixture("hid", 87, 1);
    let b = workspace::fixture("aura", 16, 2);
    {
        let mut s = shared.lock().unwrap();
        workspace::reconcile(&mut s.p.scene, &[a, b.clone()]);
        s.surfaces = Arc::new(vec![b]);
        Arc::make_mut(&mut s.p.scene)
            .zones
            .paint(1, 2, Some([1, 2, 3]));
    }
    let mut app = App::with_state(shared.clone());
    let panel = (821, 126, 257, 570);
    for _ in 0..4 {
        app.devices_click(880, 655, panel);
    }
    let s = shared.lock().unwrap();
    assert_eq!(s.p.scene.items.len(), 1);
    assert_eq!(s.p.scene.items[0].family, "aura");
    assert_eq!(s.p.scene.zones.color(0, 2), Some([1, 2, 3]));
}
const ROWS: usize = 6;
#[derive(Default)]
pub(super) struct Devices {
    page: usize,
    rename: Option<(usize, String)>,
    delete: Option<usize>,
    brightness: Option<(usize, i32)>,
}
impl App {
    pub(super) fn devices_panel(&self, c: &Canvas, p: &Profile, (x, y, w, h): Box2) {
        let scene = &p.scene;
        let (live, boards) = {
            let s = self.shared.lock().unwrap();
            (s.surfaces.clone(), s.rig.boards.clone())
        };
        let devices = &self.stage.devices;
        let pages = scene.items.len().div_ceil(ROWS).max(1);
        let page = devices.page.min(pages - 1);
        let primary = self.stage.edit.primary(scene);
        c.rect(x, y, w, h, 20, PANEL);
        c.label(x + 13, y + 10, 122, 16, WHITE, "Appareils");
        c.text(
            x + 126,
            y + 10,
            44,
            32,
            13,
            DIM,
            &format!("{}/{}", page + 1, pages),
            true,
        );
        for (dx, label) in [(171, "‹"), (210, "›")] {
            layout_art::action(c, x + dx, y + 9, 34, label, false);
        }
        for (i, item) in scene.items.iter().enumerate().skip(page * ROWS).take(ROWS) {
            let t = y + 56 + (i % ROWS) as i32 * 49;
            let on = workspace::connected(item, &live).is_some();
            let active = primary == Some(i);
            c.rect(
                x + 8,
                t,
                w - 16,
                45,
                11,
                if active { 0x203b37 } else { 0x11161d },
            );
            c.rect(x + 15, t + 19, 7, 7, 7, if on { MINT } else { 0x6a7280 });
            c.text(
                x + 29,
                t + 1,
                139,
                23,
                14,
                if active { MINT } else { WHITE },
                &device_name(i, scene, &live, &boards),
                false,
            );
            c.text(
                x + 29,
                t + 22,
                139,
                20,
                12,
                DIM,
                &format!(
                    "{} · {}%",
                    tr(if item.custom.is_some() {
                        "Virtuel"
                    } else if on {
                        "En ligne"
                    } else {
                        "Hors ligne"
                    }),
                    item.brightness
                ),
                false,
            );
            for (dx, icon, state) in [
                (171, if item.hidden { "◌" } else { "◉" }, !item.hidden),
                (209, if item.locked { "🔒" } else { "🔓" }, item.locked),
            ] {
                c.rect(x + dx, t + 6, 33, 33, 10, 0x29323e);
                c.text(
                    x + dx,
                    t + 6,
                    33,
                    33,
                    17,
                    if state { MINT } else { DIM },
                    icon,
                    true,
                );
            }
        }
        let Some(i) = primary else { return };
        let item = &scene.items[i];
        let offline = workspace::connected(item, &live).is_none();
        let rename = devices.rename.as_ref().filter(|(k, _)| *k == i);
        if let Some((_, name)) = rename {
            c.rect(x + 13, y + 361, 231, 36, 12, 0x10151c);
            c.text(
                x + 21,
                y + 361,
                215,
                36,
                14,
                MINT,
                &format!("{name}│"),
                false,
            );
        } else {
            layout_art::action(c, x + 13, y + 361, 231, "Renommer", false);
        }
        c.label(x + 13, y + 403, 161, 14, DIM, "Luminosité");
        c.text(
            x + 179,
            y + 403,
            65,
            32,
            14,
            WHITE,
            &format!("{} %", item.brightness),
            true,
        );
        let fill = item.brightness as i32 * 216 / 100;
        c.rect(x + 20, y + 443, 216, 5, 5, 0x384353);
        c.rect(x + 20, y + 443, fill.max(1), 5, 5, MINT);
        c.rect(x + 14 + fill, y + 439, 13, 13, 13, MINT);
        layout_art::action(
            c,
            x + 13,
            y + 470,
            111,
            if item.hidden { "Afficher" } else { "Masquer" },
            item.hidden,
        );
        layout_art::action(
            c,
            x + 132,
            y + 470,
            112,
            if item.locked {
                "Déverrouiller"
            } else {
                "Verrouiller"
            },
            item.locked,
        );
        if offline {
            layout_art::action(
                c,
                x + 13,
                y + 518,
                231,
                if devices.delete == Some(i) {
                    "Confirmer la suppression"
                } else {
                    "Supprimer"
                },
                devices.delete == Some(i),
            );
        } else {
            c.text(
                x + 13,
                y + 516,
                w - 26,
                33,
                12,
                DIM,
                "Masquer conserve l’éclairage.",
                false,
            );
        }
    }

    pub(super) fn devices_click(&mut self, x: i32, y: i32, panel: Box2) -> bool {
        let (dx, dy) = (x - panel.0, y - panel.1);
        let mut s = self.shared.lock().unwrap();
        let scene = s.p.scene.clone();
        let devices = &mut self.stage.devices;
        let pages = scene.items.len().div_ceil(ROWS).max(1);
        devices.page = devices.page.min(pages - 1);
        devices.rename = None;
        let confirm = devices.delete.take();
        if (9..45).contains(&dy) && (171..244).contains(&dx) {
            devices.page = (devices.page + if dx < 208 { pages - 1 } else { 1 }) % pages;
            return true;
        }
        let row = (56..350).contains(&dy);
        if row {
            let index = devices.page * ROWS + ((dy - 56) / 49) as usize;
            if index >= scene.items.len() {
                return true;
            }
            self.stage.edit.selected.clear();
            self.stage.edit.select(&scene, index, false);
            if dx < 171 {
                self.stage.camera = None;
                return true;
            }
        }
        let Some(i) = self.stage.edit.primary(&scene) else {
            return true;
        };
        if row || (470..506).contains(&dy) {
            if dx < if row { 208 } else { 129 } {
                Arc::make_mut(&mut s.p.scene).items[i].hidden = !scene.items[i].hidden;
            } else {
                self.stage.edit.command(&mut s.p.scene, Action::Lock);
            }
        } else if (361..397).contains(&dy) {
            devices.rename = Some((i, String::new()));
        } else if (430..464).contains(&dy) {
            devices.brightness = Some((i, panel.0 + 20));
            self.drag = 9;
            Arc::make_mut(&mut s.p.scene).items[i].brightness =
                ((dx - 20) * 100 / 216).clamp(0, 100) as u8;
        } else if (518..554).contains(&dy)
            && workspace::connected(&scene.items[i], &s.surfaces).is_none()
        {
            if confirm == Some(i) {
                let current = Arc::make_mut(&mut s.p.scene);
                current.items.remove(i);
                current.zones.remove_item(i);
                self.stage.edit = Edit::default();
                self.stage.zones = Default::default();
                self.stage.strips = Default::default();
                self.stage.custom = Default::default();
                self.stage.check = Default::default();
                self.stage.camera = None;
                devices.page = 0;
            } else {
                devices.delete = Some(i);
            }
        }
        true
    }
    pub(super) fn brightness_move(&mut self, x: i32) {
        if let Some((i, start)) = self.stage.devices.brightness {
            let mut s = self.shared.lock().unwrap();
            if let Some(item) = Arc::make_mut(&mut s.p.scene).items.get_mut(i) {
                item.brightness = ((x - start) * 100 / 216).clamp(0, 100) as u8;
            }
        }
    }
    pub(super) fn devices_key(&mut self, ch: char) -> bool {
        use slint::platform::Key as K;
        let Some((i, text)) = &mut self.stage.devices.rename else {
            return false;
        };
        if ch == char::from(K::Return) {
            let mut s = self.shared.lock().unwrap();
            if let Some(item) = Arc::make_mut(&mut s.p.scene).items.get_mut(*i) {
                item.name = text.trim().to_owned();
            }
            self.stage.devices.rename = None;
        } else if ch == char::from(K::Escape) {
            self.stage.devices.rename = None;
        } else if ch == char::from(K::Backspace) {
            text.pop();
        } else if !ch.is_control()
            && !('\u{e000}'..='\u{f8ff}').contains(&ch)
            && text.chars().count() < 48
        {
            text.push(ch);
        }
        true
    }
}
