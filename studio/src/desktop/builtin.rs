//! Built-in effects retain the market:<digest> identifiers stored in existing
//! profiles. A gallery card alone never authorizes a native renderer.
use super::*;
use base64::Engine;
use std::{collections::HashMap, sync::LazyLock};

pub(super) enum Renderer {
    #[cfg(windows)]
    IRacing,
    Screen(screen_effects::Kind),
    Media(media_effects::Kind),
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
    #[cfg(windows)]
    cards.insert(
        iracing::KEY,
        Card {
            renderer: Renderer::IRacing,
            fields: iracing::fields(),
            preview: iracing::preview(),
        },
    );
    for (key, kind) in media_effects::registered() {
        cards.insert(
            key,
            Card {
                renderer: Renderer::Media(kind),
                fields: kind.fields(),
                preview: kind.preview(),
            },
        );
    }
    for (key, kind) in screen_effects::registered() {
        cards.insert(
            key,
            Card {
                renderer: Renderer::Screen(kind),
                fields: kind.fields(),
                preview: kind.preview(),
            },
        );
    }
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
            #[cfg(windows)]
            Renderer::IRacing => unreachable!("telemetry cards have no offline JS metadata"),
            Renderer::Compiled(info) => native::pack_fields(info),
            Renderer::Canvas(_) => item.fields,
            Renderer::Media(_) | Renderer::Screen(_) => {
                unreachable!("screen cards have no offline JS metadata")
            }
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
    assert_eq!(
        CARDS.len(),
        renderers().count()
            + media_effects::registered().count()
            + screen_effects::registered().count()
            + usize::from(cfg!(windows))
    );
    assert!(by_id("market:unknown").is_none());
    for key in CARDS.keys() {
        assert!(by_id(&format!("user:{key}")).is_none());
    }
}
