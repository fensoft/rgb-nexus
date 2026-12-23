use super::*;
pub(super) mod backup;
mod catalog;
mod choices;
mod controls;
#[cfg(nexus_slint)]
#[path = "../../../studio/src/frontend.rs"]
mod frontend;
pub(crate) mod lang;
#[cfg(nexus_slint)]
pub use frontend::run;
#[cfg(nexus_slint)]
use frontend::{about_logo, Canvas};
mod library;
#[cfg(not(nexus_slint))]
mod output_dialog;
use choices::*;
use controls::*;
use lang::*;
use library::*;
#[cfg(not(nexus_slint))]
use std::{
    mem::zeroed,
    ptr::{null, null_mut},
};
#[cfg(not(nexus_slint))]
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::LibraryLoader::GetModuleHandleW,
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};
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
#[cfg(not(nexus_slint))]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
#[cfg(not(nexus_slint))]
fn rgb(c: u32) -> u32 {
    c.swap_bytes() >> 8
}
fn tone([r, g, b]: [u8; 3], k: f32) -> u32 {
    let v = |a: u8| (a as f32 * k) as u32;
    (v(r) << 16) | (v(g) << 8) | v(b)
}
#[cfg(not(nexus_slint))]
struct Canvas(HDC);
#[cfg(not(nexus_slint))]
impl Canvas {
    unsafe fn rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
        let brush = GetStockObject(DC_BRUSH);
        SelectObject(self.0, brush);
        SelectObject(self.0, GetStockObject(NULL_PEN));
        SetDCBrushColor(self.0, rgb(c));
        RoundRect(self.0, x, y, x + w + 1, y + h + 1, r, r);
    }
    unsafe fn text(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        size: i32,
        c: u32,
        s: &str,
        center: bool,
    ) {
        let f = CreateFontW(
            -size,
            0,
            0,
            0,
            if size >= 20 || center { 600 } else { 400 },
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
        let old = SelectObject(self.0, f);
        SetTextColor(self.0, rgb(c));
        SetBkMode(self.0, TRANSPARENT as i32);
        let mut area = RECT {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        };
        DrawTextW(
            self.0,
            wide(tr(s)).as_ptr(),
            -1,
            &mut area,
            DT_SINGLELINE
                | DT_VCENTER
                | DT_NOPREFIX
                | DT_END_ELLIPSIS
                | if center { DT_CENTER } else { 0 },
        );
        SelectObject(self.0, old);
        DeleteObject(f);
    }
    unsafe fn label(&self, x: i32, y: i32, w: i32, size: i32, c: u32, s: &str) {
        self.text(x, y, w, 32, size, c, s, false)
    }
    unsafe fn button(&self, x: i32, y: i32, w: i32, s: &str, on: bool) {
        self.rect(x, y, w, 36, 13, if on { MINT } else { 0x272d37 });
        self.text(x, y, w, 36, 15, if on { BG } else { WHITE }, s, true);
    }
}
struct App {
    layout: Layout,
    editing_field: Option<(String, String)>,
    fields: Vec<Value>,
    show_all: bool,
    output_page: usize,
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
    before: [(i32, i32); 104],
    only_favs: bool,
    error: bool,
    hover: i32,
}
impl App {
    fn new() -> Self {
        Self::with_state(start())
    }
    fn with_state(shared: Shared) -> Self {
        let p = shared.lock().unwrap().p.clone();
        use_language(&p.language);
        let page = 0;
        let mut app = Self {
            layout: Layout { w: W, h: H },
            editing_field: None,
            fields: vec![],
            show_all: false,
            output_page: 0,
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
            before: [(0, 0); 104],
            only_favs: false,
            error: false,
            hover: -1,
        };
        app.sync_page();
        app
    }
    fn save(&mut self) {
        let p = self.shared.lock().unwrap().p.clone();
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
        let n = self
            .ids(&self.shared.lock().unwrap().p)
            .len()
            .div_ceil(self.layout.count())
            .max(1);
        self.page = (self.page as i32 + step).rem_euclid(n as i32) as usize;
    }
    unsafe fn draw(&self, c: &Canvas) {
        let (p, f, active, game, usb, connected, paused, failures, receiving, indexed) = {
            let s = self.shared.lock().unwrap();
            (
                s.p.clone(),
                s.game_frame.map(models::expand).unwrap_or(s.frame),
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
        c.rect(0, 0, 190, l.h, 0, 0x15191f);
        for i in 0..3 {
            c.rect(24 + i * 8, 28 - i * 3, 5, 18 + i * 3, 5, MINT);
        }
        c.label(55, 17, 132, 21, WHITE, "RGB Nexus");
        let tabs = [
            "Éclairage",
            "Disposition",
            "Entrées / Jeux",
            "Réglages",
            "Marketplace",
            "Sortie",
        ];
        for (i, name) in tabs.iter().enumerate() {
            let y = [90, 144, 198, self.layout.h - 72, 306, 252][i];
            let on = self.tab == i;
            if on {
                c.rect(10, y, 170, 44, 14, 0x203b37);
                c.rect(10, y + 8, 4, 28, 5, MINT);
            }
            let col = if on { MINT } else { DIM };
            c.label(25, y + 5, 28, 19, col, ["☼", "⌨", "◈", "⚙", "▦", "▣"][i]);
            c.label(56, y + 5, 120, 17, col, name);
        }
        c.text(220, 9, 400, 52, 29, WHITE, tabs[self.tab], false);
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
        let (live, bound, delivered) = {
            let s = self.shared.lock().unwrap();
            (s.wled_active, s.wled_bound, s.delivered)
        };
        if self.tab <= 1 {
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
                let led = f[sample];
                let color = if selected {
                    MINT
                } else if edit {
                    tone(led, 0.78) + 0x252a30
                } else {
                    tone(led, 1.)
                };
                if !edit {
                    c.rect(x - 2, y - 2, kw + 4, kh + 4, 12, tone(led, 0.27));
                }
                c.rect(x, y, kw, kh, 10, color);
                let inset = if selected { 3 } else { 2 };
                c.rect(
                    x + inset,
                    y + inset,
                    kw - 2 * inset,
                    kh - 2 * inset,
                    8,
                    tone(led, 0.13) + if selected { 0x153b36 } else { 0x11151c },
                );
                if edit {
                    // Independent light strip keeps the actual color visible inside the selection.
                    let strip = (kw - 14).clamp(8, 36);
                    let sx = x + (kw - strip) / 2;
                    let sy = y + kh - 9;
                    c.rect(sx - 2, sy - 1, strip + 4, 6, 6, 0x080b10);
                    c.rect(sx, sy, strip, 4, 4, tone(led, 1.));
                }
                c.text(
                    x,
                    y,
                    kw,
                    if edit { kh - 7 } else { kh },
                    if k.name.len() > 4 || kw < 31 { 11 } else { 14 },
                    WHITE,
                    &k.name,
                    true,
                );
            }
        }
        if self.tab == 0 && live && matches!(active.as_str(), "rust" | "desktop") {
            c.rect(492, 19, 167, 34, 13, 0x203b37);
            c.text(492, 19, 167, 34, 15, MINT, "◉  WLED · UDP", true);
        }
        if self.tab == 0 {
            let ids = self.ids(&p);
            let bar = l.bar();
            let fw = l.width() / 6;
            for (i, t) in ["Tous", "⚙ Rust", "■ Fixe", "♫ Audio", "◈ Visuel", "★"]
                .iter()
                .enumerate()
            {
                c.button(
                    212 + i as i32 * fw,
                    bar,
                    fw - 6,
                    t,
                    if i == 5 {
                        self.only_favs
                    } else {
                        self.filter == i && (i != 0 || self.origin_filter == 0)
                    },
                );
            }
            let sw = fw;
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
                    if self.hover == j as i32 {
                        {
                            static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
                            START.get_or_init(Instant::now).elapsed().as_secs_f32()
                        }
                    } else {
                        1.35
                    },
                    p.fixed,
                );
                if on && p.mode == 2 && receiving {
                    sample.copy_from_slice(&f[..87]);
                }
                let mut pixels = [0u32; 102];
                for (ix, &cell) in CELLS.iter().enumerate() {
                    pixels[cell / 22 * 17 + cell % 22 - 1] = tone(sample[ix], 1.);
                }
                #[cfg(nexus_slint)]
                c.bitmap(x + 5, y + 6, 53, 30, 17, 6, &pixels);
                #[cfg(not(nexus_slint))]
                {
                    let mut info: BITMAPINFO = zeroed();
                    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                    info.bmiHeader.biWidth = 17;
                    info.bmiHeader.biHeight = -6;
                    info.bmiHeader.biPlanes = 1;
                    info.bmiHeader.biBitCount = 32;
                    SetStretchBltMode(c.0, HALFTONE);
                    StretchDIBits(
                        c.0,
                        x + 5,
                        y + 6,
                        53,
                        30,
                        0,
                        0,
                        17,
                        6,
                        pixels.as_ptr() as _,
                        &info,
                        DIB_RGB_COLORS,
                        SRCCOPY,
                    );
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
                        cw - 67,
                        18,
                        12,
                        TINT[group],
                        TAGS[group],
                        false,
                    );
                }
                c.text(
                    x + cw - 25,
                    y + 1,
                    24,
                    23,
                    17,
                    MINT,
                    if self.favorite(&p, i) { "★" } else { "☆" },
                    true,
                );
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
            c.text(x, 89, 246, 30, 20, WHITE, name, false);
            c.button(
                x - 145,
                19,
                116,
                if paused { "Reprendre" } else { "Pause" },
                paused,
            );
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
        if self.tab == 1 {
            c.label(
                805,
                495,
                265,
                15,
                WHITE,
                &format!("{} : {}", tr("Touches sélectionnées"), self.selected.len()),
            );
            c.button(
                565,
                383,
                505,
                &format!("{} : {}  ▾", tr("Clavier"), board_name(&p.keyboard)),
                false,
            );
            c.label(218,430,846,16,DIM,"Glisse une touche pour déplacer son point lumineux. Ctrl + clic pour grouper les touches.");
            c.button(
                218,
                383,
                335,
                &format!("{}  \u{25be}", models::title(&p.model)),
                false,
            );
            c.button(218, 493, 170, "Grille de 5 px", p.snap);
            c.button(405, 493, 175, "Aligner en ligne", false);
            c.button(598, 493, 190, "Aligner en colonne", false);
            c.button(218, 564, 180, "Réinitialiser", false);
            c.label(
                420,
                565,
                620,
                16,
                MINT,
                "Les positions sont enregistrées automatiquement.",
            );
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
        if self.tab == 3 {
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
            c.label(216,531,850,16,DIM,if cfg!(target_os="macos") { "Closing the window keeps lighting active. Use the menu bar to reopen Studio." } else { "Fermer la fenêtre garde l’éclairage actif. Double-clique sur l’icône de notification pour revenir." });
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
            &format!("●    {source}    {}", game),
        );
        c.label(l.w - 119, l.h - 43, 104, 14, DIM, "RGB NEXUS");
    }
    fn click(&mut self, x: i32, y: i32, ctrl: bool) -> bool {
        if x < 190 {
            for (i, top) in [90, 144, 198, self.layout.h - 72, 306, 252]
                .into_iter()
                .enumerate()
            {
                if (top..top + 44).contains(&y) {
                    self.picker = None;
                    self.tab = i;
                    if i == 0 {
                        self.sync_page();
                    }
                }
            }
            return false;
        }
        if self.picker.is_some() {
            self.picker_click(x, y);
            return false;
        }
        if self.tab == 1 && (383..420).contains(&y) && (218..553).contains(&x) {
            self.picker = Some(Choices::new(Kind::Model));
            return false;
        }
        if self.tab == 1 && (383..420).contains(&y) && x >= 565 {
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
                let mut s = self.shared.lock().unwrap();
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
            let bx = (x - l.board_x()) * 866 / l.board() - 14;
            let by = (y - 76) * 866 / l.board() - 16;
            if (0..840).contains(&bx) && (0..252).contains(&by) {
                let mut s = self.shared.lock().unwrap();
                if s.p.mode == 2 {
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
                if self.filter <= 2 {
                    self.filter = 0;
                }
                self.page = 0;
                return false;
            }
            if (l.bar()..l.bar() + 36).contains(&y) && x >= 212 && x < 212 + 6 * (l.width() / 6) {
                let i = ((x - 212) / (l.width() / 6)) as usize;
                if i == 5 {
                    self.only_favs = !self.only_favs
                } else {
                    if i <= 2 {
                        self.origin_filter = 0;
                    }
                    self.filter = i
                }
                self.page = 0;
                return false;
            }
            if (19..55).contains(&y) && (l.panel() - 145..l.panel() - 29).contains(&x) {
                let mut s = self.shared.lock().unwrap();
                s.paused = !s.paused;
                return false;
            }
            let dx = x - 212 - l.width() / 2;
            if (l.h - 94..l.h - 58).contains(&y) && (58..=100).contains(&dx.abs()) {
                self.turn(dx.signum());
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
                            self.before = p.offsets;
                            self.anchor = (x, y);
                        }
                    } else {
                        self.selected.clear();
                    }
                }
                if (493..530).contains(&y) {
                    if (218..388).contains(&x) {
                        p.snap = !p.snap;
                    }
                    if let Some(&i) = self.selected.first() {
                        let k = &self.keys[i];
                        let a = k.x + p.offsets[i].0;
                        let b = k.y + p.offsets[i].1;
                        for &j in &self.selected {
                            let k = &self.keys[j];
                            if (405..580).contains(&x) {
                                p.offsets[j].1 = b.min(252 - k.h) - k.y;
                            }
                            if (598..788).contains(&x) {
                                p.offsets[j].0 = a.min(840 - k.w) - k.x;
                            }
                        }
                    }
                }
                if (564..600).contains(&y) && (218..398).contains(&x) {
                    p.offsets = [(0, 0); 104];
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
        self.hover = if self.tab == 0 {
            self.layout.card(x, y).map_or(-1, |(i, _)| i as i32)
        } else {
            -1
        };
        if self.drag < 0 {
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
            .expect("MacLock logo");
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
fn maclock_logo_decodes() {
    let (w, h, pixels) = about_pixels();
    assert_eq!(pixels.len(), (w * h) as usize);
    assert!(pixels.iter().any(|&p| p != PANEL));
}
#[cfg(not(nexus_slint))]
unsafe fn about_logo(c: &Canvas) {
    let &(w, h, ref pixels) = about_pixels();
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = w;
    info.bmiHeader.biHeight = -h;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    let old = SetStretchBltMode(c.0, HALFTONE);
    StretchDIBits(
        c.0,
        236,
        415,
        80 * w / h,
        80,
        0,
        0,
        w,
        h,
        pixels.as_ptr() as _,
        &info,
        DIB_RGB_COLORS,
        SRCCOPY,
    );
    SetStretchBltMode(c.0, old);
}
#[cfg(not(nexus_slint))]
unsafe fn logo() -> HICON {
    let icon = LoadIconW(GetModuleHandleW(null()), 1 as *const u16);
    if icon.is_null() {
        LoadIconW(null_mut(), IDI_APPLICATION)
    } else {
        icon
    }
}
#[cfg(not(nexus_slint))]
unsafe fn tray(h: HWND, action: u32) {
    let mut n: NOTIFYICONDATAW = zeroed();
    n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    n.hWnd = h;
    n.uID = 1;
    n.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
    n.uCallbackMessage = WM_APP + 2;
    n.hIcon = GetClassLongPtrW(h, GCLP_HICON) as HICON;
    let tip = wide("RGB Nexus");
    n.szTip[..tip.len()].copy_from_slice(&tip);
    Shell_NotifyIconW(action, &n);
}
#[cfg(not(nexus_slint))]
unsafe fn show(h: HWND) {
    ShowWindow(h, SW_RESTORE);
    SetForegroundWindow(h);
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
#[cfg(not(nexus_slint))]
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let ptr = GetWindowLongPtrW(h, GWLP_USERDATA) as *mut App;
    if ptr.is_null() {
        return DefWindowProcW(h, msg, w, l);
    }
    let mut r: RECT = zeroed();
    GetClientRect(h, &mut r);
    let (ox, oy, cw, ch) = viewport(r.right, r.bottom);
    let layout = Layout {
        w: r.right.max(W),
        h: r.bottom.max(H),
    };
    let layout = if r.right < W || r.bottom < H {
        Layout { w: W, h: H }
    } else {
        layout
    };
    if msg == WM_SIZE && r.right > 0 && r.bottom > 0 {
        let app = &mut *ptr;
        let first = app.page * app.layout.count();
        let anchor = {
            let state = app.shared.lock().unwrap();
            app.ids(&state.p)
                .iter()
                .position(|&i| app.selected_id(&state.p, i))
                .filter(|&i| i / app.layout.count() == app.page)
                .unwrap_or(first)
        };
        let field = app.field_page * app.layout.fields();
        app.layout = layout;
        app.page = anchor / layout.count();
        app.field_page = field / layout.fields();
        app.hover = -1;
    }
    let x = (l as i16 as i32 - ox) * layout.w / cw;
    let y = ((l >> 16) as i16 as i32 - oy) * layout.h / ch;
    if msg == WM_LBUTTONDOWN {
        (*ptr).editing_field = None;
    }
    match msg {
        WM_ERASEBKGND => return 1,
        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(h, &mut ps);
            let mem = CreateCompatibleDC(dc);
            let bmp = CreateCompatibleBitmap(dc, r.right.max(1), r.bottom.max(1));
            let old = SelectObject(mem, bmp);
            let brush = CreateSolidBrush(rgb(BG));
            FillRect(mem, &r, brush);
            DeleteObject(brush);
            let saved = SaveDC(mem);
            SetMapMode(mem, MM_ANISOTROPIC);
            SetWindowExtEx(mem, layout.w, layout.h, null_mut());
            SetViewportExtEx(mem, cw, ch, null_mut());
            SetViewportOrgEx(mem, ox, oy, null_mut());
            (*ptr).draw(&Canvas(mem));
            RestoreDC(mem, saved);
            BitBlt(dc, 0, 0, r.right, r.bottom, mem, 0, 0, SRCCOPY);
            SelectObject(mem, old);
            DeleteObject(bmp);
            DeleteDC(mem);
            EndPaint(h, &ps);
            return 0;
        }
        WM_TIMER => {
            if w == 1 && (*ptr).tab == 0 {
                (*ptr).sync_fields();
            }
            if w == 2 {
                let app = &mut *ptr;
                app.market.poll();
            }
            if w == 1 && (*ptr).drag < 0 && ((*ptr).tab > 1 || (*ptr).picker.is_some()) {
                return 0;
            }
        }
        WM_LBUTTONDOWN if !(0..layout.w).contains(&x) || !(0..layout.h).contains(&y) => return 0,
        WM_LBUTTONDOWN
            if (*ptr).tab == 0
                && y >= 212
                && x >= layout.panel()
                && (*ptr).field_click(h, x, y) =>
        {
            (*ptr).save();
        }
        WM_LBUTTONDOWN
            if (*ptr).tab == 3
                && (*ptr).picker.is_none()
                && (318..354).contains(&y)
                && ((236..416).contains(&x) || (428..608).contains(&x)) =>
        {
            backup::show(h, ptr, x >= 428);
            return 0;
        }
        WM_LBUTTONDOWN
            if (*ptr).tab == 3
                && (*ptr).picker.is_none()
                && (820..1048).contains(&x)
                && (437..473).contains(&y) =>
        {
            if ShellExecuteW(
                h,
                wide("open").as_ptr(),
                wide("https://github.com/fensoft").as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            ) as usize
                <= 32
            {
                MessageBoxW(
                    h,
                    wide("Could not open https://github.com/fensoft").as_ptr(),
                    wide("RGB Nexus").as_ptr(),
                    MB_OK | MB_ICONERROR,
                );
            }
            return 0;
        }
        WM_LBUTTONDOWN => {
            if (*ptr).tab == 5 {
                let family = {
                    let app = &*ptr;
                    let s = app.shared.lock().unwrap();
                    output_gear(
                        layout,
                        &keyboards::visible(
                            app.output_page,
                            app.show_all,
                            &s.detected,
                            &s.p.outputs,
                        ),
                        x,
                        y,
                    )
                };
                if let Some(f) = family {
                    output_dialog::show(h, f);
                    return 0;
                }
            }
            if (*ptr).drag < 10 && (*ptr).click(x, y, GetKeyState(VK_CONTROL as i32) < 0) {
                DestroyWindow(h);
                return 0;
            }
            if (*ptr).drag >= 0 {
                SetCapture(h);
                (*ptr).moving(x, y);
            } else {
                (*ptr).save();
            }
        }
        WM_MOUSEMOVE => {
            (*ptr).moving(x, y);
            if (*ptr).drag < 0 {
                return 0;
            }
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            if (*ptr).drag >= 0 {
                (*ptr).drag = -1;
                (*ptr).save();
                ReleaseCapture();
            }
        }
        WM_MOUSEWHEEL => {
            let mut pt = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            ScreenToClient(h, &mut pt);
            let app = &mut *ptr;
            if app.tab == 0
                && (pt.x - ox) * layout.w / cw >= layout.panel()
                && app.shared.lock().unwrap().p.mode == 2
            {
                let pages = app.fields.len().div_ceil(layout.fields()).max(1);
                app.field_page = if (w >> 16) as i16 > 0 {
                    app.field_page.saturating_sub(1)
                } else {
                    (app.field_page + 1).min(pages - 1)
                };
            } else if (*ptr).picker.is_some() || matches!((*ptr).tab, 0 | 4) {
                (*ptr).turn(if (w >> 16) as i16 > 0 { -1 } else { 1 });
            }
        }
        WM_KEYDOWN if (*ptr).editing_field.is_some() => {}
        WM_CHAR if (*ptr).editing_field.is_some() => {
            let app = &mut *ptr;
            let (key, buf) = app.editing_field.as_mut().unwrap();
            match w {
                13 => {
                    app.shared.lock().unwrap().p.params[&app.schema][&*key] = json!(buf);
                    app.editing_field = None;
                    app.save();
                }
                27 => app.editing_field = None,
                8 => {
                    buf.pop();
                }
                _ => {
                    if let Some(ch) = char::from_u32(w as u32) {
                        if !ch.is_control() && buf.chars().count() < 256 {
                            buf.push(ch);
                        }
                    }
                }
            }
        }
        WM_CHAR if (*ptr).picker.is_some() => {
            if let Some(list) = &mut (*ptr).picker {
                list.input(w as u32);
            }
        }
        WM_KEYDOWN if (*ptr).picker.is_some() => match w as u16 {
            VK_ESCAPE => (*ptr).picker = None,
            VK_RETURN => (*ptr).pick_choice(0),
            VK_NEXT | VK_RIGHT => (*ptr).turn(1),
            VK_PRIOR | VK_LEFT => (*ptr).turn(-1),
            _ => {}
        },
        WM_CHAR if (*ptr).tab == 4 && (*ptr).market.editing => (*ptr).market.input(w as u32),
        WM_KEYDOWN if (*ptr).tab == 4 && (*ptr).market.editing => {}
        WM_KEYDOWN => match w as u16 {
            VK_LEFT => (*ptr).turn(-1),
            VK_RIGHT => (*ptr).turn(1),
            VK_ESCAPE => {
                ShowWindow(h, SW_HIDE);
            }
            VK_SPACE => {
                let mut s = (*ptr).shared.lock().unwrap();
                s.paused = !s.paused;
            }
            _ => {}
        },
        WM_CLOSE => {
            ShowWindow(h, SW_HIDE);
            return 0;
        }
        WM_SHOWWINDOW | WM_SIZE => {
            InvalidateRect(h, null(), 0);
            let visible = if msg == WM_SHOWWINDOW {
                w != 0
            } else {
                w != SIZE_MINIMIZED as usize && IsWindowVisible(h) != 0
            };
            (*ptr).shared.lock().unwrap().visible = visible;
            if visible {
                SetTimer(h, 1, 67, None);
                SetTimer(h, 2, 1000, None);
            } else {
                KillTimer(h, 1);
                KillTimer(h, 2);
            }
            return DefWindowProcW(h, msg, w, l);
        }
        WM_DESTROY => {
            tray(h, NIM_DELETE);
            PostQuitMessage(0);
            return 0;
        }
        m if m == WM_APP + 2 => match l as u32 {
            WM_LBUTTONUP => show(h),
            WM_RBUTTONUP => {
                let menu = CreatePopupMenu();
                let paused = (*ptr).shared.lock().unwrap().paused;
                for (id, name) in [
                    (1, "Ouvrir RGB Nexus"),
                    (2, if paused { "Reprendre" } else { "Pause" }),
                    (3, "Effet suivant"),
                    (4, "Quitter"),
                ] {
                    AppendMenuW(menu, MF_STRING, id, wide(tr(name)).as_ptr());
                }
                let mut pt = zeroed();
                GetCursorPos(&mut pt);
                SetForegroundWindow(h);
                let id = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_RIGHTBUTTON,
                    pt.x,
                    pt.y,
                    0,
                    h,
                    null(),
                );
                DestroyMenu(menu);
                match id {
                    1 => show(h),
                    2 => (*ptr).shared.lock().unwrap().paused = !paused,
                    3 => {
                        let app = &mut *ptr;
                        let mut s = app.shared.lock().unwrap();
                        let ids = app.ids(&s.p);
                        if !ids.is_empty() {
                            let next = ids
                                .iter()
                                .position(|&i| app.selected_id(&s.p, i))
                                .map_or(0, |i| (i + 1) % ids.len());
                            app.choose(&mut s.p, ids[next]);
                            app.page = next / app.layout.count();
                            s.paused = false;
                        }
                        drop(s);
                        (*ptr).save();
                    }
                    4 => {
                        DestroyWindow(h);
                        return 0;
                    }
                    _ => {}
                }
            }
            _ => {}
        },
        _ => return DefWindowProcW(h, msg, w, l),
    }
    InvalidateRect(h, null(), 0);
    0
}
#[cfg(not(nexus_slint))]
fn ensure_chroma() {
    use std::os::windows::process::CommandExt;
    let Some(root) = std::env::var_os("SystemRoot") else {
        return;
    };
    let system = PathBuf::from(root).join("System32");
    if system.join("RzChromaSDK64.dll").is_file() {
        return;
    }
    thread::spawn(move || {
        let result =
            std::process::Command::new(system.join("WindowsPowerShell/v1.0/powershell.exe"))
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    include_str!("../../../service/chroma.ps1"),
                ])
                .creation_flags(0x08000000)
                .output();
        if !result.is_ok_and(|o| o.status.success()) || !system.join("RzChromaSDK64.dll").is_file()
        {
            unsafe {
                MessageBoxW(
                    null_mut(),
                    wide(tr(
                        "SDK Razer non installé. Relancez RGB Nexus pour réessayer.",
                    ))
                    .as_ptr(),
                    wide("RGB Nexus · Razer Chroma").as_ptr(),
                    MB_ICONWARNING,
                );
            }
        }
    });
}
#[cfg(not(nexus_slint))]
pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let class = wide("RgbHubNativeDesktop");
        let existing = FindWindowW(class.as_ptr(), null());
        if !existing.is_null() {
            if !std::env::args().any(|a| a == "--tray") {
                show(existing);
            }
            return;
        }
        let portable = std::env::current_exe()
            .ok()
            .filter(|p| p.with_file_name("portable.flag").is_file());
        let mut bridge = if let Some(path) = portable {
            if super::status().is_none() {
                std::process::Command::new(path.with_file_name("RGB Bridge.exe"))
                    .spawn()
                    .ok()
            } else {
                None
            }
        } else {
            ensure_chroma();
            None
        };
        let instance = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = zeroed();
        wc.lpfnWndProc = Some(proc);
        wc.hIcon = logo();
        wc.hInstance = instance;
        wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        let style = WS_OVERLAPPEDWINDOW;
        let scale = (GetSystemMetrics(SM_CYSCREEN) as f32 / 810.)
            .min(GetSystemMetrics(SM_CXSCREEN) as f32 / 1200.)
            .min(GetDpiForSystem() as f32 / 96.);
        let mut r = RECT {
            left: 0,
            top: 0,
            right: (W as f32 * scale) as i32,
            bottom: (H as f32 * scale) as i32,
        };
        AdjustWindowRect(&mut r, style, 0);
        let h = CreateWindowExW(
            0,
            class.as_ptr(),
            wide("RGB Nexus").as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            r.right - r.left,
            r.bottom - r.top,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if h.is_null() {
            return;
        }
        let dark = 1i32;
        DwmSetWindowAttribute(h, 20, &dark as *const _ as _, 4);
        let mut app = Box::new(App::new());
        SetWindowLongPtrW(h, GWLP_USERDATA, &mut *app as *mut App as isize);
        SendMessageW(h, WM_SIZE, SIZE_RESTORED as usize, 0);
        tray(h, NIM_ADD);
        if std::env::args().any(|a| a == "--tray") {
            app.shared.lock().unwrap().visible = false;
        } else {
            ShowWindow(h, SW_SHOW);
        }
        let mut m = zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        if let Some(child) = bridge.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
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
