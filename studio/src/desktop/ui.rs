use super::*;
mod backup;
mod cache_badge;
mod calibration;
mod catalog;
mod choices;
mod controls;
mod device_art;
#[path = "../frontend.rs"]
mod frontend;
pub(crate) mod lang;
mod layers;
mod layout_art;
mod modes;
mod palette;
mod routines;
mod sidebar;
mod stage;
mod switching;
mod telemetry;
pub use frontend::run;
pub(crate) use frontend::wake_platform_events;
use frontend::{about_logo, Canvas};
mod library;
use choices::*;
use controls::*;
use lang::*;
use library::*;
const W: i32 = 1100;
const COLORS: [u32; 12] = [
    0xffffff, 0xffd69a, 0xff7832, 0xff3030, 0xff449b, 0xce55ff, 0x773bff, 0x346dff, 0x24d2ff,
    0x41ffbc, 0x70ff36, 0xffe235,
];
const H: i32 = 720;
const BG: u32 = 0x101217;
const PANEL: u32 = 0x191d24;
const MINT: u32 = 0x5de6bd;
const DIM: u32 = 0x9ca8b8;
const WHITE: u32 = 0xf2f5fc;

fn tone([r, g, b]: [u8; 3], k: f32) -> u32 {
    let v = |a: u8| (a as f32 * k) as u32;
    (v(r) << 16) | (v(g) << 8) | v(b)
}
struct App {
    routines: routines::Editor,
    automation: automation::Automation,
    keyboard_enabled: bool,
    screen_enabled: bool,
    screen_list: Vec<(String, String)>,
    refresh_screens: bool,
    layer_settings: bool,
    import_layer: bool,
    importing: Option<library::ImportJob>,
    layers: layers::Layers,
    palette: palette::Editor,
    stage: stage::Stage,
    cal: calibration::Calibration,
    layout: Layout,
    fields: Vec<Value>,
    show_all: bool,
    output_page: usize,
    diagnostics: bool,
    diagnostic_page: usize,
    field_page: usize,
    schema: String,
    language_name: String,
    picker: Option<Choices>,
    filter: usize,
    origin_filter: usize,
    market: market::Market,
    shared: Shared,
    keys: Vec<Key>,
    tab: usize,
    page: usize,
    drag: i32,
    anchor: (i32, i32),
    selected: Vec<usize>,
    before: Vec<(i32, i32)>,
    only_favs: bool,
    error: bool,
    hover: i32,
    pointer: (i32, i32),
    badges: std::cell::RefCell<Vec<(i32, i32, inputs::loops::Status)>>,
}
impl App {
    #[cfg(target_os = "macos")]
    fn audio_button(&self, p: &Profile) -> bool {
        self.tab == 0 && !self.layers.open && !self.palette.active && !p.is_manual()
            && p.mode == 2 && self.market.rows.iter().any(|r| r.category == market::Category::Audio && r.owns(&p.script))
    }

    // Called only after an explicit control action, never on startup or
    // profile load. OS dialogs must not hold the renderer's state lock.
    fn sync_access(&mut self, was: (bool, bool)) {
        use interaction::Grant;
        if std::mem::take(&mut self.refresh_screens) {
            self.screen_list = vec![(String::new(), tr("Écran principal").into())];
            self.screen_list.extend(capture::displays());
        }
        if was.0 != self.keyboard_enabled {
            let grant = if !self.keyboard_enabled {
                Grant::Off
            } else if crate::platform::request_keyboard_access() {
                Grant::Allowed
            } else {
                self.keyboard_enabled = false;
                Grant::Denied
            };
            self.shared.lock().unwrap().access.keyboard = grant;
        }
        if was.1 != self.screen_enabled {
            let grant = if !self.screen_enabled {
                Grant::Off
            } else if capture::request_access() {
                Grant::Allowed
            } else {
                self.screen_enabled = false;
                Grant::Denied
            };
            self.shared.lock().unwrap().access.screen = grant;
        }
    }

