//! A virtual address map. Geometry and artwork travel with the scene; no file
//! name, hardware identity or external resource is ever needed for playback.
use super::MAX_PIXELS;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Custom {
    /// Vector order is the address order. Units are local thousandths.
    pub points: Vec<[i32; 2]>,
    /// Shared across undo snapshots. Only normalized, bounded PNGs are stored.
    #[serde(default, skip_serializing_if = "str::is_empty")]
    pub png: Arc<str>,
}

impl Custom {
    pub const MAX_EDGE: u32 = 512;
    pub const MAX_PNG: usize = 128 * 1024; // encoded bytes

    pub fn valid(&self) -> bool {
        (1..=MAX_PIXELS).contains(&self.points.len())
            && self.points.iter().flatten().all(|n| (0..=1000).contains(n))
            && (self.png.is_empty() || self.png_bytes().is_some())
    }

    pub fn point(&self, index: usize) -> [f32; 2] {
        self.points
            .get(index)
            .copied()
            .unwrap_or([500; 2])
            .map(|n| n as f32 / 1000.)
    }

    /// Check bounds before a UI decoder allocates a pixel buffer. Only the
    /// canonical 8-bit RGBA format emitted by Studio is accepted.
    pub fn png_bytes(&self) -> Option<Vec<u8>> {
        if self.png.is_empty() || self.png.len() > Self::MAX_PNG {
            return None;
        }
        let bytes = STANDARD.decode(self.png.as_bytes()).ok()?;
        if !bytes.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR")
            || bytes.get(24..29)? != [8, 6, 0, 0, 0]
            || !bytes.ends_with(b"\0\0\0\0IEND\xaeB\x60\x82")
        {
            return None;
        }
        for axis in bytes[16..24].chunks_exact(4) {
            if !(1..=Self::MAX_EDGE).contains(&u32::from_be_bytes(axis.try_into().ok()?)) {
                return None;
            }
        }
        Some(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_keep_their_order_and_accept_edge_points() {
        let mut custom: Custom =
            serde_json::from_str(r#"{"points":[[1000,0],[125,750]]}"#).unwrap();
        assert!(custom.valid());
        assert_eq!(custom.point(0), [1., 0.]);
        assert_eq!(custom.point(1), [0.125, 0.75]);
        custom.points[0][1] = -1;
        assert!(!custom.valid());
        custom.points[0][1] = 1001;
        assert!(!custom.valid());
        custom.points.clear();
        assert!(!custom.valid());
        custom.points.resize(MAX_PIXELS, [250, 500]);
        assert!(custom.valid());
        custom.points.push([0, 0]);
        assert!(!custom.valid());
    }

    #[test]
    fn rejects_paths_and_oversized_or_invalid_embedded_images() {
        let mut custom = Custom {
            points: vec![[500; 2]],
            ..Default::default()
        };
        for invalid in ["file:///etc/passwd", "AAAA", "iVBORw0KGgo="] {
            custom.png = invalid.into();
            assert!(!custom.valid());
        }
        custom.png = "A".repeat(Custom::MAX_PNG + 1).into();
        assert!(!custom.valid());
    }
}
