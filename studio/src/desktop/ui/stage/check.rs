//! Transient address checks. A successful write is not optical feedback.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use zones::Dot;

const STEP: Duration = Duration::from_millis(700);
const WARN: u32 = 0xffaa86;
type Address = (usize, usize);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Flag {
    Missing,
    Wrong,
}

struct Sweep {
    item: usize,
    since: Instant,
    physical: bool,
}

#[derive(Default)]
pub(super) struct Check {
    led: usize,
    hover: Option<Address>,
    sweep: Option<Sweep>,
    flags: BTreeMap<Address, Flag>,
}

#[derive(Default)]
struct Issues {
    missing: BTreeSet<usize>,
    unmapped: BTreeSet<usize>,
    duplicates: BTreeSet<usize>,
    outside: BTreeSet<usize>,
}

impl Issues {
    fn rows(&self) -> [(&'static str, &BTreeSet<usize>); 4] {
        [
            ("Manquantes", &self.missing),
            ("Non associées", &self.unmapped),
            ("Doublons", &self.duplicates),
            ("Hors plage", &self.outside),
        ]
    }

    fn contains(&self, led: usize) -> bool {
        self.rows().iter().any(|(_, row)| row.contains(&led))
    }
}

fn inspect(
    scene: &scene::Scene,
    i: usize,
    live: &[scene::Surface],
    boards: &[bindings::Board],
    keys: &[Key],
) -> Issues {
    let mut issues = Issues::default();
    let item = &scene.items[i];
    let n = item.count;
    for zone in scene.zones.named.values() {
        issues
            .outside
            .extend(zone.range((i, n)..=(i, usize::MAX)).map(|&(_, k)| k));
    }
    issues
        .outside
        .extend(scene.zones.painted(i).filter(|&k| k >= n));
    let Some(surface) = workspace::connected(item, live) else {
        return issues;
    };
    issues.missing.extend(surface.count..n);
    issues.outside.extend(n..surface.count);
    let Some(id) = surface.keyboard else {
        return issues;
    };
    let Some(board) = boards.iter().find(|b| b.t.device == id) else {
        issues.unmapped.extend(0..n);
        return issues;
    };
    let count = board.t.leds.len().max(board.t.zones);
    issues.missing.extend(count..n);
    issues.outside.extend(n..count);
    // Driver IDs can be sparse; only address-list indices are bounded by n.
    // Shared effect coordinates and overlapping user zones are legitimate.
    let mut drivers = BTreeMap::new();
    let mut assigned = BTreeMap::new();
    for (led, &(driver, _)) in board.t.leds.iter().take(n).enumerate() {
        if let Some(other) = drivers.insert(driver, led) {
            issues.duplicates.extend([other, led]);
        }
        match board.keys.get(led).copied().flatten() {
            None => {
                issues.unmapped.insert(led);
            }
            Some(key) if keys.get(key).is_none_or(|k| k.w <= 0) => {
                issues.outside.insert(led);
            }
            Some(key) => {
                if let Some(other) = assigned.insert(key, led) {
                    issues.duplicates.extend([other, led]);
                }
            }
        }
    }
    issues
}

fn visible(scene: &scene::Scene, edit: &Edit) -> Option<usize> {
    edit.primary(scene)
        .filter(|&i| !scene.items[i].hidden)
        .or_else(|| scene.items.iter().position(|item| !item.hidden))
}

#[derive(Clone, Copy)]
enum Control {
    Device(i32),
    Step(i32),
    Sweep,
    Mark(Flag),
    Next,
}

impl Check {
    fn controls(
        &self,
        c: Option<&Canvas>,
        hit: Option<(i32, i32)>,
        panel: Box2,
        addr: Address,
    ) -> Option<Control> {
        let (x, y, _, _) = panel;
        let mut action = None;
        let mut button = |dx, dy, w, text: &str, active, op| {
            let (a, b) = (x + dx, y + dy);
            if let Some(c) = c {
                layout_art::action(c, a, b, w, text, active);
            }
            if hit.is_some_and(|(x, y)| inside((a, b, w, 36), x, y)) {
                action = Some(op);
            }
        };
        for (x, text, step) in [(171, "‹", -1), (210, "›", 1)] {
            button(x, 10, 34, text, false, Control::Device(step));
        }
        button(13, 73, 34, "‹", false, Control::Step(-1));
        button(139, 73, 34, "›", false, Control::Step(1));
        button(179, 73, 65, "Tester", false, Control::Step(0));
        let running = self.sweep.is_some();
        button(
            13,
            150,
            231,
            if running {
                "Arrêter le balayage"
            } else {
                "Balayage automatique"
            },
            running,
            Control::Sweep,
        );
        for (x, text, flag) in [
            (13, "Absente", Flag::Missing),
            (132, "Mal associée", Flag::Wrong),
        ] {
            button(
                x,
                423,
                112,
                text,
                self.flags.get(&addr) == Some(&flag),
                Control::Mark(flag),
            );
        }
        button(13, 493, 231, "Anomalie suivante", false, Control::Next);
        action
    }
}

fn summary(addresses: &BTreeSet<usize>) -> String {
    let mut text = addresses.len().to_string();
    if !addresses.is_empty() {
        text.push_str(" ·");
        for n in addresses.iter().take(2) {
            text.push_str(&format!(" #{}", n + 1));
        }
        if addresses.len() > 2 {
            text.push_str(" …");
        }
    }
    text
}

impl App {
    pub(super) fn check_panel(&self, c: &Canvas, p: &Profile, _view: View, panel: Box2) {
        let (left, y, w, h) = panel;
        let x = left + 13;
        c.rect(left, y, w, h, 20, PANEL);
        let Some(i) = visible(&p.scene, &self.stage.edit) else {
            c.label(x, y + 11, 230, 15, DIM, "Aucun appareil visible");
            return;
        };
        let item = &p.scene.items[i];
        let (live, boards, ready) = {
            let g = self.shared.lock().unwrap();
            (
                g.surfaces.clone(),
                g.rig.boards.clone(),
                g.test_surface(i).is_some(),
            )
        };
        let check = &self.stage.check;
        let led = check.led.min(item.count - 1);
        let issues = inspect(&p.scene, i, &live, &boards, &self.keys);
        check.controls(Some(c), None, panel, (i, led));
        c.label(
            x,
            y + 12,
            151,
            15,
            WHITE,
            &device_name(i, &p.scene, &live, &boards),
        );
        let hint = if item.custom.is_some() {
            "Aperçu seul · virtuel"
        } else if workspace::connected(item, &live).is_none() {
            "Aperçu seul · hors ligne"
        } else if !ready {
            "Aperçu seul · sortie inactive"
        } else {
            "Survole une LED pour la faire clignoter."
        };
        c.text(
            x,
            y + 46,
            232,
            21,
            12,
            if ready { MINT } else { DIM },
            hint,
            false,
        );
        c.text(
            left + 47,
            y + 73,
            92,
            36,
            14,
            MINT,
            &format!("#{}", led + 1),
            true,
        );
        let mut label = format!("LED {} / {}", led + 1, item.count);
        if let Some(key) = workspace::connected(item, &live)
            .and_then(|s| boards.iter().find(|b| Some(b.t.device) == s.keyboard))
            .and_then(|b| b.keys.get(led).copied().flatten())
            .and_then(|k| self.keys.get(k))
        {
            label.push_str(&format!("  ·  {}", key.name));
        }
        c.text(x, y + 113, 231, 21, 12, WHITE, &label, true);
        c.rect(x, y + 136, 231, 4, 3, 0x323944);
        c.rect(
            x,
            y + 136,
            ((led + 1) * 231 / item.count).max(3) as i32,
            4,
            3,
            MINT,
        );
        for offset in [201, 358] {
            c.rect(x, y + offset, 231, 1, 0, 0x303844);
        }
        c.label(x, y + 209, 231, 15, WHITE, "Contrôle des adresses");
        for (row, (label, values)) in issues.rows().into_iter().enumerate() {
            let dy = y + 242 + row as i32 * 27;
            c.text(x, dy, 100, 25, 13, DIM, label, false);
            c.text(
                x + 103,
                dy,
                128,
                25,
                12,
                if values.is_empty() { MINT } else { WARN },
                &summary(values),
                false,
            );
        }
        c.label(x, y + 363, 231, 15, WHITE, "Observations visuelles");
        c.text(
            x,
            y + 392,
            231,
            22,
            12,
            DIM,
            "Marque les écarts observés.",
            false,
        );
        let flagged: BTreeSet<_> = check
            .flags
            .range((i, 0)..(i, item.count))
            .map(|(&(_, k), _)| k)
            .collect();
        c.text(x, y + 463, 100, 25, 13, DIM, "Signalements", false);
        c.text(
            x + 103,
            y + 463,
            128,
            25,
            12,
            if flagged.is_empty() { DIM } else { WARN },
            &summary(&flagged),
            false,
        );
        c.text(
            x,
            y + 535,
            231,
            25,
            12,
            DIM,
            "Zoom pour voir plus de numéros.",
            true,
        );
    }

