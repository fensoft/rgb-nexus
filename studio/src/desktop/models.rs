use super::*;
// Family templates, not USB identifiers. Keep stable slugs independent of list order.
const GROUPS:&[(&str,&str,&str)]=&[
("tkl","TKL","Tenkeyless|Logitech G Pro X TKL|Logitech G915 TKL|Logitech G413 TKL SE|Razer Huntsman V2 TKL|Razer BlackWidow V3 TKL|Corsair K70 RGB TKL|SteelSeries Apex Pro TKL|HyperX Alloy Origins Core|Wooting One|Keychron Q3|Keychron K8|Keychron V3|Ducky One 3 TKL|Glorious GMMK TKL|Cooler Master CK530|ASUS ROG Strix Scope TKL|Redragon K552|Leopold FC750R|Filco Majestouch 2 TKL"),
("full","100%","Full size|Logitech G213|Logitech G512|Logitech G815|Logitech G915|Logitech MX Keys S|Razer Huntsman V2|Razer BlackWidow V3|Razer Ornata V3|Corsair K70 RGB Pro|Corsair K60 RGB Pro|SteelSeries Apex 3|SteelSeries Apex Pro|HyperX Alloy Origins|Wooting Two HE|Keychron Q6|Keychron K10|Keychron V6|Ducky One 3 Full Size|Glorious GMMK Full Size|Cooler Master CK550|ASUS ROG Strix Scope II|Redragon K582|Leopold FC900R|Cherry MX Board 3.0 S|MSI Vigor GK50 Elite"),
("mini","60%","Compact|ANSI 61 Fn Right|Wooting 60HE|Razer Huntsman Mini|Corsair K65 RGB Mini|SteelSeries Apex Pro Mini|HyperX Alloy Origins 60|Ducky One 2 Mini|Ducky One 3 Mini|Keychron Q4|Keychron K12|Royal Kludge RK61|Glorious GMMK Compact|Anne Pro 2|Vortex Pok3r"),
("arrows","65%","Compact with arrows|Keychron Q2|Keychron K6|Keychron V2|Ducky One 2 SF|Ducky One 3 SF|Razer BlackWidow V3 Mini|ASUS ROG Falchion|HyperX Alloy Origins 65|Corsair K65 Pro Mini|Akko 3068B|Royal Kludge RK68|Glorious GMMK 2 65|Epomaker TH66|Leopold FC660M"),
("compact","75%","Compact with F-row|Keychron Q1|Keychron K2|Keychron V1|Keychron K3|Glorious GMMK Pro|Razer BlackWidow V4 75|ASUS ROG Azoth|Corsair K65 Plus|Royal Kludge RK84|Akko 5075B|NuPhy Air75|Epomaker TH80|Aula F75|Rainy 75|MonsGeek M1"),
("dense","96%","Compact full size|Keychron K4|Keychron Q5|Keychron V5|Royal Kludge RK100|Royal Kludge RK96|NuPhy Air96|Akko 3098B|ASUS ROG Strix Scope II 96|Aula F99|Leopold FC980M"),
("left","Southpaw","Left numpad|Keychron Q12"),
("split","Split","Split TKL|Kinesis Freestyle Pro|Mistel Barocco MD770"),
("split60","Split 60%","Split compact|Mistel Barocco MD600"),
("ortho","Ortho","Ortholinear grid"),
("pad","Numpad","Standalone keypad|Keychron Q0|Glorious GMMK Numpad"),
("mac","Mac TKL","Command and Option"),
("macfull","Mac 100%","Extended Mac|Apple Magic Keyboard Numeric"),
];
pub fn items() -> Vec<(String, String, String)> {
    let mut v = vec![];
    for (id, title) in [
        ("tkl:smk-x51", "TKL · ZUOYA X51"),
        ("mini:smk-apayado-k61", "60% · SMK APAYADO K61"),
        ("tkl:wooting-80he", "TKL · Wooting 80HE"),
        ("full:logitech-g513", "100% · Logitech G513"),
        ("full:logitech-g810", "100% · Logitech G810"),
        ("full:logitech-g910", "100% · Logitech G910"),
        ("full:iso-105", "100% · ISO 105"),
    ] {
        v.push((id.into(), title.into(), title.to_lowercase()));
    }
    for &(kind, size, names) in GROUPS {
        for (i, name) in names.split('|').enumerate() {
            let id = if i == 0 {
                kind.to_string()
            } else {
                format!("{kind}:{}", name.to_ascii_lowercase().replace(' ', "-"))
            };
            let title = format!("{size}  ·  {name}");
            v.push((
                id,
                title.clone(),
                format!("{title} {kind} {}", name.replace(' ', "")).to_lowercase(),
            ));
        }
    }
    v
}
pub fn title(id: &str) -> String {
    static LIST: std::sync::OnceLock<Vec<(String, String, String)>> = std::sync::OnceLock::new();
    LIST.get_or_init(items)
        .iter()
        .find(|r| r.0 == id)
        .map(|r| r.1.clone())
        .unwrap_or_else(|| "TKL".into())
}
pub fn shape(id: &str, mut keys: Vec<Key>) -> Vec<Key> {
    let kind = id.split(':').next().unwrap();
    let compact = matches!(kind, "arrows" | "compact" | "dense");
    let mini = matches!(kind, "mini" | "split60" | "arrows");
    let split = matches!(kind, "split" | "split60");
    let pad = matches!(kind, "full" | "left" | "dense" | "pad" | "macfull");
    if matches!(id, "mini:ansi-61-fn-right" | "mini:smk-apayado-k61") {
        // ANSI bottom row: 1.25u modifiers around a 6.25u spacebar, at 45 px/u.
        let edges = [0, 56, 113, 169, 450, 506, 563, 619, 675];
        for (key, span) in keys[76..84].iter_mut().zip(edges.windows(2)) {
            key.x = span[0];
            key.w = span[1] - span[0] - 4;
        }
        keys[73].name.push_str(" ↑");
        for (key, name) in keys[80..84]
            .iter_mut()
            .zip(["Alt ←", "Menu ↓", "Ctrl →", "Fn"])
        {
            key.name = name.into();
        }
    }
    if matches!(kind, "mac" | "macfull") {
        for (i, name) in [(77, "Opt"), (78, "Cmd"), (80, "Cmd"), (81, "Opt")] {
            keys[i].name = name.into()
        }
    }
    for (i, k) in keys.iter_mut().enumerate() {
        if kind == "pad"
            || (mini && i < 16)
            || (matches!(kind, "mini" | "split60") && matches!(i,30..=32|47..=49|75|84..=86))
        {
            k.w = 0;
            continue;
        }
        if mini {
            k.y -= 26;
            if i == 16 {
                k.name = "Esc".into()
            }
        }
        if compact {
            match i {
                0..=12 => k.x = i as i32 * 50,
                13..=15 | 30 | 31 | 48 | 49 | 82 | 83 => {
                    k.w = 0;
                    continue;
                }
                32 => k.x = 680,
                47 => k.x = 680,
                74 => k.w = 70,
                75 => k.x = 630,
                84..=86 => k.x = 585 + (i as i32 - 84) * 45,
                81 => k.w = 36,
                _ => {}
            }
        }
        if kind == "ortho" {
            let start = match i {
                0..=15 => 0,
                16..=32 => 16,
                33..=49 => 33,
                50..=62 => 50,
                63..=75 => 63,
                _ => 76,
            };
            k.x = (i - start) as i32 * 49;
            k.w = 45;
        }
        if split && k.x >= 310 && i != 79 {
            k.x += 86
        }
        if split && i == 79 {
            k.w += 86
        }
    }
    if pad {
        let base = match kind {
            "pad" => 0,
            "dense" => 730,
            _ => 846,
        };
        if kind == "left" {
            for k in &mut keys {
                k.x += 190
            }
        }
        for (i, name) in [
            "Num", "/", "*", "-", "7", "8", "9", "+", "4", "5", "6", "1", "2", "3", "Ent", "0", ".",
        ]
        .iter()
        .enumerate()
        {
            let slot = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16, 18][i];
            keys.push(Key {
                x: if kind == "left" { 0 } else { base } + slot % 4 * 45,
                y: 52 + slot / 4 * 40,
                w: if i == 15 { 86 } else { 41 },
                h: if i == 7 || i == 14 { 76 } else { 36 },
                name: name.to_string(),
            });
        }
    }
    if id == "full:iso-105" {
        let shift = &mut keys[63];
        shift.w -= 45;
        let x = shift.x + shift.w + 4;
        let y = shift.y;
        keys.push(Key {
            x,
            y,
            w: 41,
            h: 36,
            name: "<>".into(),
        });
    }
    let width = keys
        .iter()
        .filter(|k| k.w > 0)
        .map(|k| k.x + k.w)
        .max()
        .unwrap();
    let scale = width.max(840);
    for k in keys.iter_mut().filter(|k| k.w > 0) {
        k.x = k.x * 840 / scale + (840 - width).max(0) / 2;
        k.w = k.w * 840 / scale;
    }
    keys
}
#[test]
fn detected_models_are_selectable() {
    let items = items();
    for (vendor, driver, count) in [
        (0x046d, "logi", 104),
        (0x31e3, "wooting", 126),
        (0x1532, "razer", 132),
        (0x258a, "hid", 87),
        (0x258a, "smk", 61),
        (0x1038, "steel", 0),
    ] {
        let matches: std::collections::HashSet<_> = (0..=u16::MAX)
            .filter_map(|pid| keyboards::detected_model(vendor, pid, driver, count))
            .collect();
        assert!(!matches.is_empty());
        for id in matches {
            assert!(items.iter().any(|r| r.0 == id), "{id}");
        }
    }
    assert!(keyboards::detected_model(0x046d, 0xffff, "logi", 104).is_none());
}

