// Git author (original native preset): fensoft
// Git repository: https://github.com/fensoft/rgb-nexus
// Git commit: 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Original native preset: src/effects.rs
//! The original Rust preset. Its legacy catalog index and color curve are stable.
use crate::compiled::prelude::*;

pub const INFO: EffectInfo = EffectInfo {
    id: "rainbow",
    name: "Rainbow",
    source: "Native",
    sha256: None,
    audio: false,
    clock: false,
    parameters: &[],
    create: || Box::<Rainbow>::default(),
};

#[derive(Default)]
struct Rainbow {
    phase: f32,
}

impl Effect for Rainbow {
    fn update(&mut self, ctx: &Context) {
        self.phase = ctx.now_ms as f32 / 1000. / 8.;
    }
    fn render(&self, p: Point) -> Color {
        super::super::hsv(p.x as f32 - self.phase, 1.)
    }
}

pub(in crate::effects) fn legacy(point: crate::Point) -> Color {
    super::super::hsv(point.x - point.t / 8., 1.)
}
