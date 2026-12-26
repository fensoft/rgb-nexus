//! Developer-only Pixelblaze import. Original downloads stay in the local
//! Marketplace; only source revisions in the checked-in catalog are inputs.
#[path = "../../../../src/effects/compiled/ascii.rs"]
mod ascii;
mod builtins;
mod compiler;

use crate::{checked_source, local};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

type Result<T> = std::result::Result<T, String>;
const HEADER: &str = "// Generated locally by RGB Nexus from a verified Pixelblaze revision.";
fn translate(row: &Value, raw: Vec<u8>) -> Result<String> {
    if row["unsupported"] == true {
        return Err(row["incompatibleReason"]
            .as_str()
            .unwrap_or("unsupported pattern")
            .into());
    }
    let key = row["sha256"].as_str().ok_or("missing digest")?;
    let title = row["title"].as_str().ok_or("missing name")?;
    let pattern = row["path"].as_str().ok_or("missing pattern id")?;
    let wrapper = std::str::from_utf8(&raw).map_err(|_| "invalid UTF-8")?;
    let adjusted;
    let wrapper = if row["pixelCompat"] == true {
        adjusted = checked_source::pixel_controls(wrapper, key);
        adjusted.as_str()
    } else {
        wrapper
    };
    let (meta, js) = wrapper.split_once("<script>\n").ok_or("unknown wrapper")?;
    let template = include_str!("../../../../studio/runtime/pixelblaze.js")
        .replace("\r\n", "\n")
        .replace(
            "/*CONTROLS*/",
            if row["audio"] == true || row["unusedAudioHook"] == true {
                checked_source::PIXEL_AUDIO_HOOK
            } else {
                ""
            },
        );
    let (before, after) = template.split_once("/*SOURCE*/").unwrap();
    let source = js
        .strip_prefix(before)
        .and_then(|js| js.strip_suffix("\n</script>"))
        .and_then(|js| js.strip_suffix(after))
        .ok_or("adapter revision differs")?
        .to_owned();
    let mut params = String::new();
    for (i, field) in meta.split("<meta property=\"").skip(1).enumerate() {
        let (name, rest) = field.split_once("\" label=\"").ok_or("invalid control")?;
        let (label, _) = rest.split_once("\" type=").ok_or("invalid label")?;
        let (min, max, default) = if i == 0 && name == "hubTempo" {
            (1, 300, 100)
        } else if i > 0 && name == format!("pb{}", i - 1) {
            if key.starts_with("febff169") && i == 1 {
                (0, 131, 0)
            } else if key.starts_with("332c246a") && i >= 4 {
                let (_, min, max, default, _) = *checked_source::SUNRISE_TIMES
                    .get(i - 4)
                    .ok_or("unexpected schedule control")?;
                (min, max, default)
            } else {
                (0, 100, 50)
            }
        } else {
            return Err("unexpected control".into());
        };
        params +=
            &format!("Parameter::new({name:?},{label:?},\"number\",{min},{max},{default}),\n");
    }
    let html = checked_source::checked(row, raw)?;
    let source = if row["pixelCompat"] == true {
        checked_source::normalize_pixel(&source, key)?
    } else {
        source
    };
    let digest = format!("{:x}", Sha256::digest(html.as_bytes()));
    let audio = row["audio"] == true;
    let (body, clock) = compiler::compile(&source, audio, row["helpers"] == true)?;
    let pin = local::manifest::ascii_pin(&body);
    let id = format!("pixelblaze:{key}");
    let credit = crate::origin::pixel(row)?;
    let url = row["url"].as_str().ok_or("missing Pixelblaze URL")?;
    if url != format!("https://patterns.electromage.com/pattern/{pattern}")
        || !pattern.bytes().all(|c| c.is_ascii_alphanumeric())
    {
        return Err("invalid pattern URL".into());
    }
    Ok(format!(
        r#"{HEADER}
// Pixelblaze pattern: {url}
{credit}
// Source SHA-256: {key}
{pin}#![allow(unused_imports,unused_parens, non_snake_case, unused_mut, unused_assignments, unused_variables, dead_code, unreachable_code)]
use crate::compiled::{{prelude::*,pixel as pb,patterns::{{self,Pattern,Program,Buffer,Grid,Volume,Tensor}},Parameter}};
pub const INFO:EffectInfo=EffectInfo{{
id:{id:?},name:{title:?},source:"Pixelblaze",sha256:Some("{digest}"),
audio:{audio},clock:{clock},parameters:&[{params}],
create:||Box::new(Pattern::<Kernel>::new({clock})),
}};
{body}"#
    ))
}

pub(super) fn run(root: &Path) -> std::result::Result<(), Box<dyn std::error::Error>> {
    local::run(
        root,
        "pixelblaze",
        "PIXEL",
        "pixels",
        1000,
        HEADER,
        translate,
    )
}
