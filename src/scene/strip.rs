//! Wiring order is independent of the continuous rail. Control points use
//! thousandths of the unrotated item, not pixels of a particular viewport.
use super::{Item, MAX_PIXELS};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Strip {
    pub points: Vec<[i32; 2]>,
    pub closed: bool,
    pub circle: bool,
    pub reverse: bool,
    /// Zero-based start position, counted in the chosen direction on open rails.
    pub first: usize,
    /// A one-LED strip has no index to shift. Allow positioning it in percent.
    pub single: Option<u8>,
}

impl Strip {
    pub const MAX_POINTS: usize = 64;

    pub fn rectangle() -> Self {
        Self {
            points: vec![[0, 0], [1000, 0], [1000, 1000], [0, 1000]],
            closed: true,
            ..Self::default()
        }
    }

    pub fn custom(&self) -> bool {
        self.circle || !self.points.is_empty()
    }

    pub fn valid(&self) -> bool {
        if self.first >= MAX_PIXELS || self.single.is_some_and(|p| p > 100) {
            return false;
        }
        if self.points.is_empty() {
            return self.circle == self.closed;
        }
        let min = if self.closed { 3 } else { 2 };
        !self.circle
            && (min..=Self::MAX_POINTS).contains(&self.points.len())
            && self.points.iter().flatten().all(|v| (0..=1000).contains(v))
            && self.points.windows(2).all(|p| p[0] != p[1])
            && (!self.closed || self.points.first() != self.points.last())
    }

    // Position of the first physical address on the forward rail. A changed
    // device count on reconnect should not invalidate the saved layout.
    fn start(&self, n: usize) -> usize {
        if self.reverse && !self.closed {
            n - 1 - self.first % n
        } else {
            self.first % n
        }
    }

    /// Inverse of point's wiring permutation, for painting a rail in path order.
    pub fn address(&self, slot: usize, n: usize) -> usize {
        let n = n.max(1);
        let start = self.start(n);
        if self.reverse {
            (start + n - slot % n) % n
        } else {
            (slot % n + n - start) % n
        }
    }

    /// The engine passes i/(n-1), or 0.5 for a single physical LED.
    pub fn point(&self, item: &Item, t: f32) -> Option<[f32; 2]> {
        let n = item.count.max(1);
        if !self.custom() && !self.reverse && self.first == 0 && (n > 1 || self.single.is_none()) {
            return None;
        }
        let fraction = if n == 1 {
            let t = self.single.unwrap_or(if self.closed { 0 } else { 50 }) as f32 / 100.;
            if self.reverse {
                1. - t
            } else {
                t
            }
        } else {
            let i = (t.clamp(0., 1.) * (n - 1) as f32).round() as usize;
            let start = self.start(n);
            let slot = if self.reverse {
                (start + n - i) % n
            } else {
                (start + i) % n
            };
            slot as f32 / if self.closed { n } else { n - 1 } as f32
        };
        Some(self.path_point(item, fraction))
    }

