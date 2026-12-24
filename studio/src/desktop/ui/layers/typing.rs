//! Direct navigation to a keyboard layer. This never grants input access.
use super::*;

pub(in super::super) const TYPING_Y: i32 = 144;

pub(super) const GROUPS: [(&str, std::ops::Range<usize>); 6] = [
    ("Classiques", 0..15),
    ("Ondes", 15..25),
    ("Formes", 25..35),
    ("Traînées", 35..45),
    ("Nature", 45..55),
    ("Numérique", 55..65),
];

pub(super) fn reaction_group(kind: Reaction) -> usize {
    GROUPS
        .iter()
        .position(|(_, range)| range.contains(&(kind as usize)))
        .expect("every reaction has a category")
}

fn target(layers: &[Layer], selected: usize) -> Option<usize> {
    let keyboard = |layer: &Layer| matches!(layer.source, Source::Reactive(_));
    if layers.get(selected).is_some_and(keyboard) {
        return Some(selected);
    }
    layers
        .iter()
        .rposition(|l| keyboard(l) && l.visible && l.opacity > 0)
        .or_else(|| layers.iter().rposition(keyboard))
}

// Use an actual LED in the layer's mask. The engine may have released its
// preview geometry while the user was on another tab.
fn test_point(p: &Profile, layer: &Layer, tiles: &[workspace::Tile]) -> Option<[u16; 2]> {
    let zone = match &layer.zone {
        Some(name) => Some(p.scene.zones.named.get(name)?),
        None => None,
    };
    tiles
        .iter()
        .enumerate()
        .filter(|(i, _)| p.scene.items.get(*i).is_some_and(|item| !item.hidden))
        .flat_map(|(i, tile)| {
            tile.samples
                .iter()
                .enumerate()
                .filter_map(move |(led, sample)| {
                    if zone.is_some_and(|members| !members.contains(&(i, led))) {
                        return None;
                    }
                    let [x, y] = sample.center;
                    let distance = (i32::from(x) - 160).pow(2) + (i32::from(y) - 100).pow(2);
                    Some((
                        (p.scene.items[i].shape != scene::Shape::Keys, distance),
                        sample.center,
                    ))
                })
        })
        .min_by_key(|(score, _)| *score)
        .map(|(_, point)| point)
}

impl App {
    pub(in super::super) fn open_typing(&mut self) {
        if self.editing_stage() {
            self.leave_stage();
        }
        self.end_calibration();
        self.picker = None;
        self.palette.active = false;
        self.layer_settings = false;
        self.hover = -1;
        self.tab = 0;

        let shared = self.shared.clone();
        let mut g = shared.lock().unwrap();
        let index = match target(&g.p.mix.layers, self.layers.selected) {
            Some(index) => index,
            None if g.p.mix.layers.len() < MAX_LAYERS => {
                let mix = Arc::make_mut(&mut g.p.mix);
                mix.layers.push(Layer {
                    source: Source::Reactive(Reaction::Typing),
                    blend: Blend::Add,
                    ..Default::default()
                });
                mix.layers.len() - 1
            }
            None => {
                self.focus_layer(MAX_LAYERS - 1);
                self.layers.import_error =
                    Some(format!("{} · {MAX_LAYERS}/{MAX_LAYERS}", tr("Calques")));
                return;
            }
        };
        g.p.solo = false;
        g.preview_scene = true;
        self.focus_layer(index);
        self.layers.view = View::Interactive;
        drop(g);
        self.test_reaction();
    }

    pub(super) fn test_reaction(&self) {
        let mut g = self.shared.lock().unwrap();
        let index = self.layers.index(&g.p);
        let layer = &g.p.mix.layers[index];
        if !layer.visible
            || layer.opacity == 0
            || g.paused
            || g.wled_active
            || g.game_frame.is_some()
            || g.suspended
        {
            return;
        }
        let point = if g.tiles.len() == g.p.scene.items.len() {
            test_point(&g.p, layer, &g.tiles)
        } else {
            let mut points = models::centers(&self.keys, &g.p);
            let tiles = workspace::compile(&g.p.scene, &g.surfaces, &g.rig.boards, &mut points);
            test_point(&g.p, layer, &tiles)
        };
        if let Some(point) = point {
            g.pulses.push(Instant::now(), point);
        }
    }

    pub(in super::super) fn typing_active(&self, p: &Profile) -> bool {
        self.tab == 0
            && self.layers.open
            && self.layers.view == View::Interactive
            && !self.palette.active
            && matches!(
                p.mix.layers[self.layers.index(p)].source,
                Source::Reactive(_)
            )
    }

    pub(in super::super) fn draw_typing_shortcut(&self, c: &Canvas, p: &Profile) {
        let y = TYPING_Y;
        let kind = target(&p.mix.layers, self.layers.selected)
            .and_then(|i| Interactive::from_source(&p.mix.layers[i].source));
        let active = self.typing_active(p);
        let ink = if active { MINT } else { DIM };
        if active {
            c.rect(10, y, 170, 44, 14, 0x203b37);
            c.rect(10, y + 8, 4, 28, 5, MINT);
        }
        // Three keycaps and the raised center key mirror the keyboard controls.
        for (dx, dy) in [(0, 0), (7, 0), (14, 0), (7, -8)] {
            c.rect(
                29 + dx,
                y + 23 + dy,
                6,
                6,
                3,
                if dy < 0 { MINT } else { ink },
            );
        }
        let subtitle = kind.filter(|k| *k != Interactive::Keyboard(Reaction::Typing));
        if let Some(effect) = subtitle {
            c.text(56, y + 2, 102, 22, 17, ink, "Frappe", false);
            c.text(56, y + 22, 108, 18, 12, DIM, effect.name(), false);
        } else {
            c.label(56, y + 5, 102, 17, ink, "Frappe");
        }
        if self.keyboard_enabled {
            c.rect(162, y + 19, 7, 7, 7, MINT);
        }
        if self.screen_enabled {
            let top = self.layout.h - 115;
            c.rect(24, top + 14, 6, 6, 6, MINT);
            c.text(37, top, 145, 34, 13, DIM, "Capture d’écran", false);
        }
    }
}
