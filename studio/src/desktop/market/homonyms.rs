//! Reviewed Lightscript revisions only. A matching title is never a merge key.
use super::super::Profile;
use super::Listing;
use std::collections::HashMap;

// (preferred revision, compatible revision). Keep both playback IDs, including
// their own controls, previews and saved parameters. Never rewrite a profile.
const EQUIVALENTS: &[(&str, &str)] = &[
    // ORGB: Mosaic and MotionMosaic share the same kernel and control schema.
    (
        "32ae7786f3a4ba9dec00ff1070f9d0c704b877d24b5306be3d0591d83a4814f1",
        "221684f31ab17386858999e2d9f088133cfd2f6e0fe3fcd948abbed1e8bab839",
    ),
    // Solar System
    (
        "59b160cc3e860f7a1dbdbfd3390c2fc3acd6553d70a5a3f2eaac382d3105708d",
        "5e7cb0bd1c726343876e69fca5d705588d70ab0371a681ce97ee3174c5c9871b",
    ),
    // Pixel Fill: original and reformatted mirror.
    (
        "f8d219dff60c967ddc88c3a33cbc64da0cea400a71f7fd45774bd0f294fc6efa",
        "a998da08f7f0f1147dd28c4231852096bb6fbc43a4bd800e9ba442d6566c6b30",
    ),
    // Solid Color: Lightloom also offers optional breathing (off by default).
    (
        "094c9e02aafc720eba8ece7bd9e55ef3549aa3e9913cbc241ed3d5d4b599baf4",
        "9d49774cc94ddad106f39cfb64cd570bfbba51b77711f82da4f6737a5f62b660",
    ),
];

pub(super) struct VariantName {
    pub(super) tag: String,
    pub(super) full: String,
}

pub(super) fn consolidate(rows: &mut Vec<Listing>, profile: &Profile) {
    for &(primary, other) in EQUIVALENTS {
        let find = |key: &str| rows.iter().position(|row| row.key == key);
        let (Some(a), Some(b)) = (find(primary), find(other)) else {
            continue;
        };
        if rows[a].native != rows[b].native || rows[a].category != rows[b].category {
            continue;
        }
        let alias = rows.remove(b);
        let row = &mut rows[a - usize::from(b < a)];
        row.search.push(' ');
        row.search.push_str(&alias.search);
        row.merge(alias, profile);
    }

    // Resolve once, across pages and filters, never in the preview loop.
    let mut counts = HashMap::new();
    for row in rows.iter().filter(|r| r.source == 1) {
        *counts.entry(row.title.clone()).or_insert(0usize) += 1;
    }
    for row in rows
        .iter_mut()
        .filter(|r| r.source == 1 && counts[&r.title] > 1)
    {
        let tag = match row.key.as_str() {
            "8e963b38b5efe81f7b0ef6a070135b3788e047e98ddf7304ea35a24c3b8ed7e7" => "×1",
            "24aeac9ad373c0be4797d17c69c0bd2c3d5eaa9b66b0014127c8f43806e71863" => "×10",
            _ => match row.repo.split_once('/') {
                Some((author, "SignalRGB_LightScripts" | "SignalRGB_Effects")) => author,
                Some((_, repo)) => repo,
                None => &row.repo,
            },
        };
        row.variant_name = Some(VariantName {
            full: format!("{} · {tag}", row.title),
            tag: tag.to_owned(),
        });
    }
}
