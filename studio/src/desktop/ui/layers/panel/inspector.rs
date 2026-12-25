use super::*;

impl Panel<'_> {
    fn slider(&mut self, x: i32, y: i32, key: Slider, value: i32) {
        self.track(x, y, 230, key, value);
    }

    pub(super) fn track(&mut self, x: i32, y: i32, width: i32, key: Slider, value: i32) {
        self.target(
            (x - 5, y - 12, width + 10, 26),
            Action::Slide(Track { key, x, width }),
        );
        let Some(c) = self.canvas else { return };
        let (label, unit) = match key {
            Slider::Opacity => ("Opacité", "%"),
            Slider::Intensity => ("Intensité", "%"),
            Slider::Speed => ("Vitesse", "%"),
            Slider::Fade => ("Fondu global", "ms"),
            Slider::Fps => ("Cadence", tr("im/s")),
            Slider::Smoothing => ("Lissage", "%"),
            Slider::Region(k) => (["Gauche", "Haut", "Largeur", "Hauteur"][k], "%"),
        };
        let (min, max) = key.range();
        let dx = ((value - min) * width + (max - min) / 2) / (max - min);
        let value_width = width.min(230) / 3 + 4;
        c.text(x, y - 37, width - value_width, 23, 14, WHITE, label, false);
        c.text(
            x + width - value_width,
            y - 37,
            value_width,
            23,
            13,
            MINT,
            &format!("{value} {unit}"),
            true,
        );
        c.rect(x, y - 2, width, 4, 4, 0x3a4655);
        if dx > 0 {
            c.rect(x, y - 2, dx, 4, 4, MINT);
        }
        c.rect(x + dx - 6, y - 6, 12, 12, 12, WHITE);
    }

    fn dropdown(
        &mut self,
        x: i32,
        y: i32,
        label: &str,
        view: View,
        editor: &Layers,
        warning: bool,
    ) {
        let active = editor.view == view;
        self.target((x, y, 230, 36), Action::Browse(view));
        if let Some(c) = self.canvas {
            c.rect(x, y, 230, 36, 11, if active { ACTIVE } else { CONTROL });
            let ink = if warning {
                WARNING
            } else if active {
                MINT
            } else {
                WHITE
            };
            c.text(x + 11, y, 190, 36, 14, ink, label, false);
            c.text(x + 200, y, 26, 36, 17, ink, "⌄", true);
        }
    }

    fn solid(&mut self, x: i32, color: [u8; 3], editor: &Layers) {
        for (i, &swatch) in COLORS.iter().enumerate() {
            let a = x + (i % 6) as i32 * 39;
            let y = 211 + (i / 6) as i32 * 30;
            self.target((a, y, 35, 25), Action::Source(Source::Solid(rgb(swatch))));
            if let Some(c) = self.canvas {
                if rgb(swatch) == color {
                    c.rect(a, y, 35, 25, 11, WHITE);
                    c.rect(a + 1, y + 1, 33, 23, 10, BG);
                }
                c.rect(a + 3, y + 3, 29, 19, 7, swatch);
            }
        }
        self.target((x, 273, 230, 32), Action::Input(Field::Hex));
        if let Some(c) = self.canvas {
            let focus = editor.input == Some(Field::Hex);
            let value = tone(color, 1.);
            let text = if focus {
                format!("#{}│", editor.hex)
            } else {
                format!("#{value:06X}")
            };
            c.rect(x, 273, 230, 32, 10, if focus { MINT } else { 0x353d49 });
            c.rect(x + 1, 274, 228, 30, 9, BG);
            c.rect(x + 9, 280, 26, 18, 6, value);
            c.text(x + 42, 273, 93, 32, 14, WHITE, &text, false);
            c.text(x + 138, 273, 84, 32, 12, DIM, "#RRGGBB", true);
        }
    }

    fn source(&mut self, x: i32, p: &Profile, editor: &Layers, layer: &Layer) {
        let current = &layer.source;
        let solid = if let Source::Solid(color) = current {
            *color
        } else {
            rgb(MINT)
        };
        let options = [
            (0, 48, "Base", Source::Base),
            (52, 46, "Fixe", Source::Solid(solid)),
            (156, 74, "Dégradé", Source::Gradient),
        ];
        for (dx, w, label, source) in options {
            let active = current == &source;
            self.button(
                (x + dx, 169, w, 33),
                label,
                Action::Source(source),
                active,
                true,
            );
        }
        self.button(
            (x + 102, 169, 50, 33),
            "Effet",
            Action::Browse(View::Effects),
            editor.view == View::Effects
                || matches!(
                    current,
                    Source::Native(_)
                        | Source::Script { .. }
                        | Source::Reactive(_)
                        | Source::Screen(_)
                ),
            true,
        );
        match current {
            Source::Solid(color) => self.solid(x, *color, editor),
            Source::Native(id) => {
                self.dropdown(x, 215, &effect_name(id), View::Effects, editor, false);
                self.slider(x, 292, Slider::Speed, layer.speed.into());
            }
            Source::Script { .. } | Source::Reactive(_) | Source::Screen(_) => {
                let row = self.script(layer);
                let (title, settings) = match current {
                    Source::Script { id, .. } => (
                        row.map_or(id.as_str(), |r| r.title.as_str()),
                        Action::Settings,
                    ),
                    _ => (
                        Interactive::from_source(current).unwrap().name(),
                        Action::Browse(View::Interactive),
                    ),
                };
                let failed = self.layer_error(editor.index(p), layer, row).is_some();
                self.dropdown(x, 215, title, View::Effects, editor, failed);
                if let Source::Screen(screen) = current {
                    self.screen_summary(x, screen);
                } else {
                    self.slider(x, 292, Slider::Speed, layer.speed.into());
                }
                self.button(
                    (x, 315, 112, 36),
                    "Réglages",
                    settings,
                    editor.view == View::Interactive,
                    true,
                );
                self.button(
                    (x + 118, 315, 112, 36),
                    "Palette",
                    Action::Palette,
                    layer.palette.is_some(),
                    true,
                );
                return;
            }
            Source::Gradient => {
                if let Some(c) = self.canvas {
                    if let Some(palette) = active_palette(layer) {
                        c.text(x, 210, 230, 32, 15, WHITE, &palette.name, false);
                        ribbon(c, (x, 248, 230, 42), palette);
                        for stop in &palette.stops {
                            let a = x + (stop.at as i32 * 229 / 1000);
                            c.rect(a - 4, 285, 9, 12, 5, WHITE);
                            c.rect(a - 3, 286, 7, 10, 4, tone(stop.color, 1.));
                        }
                    }
                }
            }
            Source::Base => {
                if let Some(c) = self.canvas {
                    c.text(x, 213, 230, 25, 13, DIM, "Effet actuel", false);
                    let title = match p.mode {
                        0 => effect_name(EFFECTS[p.effect].id),
                        1 => format!("#{:06X}", p.fixed),
                        _ => p.script.clone(),
                    };
                    c.text(x, 238, 230, 31, 16, WHITE, &title, false);
                }
                self.button(
                    (x, 271, 230, 36),
                    "Modifier la base",
                    Action::EditBase,
                    false,
                    true,
                );
            }
        }
        self.target((x, 315, 230, 36), Action::Palette);
        if let Some(c) = self.canvas {
            c.rect(x, 315, 230, 36, 11, CONTROL);
            if let Some(palette) = active_palette(layer) {
                ribbon(c, (x + 9, 325, 42, 16), palette);
                c.text(x + 56, 315, 166, 36, 13, WHITE, "Modifier la palette", true);
            } else {
                c.text(
                    x,
                    315,
                    230,
                    36,
                    14,
                    MINT,
                    &format!("+  {}", tr("Palette")),
                    true,
                );
            }
        }
    }

    pub(super) fn inspector(&mut self, layout: Layout, p: &Profile, editor: &Layers) {
        let left = layout.panel();
        let x = left + 14;
        let index = editor.index(p);
        let layer = &p.mix.layers[index];
        let active = p.scene.enabled;
        let (zone, missing) = mask(p, layer);
        self.target((left, 76, 258, 47), Action::Output);
        if !p.is_manual()
            && editor.view == View::Interactive
            && matches!(layer.source, Source::Reactive(_))
        {
            if let Some(c) = self.canvas {
                modes::draw_canvas_output(c, left, active);
                c.rect(left, 135, 258, 335, 18, PANEL);
                c.label(x, 150, 230, 17, WHITE, "Calque de frappe");
                c.rect(x, 243, 230, 1, 0, 0x303743);
            }
            self.button(
                (x, 190, 230, 36),
                if layer.visible {
                    "Désactiver le calque"
                } else {
                    "Activer le calque"
                },
                Action::Show(index),
                !layer.visible,
                true,
            );
            self.slider(x, 301, Slider::Speed, layer.speed.into());
            self.slider(x, 371, Slider::Intensity, layer.opacity.into());
            self.button(
                (x, 411, 230, 36),
                "Palette",
                Action::Palette,
                layer.palette.is_some(),
                true,
            );
            return;
        }
        if let Some(c) = self.canvas {
            modes::draw_canvas_output(c, left, active);
            c.rect(left, 135, 258, 448, 18, PANEL);
            c.text(x, 137, 160, 29, 14, WHITE, "Source", false);
            c.text(
                x + 168,
                137,
                62,
                29,
                13,
                DIM,
                &format!("#{:02}", index + 1),
                true,
            );
            c.rect(x, 362, 230, 1, 0, 0x303743);
            c.text(
                x,
                365,
                230,
                28,
                14,
                if missing { WARNING } else { WHITE },
                if missing { "Zone absente" } else { "Zone" },
                false,
            );
            c.text(x, 498, 230, 28, 14, WHITE, "Fusion", false);
            c.rect(left, 595, 258, 105, 18, PANEL);
            c.text(x, 666, 90, 22, 12, DIM, "0 ms", false);
            c.text(x + 178, 666, 52, 22, 12, DIM, "5 s", true);
        }
        self.source(x, p, editor, layer);
        self.dropdown(x, 394, zone, View::Zones, editor, missing);
        self.slider(x, 479, Slider::Opacity, layer.opacity.into());
        for (k, blend) in [Blend::Normal, Blend::Add, Blend::Multiply]
            .into_iter()
            .enumerate()
        {
            self.button(
                (x + k as i32 * 78, 531, 74, 34),
                blend_name(blend),
                Action::Blend(blend),
                layer.blend == blend,
                true,
            );
        }
        self.slider(x, 651, Slider::Fade, p.mix.fade_ms as i32);
    }
}