    /// Sample the full, continuous geometry for artwork, hit testing and LEDs.
    /// Rotation and mirroring happen only after measuring physical arc length.
    pub fn path_point(&self, item: &Item, t: f32) -> [f32; 2] {
        let t = t.clamp(0., 1.);
        let [w, h] = item.dimensions().map(|n| n.max(1) as f32);
        if self.circle {
            let (sin, cos) = (std::f32::consts::TAU * t).sin_cos();
            let radius = w.min(h) * 0.5;
            return item.local(0.5 + radius * sin / w, 0.5 - radius * cos / h);
        }
        if self.points.len() < 2 {
            return item.bent_point(t);
        }
        let edges = self.points.iter().zip(
            self.points
                .iter()
                .skip(1)
                .chain(self.points.first().filter(|_| self.closed)),
        );
        let length = |(&[x, y], &[u, v]): (&[i32; 2], &[i32; 2])| {
            ((u - x) as f32 * w).hypot((v - y) as f32 * h)
        };
        let mut remaining = t * edges.clone().map(length).sum::<f32>();
        for (a, b) in edges {
            let d = length((a, b));
            if remaining <= d && d > 0. {
                let f = remaining / d;
                let axis = |k: usize| (a[k] as f32 + f * (b[k] - a[k]) as f32) / 1000.;
                return item.local(axis(0), axis(1));
            }
            remaining -= d;
        }
        let [u, v] = self.points[if self.closed {
            0
        } else {
            self.points.len() - 1
        }];
        item.local(u as f32 / 1000., v as f32 / 1000.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(count: usize) -> Item {
        let mut item: Item = serde_json::from_value(serde_json::json!({
            "family":"wled","shape":"Line","count":count,"columns":count,
            "rect":{"x":0,"y":0,"w":1000,"h":1000,"rotation":0,"mirror":false}
        }))
        .unwrap();
        item.unrotated = Some([200000, 100000]);
        item
    }

    #[test]
    fn rectangle_spaces_sites_by_physical_distance_and_never_repeats_the_seam() {
        let mut item = line(6);
        item.strip = Strip::rectangle();
        for (i, expected) in [[0., 0.], [0.5, 0.], [1., 0.], [1., 1.], [0.5, 1.], [0., 1.]]
            .into_iter()
            .enumerate()
        {
            assert_eq!(item.line_point(i as f32 / 5.), expected);
        }
        item.strip.first = 2;
        item.strip.reverse = true;
        assert_eq!(item.line_point(0.), [1., 0.]);
        assert_eq!(item.line_point(0.2), [0.5, 0.]);
        assert_eq!(item.line_point(1.), [1., 1.]);
        assert_eq!(item.strip.path_point(&item, 1.), [0., 0.]);
    }

    #[test]
    fn open_path_visits_every_site_when_offset_or_reversed() {
        let mut item = line(4);
        item.strip.points = vec![[0, 0], [0, 1000], [1000, 1000]];
        item.strip.reverse = true;
        assert_eq!(item.line_point(0.), [1., 1.]);
        item.strip.first = 1;
        item.rect.mirror = true;
        item.rect.rotation = 90;
        for (i, expected) in [[1., 0.5], [1., 0.], [0., 0.], [1., 1.]]
            .into_iter()
            .enumerate()
        {
            assert_eq!(item.line_point(i as f32 / 3.), expected);
        }
    }

    #[test]
    fn circle_preserves_physical_radius_in_a_wide_box() {
        let mut item = line(4);
        item.strip.circle = true;
        item.strip.closed = true;
        for (i, [x, y]) in [[0.5, 0.], [0.75, 0.5], [0.5, 1.], [0.25, 0.5]]
            .into_iter()
            .enumerate()
        {
            let [u, v] = item.line_point(i as f32 / 3.);
            assert!((x - u).abs() < 0.0001 && (y - v).abs() < 0.0001);
        }
    }

    #[test]
    fn a_single_led_can_move_off_the_legacy_midpoint() {
        let mut item = line(1);
        assert_eq!(item.line_point(0.5), [0.5, 0.5]);
        item.strip.single = Some(25);
        assert_eq!(item.line_point(0.5), [0.25, 0.5]);
        item.strip.reverse = true;
        assert_eq!(item.line_point(0.5), [0.75, 0.5]);
    }

    #[test]
    fn invalid_paths_are_rejected_before_sampling() {
        let mut path = Strip::rectangle();
        assert!(path.valid());
        path.points[1] = [-10, 20];
        assert!(!path.valid());
        path.points = vec![[0, 0], [1000, 1000]];
        assert!(!path.valid());
        path.closed = false;
        assert!(path.valid());
        path.points[1] = [0, 0];
        assert!(!path.valid());
        path.points = vec![[500, 500]; Strip::MAX_POINTS + 1];
        assert!(!path.valid());
    }
}