    fn new() -> Self {
        let mut app = Self::with_state(start());
        app.automation = automation::Automation::load();
        app.tick_automation();
        app
    }
    fn with_state(shared: Shared) -> Self {
        let p = shared.lock().unwrap().p.clone();
        use_language(&p.language);
        let page = 0;
        let mut app = Self {
            routines: Default::default(),
            automation: Default::default(),
            keyboard_enabled: false,
            screen_enabled: false,
            screen_list: vec![(String::new(), tr("Écran principal").into())],
            refresh_screens: false,
            layer_settings: false,
            import_layer: false,
            importing: None,
            layers: Default::default(),
            palette: Default::default(),
            stage: Default::default(),
            cal: Default::default(),
            layout: Layout { w: W, h: H },
            fields: vec![],
            show_all: false,
            output_page: 0,
            diagnostics: false,
            diagnostic_page: 0,
            field_page: 0,
            schema: String::new(),
            language_name: language_name(&p.language),
            picker: None,
            filter: 0,
            origin_filter: 0,
            market: market::Market::for_profile(&p),
            shared,
            keys: models::shape(&p.model, legends(&p.keyboard)),
            tab: if std::env::args().any(|a| a == "--marketplace") {
                4
            } else {
                0
            },
            page,
            drag: -1,
            anchor: (0, 0),
            selected: vec![],
            before: Vec::new(),
            only_favs: false,
            error: false,
            hover: -1,
            pointer: (-1, -1),
            badges: Default::default(),
        };
        app.layers.open = p.is_manual();
        app.sync_page();
        app
    }
    fn save(&mut self) {
        let p = self.shared.lock().unwrap().p.clone();
        let p = self.automation.for_disk(p);
        self.error = p.save().is_err();
        #[cfg(target_os = "macos")]
        rgb_hub::mac_output::configure(&p.outputs);
    }
    fn turn(&mut self, step: i32) {
        if let Some(list) = &mut self.picker {
            return list.turn(step);
        }
        if self.tab == 4 {
            return self.market.turn(step);
        }
        if self.tab == 5 && self.diagnostics {
            let pages = self.diagnostic_pages();
            self.diagnostic_page =
                (self.diagnostic_page as i32 + step).rem_euclid(pages as i32) as usize;
            return;
        }
        let n = self
            .ids(&self.shared.lock().unwrap().p)
            .len()
            .div_ceil(self.layout.count())
            .max(1);
        self.page = (self.page as i32 + step).rem_euclid(n as i32) as usize;
    }
    fn draw(&self, c: &Canvas) {
        let (p, f, active, game, usb, connected, paused, failures, receiving, indexed) = {
            let s = self.shared.lock().unwrap();
            let mut display = s
                .game_frame
                .map(models::expand)
                .unwrap_or_else(|| s.frame.clone());
            if self.tab <= 1
                && !(self.tab == 1 && self.stage.open)
                && s.p.scene.enabled
                && s.game_frame.is_none()
                && !s.wled_active
            {
                workspace::keyboard_preview(&mut display, &s.tiles, &s.rig.boards, self.cal.target);
            }
            if s.idle_percent < 100 {
                brightness(&mut display, s.idle_percent.into());
            }
            (
                s.p.clone(),
                display,
                s.active.clone(),
                s.game.clone(),
                s.usb,
                s.connected,
                s.paused,
                s.failures,
                s.receiving,
                s.game_frame.is_some() || s.wled_active,
            )
        };
        let l = self.layout;
        c.rect(0, 0, l.w, l.h, 0, BG);
        if self.editing_stage() && self.stage.full {
            self.draw_stage(c, &p, &f);
            return;
        }
        self.draw_sidebar(c, &p);
        if self.tab == 4 {
            self.market.draw(c, &p);
        }
        c.rect(l.w - 244, 31, 9, 9, 10, if usb { MINT } else { 0xff9868 });
        c.label(
            l.w - 222,
            19,
            210,
            16,
            WHITE,
            if usb {
                "RGB   ·   Output active"
            } else {
                "No active output"
            },
        );
        if let Some(list) = &self.picker {
            list.draw(c, &p);
            return;
        }
        if self.tab == 0 {
            if self.palette.active {
                c.label(407, 19, 350, 16, MINT, "Palette");
                self.draw_palette(c, &p);
                return;
            }
            if self.layers.open && !self.typing_active(&p) {
                self.draw_mode_switch(c, &p);
            } else if p.is_manual() && !self.layers.open {
                c.button(455, 19, 200, "Retour aux calques", false);
            }
            #[cfg(target_os = "macos")]
            if self.audio_button(&p) {
                let signal = audio::has_signal();
                c.button(412, 19, 208, if signal { "♫ Audio input…" } else { "No signal · Audio input…" }, signal);
            }
            c.button(
                l.panel() - 145,
                19,
                116,
                if paused { "Reprendre" } else { "Pause" },
                paused,
            );
        }
        if self.tab == 1 && !self.cal.editing {
            layout_art::tabs(c, self.stage.open);
            if self.stage.open {
                self.draw_stage(c, &p, &f);
                return;
            }
        }
        let (live, bound, delivered) = {
            let s = self.shared.lock().unwrap();
            (s.wled_active, s.wled_bound, s.delivered)
        };
        // The prototype only caches the normal Effects screen; layer and
        // manual editors keep their existing drawing path.
        let cache_effect_preview = self.tab == 0 && !self.layers.open && !p.is_manual();
        if cache_effect_preview {
            c.begin_effect_preview();
        }
        if self.tab == 0 && !p.scene.items.is_empty() && !indexed {
            self.draw_lighting_scene(c, &p, &f);
        } else if self.tab <= 1 {
            let (left, bw) = if self.tab == 0 {
                (l.board_x(), l.board())
            } else {
                (212, 866)
            };
            c.rect(left, 76, bw, 280 * bw / 866, 22, 0x080b10);
            for (i, k) in self.keys.iter().enumerate() {
                if k.w == 0 {
                    continue;
                }
                let sample = if i < 87 || !indexed {
                    i
                } else {
                    let col = ((k.x + p.offsets[i].0 + k.w / 2) * 16 / 840 + 1) as i32;
                    let row = (k.y + p.offsets[i].1 + k.h / 2) * 5 / 252;
                    CELLS
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, cell)| {
                            let n = **cell as i32;
                            (n % 22 - col).abs() + (n / 22 - row).abs() * 2
                        })
                        .unwrap()
                        .0
                };
                let (dx, dy) = p.offsets[i];
                let x = left + (14 + k.x + dx) * bw / 866;
                let y = 76 + (16 + k.y + dy) * bw / 866;
                let kw = k.w * bw / 866;
                let kh = k.h * bw / 866;
                let edit = self.tab == 1;
                let selected = edit && self.selected.contains(&i);
                let led = f.get(sample).copied().unwrap_or_default();
                if edit {
                    layout_art::keycap(c, x, y, kw, kh, led, selected, &k.name);
                } else {
                    c.rect(x - 2, y - 2, kw + 4, kh + 4, 12, tone(led, 0.27));
                    c.rect(x, y, kw, kh, 10, tone(led, 1.));
                    c.rect(x + 2, y + 2, kw - 4, kh - 4, 8, tone(led, 0.13) + 0x11151c);
                    c.text(
                        x,
                        y,
                        kw,
                        kh,
                        if k.name.len() > 4 || kw < 31 { 11 } else { 14 },
                        WHITE,
                        &k.name,
                        true,
                    );
                }
            }
        }
        if cache_effect_preview {
            c.end_effect_preview();
        }
        if self.tab == 0 && self.layers.open {
            if !indexed && p.is_manual() {
                self.lighting_rings(c, &p);
            }
            if p.is_manual() || self.typing_active(&p) {
                self.draw_layers(c, &p);
            } else {
                self.draw_auto_layers(c, &p);
            }
            if self.layer_settings {
                self.draw_layer_settings(c, &p);
            }
            if indexed || self.error {
                let x = l.board_x() + 8;
                c.rect(x, 83, 228, 26, 10, 0x151b24);
                c.text(
                    x,
                    83,
                    228,
                    26,
                    13,
                    0xffbc75,
                    if self.error {
                        "Échec de sauvegarde"
                    } else {
                        "Source externe · scène en attente"
                    },
                    true,
                );
            }
            return;
        }
        if self.tab == 0 {
            let ids = self.ids(&p);
            let bar = l.bar();
            for (i, t) in [
                "Tous",
                "⚙ Rust",
                "■ Fixe",
                "♫ Audio",
                "◈ Visuel",
                "Interaction/capteur",
                "Nouveautés",
                "★",
            ]
            .iter()
            .enumerate()
            {
                let (x, width) = l.filter_bounds(i);
                let active = if i == 7 {
                    self.only_favs
                } else {
                    self.filter == i && (i != 0 || self.origin_filter == 0)
                };
                c.rect(x, bar, width, 36, 13, if active { MINT } else { 0x272d37 });
                c.text(
                    x,
                    bar,
                    width,
                    36,
                    if i == 7 {
                        16
                    } else if l.width() < 670 {
                        12
                    } else {
                        14
                    },
                    if active { BG } else { WHITE },
                    t,
                    true,
                );
            }
            let sw = l.width() / 6;
            for (i, name) in market::SOURCES[1..].iter().enumerate() {
                let on = self.origin_filter == i + 1;
                let x = 212 + i as i32 * sw;
                c.rect(
                    x,
                    bar + 41,
                    sw - 6,
                    29,
                    9,
                    if on { 0x203b37 } else { PANEL },
                );
                c.text(
                    x,
                    bar + 41,
                    sw - 6,
                    29,
                    14,
                    if on { MINT } else { WHITE },
                    name,
                    true,
                );
            }
            let mid = 212 + l.width() / 2;
            let nav = l.h - 94;
            let room = p.is_manual() && p.mix.layers.len() < compositor::MAX_LAYERS;
            if room {
                c.button(212, nav, 172, "Ajouter en calque", false);
            } else if p.is_manual() {
                c.text(212, nav, 172, 34, 13, DIM, "16 / 16", true);
            }
            c.button(mid - 100, nav, 42, "‹", false);
            c.button(mid + 58, nav, 42, "›", false);
            c.text(
                mid - 58,
                nav,
                116,
                36,
                15,
                DIM,
                &format!(
                    "{}  /  {}",
                    self.page + 1,
                    ids.len().div_ceil(l.count()).max(1)
                ),
                true,
            );
            if ids.is_empty() {
                c.label(
                    220,
                    l.empty_hint_y(),
                    l.width() - 16,
                    17,
                    DIM,
                    "Clique sur l’étoile d’un effet pour l’ajouter aux favoris.",
                );
            }
            for (j, &i) in ids
                .iter()
                .skip(self.layout.count() * self.page)
                .take(self.layout.count())
                .enumerate()
            {
                let x = 212 + j as i32 % l.cols() * l.pitch();
                let cw = l.pitch() - 7;
                let y = l.grid() + j as i32 / l.cols() * 46;
                let on = self.selected_id(&p, i);
                c.rect(
                    x,
                    y,
                    cw,
                    42,
                    10,
                    if on {
                        MINT
                    } else if self.hover == j as i32 {
                        DIM
                    } else {
                        PANEL
                    },
                );
                c.rect(
                    x + 1,
                    y + 1,
                    cw - 2,
                    40,
                    9,
                    if on { 0x203b37 } else { PANEL },
                );
                let (name, mut sample) = self.thumbnail(
                    i,
                    (self.hover == j as i32).then(|| {
                        static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
                        START.get_or_init(Instant::now).elapsed().as_secs_f32()
                    }),
                    p.fixed,
                );
                if on && p.mode == 2 && receiving {
                    sample.copy_from_slice(&f[..87]);
                }
                let mut pixels = [0u32; 102];
                for (ix, &cell) in CELLS.iter().enumerate() {
                    pixels[cell / 22 * 17 + cell % 22 - 1] = tone(sample[ix], 1.);
                }
                if (self.hover == j as i32 && i < EFFECTS.len())
                    || (on && p.mode == 2 && receiving)
                {
                    c.animated_bitmap(x + 5, y + 6, 53, 30, 17, 6, &pixels);
                } else {
                    c.bitmap(x + 5, y + 6, 53, 30, 17, 6, &pixels);
                }
                let group = self.group(i);
                c.text(
                    x + 64,
                    y + 2,
                    cw - 90,
                    20,
                    14,
                    if on { MINT } else { WHITE },
                    &name,
                    false,
                );
                if self.origin(i) > 1 {
                    let origins = &self.market.rows[i - EFFECTS.len() - 1].origins;
                    let compact = origins.len() > 2 && cw < 260;
                    let mut left = x + 64;
                    for &src in origins {
                        let text = if compact {
                            ["", "", "PB", "WL", "LF", "OR", "FL"][src]
                        } else {
                            market::SOURCES[src]
                        };
                        let width = if compact {
                            27
                        } else {
                            [0, 0, 66, 43, 41, 59, 53][src]
                        };
                        c.rect(left, y + 23, width, 16, 6, 0x293643);
                        c.text(
                            left,
                            y + 23,
                            width,
                            16,
                            11,
                            [WHITE, WHITE, 0xe3adff, 0x77deff, 0xffac78, MINT, 0xffce70][src],
                            text,
                            true,
                        );
                        left += width + 3;
                    }
                } else {
                    c.text(
                        x + 64,
                        y + 21,
                        cw - 90,
                        18,
                        if group == 5 && cw < 210 { 10 } else { 12 },
                        TINT[group],
                        TAGS[group],
                        false,
                    );
                }
                c.text(
                    x + cw - 25,
                    y + if room { 1 } else { 9 },
                    24,
                    23,
                    17,
                    MINT,
                    if self.favorite(&p, i) { "★" } else { "☆" },
                    true,
                );
                if room {
                    c.text(x + cw - 25, y + 21, 24, 20, 16, MINT, "+", true);
                }
            }
            let x = l.panel();
            c.rect(x - 14, 76, 274, l.h - 134, 16, 0x141920);
            let name = match p.mode {
                0 => EFFECTS[p.effect].id,
                1 => tr("Couleur fixe"),
                _ => self
                    .market
                    .rows
                    .iter()
                    .find(|r| r.local.as_deref() == Some(&p.script))
                    .map_or("Lightscript", |r| {
                        r.variant(self.origin_filter).title.as_str()
                    }),
            };
            let status = self.base_status(&p);
            c.text(x, 89, if status.is_some() { 218 } else { 246 }, 30, 20, WHITE, name, false);
            if let Some(status) = status {
                self.cache_badge(c, x + 222, 92, status);
            }
            let slider = |y, name: &str, v: i32, max: i32, label: String| {
                c.label(x + 7, y, 157, 16, WHITE, name);
                c.text(x + 165, y, 80, 32, 15, MINT, &label, true);
                let w = v * 230 / max;
                c.rect(x + 8, y + 42, 230, 5, 4, 0x343b47);
                c.rect(x + 8, y + 42, w, 5, 4, MINT);
                c.rect(x + 1 + w, y + 37, 15, 15, 15, MINT);
            };
            slider(136, "Luminosité", p.level, 100, format!("{} %", p.level));
            match p.mode {
                0 => slider(
                    212,
                    "Vitesse",
                    p.speed - 10,
                    290,
                    format!("{:.2} ×", p.speed as f32 / 100.),
                ),
                1 => {
                    c.label(
                        x,
                        212,
                        235,
                        16,
                        WHITE,
                        &format!("{}   #{:06X}", tr("Couleur"), p.fixed),
                    );
                    for (n, &col) in COLORS.iter().enumerate() {
                        let xx = x + n as i32 % 4 * 62;
                        let yy = 254 + n as i32 / 4 * 50;
                        if p.fixed == col {
                            c.rect(xx, yy, 56, 44, 12, WHITE);
                        }
                        c.rect(xx + 3, yy + 3, 50, 38, 10, col);
                    }
                }
                _ => self.draw_fields(c, &p),
            }
        }
        if self.tab == 1 && !self.cal.editing {
            layout_art::controls(c, &p, self.selected.len());
        }
        if self.tab == 1 {
            self.hardware_panel(c);
        }
        if self.tab == 2 {
            #[cfg(target_os = "macos")]
            c.button(644, 19, 184, "Audio input…", false);
            c.rect(215, 558, 858, 83, 15, PANEL);
            c.label(237, 565, 465, 18, WHITE, "WLED · UDP   /   127.0.0.1:21324");
            c.label(237, 596, 605, 14, DIM, "DRGB   ·   87 LED");
            c.label(
                705,
                582,
                170,
                15,
                if live { MINT } else { DIM },
                if !p.wled {
                    "—"
                } else if !bound {
                    "Port indisponible"
                } else if live {
                    "En direct"
                } else {
                    "En attente"
                },
            );
            c.button(
                887,
                581,
                161,
                if p.wled {
                    "✓  WLED UDP"
                } else {
                    "+  WLED UDP"
                },
                p.wled,
            );
            c.label(
                216,
                85,
                850,
                18,
                DIM,
                if cfg!(target_os = "macos") {
                    "Windows game SDKs unavailable · WLED UDP takes priority over desktop effects."
                } else {
                    "Priorité : jeu actif, puis WLED UDP, puis effet sélectionné."
                },
            );
            for (i, (id, name)) in [
                ("sdk", "Razer Chroma · natif / REST"),
                ("icue", "Corsair iCUE"),
                ("aura", "ASUS Aura"),
                ("msi", "MSI Mystic Light"),
                ("ambient", "MSI Ambient Link"),
                ("logitech", "Logitech LIGHTSYNC"),
            ]
            .iter()
            .enumerate()
            {
                let y = 130 + 71 * i as i32;
                let on = *id == active || (*id == "sdk" && active.len() == 36);
                c.rect(215, y, 858, 62, 15, PANEL);
                c.label(237, y + 15, 400, 18, WHITE, name);
                c.label(
                    655,
                    y + 15,
                    400,
                    16,
                    if on { MINT } else { DIM },
                    if cfg!(target_os = "macos") {
                        "Windows only"
                    } else if on {
                        if game.is_empty() {
                            "En direct"
                        } else {
                            &game
                        }
                    } else {
                        "En attente"
                    },
                );
            }
        }
        if self.tab == 5 {
            c.button(l.w - 436, 19, 164, "Diagnostics", self.diagnostics);
            if self.diagnostics {
                self.draw_diagnostics(c);
                return;
            }
            let (outputs, errors, notes, detected) = {
                let s = self.shared.lock().unwrap();
                (
                    s.output_status.clone(),
                    s.output_errors.clone(),
                    s.output_notes.clone(),
                    s.detected.clone(),
                )
            };
            let width = (l.w - 234) / 2;
            let rows = keyboards::visible(self.output_page, self.show_all, &detected, &p.outputs);
            if rows.is_empty() {
                c.text(
                    215,
                    160,
                    l.w - 235,
                    44,
                    19,
                    DIM,
                    "No active outputs here. Use Show all to add one.",
                    true,
                );
            }
            for (i, family) in rows.iter().enumerate() {
                let x = 215 + (i as i32 % 2) * (width + 10);
                let y = 84 + (i as i32 / 2) * 63;
                let on = keyboards::enabled(&p.outputs, family.id);
                let count = outputs[family.id].as_u64().unwrap_or(0);
                let reason = errors[family.id].as_str();
                let note = notes[family.id].as_str();
                let setup = note.is_some_and(|n| n != "Ready");
                let error = reason.is_some();
                let available = supported(family.id)
                    && (self.output_page == 2 || detected.iter().any(|id| id == family.id));
                let muted = 0x747c88;
                c.rect(
                    x,
                    y,
                    width,
                    60,
                    14,
                    if available { PANEL } else { 0x161920 },
                );
                c.text(
                    x + 15,
                    y + 4,
                    width - 218,
                    26,
                    17,
                    if available { WHITE } else { muted },
                    family.title,
                    false,
                );
                c.text(
                    x + 15,
                    y + 30,
                    width - 148,
                    24,
                    15,
                    if available { DIM } else { muted },
                    if !supported(family.id) {
                        "Windows only"
                    } else if available && on {
                        reason.or(note.filter(|_| setup)).unwrap_or(family.models)
                    } else {
                        family.models
                    },
                    false,
                );
                let text = if !available {
                    "—".into()
                } else if !on {
                    "".into()
                } else if error {
                    match (family.id, self.output_page) {
                        ("adalight", _) => "Port error",
                        (_, 2) => "Net error",
                        _ => "Error",
                    }
                    .into()
                } else if setup {
                    "Setup".into()
                } else if count > 0 {
                    if self.output_page == 2 {
                        "TX".into()
                    } else {
                        format!("× {count}")
                    }
                } else if note == Some("Ready") {
                    "Ready".into()
                } else {
                    "…".into()
                };
                c.text(
                    x + width - 200,
                    y + 4,
                    65,
                    26,
                    14,
                    if !available {
                        muted
                    } else if error || setup {
                        0xff9868
                    } else {
                        MINT
                    },
                    &text,
                    true,
                );
                if supported(family.id) {
                    c.button(x + width - 125, y + 12, 36, "⚙", false);
                }
                if available {
                    c.button(
                        x + width - 83,
                        y + 12,
                        70,
                        if on { "Disable" } else { "Enable" },
                        !on,
                    )
                } else {
                    c.rect(x + width - 83, y + 12, 70, 36, 13, 0x20242b);
                    c.text(
                        x + width - 83,
                        y + 12,
                        70,
                        36,
                        14,
                        muted,
                        if on { "Disable" } else { "Enable" },
                        true,
                    );
                }
            }
            c.button(
                l.w - 185,
                593,
                160,
                if self.show_all {
                    "Active only"
                } else {
                    "Show all"
                },
                self.show_all,
            );
            for (i, name) in ["Keyboards", "Accessories", "LAN / Serial"]
                .iter()
                .enumerate()
            {
                c.button(215 + i as i32 * 170, 593, 160, name, i == self.output_page);
            }
            c.label(
                217,
                631,
                l.w - 245,
                15,
                DIM,
                &format!(
                    "{}   ·   {} frames   ·   {} errors   {}",
                    active,
                    delivered,
                    failures,
                    errors["settings"].as_str().unwrap_or("")
                ),
            );
        }
        if self.tab == 6 {
            self.draw_routines(c, &p);
        }
        if self.tab == 3 {
            c.button(588, 19, 226, "Automatisation", false);
            c.label(216, 98, 750, 21, WHITE, "Langue");
            c.button(
                216,
                153,
                654,
                &format!("{}   ·   {}", self.language_name, coverage(&p.language)),
                false,
            );
            c.button(884, 153, 185, "Changer", true);
            c.rect(216, 225, 853, 152, 16, PANEL);
            c.label(236, 239, 780, 19, WHITE, "Profile backup");
            c.label(236,273,810,15,DIM,"Effects, favorites, layouts and output choices. Device connections and plugins stay local.");
            c.button(236, 318, 180, "Import", false);
            c.button(428, 318, 180, "Export", true);
            c.rect(216, 399, 853, 112, 16, PANEL);
            about_logo(c);
            c.label(
                338,
                418,
                460,
                20,
                WHITE,
                concat!("About RGB Nexus   /   v", env!("CARGO_PKG_VERSION")),
            );
            c.label(338, 455, 450, 16, DIM, "Created by Fensoft");
            c.button(820, 437, 228, "github.com/fensoft", true);
            c.label(216,531,850,16,DIM,if !self.automation.config.close_to_tray {"Fermer la fenêtre quitte RGB Nexus."} else if cfg!(target_os="macos") { "Closing the window keeps lighting active. Use the menu bar to reopen Studio." } else { "Fermer la fenêtre garde l’éclairage actif. Double-clique sur l’icône de notification pour revenir." });
            c.button(217, 581, 200, "Quitter RGB Nexus", false);
        }
        c.rect(190, l.h - 53, l.w - 190, 1, 0, 0x2a303a);
        let render_error = self.shared.lock().unwrap().render_error.clone();
        let source = if self.error {
            "Échec de sauvegarde"
        } else if let Some(message) = render_error.as_deref() {
            message
        } else if !usb {
            "Waiting for an output"
        } else if (active == "rust" || (cfg!(target_os = "macos") && active == "desktop"))
            && connected
        {
            if live {
                "WLED   /   DRGB"
            } else if paused {
                "Bureau   /   Pause"
            } else if p.scene.enabled && !p.solo && !p.base_visible() {
                tr("Calques actifs")
            } else if p.mode == 1 {
                "Couleur fixe"
            } else if p.mode == 2 {
                if receiving {
                    self.market
                        .rows
                        .iter()
                        .find(|r| r.local.as_deref() == Some(&p.script))
                        .map_or("Lightscripts", |r| {
                            r.variant(self.origin_filter).title.as_str()
                        })
                } else {
                    "Chargement…"
                }
            } else {
                EFFECTS[p.effect].id
            }
        } else if !connected {
            "Connexion au pont…"
        } else if active == "desktop" {
            "Lightscripts"
        } else {
            &active
        };
        c.label(
            216,
            l.h - 43,
            825,
            15,
            MINT,
            &format!(
                "●    {}    {}    {}",
                tr(source),
                game,
                if self.tab != 6
                    && (self.automation.current.is_some()
                        || self.automation.manual
                        || self.automation.idle_percent < 100)
                {
                    &self.automation.status
                } else {
                    ""
                }
            ),
        );
        c.label(l.w - 119, l.h - 43, 104, 14, DIM, "RGB NEXUS");
    }
    fn click(&mut self, x: i32, y: i32, ctrl: bool) -> bool {
        if self.editing_stage() && self.stage.full {
            self.stage_click(x, y, ctrl);
            return false;
        }
        if x < 190 {
            self.sidebar_click(x, y);
            return false;
        }
        if self.tab == 6 {
            self.routines_click(x, y);
            return false;
        }
        if self.picker.is_some() {
            self.picker_click(x, y);
            return false;
        }
        if self.tab == 3 && (588..814).contains(&x) && (19..55).contains(&y) {
            self.tab = 6;
            self.automation.refresh_login();
            return false;
        }
        if self.tab == 1 && !self.cal.editing {
            if (504..828).contains(&x) && (16..58).contains(&y) {
                if self.stage.open && x < 666 {
                    self.leave_stage();
                }
                self.stage.open = x >= 666;
                self.shared.lock().unwrap().preview_scene = self.stage.open;
                self.drag = -1;
                return false;
            }
            if self.stage.open {
                self.stage_click(x, y, ctrl);
                return false;
            }
        }
        if self.tab == 1 && self.hardware_click(x, y) {
            return false;
        }
        if self.tab == 1 && (371..435).contains(&y) && (215..553).contains(&x) {
            self.picker = Some(Choices::new(Kind::Model));
            return false;
        }
        if self.tab == 1 && (371..435).contains(&y) && (565..1075).contains(&x) {
            self.picker = Some(Choices::new(Kind::Keyboard));
            return false;
        }
        if self.tab == 3 && (153..190).contains(&y) {
            self.picker = Some(Choices::new(Kind::Language));
            return false;
        }
        if self.tab == 2 && (581..618).contains(&y) && (887..1049).contains(&x) {
            let mut g = self.shared.lock().unwrap();
            g.p.wled = !g.p.wled;
            return false;
        }
        if self.tab == 4 {
            if let Some(script) = self.market.click(x, y) {
                self.library_changed();
                let mut s = self.shared.lock().unwrap();
                s.removed_scripts.insert(script.clone());
                let mix = s.p.mix.clone();
                for layer in &mix.layers {
                    if let compositor::Source::Script { id, .. } = &layer.source {
                        if !self
                            .market
                            .rows
                            .iter()
                            .any(|r| r.variants().any(|v| v.local.as_ref() == Some(id)))
                        {
                            s.removed_scripts.insert(id.clone());
                        }
                    }
                }
                if s.p.script == script {
                    if s.p.mode == 2 {
                        s.p.mode = 0;
                    }
                    s.p.script.clear();
                }
            }
            return false;
        }
        let l = self.layout;
        if self.tab == 0 {
            if self.palette.active {
                self.palette_click(x, y);
                return false;
            }
            if (19..55).contains(&y) && (l.panel() - 145..l.panel() - 29).contains(&x) {
                let mut s = self.shared.lock().unwrap();
                s.paused = !s.paused;
                return false;
            }
            let (manual, typing) = {
                let state = self.shared.lock().unwrap();
                (state.p.is_manual(), self.typing_active(&state.p))
            };
            if self.layers.open {
                if !typing {
                    if self.mode_switch_click(x, y) {
                        return false;
                    }
                    if !manual {
                        self.auto_layers_click(x, y);
                        return false;
                    }
                }
                if self.layer_settings {
                    if x >= l.panel() {
                        if (85..121).contains(&y) {
                            self.layer_settings = false;
                        }
                        return false;
                    }
                    self.layer_settings = false;
                }
                if !self.lighting_select(x, y, ctrl) {
                    self.layers_click(x, y, ctrl);
                    if std::mem::take(&mut self.import_layer) {
                        self.import_layer_script();
                    }
                    if self.layer_settings {
                        self.field_page = 0;
                    }
                }
                return false;
            }
            if manual && (455..655).contains(&x) && (19..55).contains(&y) {
                self.layers.show_stack();
                self.hover = -1;
                return false;
            }
            if manual && (l.h - 94..l.h - 58).contains(&y) && (212..384).contains(&x) {
                self.add_library_layer(None);
                return false;
            }
            if let Some((j, true)) = l.card(x, y) {
                if manual && (y - l.grid()) % 46 >= 22 {
                    self.add_library_layer(Some(j));
                    return false;
                }
            }
            {
                let mut s = self.shared.lock().unwrap();
                if !s.p.scene.items.is_empty() && s.game_frame.is_none() && !s.wled_active {
                    if let Some(point) = self.scene_tap(&s.p.scene, x, y) {
                        s.pulses.push(Instant::now(), point);
                        if s.p.mode == 2 || s.plan.as_ref().is_some_and(|p| p.scripts.is_some()) {
                            s.tap = Some(point);
                        }
                        return false;
                    }
                }
            }
            let bx = (x - l.board_x()) * 866 / l.board() - 14;
            let by = (y - 76) * 866 / l.board() - 16;
            if (0..840).contains(&bx) && (0..252).contains(&by) {
                let mut s = self.shared.lock().unwrap();
                s.pulses.push(Instant::now(), models::pixel(bx, by));
                if s.p.mode == 2 || s.plan.as_ref().is_some_and(|p| p.scripts.is_some()) {
                    s.tap = Some(models::pixel(bx, by));
                }
                return false;
            }
            if (l.bar() + 41..l.bar() + 70).contains(&y)
                && x >= 212
                && x < 212 + 6 * (l.width() / 6)
            {
                let origin = 1 + ((x - 212) / (l.width() / 6)) as usize;
                self.origin_filter = if self.origin_filter == origin {
                    0
                } else {
                    origin
                };
                if self.filter <= 2 || self.filter == 6 {
                    self.filter = 0;
                }
                self.page = 0;
                return false;
            }
            if (l.bar()..l.bar() + 36).contains(&y) && (212..212 + l.width()).contains(&x) {
                let Some(i) = (0..8).find(|&n| {
                    let (left, w) = l.filter_bounds(n);
                    (left..left + w).contains(&x)
                }) else {
                    return false;
                };
                if i == 7 {
                    self.only_favs = !self.only_favs
                } else {
                    if i <= 2 || i == 6 {
                        self.origin_filter = 0;
                    }
                    self.filter = i
                }
                self.page = 0;
                return false;
            }
            let dx = x - 212 - l.width() / 2;
            if (l.h - 94..l.h - 58).contains(&y) && (58..=100).contains(&dx.abs()) {
                self.turn(dx.signum());
                return false;
            }
        }
        if self.tab == 5 {
            if (19..55).contains(&y) && (l.w - 436..l.w - 272).contains(&x) {
                self.diagnostics = !self.diagnostics;
                self.diagnostic_page = 0;
                return false;
            }
            if self.diagnostics {
                if (591..627).contains(&y) {
                    if (l.w - 166..l.w - 124).contains(&x) {
                        self.turn(-1);
                    }
                    if (l.w - 68..l.w - 26).contains(&x) {
                        self.turn(1);
                    }
                }
                return false;
            }
        }
        let mut s = self.shared.lock().unwrap();
        let detected = s.detected.clone();
        let p = &mut s.p;
        match self.tab {
            5 => {
                if (593..629).contains(&y) && (self.layout.w - 185..self.layout.w - 25).contains(&x)
                {
                    self.show_all = !self.show_all;
                    return false;
                }
                if (593..629).contains(&y) && (215..725).contains(&x) && (x - 215) % 170 < 160 {
                    self.output_page = ((x - 215) / 170) as usize;
                    return false;
                }
                let width = (self.layout.w - 234) / 2;
                for (i, family) in
                    keyboards::visible(self.output_page, self.show_all, &detected, &p.outputs)
                        .iter()
                        .enumerate()
                {
                    let left = 215 + (i as i32 % 2) * (width + 10);
                    let top = 84 + (i as i32 / 2) * 63;
                    if (left + width - 83..left + width - 13).contains(&x)
                        && (top + 12..top + 48).contains(&y)
                    {
                        if !supported(family.id)
                            || self.output_page != 2 && !detected.iter().any(|id| id == family.id)
                        {
                            return false;
                        }
                        let on = keyboards::enabled(&p.outputs, family.id);
                        p.outputs[family.id] = json!(!on);
                        break;
                    }
                }
            }
            0 => {
                if let Some((j, star)) = self.layout.card(x, y) {
                    {
                        let ids = self.ids(p);
                        if let Some(&id) = ids.get(self.page * self.layout.count() + j) {
                            if star {
                                self.toggle_star(p, id);
                                self.page = self
                                    .page
                                    .min(self.ids(p).len().saturating_sub(1) / self.layout.count());
                            } else {
                                self.choose(p, id);
                                s.paused = false;
                            }
                        }
                    }
                }
                let p = &mut s.p;
                let dx = x - l.panel();
                if (0..246).contains(&dx) {
                    self.drag = match y {
                        162..=197 => 0,
                        238..=273 if p.mode == 0 => 1,
                        254..=403 if p.mode == 1 => {
                            let dy = y - 254;
                            if dx % 62 < 56 && dy % 50 < 44 {
                                p.fixed = COLORS[(dy / 50 * 4 + dx / 62) as usize];
                            }
                            -1
                        }
                        _ => -1,
                    };
                }
            }
            1 => {
                if y < 365 {
                    if let Some(i) = self.keys.iter().enumerate().rev().find_map(|(i, k)| {
                        let (dx, dy) = p.offsets[i];
                        let a = x - 226 - k.x - dx;
                        let b = y - 92 - k.y - dy;
                        ((0..k.w).contains(&a) && (0..k.h).contains(&b)).then_some(i)
                    }) {
                        if ctrl && self.selected.contains(&i) {
                            self.selected.retain(|&j| j != i);
                        } else {
                            if !ctrl && !self.selected.contains(&i) {
                                self.selected.clear();
                            }
                            if !self.selected.contains(&i) {
                                self.selected.push(i);
                            }
                            self.drag = 2;
                            self.before.clone_from(&p.offsets);
                            self.anchor = (x, y);
                        }
                    } else {
                        self.selected.clear();
                    }
                }
                if (495..531).contains(&y) {
                    if (231..389).contains(&x) {
                        p.snap = !p.snap;
                    }
                    if let Some(&i) = self.selected.first() {
                        let k = &self.keys[i];
                        let a = k.x + p.offsets[i].0;
                        let b = k.y + p.offsets[i].1;
                        for &j in &self.selected {
                            let k = &self.keys[j];
                            if (400..587).contains(&x) {
                                p.offsets[j].1 = b.min(252 - k.h) - k.y;
                            }
                            if (598..790).contains(&x) {
                                p.offsets[j].0 = a.min(840 - k.w) - k.x;
                            }
                        }
                    }
                }
                if (495..531).contains(&y) && (920..1059).contains(&x) {
                    p.offsets.fill((0, 0));
                    self.selected.clear();
                }
            }
            3 => {
                if (581..617).contains(&y) && (217..417).contains(&x) {
                    return true;
                }
            }
            _ => {}
        }
        false
    }
    fn moving(&mut self, x: i32, y: i32) {
        if (x, y) == (-1, -1) && self.drag >= 0 {
            return;
        }
        self.hover = if self.tab == 0 && !self.layers.open {
            self.layout.card(x, y).map_or(-1, |(i, _)| i as i32)
        } else {
            -1
        };
        if self.drag < 0 {
            return;
        }
        if self.tab == 0 && self.layers.open {
            if self.layer_settings {
                let mut g = self.shared.lock().unwrap();
                self.adjust_field(&mut g.p, x);
            } else if self.palette.active {
                self.palette_move(x, y);
            } else {
                self.layers_move(x, y);
            }
            return;
        }
        if self.editing_stage() && matches!(self.drag, 3..=9 | 11 | 12) {
            self.move_stage(x, y);
            return;
        }
        let mut g = self.shared.lock().unwrap();
        let p = &mut g.p;
        match self.drag {
            10.. => self.adjust_field(p, x),
            0 => p.level = (x - self.layout.panel() - 8).clamp(0, 230) * 100 / 230,
            1 => p.speed = 10 + (x - self.layout.panel() - 8).clamp(0, 230) * 290 / 230,
            _ => {
                let step = if p.snap { 5 } else { 1 };
                for &i in &self.selected {
                    let k = &self.keys[i];
                    let (a, b) = self.before[i];
                    p.offsets[i] = (
                        (a + (x - self.anchor.0) / step * step).clamp(-k.x, 840 - k.w - k.x),
                        (b + (y - self.anchor.1) / step * step).clamp(-k.y, 252 - k.h - k.y),
                    );
                }
            }
        }
    }
}
fn about_pixels() -> &'static (i32, i32, Vec<u32>) {
    static IMAGE: std::sync::OnceLock<(i32, i32, Vec<u32>)> = std::sync::OnceLock::new();
    IMAGE.get_or_init(|| {
        let img = tiny_skia::Pixmap::decode_png(include_bytes!("../../../assets/fensoft.png"))
            .expect("Fensoft logo");
        let pixels = img
            .pixels()
            .iter()
            .map(|p| {
                let blend = |v: u8, b: u32| v as u32 + b * (255 - p.alpha() as u32) / 255;
                blend(p.red(), PANEL >> 16) << 16
                    | blend(p.green(), (PANEL >> 8) & 255) << 8
                    | blend(p.blue(), PANEL & 255)
            })
            .collect();
        (img.width() as i32, img.height() as i32, pixels)
    })
}
#[test]
fn fensoft_logo_decodes() {
    let (w, h, pixels) = about_pixels();
    assert_eq!(pixels.len(), (w * h) as usize);
    assert!(pixels.iter().any(|&p| p != PANEL));
}
fn supported(id: &str) -> bool {
    !cfg!(target_os = "macos") || !matches!(id, "acer" | "asus" | "msi")
}
fn output_gear(
    layout: Layout,
    rows: &[&'static keyboards::Family],
    x: i32,
    y: i32,
) -> Option<&'static keyboards::Family> {
    let width = (layout.w - 234) / 2;
    rows.iter().copied().enumerate().find_map(|(i, f)| {
        let left = 215 + (i as i32 % 2) * (width + 10) + width - 125;
        let top = 84 + (i as i32 / 2) * 63 + 12;
        (supported(f.id) && (left..left + 36).contains(&x) && (top..top + 36).contains(&y))
            .then_some(f)
    })
}
#[test]
fn gear_targets_only_its_output() {
    for w in [1100, 1920, 2560] {
        let layout = Layout { w, h: 1080 };
        let width = (w - 234) / 2;
        for page in 0..3 {
            let rows = keyboards::visible(page, true, &[], &Value::Null);
            for (i, f) in rows.iter().enumerate() {
                let right = 215 + (i as i32 % 2) * (width + 10) + width;
                let y = 84 + (i as i32 / 2) * 63 + 30;
                assert_eq!(
                    output_gear(layout, &rows, right - 107, y).map(|row| row.id),
                    supported(f.id).then_some(f.id)
                );
                assert!(output_gear(layout, &rows, right - 45, y).is_none());
            }
        }
    }
}
