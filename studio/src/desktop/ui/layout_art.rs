//! Visual controls for Layout. Drawing never changes the hardware mapping.
use super::*;

pub(super) fn mix(a: u32, b: u32, t: u32) -> u32 {
    let channel = |shift: u32| (((a >> shift) & 255) * (100 - t) + ((b >> shift) & 255) * t) / 100;
    channel(16) << 16 | channel(8) << 8 | channel(0)
}

pub(super) fn action(c: &Canvas, x: i32, y: i32, w: i32, text: &str, on: bool) {
    c.rect(x, y, w, 36, 14, if on { 0x2b685b } else { 0x323944 });
    c.rect(
        x + 1,
        y + 1,
        w - 2,
        34,
        12,
        if on { 0x193b35 } else { 0x222832 },
    );
    c.text(
        x,
        y,
        w,
        36,
        14,
        if on { MINT } else { 0xdde4ef },
        text,
        true,
    );
}

pub(super) fn tabs(c: &Canvas, scene: bool) {
    c.rect(504, 16, 324, 42, 18, 0x080c11);
    for (i, label) in ["Clavier", "Scène 2D"].iter().enumerate() {
        let x = 508 + 158 * i as i32;
        let active = scene == (i == 1);
        if active {
            c.rect(x, 20, 158, 34, 13, 0x203c37);
        }
        c.text(
            x,
            20,
            158,
            34,
            15,
            if active { MINT } else { DIM },
            label,
            true,
        );
    }
}

fn selector(c: &Canvas, x: i32, width: i32, name: &str, value: &str) {
    c.rect(x, 371, width, 64, 18, 0x2c333e);
    c.rect(x + 1, 372, width - 2, 62, 16, 0x191e26);
    c.text(x + 16, 377, width - 52, 20, 12, DIM, name, false);
    c.text(x + 16, 397, width - 52, 29, 16, WHITE, value, false);
    c.text(x + width - 39, 384, 28, 34, 18, DIM, "⌄", true);
}

pub(super) fn controls(c: &Canvas, p: &Profile, n: usize) {
    selector(c, 215, 338, "Modèle", &models::title(&p.model));
    selector(
        c,
        565,
        510,
        "Disposition des touches",
        &board_name(&p.keyboard),
    );
    c.rect(215, 450, 860, 126, 22, PANEL);
    c.label(231, 458, 543, 16, WHITE, "Position des touches");
    c.text(
        811,
        458,
        244,
        32,
        14,
        if n > 0 { MINT } else { DIM },
        &format!("{} : {n}", tr("Touches sélectionnées")),
        true,
    );
    action(c, 231, 495, 158, "Grille de 5 px", p.snap);
    action(c, 400, 495, 187, "Aligner en ligne", false);
    action(c, 598, 495, 192, "Aligner en colonne", false);
    action(c, 920, 495, 139, "Réinitialiser", false);
    c.label(
        231,
        537,
        825,
        14,
        DIM,
        "Glisse une touche pour déplacer son point lumineux. Ctrl + clic pour grouper les touches.",
    );
    c.rect(215, 589, 860, 66, 21, PANEL);
}

// Reserve the bevel and about 0.7 em per semibold character. Count glyphs
// rather than UTF-8 bytes so accents don't shrink a short legend.
pub(super) fn legend_size(label: &str, width: i32) -> i32 {
    let count = label.chars().count().max(1) as i32;
    let preferred = if count > 4 || width < 32 { 11 } else { 14 };
    ((width - 4) * 10 / (7 * count)).clamp(8, preferred)
}

pub(super) fn keycap(
    c: &Canvas,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    led: [u8; 3],
    selected: bool,
    label: &str,
) {
    let light = tone(led, 1.);
    let edge = if selected {
        MINT
    } else {
        mix(0x394252, light, 37)
    };
    let face = if selected {
        0x22483f
    } else {
        mix(0x1d232d, light, 10)
    };
    c.rect(x, y + 2, w, h, 10, 0x06080c);
    c.rect(x, y, w, h, 10, edge);
    let border = if selected { 2 } else { 1 };
    c.rect(
        x + border,
        y + border,
        w - 2 * border,
        h - 2 * border,
        8,
        face,
    );
    c.literal_text(
        x + 1,
        y,
        w - 2,
        h - 4,
        legend_size(label, w),
        if selected { MINT } else { WHITE },
        label,
        true,
    );
    let bar = (w - 12).clamp(7, 48);
    c.rect(x + (w - bar) / 2, y + h - 6, bar, 3, 3, light);
}
