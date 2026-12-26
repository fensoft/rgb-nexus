// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1
// Source: https://github.com/MrMoraleDev/Lightloom/blob/dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1/effects/fire.html
// Source SHA-256: 9909818ae26278a14a73e1ed676a2018233f6d3c8ca233eda5d8a6802d914fd6
// Kernel SHA-256: 3fcadf2da58e973ad227dd8530b261610bb7ae021d99b57be8b8ce4d89deae32  visual/fire_grid.rs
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
    key: "9909818ae26278a14a73e1ed676a2018233f6d3c8ca233eda5d8a6802d914fd6",
    title: "Fire",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("visual/fire_grid.rs");

impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
