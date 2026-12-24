//! Session-only input gates. Neither OS permission nor transient input state
//! belongs in a scene, a backup, an effect parameter or a script callback.
use super::*;
use std::collections::VecDeque;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Grant {
    #[default]
    Off,
    Allowed,
    Denied,
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Access {
    pub keyboard: Grant,
    pub screen: Grant,
}

/// Only positions on the RGB canvas enter the queue. Drop stale input
/// rather than replaying a burst when a slow effect finishes loading.
#[derive(Default)]
pub(super) struct Pulses(VecDeque<(Instant, [u16; 2])>);
impl Pulses {
    pub fn push(&mut self, now: Instant, point: [u16; 2]) {
        if self.0.len() == 64 {
            self.0.pop_front();
        }
        self.0.push_back((now, point));
    }
    #[cfg(test)]
    pub(super) fn take(&mut self, now: Instant) -> models::Points {
        self.timed(now).into_iter().map(|(p, _)| p).collect()
    }
    fn timed(&mut self, now: Instant) -> Vec<([u16; 2], f32)> {
        self.0
            .drain(..)
            .filter(|(at, _)| now.saturating_duration_since(*at) <= Duration::from_millis(250))
            .map(|(time, point)| (point, now.saturating_duration_since(time).as_secs_f32()))
            .collect()
    }
}

/// Template slots are physical positions, independent of the language
/// used to draw the legends. Project them just as workspace::compile does.
#[derive(Default, PartialEq)]
pub(super) struct Origins(Vec<models::Points>);
impl Origins {
    pub fn new(scene: &scene::Scene, keys: &[Key], points: &models::Points) -> Self {
        let keyboards: Vec<_> = scene
            .items
            .iter()
            .filter(|item| item.shape == scene::Shape::Keys && item.custom.is_none())
            .collect();
        let mut sites: Vec<models::Points> = keys
            .iter()
            .zip(points)
            .map(|(key, &[x, y])| {
                if key.w <= 0 {
                    return vec![];
                }
                if keyboards.is_empty() {
                    return vec![[x, y]];
                }
                keyboards
                    .iter()
                    .map(|item| {
                        item.rect
                            .pixel(item.local(x as f32 / 320., y as f32 / 200.))
                    })
                    .collect()
            })
            .collect();
        if keys.first().is_some_and(|k| k.w == 0) && keys.get(16).is_some_and(|k| k.name == "Esc") {
            sites[0] = sites[16].clone();
        }
        // Windows reports both Enter switches as VK_RETURN. Pick just one
        // site, using the keypad Enter for a standalone keypad template.
        #[cfg(windows)]
        if sites.len() > 101 && sites[62].is_empty() {
            sites[62] = sites[101].clone();
        }
        Self(sites)
    }
}

#[derive(Default)]
struct Edges(Option<u128>);
impl Edges {
    fn sample(&mut self, down: u128, origins: &Origins, now: Instant, pulses: &mut Pulses) {
        // Establish a baseline on activation. Held keys aren't new presses.
        let Some(old) = self.0.replace(down) else {
            return;
        };
        let mut hits = down & !old;
        while hits != 0 {
            let slot = hits.trailing_zeros() as usize;
            hits &= hits - 1;
            if let Some(sites) = origins.0.get(slot) {
                for &site in sites {
                    pulses.push(now, site);
                }
            }
        }
    }
}

// The animation/render thread may stall on a device. Sample independently
// while enabled and immediately project changes to anonymous canvas points.
// Dropping the sender stops the sampler even when no new pulse arrives.
struct Sampler {
    _stop: std::sync::mpsc::Sender<()>,
    pending: Arc<Mutex<(Pulses, bool)>>,
}
impl Sampler {
    fn start(map: Arc<Origins>, read: fn() -> Option<u128>) -> Option<Self> {
        let (stop, signal) = std::sync::mpsc::channel();
        let pending = Arc::new(Mutex::new((Pulses::default(), false)));
        let slot = pending.clone();
        thread::Builder::new()
            .name("RGB key lights".into())
            .spawn(move || {
                let mut edges = Edges::default();
                while signal.try_recv() == Err(std::sync::mpsc::TryRecvError::Empty) {
                    let Some(state) = read() else {
                        *slot.lock().unwrap() = (Pulses::default(), true);
                        break;
                    };
                    edges.sample(state, &map, Instant::now(), &mut slot.lock().unwrap().0);
                    if signal.recv_timeout(Duration::from_millis(8))
                        != Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                    {
                        break;
                    }
                }
            })
            .ok()?;
        Some(Self {
            _stop: stop,
            pending,
        })
    }
}

#[derive(Default)]
pub(super) struct Live {
    origins: Arc<Origins>,
    previous: Access,
    sampler: Option<Sampler>,
    reactive: inputs::reactive::Engine,
    screens: capture::Pool,
    held: Vec<(usize, compositor::Screen, Arc<models::Preview>)>,
    held_sites: std::sync::Weak<models::Points>,
}

impl Live {
    pub fn set_origins(&mut self, origins: Origins) {
        if *self.origins != origins {
            self.sampler = None;
            self.origins = Arc::new(origins);
        }
    }
    pub fn update(
        &mut self,
        plan: &Plan,
        points: &Arc<models::Points>,
        access: Access,
        blocked: bool,
        paused: bool,
        clock: Duration,
        now: Instant,
        pulses: &mut Pulses,
        frames: &mut inputs::LayerFrames,
        read: fn() -> Option<u128>,
    ) {
        if self.previous.keyboard != access.keyboard || blocked || plan.reactions.is_empty() {
            self.sampler = None;
            self.reactive = Default::default();
        }
        self.previous = access;
        if blocked || plan.reactions.is_empty() && plan.screens.is_empty() {
            self.screens = Default::default();
            self.held.clear();
            pulses.0.clear();
            return;
        }
        frames.colors.resize(plan.layer_count, None);
        frames.errors.resize(plan.layer_count, None);
        if paused {
            self.sampler = None;
            pulses.0.clear();
        }
        let mut denied = access.keyboard == Grant::Denied;
        if !paused && !plan.reactions.is_empty() && access.keyboard == Grant::Allowed {
            if self.sampler.is_none() {
                self.sampler = Sampler::start(self.origins.clone(), read);
            }
            if let Some(sampler) = &self.sampler {
                let mut slot = sampler.pending.lock().unwrap();
                denied = slot.1;
                for (time, point) in slot.0 .0.drain(..) {
                    pulses.push(time, point);
                }
            } else {
                denied = true;
            }
            if denied {
                self.reactive = Default::default();
            }
        }
        if denied {
            for &(i, _, _) in &plan.reactions {
                frames.errors[i] = Some("Accès au clavier refusé".into());
            }
        }
        self.reactive
            .update_timed(&plan.reactions, clock, points, &pulses.timed(now), frames);

        if access.screen != Grant::Allowed || plan.screens.is_empty() {
            self.held.clear();
            self.screens = Default::default();
            if access.screen == Grant::Denied {
                for (i, _) in &plan.screens {
                    frames.errors[*i] = Some("Accès à l’écran refusé".into());
                }
            }
        } else if paused {
            // Stop the OS reader and keep only the LED colors, not the image.
            self.screens = Default::default();
            self.held.retain(|(i, config, _)| {
                self.held_sites.as_ptr() == Arc::as_ptr(points)
                    && plan
                        .screens
                        .iter()
                        .any(|(slot, s)| slot == i && s == config)
            });
            for (i, _, colors) in &self.held {
                frames.colors[*i] = Some(colors.clone());
            }
        } else {
            self.screens.update(&plan.screens, points, frames);
            self.held_sites = Arc::downgrade(points);
            self.held.clear();
            for (i, config) in &plan.screens {
                if let Some(colors) = &frames.colors[*i] {
                    self.held.push((*i, config.clone(), colors.clone()));
                }
            }
        }
    }
}
#[cfg(test)]
mod tests;
