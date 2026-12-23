use crate::keyboards::{create_settings, DEFAULTS};
use serde_json::{json, Value};
use std::io::Write;
pub struct Field {
    pub key: &'static str,
    pub label: &'static str,
    pub value: String,
    pub choices: &'static [&'static str],
}
fn read() -> Result<Value, String> {
    let path = create_settings().map_err(|e| e.to_string())?;
    serde_json::from_slice::<Value>(&std::fs::read(path).map_err(|e| e.to_string())?)
        .ok()
        .filter(Value::is_object)
        .ok_or("Cannot read output settings. Existing settings have not been overwritten.".into())
}
pub fn load(id: &str) -> Result<Vec<Field>, String> {
    Ok(fields(id, &read()?))
}
/// Factory values for a disconnected preview; never opens or creates user files.
pub fn defaults(id: &str) -> Vec<Field> {
    fields(id, &Value::Null)
}
fn fields(id: &str, data: &Value) -> Vec<Field> {
    let defaults: Value = serde_json::from_str(DEFAULTS).unwrap();
    let mut fields = Vec::new();
    for (key, label) in [
        ("broker", "Broker (host:port)"),
        ("username", "Username"),
        ("password", "Password"),
        ("topic", "Light command topic"),
        ("host", "Host / IP"),
        ("port", "Port"),
        ("token", "Access token"),
        ("tls", "TLS"),
        ("entity", "Light entity"),
        ("light", "Light ID"),
        ("panels", "Panel IDs (comma-separated)"),
        ("protocol", "Protocol"),
        ("channel", "Channel"),
        ("fans", "Fan count"),
        ("baud", "Baud rate"),
        ("universe", "First universe"),
        ("leds", "LED count"),
        ("columns", "Columns"),
        ("serpentine", "Serpentine"),
        ("brightness", "Brightness (%)"),
        ("fps", "Frame rate (FPS)"),
        ("mode", "Mapping"),
        ("rotation", "Rotation (°)"),
        ("mirror", "Mirror"),
        ("x", "Left (0–1)"),
        ("y", "Top (0–1)"),
        ("width", "Width (0–1)"),
        ("height", "Height (0–1)"),
    ] {
        let v = if defaults["mapping"].get(key).is_some() {
            data[id]["mapping"]
                .get(key)
                .or_else(|| defaults[id]["mapping"].get(key))
                .or_else(|| data["mapping"].get(key))
                .unwrap_or(&defaults["mapping"][key])
        } else if let Some(d) = defaults[id].get(key) {
            data[id].get(key).unwrap_or(d)
        } else {
            continue;
        };
        let choices: &'static [&'static str] = match key {
            "mode" => &["canvas", "average"],
            "rotation" => &["0", "90", "180", "270"],
            "protocol" => &["ddp", "drgb"],
            "mirror" | "tls" | "serpentine" => &["false", "true"],
            _ => &[],
        };
        let value = match v {
            Value::String(s) => s.clone(),
            Value::Array(a) => a
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join(", "),
            _ => v.to_string(),
        };
        fields.push(Field {
            key,
            label,
            value,
            choices,
        })
    }
    fields
}
fn update(data: &mut Value, id: &str, values: &[String]) -> Result<(), String> {
    let defaults: Value = serde_json::from_str(DEFAULTS).unwrap();
    let schema = fields(id, data);
    if schema.len() != values.len()
        || (!data[id].is_null() && !data[id].is_object())
        || (!data[id]["mapping"].is_null() && !data[id]["mapping"].is_object())
    {
        return Err("Invalid output configuration".into());
    }
    let mut next = data.clone();
    for (field, input) in schema.iter().zip(values) {
        let k = field.key;
        let s = if k == "password" {
            input.as_str()
        } else {
            input.trim()
        };
        let invalid = || format!("Invalid {}", field.label);
        if !field.choices.is_empty() && !field.choices.contains(&s) {
            return Err(invalid());
        }
        let v = match k {
            "panels" => {
                let mut ids = vec![];
                if !s.is_empty() {
                    for part in s.split(',') {
                        ids.push(part.trim().parse::<u16>().map_err(|_| invalid())?);
                    }
                }
                if ids.len() > 150 {
                    return Err(invalid());
                }
                json!(ids)
            }
            "broker" | "username" | "password" | "topic" | "host" | "token" | "entity"
            | "protocol" | "mode" => json!(s),
            "port" if id == "adalight" => json!(s),
            "mirror" | "tls" | "serpentine" => json!(s == "true"),
            "x" | "y" | "width" | "height" => {
                let n = s.replace(',', ".").parse::<f64>().map_err(|_| invalid())?;
                if !(0.0..=1.0).contains(&n) || (n == 0. && matches!(k, "width" | "height")) {
                    return Err(invalid());
                }
                json!(n)
            }
            _ => {
                let (lo, hi) = match k {
                    "brightness" => (0, 100),
                    "fps" => (1, 200),
                    "rotation" => (0, 270),
                    "fans" => (1, 4),
                    "baud" => (1, 4_000_000),
                    "channel" => (
                        0,
                        match id {
                            "node" => 1,
                            "a1" => 2,
                            "aura" => 4,
                            _ => 3,
                        },
                    ),
                    "universe" if id == "artnet" => (0, 32767),
                    "universe" => (1, 63999),
                    "leds" | "columns" => (
                        1,
                        match id {
                            "nzxt" => 40,
                            "a1" => 60,
                            "node" | "aura" => 120,
                            _ => 4096,
                        },
                    ),
                    _ => (1, 65535),
                };
                let n = s.parse::<u32>().map_err(|_| invalid())?;
                if !(lo..=hi).contains(&n) {
                    return Err(format!("{}: {lo}–{hi}", field.label));
                }
                json!(n)
            }
        };
        if defaults["mapping"].get(k).is_some() {
            if s != field.value {
                next[id]["mapping"][k] = v
            }
        } else {
            next[id][k] = v
        }
    }
    if id == "wled"
        && next[id]["protocol"] == "drgb"
        && next[id]["leds"].as_u64().unwrap_or(0) > 490
    {
        return Err("DRGB supports up to 490 LEDs".into());
    }
    *data = next;
    Ok(())
}
pub fn save(id: &str, values: &[String]) -> Result<(), String> {
    let mut data = read()?;
    update(&mut data, id, values)?;
    let path = crate::keyboards::settings_path();
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(&tmp).map_err(|e| e.to_string())?;
    let result = (|| -> std::io::Result<()> {
        f.write_all(&serde_json::to_vec_pretty(&data)?)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    result.map_err(|e| e.to_string())
}
#[test]
fn settings_round_trip() {
    let mut data: Value = serde_json::from_str(DEFAULTS).unwrap();
    for f in crate::keyboards::FAMILIES {
        let schema = fields(f.id, &data);
        assert!(schema.len() <= 14);
        let mut v: Vec<_> = schema.iter().map(|x| x.value.clone()).collect();
        let i = schema.iter().position(|x| x.key == "brightness").unwrap();
        let old = data.clone();
        v[i] = "101".into();
        assert!(update(&mut data, f.id, &v).is_err());
        assert_eq!(data, old);
        v[i] = "73".into();
        update(&mut data, f.id, &v).unwrap();
        assert_eq!(data[f.id]["mapping"]["brightness"], 73);
        assert_eq!(data["mapping"]["brightness"], 100)
    }
}
