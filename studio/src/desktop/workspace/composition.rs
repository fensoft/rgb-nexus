//! Compile per-LED masks once when the rig, scene or stack changes. The same
//! composed buffer drives Studio, the hardware packet and the keyboard view.
use super::*;
use compositor::{Layer, Mix, Program, Source, Transition};

#[cfg(test)]
mod tests;

pub(in crate::desktop) struct Plan {
    program: Option<Program>,
    keyboard_preview: Option<Program>,
    masks: Vec<u16>,
    paint: Vec<(std::ops::Range<usize>, [u8; 3])>,
    aliases: Vec<usize>,
    // Legacy, canvas, optional backdrop, then extra address colors sharing
    // a single sample. Resizing one section must not cancel another's fade.
    pub(in crate::desktop) ends: [usize; 3],
    skip: usize,
    pub(in crate::desktop) animated: bool,
    pub(in crate::desktop) scripts: Option<Mix>,
    pub(in crate::desktop) layer_count: usize,
    pub(in crate::desktop) reactions: Vec<(usize, compositor::Reaction, u16)>,
    pub(in crate::desktop) screens: Vec<(usize, compositor::Screen)>,
    pub(in crate::desktop) needs_base: bool,
    pub(in crate::desktop) screen_base_active: bool,
}

impl Plan {
    /// Simulated sites are useful only while visible. An unrelated online
    /// device must not keep a masked screen/keyboard reader running.
    pub(in crate::desktop) fn retain_active(
        &mut self,
        mix: &Mix,
        scene: &Scene,
        tiles: &[Tile],
        preview: bool,
    ) {
        // With no devices the UI draws the model keys, not scene tiles.
        // Keep this pass separate: previewing must not change legacy packets.
        if preview && scene.items.is_empty() && !scene.enabled && self.ends[0] > 0 {
            let mut keyboard = mix.clone();
            for (slot, layer) in keyboard.layers.iter_mut().enumerate() {
                layer.visible &= layer.zone.is_none() && layer.opacity > 0;
                match layer.source {
                    Source::Reactive(kind) if layer.visible => {
                        self.reactions.push((slot, kind, layer.speed));
                    }
                    Source::Base => {}
                    _ => layer.visible = false,
                }
            }
            if !self.reactions.is_empty() {
                self.keyboard_preview = Some(Program::new(&keyboard));
                self.animated = true;
            }
        }
        let eligible = |i: usize, led: usize| {
            tiles.get(i).is_some_and(|tile| {
                tile.gain > 0
                    && led < tile.samples.len()
                    && (scene.enabled && tile.target.is_some() || preview && !scene.items[i].hidden)
            })
        };
        let used = |slot: usize| match &mix.layers[slot].zone {
            None => (0..tiles.len()).any(|i| eligible(i, 0)),
            Some(zone) => scene
                .zones
                .named
                .get(zone)
                .is_some_and(|set| set.iter().any(|&(i, k)| eligible(i, k))),
        };
        // A configured zone isn't necessarily visible: keep the display
        // reader off unless a base layer can reach a live or previewed site.
        // Legacy keyboard packets and previews don't have a scene tile.
        let legacy = !scene.enabled && self.ends[0] > 0;
        self.screen_base_active = mix
            .layers
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, l)| l.visible && l.opacity > 0)
            .take_while(|(_, l)| {
                matches!(l.source, Source::Base)
                    || l.zone.is_some()
                    || l.opacity < 100
                    || l.blend != compositor::Blend::Normal
            })
            .any(|(slot, l)| {
                matches!(l.source, Source::Base) && (used(slot) || legacy && l.zone.is_none())
            });
        self.reactions.retain(|(slot, _, _)| {
            used(*slot) || (preview && scene.items.is_empty() && mix.layers[*slot].zone.is_none())
        });
        self.screens.retain(|(slot, _)| used(*slot));
        if let Some(scripts) = &mut self.scripts {
            for (slot, layer) in scripts.layers.iter_mut().enumerate() {
                if matches!(&layer.source, Source::Script { id, .. } if screen_effects::is_screen(id))
                {
                    layer.visible &= used(slot);
                }
            }
        }
    }

    pub(in crate::desktop) fn new(
        mix: &Mix,
        scene: &Scene,
        tiles: &mut [Tile],
        legacy: usize,
        count: usize,
    ) -> Self {
        let program = (mix.layers != [Layer::default()]).then(|| Program::new(mix));
        let mut scripts = None;
        let mut reactions = Vec::new();
        let mut screens = Vec::new();
        if (scene.enabled || !tiles.is_empty())
            && mix.layers.iter().any(|l| {
                matches!(
                    l.source,
                    Source::Script { .. } | Source::Reactive(_) | Source::Screen(_)
                )
            })
        {
            let mut workers = mix.clone();
            // Leave indices intact for blending, but do not spin up a VM for
            // a zone that currently has no addressable points.
            for (i, layer) in workers.layers.iter_mut().enumerate() {
                if let Some(zone) = &layer.zone {
                    layer.visible &= scene.zones.named.get(zone).is_some_and(|members| {
                        members
                            .iter()
                            .any(|&(i, k)| tiles.get(i).is_some_and(|t| k < t.samples.len()))
                    });
                }
                if layer.visible && layer.opacity > 0 {
                    match &layer.source {
                        Source::Reactive(kind) => reactions.push((i, *kind, layer.speed)),
                        Source::Screen(config) => screens.push((i, config.clone())),
                        _ => {}
                    }
                }
            }
            if workers
                .layers
                .iter()
                .any(|l| l.visible && l.opacity > 0 && matches!(l.source, Source::Script { .. }))
            {
                scripts = Some(workers);
            }
        }
        let needs_base = !scene.enabled
            || mix
                .layers
                .iter()
                .any(|l| l.visible && l.opacity > 0 && matches!(l.source, Source::Base));
        let animated = scripts.is_some()
            || !screens.is_empty()
            || !reactions.is_empty()
            || mix
                .layers
                .iter()
                .any(|l| l.visible && l.opacity > 0 && matches!(l.source, Source::Native(_)));
        let mut masks = program
            .as_ref()
            .map_or_else(Vec::new, |p| vec![p.mask(&scene.zones, None); count]);
        let mut aliases = Vec::new();
        let mut paint = Vec::new();
        let mut canvas_end = legacy;
        for (i, tile) in tiles.iter_mut().enumerate() {
            let mut last = None;
            for (led, sample) in tile.samples.iter_mut().enumerate() {
                let start = sample.start;
                canvas_end = canvas_end.max(start + sample.len);
                // A point-shaped device samples the base once but each address
                // can have its own paint and mask. Don't add script iterations.
                if last == Some(start) {
                    sample.start = count + aliases.len();
                    aliases.push(start);
                    if program.is_some() {
                        masks.push(0);
                    }
                }
                last = Some(start);
                let range = sample.start..sample.start + sample.len;
                if let Some(p) = &program {
                    masks[range.clone()].fill(p.mask(&scene.zones, Some((i, led))));
                }
                if let Some(color) = sample.paint.take() {
                    paint.push((range, color));
                }
            }
        }
        Self {
            layer_count: mix.layers.len(),
            reactions,
            screens,
            scripts,
            needs_base,
            screen_base_active: false,
            ends: [legacy, canvas_end, count],
            program,
            keyboard_preview: None,
            masks,
            paint,
            aliases,
            skip: if scene.enabled { 0 } else { legacy },
            animated,
        }
    }

    pub(in crate::desktop) fn render_keyboard_preview(
        &self,
        points: &models::Points,
        frame: &mut [[u8; 3]],
        frames: &inputs::LayerFrames,
        level: i32,
    ) {
        let Some(program) = &self.keyboard_preview else {
            return;
        };
        for (i, (color, &point)) in frame.iter_mut().zip(points).enumerate() {
            *color = program.pixel_with(u16::MAX, *color, 0., i, point, |slot| {
                let mut rgb = *frames.colors.get(slot)?.as_ref()?.get(i)?;
                brightness(std::slice::from_mut(&mut rgb), level);
                Some(rgb)
            });
        }
    }

    pub(in crate::desktop) fn render(
        &self,
        points: &models::Points,
        frame: &mut models::Preview,
        clock: f32,
    ) {
        self.render_with(points, frame, clock, &inputs::LayerFrames::default());
    }

    pub(in crate::desktop) fn render_with(
        &self,
        points: &models::Points,
        frame: &mut models::Preview,
        clock: f32,
        scripts: &inputs::LayerFrames,
    ) {
        self.render_preview(points, frame, clock, scripts, false);
    }

    pub(in crate::desktop) fn render_preview(
        &self,
        points: &models::Points,
        frame: &mut models::Preview,
        clock: f32,
        scripts: &inputs::LayerFrames,
        base_only: bool,
    ) {
        if points.len() != frame.len() {
            return;
        }
        frame.reserve(self.aliases.len());
        for &source in &self.aliases {
            frame.push(frame[source]);
        }
        for (range, rgb) in &self.paint {
            frame[range.clone()].fill(*rgb);
        }
        if base_only {
            return;
        }
        if let Some(program) = &self.program {
            for (index, color) in frame.iter_mut().enumerate().skip(self.skip) {
                let k = if index < points.len() {
                    index
                } else {
                    self.aliases[index - points.len()]
                };
                *color =
                    program.pixel_with(self.masks[index], *color, clock, k, points[k], |slot| {
                        scripts.colors.get(slot)?.as_ref()?.get(k).copied()
                    });
            }
        }
    }
}

