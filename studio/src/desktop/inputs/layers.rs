use super::*;
use compositor::{Mix, Source};
use std::collections::HashMap;

#[derive(Clone, Default)]
pub(in super::super) struct LayerFrames {
    pub colors: Vec<Option<Arc<models::Preview>>>,
    pub errors: Vec<Option<String>>,
}

pub(super) struct Active {
    id: String,
    feed: Result<Feed, String>,
}

pub(in super::super) struct LayerFeeds {
    pub(in super::super) screen: screen_effects::Input,
    pub(super) feeds: HashMap<u64, Active>,
    pub(super) load: Loader,
    pub(crate) fps: u64,
}

impl Default for LayerFeeds {
    fn default() -> Self {
        Self {
            screen: Default::default(),
            feeds: HashMap::new(),
            load: store::load_installed,
            fps: 30,
        }
    }
}

impl LayerFeeds {
    pub fn statuses(&self) -> Vec<(u64, String, loops::Status)> {
        self.feeds
            .iter()
            .filter_map(|(&instance, active)| {
                Some((
                    instance,
                    active.id.clone(),
                    active.feed.as_ref().ok()?.status(),
                ))
            })
            .collect()
    }
    pub fn invalidate(&mut self, removed: &std::collections::BTreeSet<String>) {
        self.feeds.retain(|_, active| !removed.contains(&active.id));
    }

    pub fn update(
        &mut self,
        mix: &Mix,
        paused: bool,
        layout: &Arc<ScriptLayout>,
        tap: Option<[u16; 2]>,
        revision: u64,
    ) -> LayerFrames {
        let n = mix.layers.len();
        let mut frames = LayerFrames {
            colors: vec![None; n],
            errors: vec![None; n],
        };
        // Instance IDs follow reorders; the script ID additionally guards
        // against a replacement reusing the old layer's instance number.
        let layers = mix
            .layers
            .iter()
            .take(compositor::MAX_LAYERS)
            .enumerate()
            .filter(|(_, l)| l.visible && l.opacity != 0);
        self.feeds.retain(|key, active| {
            layers.clone().any(|(_, l)| {
                matches!(&l.source, Source::Script { instance, id, .. }
                if key == instance && *id == active.id)
            })
        });
        let load = self.load;
        for (index, layer) in layers {
            let Source::Script {
                id,
                params,
                instance,
            } = &layer.source
            else {
                continue;
            };
            let active = self.feeds.entry(*instance).or_insert_with(|| {
                let mut initial = Control::default();
                initial.configure(params, Some(layout), paused, layer.speed, revision);
                Active {
                    id: id.clone(),
                    feed: Feed::script(id, load, initial).map_err(|e| e.to_string()),
                }
            });
            match &active.feed {
                Ok(feed) => {
                    let mut c = feed.control.lock().unwrap();
                    // Keep healthy live VMs stable across unrelated downloads.
                    // A recording or replay must revalidate before publishing.
                    let revision = if c.status.phase == loops::Phase::Direct
                        && c.latest.is_some()
                        && c.error.is_none()
                    {
                        c.revision
                    } else {
                        revision
                    };
                    c.configure(params, Some(layout), paused, layer.speed, revision);
                    c.set_screen(id, &self.screen);
                    c.fps = self.fps;
                    if let Some(point) = tap {
                        c.interact(point);
                    }
                    // Like Source::Screen, an inactive display layer is
                    // transparent: do not cover the rest of the mix in black.
                    if !screen_effects::is_screen(id)
                        || !matches!(c.screen, screen_effects::Input::Off)
                    {
                        frames.colors[index] = c.latest.clone();
                    }
                    frames.errors[index] = c.error.clone();
                }
                Err(error) => frames.errors[index] = Some(error.clone()),
            }
        }
        frames
    }
}
