//! One timeline per worker. Simulated time bounds search; scaled layer time drives replay.
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    time::{Duration, Instant},
};

pub(super) const LIMIT: usize = 16 * 1024 * 1024;
const CAPTURE: f64 = 300_000.;
const MIN_FRAMES: usize = 24;
type Rgb = [u8; 3];

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    #[default]
    Direct,
    Native,
    Capture,
    Checking,
    Verified,
    Approximate,
}
#[derive(Default, Clone, Copy, Debug)]
pub(crate) struct Status {
    pub phase: Phase,
    pub accepts_taps: bool,
    pub elapsed_ms: f64,
    pub captured_ms: f64,
    pub loop_ms: f64,
    pub bytes: usize,
    pub limited: bool,
    pub reason: &'static str,
    pub calculated: f64,
    pub simulation_fps: f64,
    pub compute_ms: f64,
    pub replayed: f64,
}
struct Sample {
    time: f64,
    hash: u64,
    totals: [u32; 3],
    rgb: Box<[Rgb]>,
    // Number of consecutive matching pairs at lag (index + 1).
    matched: usize,
    period: f64,
}
fn cost(points: usize) -> usize {
    std::mem::size_of::<Sample>() + 3 * points
}
fn difference(a: &[Rgb], b: &[Rgb]) -> u64 {
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(&x, &y)| u64::from(x.abs_diff(y)).pow(2))
        .sum()
}
#[derive(PartialOrd, Ord, PartialEq, Eq)]
struct Seam {
    short: bool,
    error: u64,
    light: u64,
    duration: std::cmp::Reverse<u64>,
    first: usize,
    last: usize,
}
#[derive(Default)]
pub(super) struct Cache {
    pub status: Status,
    frames: Vec<Sample>,
    count: usize,
    previous: f64,
    deadline: f64,
    start: usize,
    end: usize,
    origin: f64,
    best: Option<Seam>,
    scan: (usize, usize),
}
impl Cache {
    pub fn new(points: usize, budget: usize) -> Self {
        let n = (budget / cost(points)).min(9000);
        if points == 0 || n < MIN_FRAMES {
            return Self::direct("Mémoire ou points insuffisants");
        }
        Self {
            frames: Vec::with_capacity(n),
            deadline: 2. * CAPTURE,
            status: Status {
                phase: Phase::Capture,
                bytes: n * std::mem::size_of::<Sample>(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
    pub fn direct(reason: &'static str) -> Self {
        Self {
            status: Status {
                reason,
                ..Default::default()
            },
            ..Default::default()
        }
    }
    pub fn play(&self, t: f64) -> Option<&[Rgb]> {
        if self.end == 0 {
            return None;
        }
        let at = self.frames[self.start].time + (t - self.origin).rem_euclid(self.status.loop_ms);
        let range = &self.frames[self.start..self.end];
        Some(&range[range.partition_point(|f| f.time <= at).saturating_sub(1)].rgb)
    }
    // Compare every LED in place. Bucket mean squared error before breaking ties
    // by total brightness, then prefer longer loops. End is inclusive here.
    fn seam(&mut self, a: usize, b: usize) {
        let first = &self.frames[a];
        let last = &self.frames[b];
        if b - a + 1 < MIN_FRAMES || last.time - first.time < 1000. {
            return;
        }
        let duration = last.time - first.time;
        let short = duration < 10_000.;
        let n = first.rgb.len() as u64;
        let mut light = 0u64;
        let mut lower = 0u64;
        for (x, y) in first.totals.into_iter().zip(last.totals) {
            lower += u64::from(x.abs_diff(y)).pow(2);
            light += u64::from(x) + u64::from(y);
        }
        // Cauchy-Schwarz, per channel: sum(delta)^2 <= n * sum(delta^2).
        // Prune only if even the best possible per-pixel score loses. Ties
        // still require a full RGB comparison, including LED positions.
        if self.best.as_ref().is_some_and(|best| {
            (short, lower / (3 * n * n), light) > (best.short, best.error, best.light)
        }) {
            return;
        }
        let diff = difference(&first.rgb, &last.rgb) / (3 * n);
        let rank = Seam {
            short,
            error: diff,
            light,
            duration: std::cmp::Reverse(duration as u64),
            first: a,
            last: b,
        };
        if self.best.as_ref().is_none_or(|old| rank < *old) {
            self.best = Some(rank)
        }
    }
    // Discard the warm-up and second pass, without copying pixel buffers.
    fn keep_loop(&mut self) {
        self.frames.truncate(self.end);
        self.frames.drain(..self.start);
        self.frames.shrink_to_fit();
        self.end = self.frames.len();
        self.start = 0;
        self.status.bytes = self.frames.capacity() * std::mem::size_of::<Sample>()
            + self.frames.len() * std::mem::size_of_val(self.frames[0].rgb.as_ref());
    }
    pub(super) fn finish(&mut self, t: f64) {
        if let Some(Seam {
            first: a, last: b, ..
        }) = self.best
        {
            self.start = a;
            self.end = b + 1;
            self.origin = t;
            let end_time = self.frames.get(b + 1).map_or_else(
                || 2. * self.frames[b].time - self.frames[b - 1].time,
                |s| s.time,
            );
            self.status.loop_ms = end_time - self.frames[a].time;
            self.status.phase = Phase::Approximate;
            self.keep_loop();
        } else {
            *self = Self::direct("Séquence trop courte");
        }
    }
    pub(super) fn end_capture(&mut self, simulated: f64) {
        self.status.phase = Phase::Checking;
        self.deadline = simulated.min(CAPTURE) + CAPTURE;
    }
    pub fn advance(&mut self, simulated: f64, t: f64) {
        if !matches!(self.status.phase, Phase::Capture | Phase::Checking) {
            return;
        }
        if self.status.phase == Phase::Capture
            && (simulated >= CAPTURE || self.frames.len() == self.frames.capacity())
        {
            self.status.limited = simulated < CAPTURE && self.frames.capacity() < 9000;
            self.end_capture(simulated);
        }
        self.status.elapsed_ms = simulated.min(self.deadline);
        if simulated >= self.deadline {
            self.finish(t);
        }
    }
    pub fn observe(&mut self, simulated: f64, t: f64, rgb: &[Rgb]) {
        self.advance(simulated, t);
        if !matches!(self.status.phase, Phase::Capture | Phase::Checking) {
            return;
        }
        if self.count > 0 && t <= self.previous {
            return;
        }
        let mut h = DefaultHasher::new();
        rgb.hash(&mut h);
        let hash = h.finish();
        let i = self.count;
        let n = self.frames.len();
        if self.status.phase == Phase::Capture {
            self.frames.push(Sample {
                time: t,
                hash,
                totals: rgb.iter().fold([0u32; 3], |mut sum, rgb| {
                    for i in 0..3 {
                        sum[i] += u32::from(rgb[i]);
                    }
                    sum
                }),
                rgb: rgb.into(),
                matched: 0,
                period: 0.,
            });
            self.status.captured_ms = simulated;
            self.status.bytes += std::mem::size_of_val(rgb);
            if n + 1 >= MIN_FRAMES {
                self.seam(0, n);
            }
        }
        // The second pass may extend past the storage limit. Only its current
        // frame is needed. A signature is a filter, never the acceptance test.
        for lag in MIN_FRAMES.max(i.saturating_sub(n) + 1)..=n {
            let j = i - lag;
            let mut run = self.frames[lag - 1].matched;
            if hash != self.frames[j].hash {
                self.frames[lag - 1].matched = 0;
                continue;
            }
            if run > 0 {
                let dt = self.frames[j].time - self.frames[j - 1].time;
                let drift = (t - self.frames[j].time) - self.frames[lag - 1].period;
                if (t - self.previous - dt).abs() > dt * 0.35 + 2. || drift.abs() > dt * 0.75 + 2. {
                    run = 0;
                }
            }
            // Skip long stills before doing a full RGB comparison on every lag.
            if run == 0 && (i > n || j > 0 && self.frames[j - 1].hash == hash) {
                self.frames[lag - 1].matched = 0;
                continue;
            }
            if self.frames[j].rgb.as_ref() != rgb {
                self.frames[lag - 1].matched = 0;
                continue;
            }
            if run == 0 {
                self.frames[lag - 1].matched = 0;
                let gap = t - self.previous;
                let nominal = self.frames[j + 1].time - self.frames[j].time;
                if (gap - nominal).abs() > nominal * 0.5 + 2. {
                    continue;
                }
                self.frames[lag - 1].period = t - self.frames[j].time;
            }
            run += 1;
            self.frames[lag - 1].matched = run;
            if run == lag {
                let a = j + 1 - lag;
                let duration = self.frames[j].time - self.frames[a].time;
                if duration >= 750. && self.frames[a..=j].iter().any(|f| f.hash != hash) {
                    self.start = a;
                    self.end = j + 1;
                    self.origin = t - duration;
                    self.status.loop_ms = self.frames[lag - 1].period;
                    self.status.phase = Phase::Verified;
                    self.keep_loop();
                    return;
                }
                self.frames[lag - 1].matched = 0;
            }
        }
        self.previous = t;
        self.count += 1;
        // Amortize the triangular seam scan. Always have a cheap first-to-last
        // fallback even when paused across the deadline.
        let until = Instant::now() + Duration::from_micros(650);
        while self.scan.1 < self.frames.len() && Instant::now() < until {
            let (a, b) = self.scan;
            if a + MIN_FRAMES > b + 1 {
                self.scan = (0, b + 1);
                continue;
            }
            self.seam(a, b);
            self.scan.0 += 1;
        }
    }

    pub fn searching(&self) -> bool {
        matches!(self.status.phase, Phase::Capture | Phase::Checking)
    }

    // The UI's clock has advanced by real scaled time, not by the duration
    // of the simulation. Keep verified loops in phase with their first pass.
    pub fn align(&mut self, base: f64, now: f64) {
        if self.end != 0 {
            self.origin = match self.status.phase {
                Phase::Verified => (base + self.frames[0].time).min(now),
                _ => now,
            };
        }
    }

    pub fn pending(&mut self) -> Self {
        let job = std::mem::take(self);
        self.status = job.status;
        job
    }
}

#[cfg(test)]
#[path = "loops_tests.rs"]
mod tests;
