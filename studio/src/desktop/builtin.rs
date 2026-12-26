//! Built-in effects retain the market:<digest> identifiers stored in existing
//! profiles. A gallery card alone never authorizes a native renderer.
use super::*;
use base64::Engine;
use std::{collections::HashMap, sync::LazyLock};

pub(super) enum Renderer {
    Compiled(&'static compiled::EffectInfo),
    Canvas(&'static lights::Info),
}

pub(super) struct Card {
    pub renderer: Renderer,
    pub fields: Vec<Value>,
    pub preview: Frame,
}

#[derive(serde::Deserialize)]
struct GalleryEntry {
    preview: String,
    #[serde(default)]
    fields: Vec<Value>,
}

// Keep gallery export and application registration on the same identifiers.
// The original Pixelblaze key precedes the runtime helper expansion.
pub(super) fn renderers() -> impl Iterator<Item = (&'static str, Renderer)> {
    compiled::REGISTRY
        .iter()
        .filter_map(|info| {
            let key = info.id.strip_prefix("pixelblaze:").or(info.sha256)?;
            Some((key, Renderer::Compiled(info)))
        })
        .chain(
            lights::registered()
                .iter()
                .map(|info| (info.key, Renderer::Canvas(info))),
        )
}

static CARDS: LazyLock<HashMap<&'static str, Card>> = LazyLock::new(|| {
    let mut gallery: HashMap<&str, GalleryEntry> =
        serde_json::from_str(include_str!("../../../assets/catalogs/native.json"))
            .expect("native library metadata");
    let mut cards = HashMap::new();
    for (key, renderer) in renderers() {
        let Some(item) = gallery.remove(key) else {
            continue;
        };
        let pixels = base64::engine::general_purpose::STANDARD
            .decode(item.preview)
            .unwrap();
        let mut preview = [[0; 3]; 87];
        preview.as_flattened_mut().copy_from_slice(&pixels);
        let fields = match renderer {
            Renderer::Compiled(info) => native::pack_fields(info),
            Renderer::Canvas(_) => item.fields,
        };
        assert!(cards
            .insert(
                key,
                Card {
                    renderer,
                    fields,
                    preview
                }
            )
            .is_none());
    }
    cards
});

pub(super) fn by_key(key: &str) -> Option<&'static Card> {
    CARDS.get(key)
}
pub(super) fn by_id(id: &str) -> Option<&'static Card> {
    by_key(id.strip_prefix("market:")?)
}

#[test]
fn gallery_tracks_compiled_revisions_not_families() {
    assert_eq!(CARDS.len(), renderers().count());
    assert!(by_id("market:unknown").is_none());
    for key in CARDS.keys() {
        assert!(by_id(&format!("user:{key}")).is_none());
    }
}
