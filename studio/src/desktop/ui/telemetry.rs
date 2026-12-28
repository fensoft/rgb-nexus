use super::*;

const ROWS: usize = 6;
const WARN: u32 = 0xff9868;

#[test]
fn diagnostics_distinguish_sleep_and_unconfirmed_writes() {
    let shared = initial(Profile::default());
    let mut s = shared.lock().unwrap();
    s.apply_status(json!({"active":"rust","suspended":true,"diagnostics":[]}));
    assert_eq!(s.bridge_label(), "En veille");
    assert_eq!(source(&s), tr("Source inactive"));
    assert_eq!(device_state("wled", true, true, false).1, "Canal ouvert");
    assert_eq!(device_state("lamp", true, false, true).1, "En veille");
    assert_eq!(device_state("lamp", true, true, false).1, "En ligne");
}

fn latency(pair: Option<(u64, u64)>) -> String {
    pair.map_or_else(
        || "—".into(),
        |(p50, p95)| format!("{:.2} / {:.2}", p50 as f64 / 1000., p95 as f64 / 1000.),
    )
}
fn age(ms: Option<u64>) -> String {
    match ms {
        None => "—".into(),
        Some(n) if n < 1000 => format!("{n} ms"),
        Some(n) if n < 60000 => format!("{:.1} s", n as f64 / 1000.),
        Some(n) if n < 3600000 => format!("{} min", n / 60000),
        Some(n) => format!("{} h", n / 3600000),
    }
}
pub(super) fn source(s: &State) -> &str {
    if s.suspended {
        return tr("Source inactive");
    }
    match s.active.as_str() {
        "" => tr("Source inactive"),
        "rust" | "desktop" if s.active == "rust" || cfg!(target_os = "macos") => {
            if s.wled_active {
                "WLED / DRGB"
            } else {
                "Studio"
            }
        }
        "desktop" => "Lightscripts",
        _ if !s.game.is_empty() => &s.game,
        id => id,
    }
}
fn device_state(id: &str, enabled: bool, live: bool, suspended: bool) -> (u32, &'static str) {
    if !enabled {
        (DIM, "Désactivé")
    } else if suspended {
        (DIM, "En veille")
    } else if !live {
        (WARN, "Hors ligne")
    } else if matches!(
        id,
        "wled" | "artnet" | "sacn" | "nano" | "govee" | "lifx" | "adalight"
    ) {
        (WHITE, "Canal ouvert")
    } else {
        (MINT, "En ligne")
    }
}
impl App {
    pub(super) fn diagnostic_pages(&self) -> usize {
        self.shared
            .lock()
            .unwrap()
            .devices
            .as_array()
            .map_or(1, |v| v.len().div_ceil(ROWS).max(1))
    }