#[test]
fn templates_fit() {
    let mut ids = std::collections::HashSet::new();
    for (id, _, _) in items() {
        assert!(ids.insert(id.clone()));
        let keys = shape(&id, layout());
        for (i, k) in keys.iter().enumerate().filter(|(_, k)| k.w > 0) {
            assert!(
                k.x >= 0 && k.x + k.w <= 840 && k.y >= 0 && k.y + k.h <= 252,
                "{id} {i}"
            );
            for (j, b) in keys.iter().enumerate().take(i).filter(|(_, b)| b.w > 0) {
                assert!(
                    k.x >= b.x + b.w || b.x >= k.x + k.w || k.y >= b.y + b.h || b.y >= k.y + k.h,
                    "{id} {i} {j}"
                );
            }
        }
    }
}

pub type Points = Vec<[u16; 2]>;
pub type Preview = Vec<[u8; 3]>;
pub fn pixel(x: i32, y: i32) -> [u16; 2] {
    [
        (x.clamp(0, 839) * 320 / 840) as u16,
        (y.clamp(0, 251) * 200 / 252) as u16,
    ]
}
pub fn centers(keys: &[Key], p: &Profile) -> Points {
    (0..keys.len())
        .map(|i| {
            if let Some(k) = keys.get(i).filter(|k| k.w > 0) {
                let (dx, dy) = p.offsets.get(i).copied().unwrap_or_default();
                pixel(k.x + dx + k.w / 2, k.y + dy + k.h / 2)
            } else {
                let cell = CELLS[i.min(86)];
                [
                    (((cell % 22) * 2 + 1) * 320 / 44) as u16,
                    (((cell / 22) * 2 + 1) * 200 / 12) as u16,
                ]
            }
        })
        .collect()
}
pub fn expand(frame: Frame) -> Preview {
    frame.to_vec()
}
