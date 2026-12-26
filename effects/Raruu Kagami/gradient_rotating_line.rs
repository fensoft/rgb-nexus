// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Raruu Kagami
// Git repository: https://github.com/Raruu/SignalRGB_LightScripts
// Git commit: 3fe160c96a7ac1075eabf02d92c4522e656086a5
// Source: https://github.com/Raruu/SignalRGB_LightScripts/blob/3fe160c96a7ac1075eabf02d92c4522e656086a5/GradientLine.html
// Source SHA-256: ea1e27dba6e264c490c334c21aedfbd236bd64363935737dad89a0988d1ec2b1
// Kernel SHA-256: ff536775574ff5d0db44a3075ed34b6147bd7ab0c557065a573885c9a0a342c5  rotating/channels.rs
// Kernel SHA-256: adefc5fe2f38f022fc31fd6214019622bdf8bfe51763ee83f07a8f06258d19ff  rotating/gradient.rs
// Kernel SHA-256: f62ba80e6c655a33e0461f0aa2b4438eaec52991153fcf9781ba952d9e72dff6  rotating/line.rs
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
    key: "ea1e27dba6e264c490c334c21aedfbd236bd64363935737dad89a0988d1ec2b1",
    title: "Gradient Rotating Line",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/channels.rs");

light_kernel!("rotating/gradient.rs");

const CONTINUOUS: bool = false;
const THROTTLED: bool = false;
const ACCUMULATE: bool = !CONTINUOUS && !THROTTLED;

light_kernel!("rotating/line.rs");

impl Snapshot for Kernel {}
