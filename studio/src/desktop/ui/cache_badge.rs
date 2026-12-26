use super::*;
use inputs::loops::{Phase, Status};

fn indicator(phase: Phase) -> (&'static str, u32, &'static str) {
    match phase {
        Phase::Native => ("🚀", 0xba8cff, "Rendu natif Rust"),
        Phase::Direct => ("🐢", 0xff9958, "Calcul en temps réel · CPU sollicité"),
        Phase::Capture => ("⏳", 0xffd469, "Capture de la boucle"),
        Phase::Checking => ("⏳", 0xffd469, "Vérification de la boucle"),
        Phase::Verified => ("⚡", MINT, "Boucle validée · deux passages"),
        Phase::Approximate => ("⚡", 0x71baff, "Raccord approximatif"),
    }
}

impl App {
    pub(super) fn base_status(&self, p: &Profile) -> Option<Status> {
        self.shared
            .lock()
            .unwrap()
            .base_cache
            .as_ref()
            .filter(|(id, _)| p.mode == 2 && *id == p.script)
            .map(|(_, status)| *status)
    }
    pub(super) fn cache_badge(&self, c: &Canvas, x: i32, y: i32, status: Status) {
        let (icon, color, _) = indicator(status.phase);
        c.text(x, y, 24, 24, 20, color, icon, true);
        self.badges.borrow_mut().push((x, y, status));
    }
    fn badge_at(&self, (px, py): (i32, i32)) -> Option<(i32, i32, Status)> {
        self.badges
            .borrow()
            .iter()
            .copied()
            .find(|&(x, y, _)| (x..x + 24).contains(&px) && (y..y + 24).contains(&py))
    }
    pub(super) fn move_badge(&mut self, x: i32, y: i32) -> bool {
        let old = self.badge_at(self.pointer).is_some();
        self.pointer = (x, y);
        old != self.badge_at(self.pointer).is_some()
    }
    pub(super) fn cache_tip(&self, c: &Canvas) {
        let Some((x, y, s)) = self.badge_at(self.pointer) else {
            return;
        };
        let (_, color, title) = indicator(s.phase);
        let x = x.clamp(196, self.layout.w - 396);
        if s.phase == Phase::Native {
            let lines = [
                format!("{} · {:.1} FPS", tr(title), s.calculated),
                tr("Sans QuickJS, précalcul ni cache de boucle").to_owned(),
            ];
            return draw_tip(c, x, y, color, &lines);
        }
        let lines = [
            tr(title).to_owned(),
            format!(
                "Capture {:.1} s · {:.1} / 600 s {} ({:.0} %)",
                s.captured_ms / 1000.,
                s.elapsed_ms / 1000.,
                tr("simulées"),
                s.elapsed_ms / 6000.
            ),
            if s.compute_ms > 0. {
                format!(
                    "{} {:.3} s · {:.0} FPS",
                    tr("Précalcul"),
                    s.compute_ms / 1000.,
                    s.simulation_fps
                )
            } else if s.phase == Phase::Capture {
                tr("Précalcul en attente").to_owned()
            } else {
                String::new()
            },
            format!(
                "{} {:.2} s · {:.2} MiB / 16 MiB",
                tr("Boucle"),
                s.loop_ms / 1000.,
                s.bytes as f64 / 1048576.
            ),
            format!(
                "QuickJS {:.1} FPS · {} {:.1} FPS",
                s.calculated,
                tr("Lecture"),
                s.replayed
            ),
            format!(
                "{} {}",
                tr(s.reason),
                if s.limited {
                    tr("Capture réduite · mémoire")
                } else {
                    ""
                }
            ),
        ];
        draw_tip(c, x, y, color, &lines);
    }
}

fn draw_tip(c: &Canvas, x: i32, y: i32, color: u32, lines: &[String]) {
    let height = 13 + 25 * lines.len() as i32;
    let y = if y > 180 { y - height - 6 } else { y + 28 };
    c.rect(x, y, 386, height, 12, 0x414f63);
    c.rect(x + 1, y + 1, 384, height - 2, 11, 0x111921);
    for (i, line) in lines.iter().enumerate() {
        c.text(
            x + 13,
            y + 7 + 25 * i as i32,
            360,
            24,
            if i == 0 { 15 } else { 13 },
            if i == 0 { color } else { WHITE },
            line,
            false,
        );
    }
}

#[test]
fn status_icons_distinguish_approximate_and_verified() {
    assert_eq!(indicator(Phase::Native).0, "🚀");
    assert_ne!(
        indicator(Phase::Verified).1,
        indicator(Phase::Approximate).1
    );
    for phase in [
        Phase::Native,
        Phase::Direct,
        Phase::Capture,
        Phase::Checking,
        Phase::Verified,
        Phase::Approximate,
    ] {
        assert!(!frontend::symbol(indicator(phase).0).is_empty());
    }
}