    pub(super) fn check_overlay(&self, c: &Canvas, p: &Profile, view: View) {
        let Some(i) = visible(&p.scene, &self.stage.edit) else {
            return;
        };
        let check = &self.stage.check;
        let focus = (i, check.led.min(p.scene.items[i].count - 1));
        let dots = self.zone_dots(p, view);
        // Reserve space in screen coordinates. Zoom reveals progressively
        // more labels, without emitting thousands of overlapping text nodes.
        let (left, top, w, h) = view.clip;
        let cols = (w / 4 + 16) as usize;
        let mut occupied = vec![false; cols * (h / 4 + 12) as usize];
        let mut labels = 0;
        let mut draw = |&Dot(addr, (x, y)): &Dot| {
            if labels >= 512 {
                return;
            }
            let selected = addr == focus;
            let warned = check.flags.contains_key(&addr);
            let width = match addr.1 + 1 {
                1..=99 => 20,
                100..=999 => 27,
                _ => 34,
            };
            let col = ((x - left + 24 - width / 2) / 4) as usize;
            let row = ((y - top + 8) / 4) as usize;
            let range = |r: usize| {
                let start = r * cols + col;
                start..start + (width as usize).div_ceil(4) + 1
            };
            if (row..row + 5).any(|r| occupied[range(r)].contains(&true)) {
                return;
            }
            for r in row..row + 5 {
                occupied[range(r)].fill(true);
            }
            let bg = if warned {
                WARN
            } else if selected {
                MINT
            } else {
                0x121921
            };
            let fg = if selected || warned { BG } else { WHITE };
            c.rect(x - width / 2, y - 9, width, 18, 8, bg);
            c.text(
                x - width / 2,
                y - 9,
                width,
                18,
                12,
                fg,
                &(addr.1 + 1).to_string(),
                true,
            );
            labels += 1;
        };
        if let Some(dot) = dots.iter().find(|d| d.0 == focus) {
            draw(dot);
        }
        for dot in dots.iter().rev() {
            if dot.0 != focus {
                draw(dot);
            }
        }
    }

