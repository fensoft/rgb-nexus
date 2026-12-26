// Native Rust port of LedFx · Game Of Life
// Original author: Shaun Eccles-Smith and LedFx contributors
// Git repository: https://github.com/LedFx/LedFx
// Git commit: db4b144a5b833207e5330e427ea190d9918b0ab4
// Source: ledfx/effects/game_of_life.py
// Original license: GPL-3.0
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "ledfx:game_of_life",
    name: "Game Of Life",
    source: "LedFx",
    sha256: Some("799f0986dedcf5db1cea7d1c8fa4ca01e797a5ee811db4865682321fb79bfef4"),
    audio: false,
    clock: false,
    parameters: CONTROLS,
    create: || Box::<GameOfLife>::default(),
};

// LedFx's non-audio configuration: impulse_decay = 0.01 (full rate),
// beat_inject = false. The host supplies a 22-by-6 matrix and milliseconds.
const CONTROLS: &[Parameter] = &[
    Parameter::new("base_game_speed", "Steps per second", "number", 1, 60, 30),
    Parameter::new(
        "health_check_interval",
        "Check interval (s)",
        "number",
        1,
        30,
        5,
    ),
    Parameter::new("restart_dead", "Restart still boards", "boolean", 0, 1, 1),
    Parameter::new(
        "restart_oscillating",
        "Restart oscillations",
        "boolean",
        0,
        1,
        1,
    ),
];
const WIDTH: usize = 22;
const HEIGHT: usize = 6;
type Board = [[bool; WIDTH]; HEIGHT];
const DEAD: [Color; 6] = [
    [180, 0, 0],
    [120, 0, 0],
    [60, 0, 0],
    [30, 0, 0],
    [15, 0, 0],
    [0; 3],
];
const LIVE: [Color; 6] = [
    [0, 180, 0],
    [0, 255, 0],
    [255; 3],
    [200; 3],
    [150; 3],
    [100; 3],
];

#[derive(Default)]
struct GameOfLife {
    board: Board,
    history: [Board; 5],
    random_index: u32,
    step_ms: f64,
    check_ms: f64,
    restart_dead: bool,
    restart_oscillating: bool,
    previous_ms: Option<f64>,
    last_step: f64,
    last_check: f64,
}

impl GameOfLife {
    fn populate(&mut self) {
        self.history.fill([[false; WIDTH]; HEIGHT]);
        for cell in self.board.iter_mut().flatten() {
            *cell = rand(f64::from(self.random_index)) < 0.5;
            self.random_index = self.random_index.wrapping_add(1);
        }
    }

    fn step(&mut self) {
        self.history.rotate_right(1);
        self.history[0] = self.board;
        let old = &self.history[0];
        for (y, row) in self.board.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                let mut neighbors = 0;
                for ny in [(y + HEIGHT - 1) % HEIGHT, y, (y + 1) % HEIGHT] {
                    for nx in [(x + WIDTH - 1) % WIDTH, x, (x + 1) % WIDTH] {
                        if (ny, nx) != (y, x) && old[ny][nx] {
                            neighbors += 1;
                        }
                    }
                }
                *cell = neighbors == 3 || (neighbors == 2 && old[y][x]);
            }
        }
    }

    fn stalled(&self) -> bool {
        (self.restart_dead && self.history[0] == self.history[1])
            || (self.restart_oscillating && self.history[1..].contains(&self.history[0]))
    }

    fn advance(&mut self, now: f64) {
        let previous = self.previous_ms.replace(now);
        let Some(previous) = previous.filter(|&t| t <= now) else {
            self.last_step = now;
            self.last_check = now;
            return;
        };
        if now - self.last_check >= self.check_ms {
            if self.stalled() {
                self.populate();
            }
            self.last_check = now;
        }
        let late = now - self.last_step - self.step_ms;
        if late >= 0. {
            self.step();
            self.last_step = now - late.min(now - previous);
        }
    }

    fn color(&self, x: usize, y: usize) -> Color {
        // Count all five prior boards, not just consecutive frames.
        let alive = self.history.iter().filter(|board| board[y][x]).count();
        if self.board[y][x] {
            LIVE[alive]
        } else {
            DEAD[5 - alive]
        }
    }
}

impl Effect for GameOfLife {
    fn configure_pattern(&mut self, controls: &[f64], seed: Option<u32>) {
        self.step_ms = 1000. / controls[0];
        self.check_ms = 1000. * controls[1];
        self.restart_dead = controls[2] != 0.;
        self.restart_oscillating = controls[3] != 0.;
        self.random_index = seed.unwrap_or_default();
        self.populate();
        self.previous_ms = None;
    }
    fn update(&mut self, ctx: &Context) {
        self.advance(ctx.now_ms);
    }
    fn render(&self, point: Point) -> Color {
        self.color(point.col as usize, point.row as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blinker_wraps_both_axes_and_shows_history_colors() {
        let mut game = GameOfLife {
            restart_oscillating: true,
            ..Default::default()
        };
        for x in [21, 0, 1] {
            game.board[0][x] = true;
        }
        game.step();
        assert_eq!(game.board.iter().flatten().filter(|&&c| c).count(), 3);
        assert!(game.board[5][0] && game.board[0][0] && game.board[1][0]);
        assert_eq!(game.color(0, 0), [0, 255, 0]);
        assert_eq!(game.color(0, 5), [0, 180, 0]);
        assert_eq!(game.color(21, 0), [15, 0, 0]);
        assert_eq!(game.color(21, 5), [0, 0, 0]);
        game.step();
        assert_eq!(game.color(0, 0), [255; 3]);
        assert!(!game.stalled());
        game.step();
        assert!(game.stalled());
    }

    #[test]
    fn health_check_repopulates_still_life_and_clears_history() {
        let mut game = GameOfLife::default();
        game.configure_pattern(&[10., 5., 1., 1.], Some(42));
        game.board = [[false; WIDTH]; HEIGHT];
        game.advance(10.);
        game.advance(5009.);
        assert!(!game.board.iter().flatten().any(|&v| v));
        game.advance(5010.);
        assert!(game.board.iter().flatten().any(|&v| v));
        assert_eq!(game.history[1], [[false; WIDTH]; HEIGHT]);
    }
}
