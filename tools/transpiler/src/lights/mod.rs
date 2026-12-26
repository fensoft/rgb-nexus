//! Revision-specific Canvas lowerings. Only developer-reviewed Rust templates
//! are emitted; neither HTML nor JS expressions are pasted into Rust code.
// Keep reviewed Rust code in one place. Both stage and production
// modules refer to the same files, pinned by content below.
macro_rules! part {
    ($path:expr) => {
        concat!("\nlight_kernel!(\"", $path, "\");\n")
    };
}
mod audio;
mod eq;
mod grid;
mod interaction;
mod organic;
mod orgb;
mod rotating;
mod specials;
mod visual;
use crate::{checked_source, local};
use serde_json::Value;
use std::path::Path;
const HEADER: &str = "// Generated locally by RGB Nexus from a verified Lightscript revision.";

fn translate(row: &Value, raw: Vec<u8>) -> Result<String, String> {
    let html = checked_source::checked(row, raw)?;
    let key = row["sha256"].as_str().ok_or("missing hash")?;
    let title = row["title"].as_str().ok_or("missing title")?;
    let source = regex::Regex::new(r"(?is)<script\b[^>]*>(.*?)</script\s*>")
        .unwrap()
        .captures_iter(&html)
        .map(|c| c[1].to_owned())
        .collect::<Vec<_>>()
        .join("\n");
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_javascript::LANGUAGE.into())
        .unwrap();
    let tree = parser.parse(&source, None).ok_or("missing syntax tree")?;
    if tree.root_node().has_error() {
        return Err("unsupported syntax".into());
    }
    let id = &key[..8];
    let body = visual::lower(id, &source, tree.root_node())
        .or_else(|| specials::lower(id, &source, tree.root_node()))
        .or_else(|| grid::lower(id, &source))
        .or_else(|| eq::lower(id, &source))
        .or_else(|| organic::lower(id, &source))
        .or_else(|| rotating::lower(id, &source))
        .or_else(|| orgb::lower(id, &source))
        .or_else(|| audio::lower(id, &source))
        .or_else(|| interaction::lower(id, &source))
        .ok_or_else(|| fallback_reason(id))?;
    let audio = row["audio"] == true;
    let (pins, parts) = crate::local::manifest::kernel_sources(&body, crate::local::kernels())
        .ok_or("missing or invalid rendering kernel")?;
    let normalized = format!("{body}\n{parts}")
        .split_whitespace()
        .collect::<String>();
    let taps = normalized.contains("fntap(");
    let calendar = normalized.contains("h.hour") || normalized.contains("h.minute");
    let dense = normalized.contains("constDENSE:bool=true;");
    // Sparse draws only paint the requested LED coordinates. A snapshot of
    // kernel state lets a paused remap evaluate new sites without a live tick.
    let body = if dense {
        let body = body.replacen("struct Kernel", "#[derive(Clone)] struct Kernel", 1);
        format!("{body}\nimpl Snapshot for Kernel{{fn snapshot(&self)->Option<Box<dyn Light>>{{Some(Box::new(self.clone()))}}}}")
    } else {
        format!("{body}\nimpl Snapshot for Kernel{{}}")
    };
    let credit = crate::origin::lightscript(row)?;
    Ok(format!(
        r#"{HEADER}
{credit}
// Source SHA-256: {key}
{pins}#![allow(dead_code,unused_imports,unused_variables,unused_mut,unused_parens,non_snake_case)]
use super::*;
pub(super) const INFO:Info=Info{{key:{key:?},title:{title:?},audio:{audio},taps:{taps},dense:{dense},calendar:{calendar},create:||Box::<Kernel>::default()}};
{body}"#
    ))
}
pub(super) fn run(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    local::run(
        root,
        "lightscripts",
        "LIGHT",
        "lights",
        64,
        HEADER,
        translate,
    )
}

#[test]
fn rejects_an_edited_revision_before_lowering() {
    let row = serde_json::json!({"sha256":"b745446b","title":"Custom Color Cycle"});
    assert_eq!(
        translate(&row, b"changed".to_vec()).unwrap_err(),
        "Révision modifiée"
    );
}

// A missing port isn't an RGB comparison failure. Keep the specific reason in
// the local report so a new revision never inherits an old diagnosis by title.
fn fallback_reason(id: &str) -> &'static str {
    match id{
        "a998da08"|"f8d219df"=>"Pixel Fill: the host does not run onfillMethodChanged; markForFillFunction remains a no-op",
        "f55ae649"=>"initialization requires parameter callbacks not invoked at startup",
        "ffb85c34"=>"WebGL shader; the Canvas host only paints the error fallback",
        "19c69c74"=>"console-specific vector paths, sprites and animated buttons",
        "82811c34"=>"remote background loading, weather layers and audio envelopes",
        "6ca23090"=>"configurable shape engine, per-object JSON, bitmap fonts and audio metrics",
        "da3f5c18"=>"eight randomized renderers with crossfades, scheduled sleep and taps",
        "190e5eb4"|"424afac4"=>"multi-scene drawing, quadratic curves, particles and tap postprocessing",
        _=>"no reviewed Canvas lowering",
    }
}
