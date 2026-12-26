//! Version-specific lowerings. The caller verifies the complete catalog digest.
//! Each pack and its stand-alone variants share the same state transitions but
//! use different parameter names, clocks, and (in some cases) random draw order.
use std::fmt::Write;

struct Mode {
    digest: &'static str,
    name: &'static str,
    kernel: &'static str,
}

macro_rules! mode {
    ($digest:literal, $name:ident, $file:literal) => {
        Mode {
            digest: $digest,
            name: stringify!($name),
            kernel: part!(concat!("interaction/", $file, ".rs")),
        }
    };
}

const KEYS: &[Mode] = &[
    mode!("667efbf0", Shockwave, "shockwave"),
    mode!("56f26edb", Lightning, "lightning"),
    mode!("5b7499cf", Ink, "ink"),
    mode!("ec49ba1c", Sparks, "sparks"),
    mode!("1e91842b", Heatmap, "heatmap"),
    mode!("53578def", Sonar, "sonar"),
];

const STATIC: &[Mode] = &[
    mode!("aab559e8", Gradient, "gradient"),
    mode!("caacc570", Breathing, "breathing"),
    mode!("c3356ef9", Wave, "wave"),
    mode!("86b2fa76", Scanner, "scanner"),
    mode!("3833e335", Twinkle, "twinkle"),
    mode!("", Rain, "rain"), // pack-only
];

pub(super) fn lower(key: &str, _source: &str) -> Option<String> {
    match key {
        "fefe37ca" => Some(part!("interaction/ambient.rs").into()),
        "2874c3d9" => Some(part!("interaction/monitor.rs").into()),
        "b2ba8a51" => Some(part!("interaction/sensor.rs").into()),
        "f6f168af" => Some(part!("interaction/corsair.rs").into()),
        "e7366ff5" => Some(part!("interaction/gauge.rs").into()),
        "29bead20" => Some(part!("interaction/bombs.rs").into()),
        "12f91548" => Some(part!("interaction/camo.rs").into()),
        "40339ab7" => Some(family(KEYS, true, true)),
        "9e667332" => Some(family(STATIC, true, false)),
        "" => None,
        _ => [(KEYS, true), (STATIC, false)]
            .into_iter()
            .find_map(|(modes, reactive)| {
                modes
                    .iter()
                    .find(|mode| mode.digest == key)
                    .map(|mode| family(std::slice::from_ref(mode), false, reactive))
            }),
    }
}

fn family(modes: &[Mode], pack: bool, reactive: bool) -> String {
    let mut out = part!("interaction/common.rs").to_owned();
    writeln!(out, "const PACK: bool = {pack};").unwrap();
    if modes
        .iter()
        .any(|mode| matches!(mode.name, "Gradient" | "Wave"))
    {
        out.push_str(part!("interaction/pixels.rs"));
    }
    for mode in modes {
        out.push_str(mode.kernel);
    }
    out.push_str("#[derive(Default)] struct Kernel {prev:f64,");
    for mode in modes {
        writeln!(out, "{}: {},", mode.name.to_lowercase(), mode.name).unwrap();
    }
    out.push_str("} impl Light for Kernel {");
    let selector = if reactive { "keyMode" } else { "staticMode" };
    if reactive {
        out.push_str("fn tap(&mut self,_:&mut Canvas,h:&Host,x:f64,y:f64){");
        dispatch(&mut out, modes, selector, "tap(h,x,y)", true);
        out.push('}');
    }
    out.push_str("fn draw(&mut self,c:&mut Canvas,h:&Host){let dt=(h.time-self.prev)/1000.;self.prev=h.time;");
    if pack || matches!(modes[0].name, "Sparks" | "Twinkle") {
        out.push_str("let dt=dt.min(0.05);");
    }
    if reactive {
        out.push_str("let bg=if PACK{hex(h.text(\"colorBg\"))}else{[(h.num(\"bgBrightness\")*2.55).round();3]};background(c,bg);");
    }
    dispatch(&mut out, modes, selector, "render(c,h,dt)", false);
    out.push_str("}}");
    out
}

fn dispatch(out: &mut String, modes: &[Mode], selector: &str, call: &str, tap: bool) {
    if modes.len() == 1 {
        writeln!(out, "self.{}.{call};", modes[0].name.to_lowercase()).unwrap();
        return;
    }
    writeln!(out, "match h.text({selector:?}) {{").unwrap();
    for mode in modes {
        writeln!(
            out,
            "{:?} => self.{}.{call},",
            mode.name,
            mode.name.to_lowercase()
        )
        .unwrap();
    }
    if tap {
        out.push_str("_=>(),");
    } else {
        writeln!(out, "_ => self.{}.{call},", modes[0].name.to_lowercase()).unwrap();
    }
    out.push('}');
}
