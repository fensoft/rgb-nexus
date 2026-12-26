// Rust port of https://github.com/wled/WLED at cfd79d91833149bd5f35764eff814a64296c2ccd.
// Copyright (c) 2016-present Christian Schwinne and individual WLED contributors.
// EUPL-1.2-or-later; see LICENSE.upstream.
// wled00/FX.cpp: mode_2Dgameoflife by Ewoud Wijma, modified by Brandon Butler.
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "wled:game_of_life",
    name: "Game Of Life",
    source: "WLED",
    sha256: Some("0ffbe083cb606705c7ddb00730f607c1dc138e5fe5977b505fc26d970cb9d6ca"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("speed", "Speed", "number", 0, 255, 128),
        Parameter::new("blur", "Blur", "number", 0, 255, 0),
        Parameter::new("mutation", "Mutation", "boolean", 0, 1, 0),
    ],
    create: || Box::<Life>::default(),
};
use crate::compiled::upstream_wled::{rainbow, random};

const N: usize = 22 * 6;
struct Life {
    alive: [bool; N],
    oscillator: [bool; N],
    spaceship: [bool; N],
    color: [Color; N],
    generation: u16,
    next: u64,
    rng: u32,
    interval: u64,
    fade: u16,
    mutation: bool,
}
impl Default for Life {
    fn default() -> Self {
        Self {
            alive: [false; N],
            oscillator: [false; N],
            spaceship: [false; N],
            color: [[0; 3]; N],
            generation: 1,
            next: 0,
            rng: 1,
            interval: 1000 / 21,
            fade: 255,
            mutation: false,
        }
    }
}

fn fade(c: Color, amount: u16) -> Color {
    c.map(|v| ((u16::from(v) * (256 - amount)) >> 8) as u8)
}

impl Life {
    fn reset(&mut self, now: u64) {
        self.oscillator.fill(false);
        self.spaceship.fill(false);
        self.generation = 1;
        self.next = now + 1280;
        for i in 0..N {
            self.alive[i] = random(&mut self.rng, 3) == 0;
            self.color[i] = if self.alive[i] {
                rainbow(random(&mut self.rng, 256) as u8)
            } else {
                [0; 3]
            };
        }
    }

    fn step(&mut self, now: u64) {
        let repeat = self.alive == self.oscillator
            || self.alive == self.spaceship
            || !self.alive.contains(&true);
        if self.generation % 16 == 0 {
            self.oscillator = self.alive;
        }
        // Four generations per diagonal step, lcm(22, 6) steps to wrap.
        if self.generation % 264 == 0 {
            self.spaceship = self.alive;
        }
        let mut next = self.alive;
        let mut birth = rainbow(128);
        // Keep WLED's reverse traversal: a neighbor already marked for death
        // still counts for B3/S23, but cannot pass on its color.
        for i in (0..N).rev() {
            let (x, y) = (i % 22, i / 22);
            let mut neighbors = 0;
            let mut count = 0;
            let mut parents = [0; 3];
            for dy in [5, 0, 1] {
                for dx in [21, 0, 1] {
                    let j = ((y + dy) % 6) * 22 + (x + dx) % 22;
                    if i != j && self.alive[j] {
                        neighbors += 1;
                        if next[j] && neighbors <= 3 {
                            parents[count] = j;
                            count += 1;
                        }
                    }
                }
            }
            next[i] = if self.alive[i] {
                matches!(neighbors, 2 | 3)
            } else {
                let mutation = self.mutation && random(&mut self.rng, 128) == 0;
                neighbors == if mutation { 2 } else { 3 }
            };
            if !next[i] {
                self.color[i] = fade(self.color[i], self.fade);
            } else if !self.alive[i] {
                if count != 0 {
                    birth = self.color[parents[random(&mut self.rng, count as u32) as usize]];
                }
                self.color[i] = birth;
            }
        }
        self.alive = next;
        if repeat {
            self.generation = 0;
            self.next += 1024;
        } else {
            self.generation = self.generation.wrapping_add(1);
            self.next = now;
        }
    }
}
impl Effect for Life {
    fn configure_pattern(&mut self, p: &[f64], seed: Option<u32>) {
        self.interval = 1000 / (1 + p[0] as u64 * 41 / 255);
        self.fade = 255 - p[1] as u16 * 251 / 255;
        self.mutation = p[2] != 0.;
        self.rng = seed.unwrap_or(1);
    }
    fn update(&mut self, ctx: &Context) {
        let now = ctx.now_ms as u64;
        if self.next == 0 || (self.generation == 0 && now >= self.next) {
            self.reset(now);
        } else if now >= self.next + self.interval || self.next.abs_diff(now) > 2000 {
            self.step(now);
        } else {
            for (alive, c) in self.alive.iter().zip(&mut self.color) {
                if !alive {
                    *c = fade(*c, 2);
                }
            }
        }
    }
    fn render(&self, point: Point) -> Color {
        self.color[point.i as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blinker_wraps_at_both_edges_and_inherits_color() {
        let mut life = Life::default();
        for i in [21, 0, 1] {
            life.alive[i] = true;
            life.color[i] = [255, 0, 0];
        }
        life.step(100);
        assert_eq!(life.alive.iter().filter(|&&b| b).count(), 3);
        for i in [110, 0, 22] {
            assert!(life.alive[i]);
            assert_eq!(life.color[i], [255, 0, 0]);
        }
        assert_eq!(life.color[21], [0; 3]);
    }

    #[test]
    fn stationary_block_triggers_repeat_pause_after_snapshot() {
        let mut life = Life::default();
        for i in [0, 1, 22, 23] {
            life.alive[i] = true;
        }
        life.generation = 16;
        life.step(100);
        assert_eq!(life.generation, 17);
        life.step(150);
        assert_eq!(life.generation, 0);
        assert_eq!(life.next, 1124);
    }
}
