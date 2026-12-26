// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a/Effects/Explosion/Explosion.html
// Source SHA-256: b8dc8058c37eca95cb62667fd482b4607d5cbd9cf525c3ff878d136ace8c9225
// Kernel SHA-256: 42892b3c0034bfde5cc47a06dd0308eeca8b5f6bced3ee40e54d106ee7f661e1  visual/explosion.rs
#![allow(
    dead_code,
    unused_imports,
    unused_variables,
    unused_mut,
    unused_parens,
    non_snake_case
)]
use super::*;
pub(super) const INFO: Info = Info {
    key: "b8dc8058c37eca95cb62667fd482b4607d5cbd9cf525c3ff878d136ace8c9225",
    title: "Explosion",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("visual/explosion.rs");

impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