pub(in crate::desktop) fn brightness(frame: &mut [[u8; 3]], level: i32) {
    if level != 100 {
        let level = level.clamp(0, 100) as u16;
        for v in frame.as_flattened_mut() {
            *v = (*v as u16 * level / 100) as u8;
        }
    }
}

#[derive(Default)]
pub(in crate::desktop) struct Playback {
    transitions: [Transition; 4],
    previous: Option<Settings>,
}

struct Settings {
    mix: Arc<Mix>,
    scene: Arc<Scene>,
    mode: usize,
    fixed: u32,
    effect: usize,
    script: String,
}

impl Playback {
    pub(in crate::desktop) fn active(&self) -> bool {
        self.transitions.iter().any(Transition::active)
    }

    pub(in crate::desktop) fn apply(
        &mut self,
        p: &Profile,
        now: Duration,
        blocked: bool,
        frame: &mut [[u8; 3]],
        ends: [usize; 3],
    ) {
        brightness(frame, p.level);
        // Never replay a previous takeover or a frame captured before sleep.
        if blocked || p.mix.fade_ms == 0 || p.level == 0 {
            if self.previous.is_some() {
                *self = Self::default();
            }
            return;
        }
        let mut base_changed = false;
        let mut layers_changed = false;
        if let Some(old) = &mut self.previous {
            base_changed = old.mode != p.mode
                || match p.mode {
                    1 => old.fixed != p.fixed,
                    2 => old.script != p.script,
                    _ => old.effect != p.effect,
                };
            if !Arc::ptr_eq(&old.mix, p.playback_mix()) {
                layers_changed |= old.mix.layers != p.playback_mix().layers;
                old.mix = p.playback_mix().clone();
            }
            if !Arc::ptr_eq(&old.scene, &p.scene) {
                layers_changed |= old.scene.zones != p.scene.zones;
                if old.scene.enabled != p.scene.enabled {
                    self.transitions[0] = Transition::default();
                }
                old.scene = p.scene.clone();
            }
            old.mode = p.mode;
            old.fixed = p.fixed;
            old.effect = p.effect;
            if old.script != p.script {
                old.script.clone_from(&p.script);
            }
        } else {
            self.previous = Some(Settings {
                mix: p.playback_mix().clone(),
                scene: p.scene.clone(),
                mode: p.mode,
                fixed: p.fixed,
                effect: p.effect,
                script: p.script.clone(),
            });
        }
        let mut start = 0;
        for (i, end) in ends.into_iter().chain([frame.len()]).enumerate() {
            let changed = base_changed || (layers_changed && (i != 0 || p.scene.enabled));
            self.transitions[i].apply(now, p.mix.fade_ms, changed, &mut frame[start..end]);
            start = end;
        }
    }
}
