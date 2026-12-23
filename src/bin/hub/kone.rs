//! ROCCAT volatile lighting reports. Never write onboard DPI, button or profile data.
//! See roccat-tools koneplus_talk.c and Eruption's roccat_kone_* HID traces.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Model {
    Xtd,
    Aimo,
    Pure,
    Pro,
    Air,
    Xp,
}
use Model::*;

pub(super) fn identify(pid: u16, interface: i32, usage: (u16, u16)) -> Option<Model> {
    let (model, expected) = match pid {
        // Windows exposes the XTD's feature reports on MI_00/COL04.
        // MI_01 is a keyboard and cannot accept TalkFX reports.
        0x2e22 if cfg!(windows) => return (interface == 0 && usage == (0x0b, 0)).then_some(Xtd),
        0x2e22 => (Xtd, 1),
        0x2e27 | 0x2e2c => (Aimo, 1),
        0x2dd2 => (Pure, 2),
        0x2c88 => (Pro, 2),
        0x2c8e => (Air, 2),
        0x2c92 => (Air, 1),
        0x2c8b => (Xp, 2),
        _ => return None,
    };
    (interface == expected).then_some(model)
}
// TalkFX leaves EasyShift, its lock and EasyAim untouched (0xff).
fn talk(color: Option<Color>) -> [u8; 16] {
    let mut b = [0; 16];
    b[..5].copy_from_slice(&[0x10, 16, 255, 255, 255]);
    if let Some(rgb) = color {
        b[5..10].copy_from_slice(&[1, 3, 0, 1, 2]);
        b[10..13].copy_from_slice(&rgb);
        b[13..].copy_from_slice(&rgb);
    }
    b
}
impl Model {
    pub(super) fn start(self, d: &impl Transport) -> Result<()> {
        match self {
            Xtd => Ok(()),
            Air => packet(d, &[0x90]),
            _ => feature(d, &[14, 6, 1, 1, 0, 255]),
        }
    }
    pub(super) fn release(self, d: &impl Transport) {
        match self {
            Xtd => {
                let _ = feature(d, &talk(None));
            }
            _ => {}
        }
    }
    pub(super) fn count(self) -> usize {
        match self {
            Xtd | Pure => 1,
            Air | Pro => 2,
            Aimo => 11,
            Xp => 39,
        }
    }
    pub(super) fn send(self, d: &impl Transport, g: &Grid, native: Option<&[Color]>) -> Result<()> {
        let pixel = |i: usize, z, n| native.map_or_else(|| zone(g, z, n), |px| px[i]);
        let (len, n, stride) = match self {
            // The rightmost fifth covers columns 15–17 (navigation and arrows).
            Xtd => return feature(d, &talk(Some(pixel(0, 4, 5)))),
            Air => {
                let mut b = [0; 65];
                b[1..10].copy_from_slice(&[16, 16, 11, 0, 9, 100, 100, 100, 6]);
                b[10..13].copy_from_slice(&pixel(0, 0, 2));
                b[13..16].copy_from_slice(&pixel(1, 1, 2));
                write(d, &b)?;
                let mut ack = [0; 65];
                d.read_timeout(&mut ack, 10)?;
                return Ok(());
            }
            Aimo => (46, 11, 4),
            Pure => (11, 1, 3),
            Pro => (11, 2, 3),
            Xp => (122, 39, 3),
        };
        let mut b = [0; 122];
        b[0] = 13;
        b[1] = len as u8;
        for i in 0..n {
            let pos = 2 + i * stride;
            let rgb = if n > 17 {
                pixel(i, i * 17 / n, 17)
            } else {
                pixel(i, i, n)
            };
            b[pos..pos + 3].copy_from_slice(&rgb);
            if stride == 4 {
                b[pos + 3] = 255;
            }
        }
        if self == Xp {
            b[119..].fill(255);
        }
        feature(d, &b[..len])
    }
}
#[test]
fn xtd_talkfx() {
    assert_eq!(
        talk(Some([12, 34, 56])),
        [16, 16, 255, 255, 255, 1, 3, 0, 1, 2, 12, 34, 56, 12, 34, 56]
    );
    assert_eq!(
        talk(None),
        [16, 16, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    #[cfg(not(windows))]
    {
        assert_eq!(identify(0x2e22, 0, (0, 0)), None);
        assert_eq!(identify(0x2e22, 1, (0, 0)), Some(Xtd));
    }
    assert_eq!(identify(0x2c8e, 1, (0, 0)), None);
    assert_eq!(identify(0x2c92, 1, (0, 0)), Some(Air));
    assert_eq!(identify(0xffff, 1, (0, 0)), None);
}
