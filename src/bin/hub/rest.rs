use super::*;
use tiny_http::{Header, Request, Response, Server};
#[link(name = "ole32")]
extern "system" {
    fn CoCreateGuid(g: *mut win::core::GUID) -> i32;
}
pub fn uuid() -> String {
    let mut g = unsafe { std::mem::zeroed::<win::core::GUID>() };
    assert_eq!(unsafe { CoCreateGuid(&mut g) }, 0);
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        g.data1,
        g.data2,
        g.data3,
        u16::from_be_bytes([g.data4[0], g.data4[1]]),
        u64::from_be_bytes(g.data4) & 0xffffffffffff
    )
}
fn body(r: &mut Request) -> Option<Vec<u8>> {
    let mut b = Vec::new();
    r.as_reader().take(65537).read_to_end(&mut b).ok()?;
    (b.len() <= 65536).then_some(b)
}
fn reply(r: Request, v: Value) {
    let _ = r.respond(
        Response::from_string(v.to_string())
            .with_header(Header::from_bytes("Content-Type", "application/json").unwrap()),
    );
}
fn matrix(kind: &str, p: &Value) -> Option<Grid> {
    let mut g = BLACK;
    let number = |v: &Value| {
        v.as_i64()
            .filter(|x| (-2147483648..=4294967295).contains(x))
            .map(|x| x as u32)
    };
    for (i, c) in g.iter_mut().enumerate() {
        let (y, x) = (i / 22, i % 22);
        *c = rgb(match kind {
            "CHROMA_NONE" => 0,
            "CHROMA_STATIC" => number(&p["color"])?,
            "CHROMA_CUSTOM" => number(&p[y][x])?,
            "CHROMA_CUSTOM_KEY" | "CHROMA_CUSTOM2" => {
                let k = number(&p["key"][y][x])?;
                let d = (kind == "CHROMA_CUSTOM2") as usize;
                if k & 0x1000000 != 0 {
                    k
                } else {
                    number(&p["color"][y + d][x + d])?
                }
            }
            _ => return None,
        });
    }
    Some(g)
}
struct Session {
    last: Instant,
    tick: u64,
    effects: HashMap<String, Grid>,
}
fn route(map: &mut HashMap<String, Session>, path: &str, m: &str, b: &Value) -> Option<Value> {
    let path = path.strip_prefix("/razer/chromasdk")?;
    if path.is_empty() {
        return match m {
            "GET" => Some(json!({"core":"4.0.0","device":"4.0.0","version":"4.0.0"})),
            "POST" if map.len() < 32 => {
                let id = u32::from_str_radix(&uuid()[..8], 16).ok()? & 0x7fffffff;
                map.insert(
                    id.to_string(),
                    Session {
                        last: Instant::now(),
                        tick: 0,
                        effects: HashMap::new(),
                    },
                );
                Some(
                    json!({"sessionid":id,"uri":format!("http://127.0.0.1:54235/razer/chromasdk/{id}")}),
                )
            }
            _ => None,
        };
    }
    let mut parts = path.strip_prefix('/')?.split('/');
    let id = parts.next()?;
    let s = map.get_mut(id)?;
    s.last = Instant::now();
    match (parts.next(), m) {
        (None, "DELETE") => {
            map.remove(id);
            state().set(id, None)
        }
        (Some("heartbeat"), "PUT") => {
            s.tick += 1;
            return Some(json!({"tick":s.tick,"result":0}));
        }
        (Some("keyboard"), "PUT" | "POST") => {
            let g = matrix(b["effect"].as_str()?, &b["param"])?;
            if m == "POST" {
                if s.effects.len() >= 4096 {
                    return None;
                }
                let key = uuid();
                s.effects.insert(key.clone(), g);
                return Some(json!({"result":0,"id":key}));
            }
            state().set(id, Some(g))
        }
        (Some("effect"), "PUT") => state().set(id, Some(*s.effects.get(b["id"].as_str()?)?)),
        (Some("effect"), "DELETE") => {
            s.effects.remove(b["id"].as_str()?)?;
        }
        _ => return Some(json!({"result":50})),
    }
    Some(json!({"result":0}))
}
pub fn serve(server: Server) {
    let mut sessions = HashMap::<String, Session>::new();
    let mut desktop = None::<Instant>;
    loop {
        sessions.retain(|id, s| {
            if s.last.elapsed().as_secs() >= 5 {
                state().set(id, None);
                false
            } else {
                true
            }
        });
        if desktop.is_some_and(|t| t.elapsed().as_secs() >= 3) {
            state().set("desktop", None);
            desktop = None
        }
        let request = if sessions.is_empty() && desktop.is_none() {
            server.recv().map(Some)
        } else {
            server.recv_timeout(Duration::from_millis(250))
        };
        let Ok(Some(mut r)) = request else {
            continue;
        };
        let Some(raw) = body(&mut r) else {
            reply(r, json!({"result":87}));
            continue;
        };
        let m = r.method().as_str();
        let normalized = r
            .url()
            .split('?')
            .next()
            .unwrap_or("")
            .trim_end_matches('/')
            .to_ascii_lowercase();
        let path = normalized.as_str();
        if path == "/rgbhub/rgb" && m == "PUT" && raw.len() == 396 {
            let mut g = BLACK;
            g.as_flattened_mut().copy_from_slice(&raw);
            desktop = Some(Instant::now());
            let mut s = state();
            s.set("desktop", Some(g));
            let code = if s.outputs.is_empty() {
                "0"
            } else {
                match s.winner().unwrap().0.as_str() {
                    "desktop" => "1",
                    "icue" => "3",
                    "aura" => "4",
                    "msi" | "ambient" => "5",
                    "logitech" => "6",
                    "rust" | "native" => "7",
                    _ => "2",
                }
            };
            drop(s);
            let _ = r.respond(Response::from_string(code));
            continue;
        }
        let b = serde_json::from_slice(&raw).unwrap_or(Value::Null);
        let result = match (path, m) {
            ("/rgbhub/status", "GET") => Some(state().status()),
            ("/rgbhub/desktop", "PUT" | "DELETE") => {
                let g = matrix("CHROMA_CUSTOM", &b["pixels"]);
                if m == "DELETE" || g.is_some() {
                    desktop = Some(Instant::now());
                    let mut s = state();
                    s.set("desktop", if m == "DELETE" { None } else { g });
                    Some(s.status())
                } else {
                    None
                }
            }
            _ => route(&mut sessions, path, m, &b),
        };
        reply(r, result.unwrap_or(json!({"result":87})))
    }
}
fn color(v: &Value) -> [u8; 3] {
    ["r", "g", "b"].map(|k| v[k].as_u64().unwrap_or(0).min(255) as u8)
}
fn cell(v: u64) -> Option<usize> {
    for (start, row) in [
        (24, "1234567890"),
        (46, "QWERTYUIOP"),
        (68, "ASDFGHJKL"),
        (91, "ZXCVBNM"),
    ] {
        if let Some(i) = row.bytes().position(|c| c as u64 == v) {
            return Some(start + i);
        }
    }
    Some(match v {
        32 => 117,
        9 => 45,
        13 => 80,
        27 => 1,
        16 => 89,
        17 => 111,
        18 => 113,
        37 => 125,
        38 => 104,
        39 => 127,
        40 => 126,
        _ => return None,
    })
}
fn game_pid() -> Option<u32> {
    use win::Win32::{Foundation::*, System::Diagnostics::ToolHelp::*};
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut e = std::mem::zeroed::<PROCESSENTRY32W>();
        e.dwSize = std::mem::size_of_val(&e) as u32;
        let mut ok = Process32FirstW(snap, &mut e);
        let mut pid = 0;
        while ok != 0 {
            let n = e
                .szExeFile
                .iter()
                .position(|v| *v == 0)
                .unwrap_or(e.szExeFile.len());
            if matches!(
                String::from_utf16_lossy(&e.szExeFile[..n])
                    .to_ascii_lowercase()
                    .as_str(),
                "grb.exe" | "grb_vulkan.exe" | "grb_upp.exe" | "grb_upp_vulkan.exe"
            ) {
                pid = e.th32ProcessID;
                break;
            }
            ok = Process32NextW(snap, &mut e)
        }
        CloseHandle(snap);
        Some(pid)
    }
}
pub fn ambient() {
    let Ok(server) = Server::http("127.0.0.1:1462") else {
        return;
    };
    let start = Instant::now();
    let mut pid = 0;
    let mut check = 0.;
    let mut until = 0.;
    let mut pulse = 0.;
    let mut enabled = true;
    let mut scene = String::new();
    let mut bars = HashMap::<String, (f64, [u8; 3])>::new();
    let mut keys = HashMap::new();
    state()
        .names
        .insert("ambient".into(), "Ghost Recon Breakpoint".into());
    loop {
        // The first game event starts the animation clock. Until then,
        // block on the socket instead of polling an empty scene at 25 Hz.
        let request = if until == 0. && pid == 0 {
            server.recv().map(Some)
        } else {
            server.recv_timeout(Duration::from_millis(40))
        };
        if let Ok(Some(mut r)) = request {
            if r.headers()
                .iter()
                .any(|h| h.field.equiv("Origin") || h.field.equiv("Transfer-Encoding"))
            {
                let _ = r.respond(Response::empty(403));
                continue;
            }
            let Some(data) = body(&mut r) else {
                let _ = r.respond(Response::empty(400));
                continue;
            };
            let b: Value = serde_json::from_slice(&data).unwrap_or_default();
            let action = r.url().strip_prefix("/sdk/").unwrap_or("");
            let action = action.split_once('/').map_or(action, |v| v.1);
            let name = b["name"].as_str().unwrap_or("");
            let result = match action {
                "version" => json!({"version":"1.0.0"}),
                "exit" | "user" if action == "exit" || r.method().as_str() == "DELETE" => {
                    until = 0.;
                    pulse = 0.;
                    scene.clear();
                    bars.clear();
                    keys.clear();
                    json!({})
                }
                "user" => json!({"user_token":"rgbhub-breakpoint","name":"GhostReconBreakpoint"}),
                "option" => {
                    enabled = b["vfx_on"].as_bool().unwrap_or(enabled);
                    json!({"vfx_on":enabled,"keyboard_mouse_input":true})
                }
                "events" => {
                    json!({"names":"MainMenu,Menu,Loading,InGame,LowHealth,Damage,Death,Heal,Explosion,Combat,Alert,Stealth,Shooting,Reload,Health,Stamina"})
                }
                "start/event" | "stop/event" | "trigger/event" | "device/event" => {
                    until = start.elapsed().as_secs_f64() + 30.;
                    match action {
                        "start/event" => scene = name.to_lowercase(),
                        "stop/event" if scene == name.to_lowercase() => scene.clear(),
                        "trigger/event" => pulse = until - 29.65,
                        "device/event" => {
                            for v in b["statebar"]["statebarinfos"]
                                .as_array()
                                .into_iter()
                                .flatten()
                            {
                                let k = v["name"].as_str().unwrap_or("");
                                if !matches!(k, "health" | "ammo" | "ability_0") {
                                    continue;
                                }
                                if v["action"] == "off" {
                                    bars.remove(k);
                                } else {
                                    bars.insert(
                                        k.to_owned(),
                                        (
                                            v["percentage"].as_f64().unwrap_or(0.).clamp(0., 100.),
                                            color(&v["color"]),
                                        ),
                                    );
                                }
                            }
                            for v in b["keyboard"]["keycolors"].as_array().into_iter().flatten() {
                                if let Some(c) = v["key"].as_u64().and_then(cell) {
                                    if v["action"] == "off" {
                                        keys.remove(&c);
                                    } else {
                                        keys.insert(c, color(v));
                                    }
                                }
                            }
                            state().gauges = json!(bars
                                .iter()
                                .map(|(k, v)| (k, v.0))
                                .collect::<HashMap<_, _>>());
                        }
                        _ => {}
                    }
                    json!({})
                }
                _ => json!({"result":87}),
            };
            reply(r, result)
        }
        let now = start.elapsed().as_secs_f64();
        if now >= check && (until > 0. || pid != 0) {
            check = now + 2.;
            if let Some(current) = game_pid() {
                if pid != current {
                    if pid != 0 {
                        until = 0.;
                        scene.clear();
                        bars.clear();
                        keys.clear();
                        state().gauges = json!({});
                    }
                    pid = current;
                    enabled = true;
                }
            }
        }
        if pid == 0 && now >= until {
            until = 0.;
        }
        if until == 0. || !enabled {
            state().set("ambient", None);
            continue;
        }
        let base = if ["damage", "health", "death", "combat", "alert"]
            .iter()
            .any(|k| scene.contains(k))
        {
            [254, 44, 18]
        } else {
            [39, 220, 163]
        };
        let flash = ((pulse - now) / 0.35).clamp(0., 1.);
        let mut g = std::array::from_fn(|i| {
            let v = 0.25 + 0.75 * (0.5 + 0.5 * ((i % 22) as f64 * 0.42 - now * 3.).cos()).powi(4);
            base.map(|c| (c as f64 * v * (1. - flash) + 255. * flash) as u8)
        });
        for (k, a, n) in [("health", 3, 12), ("ammo", 24, 10), ("ability_0", 125, 3)] {
            if let Some((pct, col)) = bars.get(k) {
                for i in 0..n {
                    g[a + i] = if (i as f64) < pct * n as f64 / 100. {
                        *col
                    } else {
                        [0; 3]
                    }
                }
            }
        }
        for (&i, &c) in &keys {
            g[i] = c
        }
        state().set("ambient", Some(g))
    }
}