    pub(super) fn draw_diagnostics(&self, c: &Canvas) {
        let w = self.layout.w;
        let width = (w - 260) / 3;
        let now = Instant::now();
        // Copy only the visible page. Never hold the engine lock while painting.
        let (render, send, online, bridge, channel, active, rows, empty, pages, page, totals) = {
            let s = self.shared.lock().unwrap();
            let measure = |m: &diagnostics::Meter| (m.fps(now), m.percentiles());
            let render = s.script_render.as_ref().map_or_else(
                || measure(&s.render),
                |meter| measure(&meter.lock().unwrap()),
            );
            let list = s.devices.as_array().map_or(&[][..], Vec::as_slice);
            let pages = list.len().div_ceil(ROWS).max(1);
            let page = self.diagnostic_page.min(pages - 1);
            let rows = list
                .iter()
                .skip(ROWS * page)
                .take(ROWS)
                .map(|d| {
                    let id = d["id"].as_str().unwrap_or("");
                    (
                        d.clone(),
                        device_state(
                            id,
                            keyboards::enabled(&s.p.outputs, id),
                            d["online"] == true,
                            s.suspended,
                        ),
                    )
                })
                .collect::<Vec<_>>();
            let empty = if !s.bridge_online {
                "Pont indisponible. Nouvelle tentative automatique…"
            } else if !s.devices.is_array() {
                "Mets à jour le pont pour afficher les mesures par périphérique."
            } else {
                "Aucune sortie ouverte depuis le démarrage."
            };
            (
                render,
                measure(&s.sent),
                s.bridge_online,
                s.bridge_label(),
                s.connected && !s.suspended,
                source(&s).to_string(),
                rows,
                empty,
                pages,
                page,
                (s.delivered, s.failures),
            )
        };
        for (i, (title, (fps, pair))) in
            [("Rendu", render), ("Envoi", send)].into_iter().enumerate()
        {
            let x = 215 + i as i32 * (width + 10);
            c.rect(x, 80, width, 112, 14, PANEL);
            c.label(x + 16, 87, width - 30, 15, DIM, title);
            c.label(
                x + 16,
                117,
                width - 30,
                23,
                if fps > 0. { MINT } else { WARN },
                &format!("{fps:.1} FPS"),
            );
            c.label(
                x + 16,
                151,
                width - 30,
                14,
                WHITE,
                &format!("p50 / p95   ·   {} ms", latency(pair)),
            );
        }
        let x = 215 + 2 * (width + 10);
        c.rect(x, 80, width, 112, 14, PANEL);
        c.label(
            x + 16,
            87,
            width - 30,
            15,
            DIM,
            &format!("{}   ·   {}", tr("Pont"), tr(bridge)),
        );
        c.label(
            x + 16,
            117,
            width - 30,
            21,
            if online && channel { MINT } else { WARN },
            &active,
        );
        c.label(
            x + 16,
            151,
            width - 30,
            14,
            WHITE,
            if channel {
                "Canal ouvert"
            } else {
                "Canal fermé"
            },
        );
        let columns = [0, 170, 278, 335, 471, 580, 677, 744, 850];
        let field = |i: usize, y, color, label: &str| {
            let left = columns[i] * (w - 250) / 850;
            let right = columns[i + 1] * (w - 250) / 850;
            c.text(225 + left, y, right - left - 3, 32, 14, color, label, false);
        };
        for (i, name) in [
            "Périphérique",
            "État",
            "FPS",
            "p50 / p95 (ms)",
            "Dernier envoi",
            "Remplacées",
            "Erreurs",
            "Reconnexions",
        ]
        .iter()
        .enumerate()
        {
            field(i, 205, DIM, name);
        }
        if rows.is_empty() {
            c.text(215, 350, w - 240, 48, 17, DIM, empty, true);
        }
        for (i, (d, (color, label))) in rows.iter().enumerate() {
            let y = 245 + i as i32 * 55;
            let id = d["id"].as_str().unwrap_or("");
            let title = keyboards::FAMILIES
                .iter()
                .find(|f| f.id == id)
                .map_or(id, |f| f.title);
            c.rect(215, y, w - 240, 48, 10, PANEL);
            field(0, y + 8, WHITE, &format!("#{}  {title}", d["instance"]));
            field(1, y + 8, *color, label);
            field(
                2,
                y + 8,
                WHITE,
                &format!("{:.1}", d["fps"].as_f64().unwrap_or_default()),
            );
            field(
                3,
                y + 8,
                WHITE,
                &latency(d["p50Us"].as_u64().zip(d["p95Us"].as_u64())),
            );
            field(4, y + 8, WHITE, &age(d["ageMs"].as_u64()));
            for (j, key) in ["replaced", "errors", "reconnects"].iter().enumerate() {
                let n = d[key].as_u64().unwrap_or_default();
                field(
                    j + 5,
                    y + 8,
                    if j == 1 && n > 0 { WARN } else { WHITE },
                    &n.to_string(),
                );
            }
        }
        c.label(
            215,
            592,
            w - 400,
            15,
            DIM,
            "FPS sur 2 s   ·   p50 / p95 en ms   ·   délai par sortie : réception → écriture",
        );
        if pages > 1 {
            c.button(w - 166, 591, 42, "‹", false);
            c.text(
                w - 124,
                591,
                56,
                36,
                14,
                WHITE,
                &format!("{}/{pages}", page + 1),
                true,
            );
            c.button(w - 68, 591, 42, "›", false);
        }
        c.rect(190, self.layout.h - 53, w - 190, 1, 0, 0x2a303a);
        c.label(
            215,
            self.layout.h - 43,
            w - 245,
            15,
            DIM,
            &format!(
                "{} : {}    ·    {} : {}",
                tr("Écritures"),
                totals.0,
                tr("Erreurs"),
                totals.1
            ),
        );
    }
}