    pub(super) fn check_exit(&mut self) {
        self.shared.lock().unwrap().led_test = None;
        self.stage.check = Check::default();
    }

    pub(super) fn check_hover(&mut self, x: i32, y: i32, view: View) -> bool {
        if self.stage.check.sweep.is_some() {
            return false;
        }
        let p = self.shared.lock().unwrap().p.clone();
        let target = if inside(view.clip, x, y) && self.drag < 0 && self.stage.menu.is_none() {
            zones::nearest(&self.zone_dots(&p, view), (x, y)).map(|d| d.0)
        } else {
            None
        };
        if self.stage.check.hover == target {
            return false;
        }
        self.stage.check.hover = target;
        let mut g = self.shared.lock().unwrap();
        if let Some((i, led)) = target {
            self.stage.edit.select(&p.scene, i, false);
            self.stage.check.led = led;
            g.start_led_test(i, led, Instant::now());
        } else {
            g.led_test = None;
        }
        true
    }

    pub(super) fn check_click(
        &mut self,
        x: i32,
        y: i32,
        _ctrl: bool,
        view: View,
        panel: Box2,
    ) -> bool {
        let p = self.shared.lock().unwrap().p.clone();
        let scene = &p.scene;
        let Some(i) = visible(scene, &self.stage.edit) else {
            return true;
        };
        let n = scene.items[i].count;
        let led = self.stage.check.led.min(n - 1);
        if inside(view.clip, x, y) {
            let hit = zones::nearest(&self.zone_dots(&p, view), (x, y));
            let mut g = self.shared.lock().unwrap();
            self.stage.check.sweep = None;
            g.led_test = None;
            if let Some(Dot((device, address), _)) = hit {
                self.stage.edit.select(scene, device, false);
                self.stage.check.led = address;
                self.stage.check.hover = Some((device, address));
                g.start_led_test(device, address, Instant::now());
            } else if let Some((device, _)) = view.pick(scene, Some(i), x, y) {
                self.stage.edit.select(scene, device, false);
                self.stage.check.led = 0;
            }
            return true;
        }
        let check = &mut self.stage.check;
        let Some(action) = check.controls(None, Some((x, y)), panel, (i, led)) else {
            return inside(panel, x, y);
        };
        let mut g = self.shared.lock().unwrap();
        let running = check.sweep.take().is_some();
        check.hover = None;
        g.led_test = None;
        let now = Instant::now();
        match action {
            Control::Device(delta) => {
                let len = scene.items.len() as i32;
                if let Some(next) = (1..=len)
                    .map(|k| (i as i32 + delta * k).rem_euclid(len) as usize)
                    .find(|&j| !scene.items[j].hidden)
                {
                    self.stage.edit.select(scene, next, false);
                    check.led = 0;
                }
            }
            Control::Step(delta) => {
                check.led = (led as i32 + delta).rem_euclid(n as i32) as usize;
                g.start_led_test(i, check.led, now);
            }
            Control::Sweep if !running => {
                check.led = 0;
                check.sweep = Some(Sweep {
                    item: i,
                    since: now,
                    physical: g.start_led_test(i, 0, now),
                });
            }
            Control::Sweep => {}
            Control::Mark(flag) => {
                if check.flags.insert((i, led), flag) == Some(flag) {
                    check.flags.remove(&(i, led));
                }
            }
            Control::Next => {
                let issues = inspect(scene, i, &g.surfaces, &g.rig.boards, &self.keys);
                if let Some(k) = (led + 1..n)
                    .chain(0..=led)
                    .find(|&k| issues.contains(k) || check.flags.contains_key(&(i, k)))
                {
                    check.led = k;
                    g.start_led_test(i, k, now);
                }
            }
        }
        true
    }

    pub(super) fn check_tick(&mut self) -> bool {
        let before = (self.stage.check.led, self.stage.check.sweep.is_some());
        self.advance_check(Instant::now());
        before != (self.stage.check.led, self.stage.check.sweep.is_some())
    }

    fn advance_check(&mut self, now: Instant) {
        let check = &mut self.stage.check;
        let Some(sweep) = &mut check.sweep else {
            return;
        };
        let mut g = self.shared.lock().unwrap();
        let i = sweep.item;
        if !g.visible
            || !g.preview_scene
            || visible(&g.p.scene, &self.stage.edit) != Some(i)
            || (sweep.physical && g.testing_led(now, false).is_none())
        {
            check.sweep = None;
            g.led_test = None;
            return;
        }
        if now.saturating_duration_since(sweep.since) < STEP {
            return;
        }
        if check.led + 1 >= g.p.scene.items[i].count {
            check.sweep = None;
            g.led_test = None;
            return;
        }
        // Never skip an address after a delayed tick. A preview-only sweep
        // must never become physical because a device appeared mid-test.
        sweep.since = now;
        check.led += 1;
        if sweep.physical {
            g.start_led_test(i, check.led, now);
        }
    }
}

#[cfg(test)]
mod tests;
