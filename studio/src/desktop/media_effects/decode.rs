use super::*;
use image::{codecs::gif::GifDecoder, AnimationDecoder, ImageDecoder, ImageReader, Limits};

const BAD: &str = "Invalid or unsupported image (GIF, PNG or JPEG required)";
const LARGE: &str = "Image exceeds the media size or animation limits";
const MAX_PIXELS: u64 = 12_000_000;
const MAX_ANIMATION_PIXELS: u64 = 48_000_000;
const MAX_FRAMES: usize = 1024;

fn limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    limits
}

fn check_size((w, h): (u32, u32)) -> Result<u64, String> {
    let area = u64::from(w) * u64::from(h);
    if area == 0 || w.max(h) > 4096 || area > MAX_PIXELS {
        return Err(LARGE.into());
    }
    Ok(area)
}

// Walk only container block lengths. This distinguishes an absent repeat
// extension (QMovie plays once) from explicit infinite repeat, which the
// image crate maps to the same LoopCount. Reject oversized subframes before
// the decoder allocates them, even if the logical canvas is much smaller.
fn gif_bounds(raw: &[u8], area: u64, first_only: bool) -> Result<Option<u64>, String> {
    let mut pos = 13;
    let palette = |flags: u8| {
        if flags & 128 == 0 {
            0
        } else {
            6usize << (flags & 7)
        }
    };
    pos += palette(*raw.get(10).ok_or(BAD)?);
    let mut plays = Some(1);
    let mut total = 0;
    let mut count = 0;
    loop {
        let marker = *raw.get(pos).ok_or(BAD)?;
        pos += 1;
        match marker {
            0x3b => break,
            0x21 => {
                let label = *raw.get(pos).ok_or(BAD)?;
                pos += 1;
                if label == 0xff
                    && raw
                        .get(pos..pos + 12)
                        .is_some_and(|s| s == b"\x0bNETSCAPE2.0" || s == b"\x0bANIMEXTS1.0")
                {
                    let data = raw.get(pos + 12..pos + 16).ok_or(BAD)?;
                    if data[..2] == [3, 1] {
                        let n = u16::from_le_bytes([data[2], data[3]]);
                        plays = (n != 0).then_some(u64::from(n) + 1);
                    }
                }
            }
            0x2c => {
                let info = raw.get(pos..pos + 9).ok_or(BAD)?;
                let width = u16::from_le_bytes([info[4], info[5]]);
                let height = u16::from_le_bytes([info[6], info[7]]);
                total += area.max(check_size((width.into(), height.into()))?);
                count += 1;
                if count > MAX_FRAMES || total > MAX_ANIMATION_PIXELS {
                    return Err(LARGE.into());
                }
                if first_only {
                    break;
                }
                pos += 10 + palette(info[8]); // image descriptor, local table, LZW code size
            }
            _ => return Err(BAD.into()),
        }
        loop {
            let len = usize::from(*raw.get(pos).ok_or(BAD)?);
            pos += 1 + len;
            if len == 0 {
                break;
            }
        }
    }
    if count == 0 {
        return Err(BAD.into());
    }
    Ok(plays)
}

pub(super) fn load(
    kind: Kind,
    params: &Value,
    raw: &[u8],
    cancelled: impl Fn() -> bool,
) -> Result<Playback, String> {
    if raw.len() > MAX_BYTES {
        return Err(LARGE.into());
    }
    if cancelled() {
        return Err("Décodage annulé".into());
    }
    let format = image::guess_format(raw).map_err(|_| BAD)?;
    let mut frames = Vec::new();
    let mut delays = Vec::new();
    let mut plays = Some(1);
    if format == ImageFormat::Gif {
        let mut decoder = GifDecoder::new(Cursor::new(raw)).map_err(|_| BAD)?;
        decoder.set_limits(limits()).map_err(|_| LARGE)?;
        let area = check_size(decoder.dimensions())?;
        plays = gif_bounds(raw, area, kind == Kind::ImageSpin)?;
        for frame in decoder.into_frames() {
            if cancelled() {
                return Err("Décodage annulé".into());
            }
            let frame = frame.map_err(|_| BAD)?;
            if kind == Kind::ImageSpin {
                return Ok(Playback::Spin(spin::Spin::new(frame.into_buffer(), params)));
            }
            if frames.len() >= MAX_FRAMES || (frames.len() + 1) as u64 * area > MAX_ANIMATION_PIXELS
            {
                return Err(LARGE.into());
            }
            let (n, d) = frame.delay().numer_denom_ms();
            delays.push(u64::from(n / d));
            frames.push(kind.matrix(frame.into_buffer(), params));
        }
    } else if matches!(format, ImageFormat::Png | ImageFormat::Jpeg) {
        let mut reader = ImageReader::with_format(Cursor::new(raw), format);
        reader.limits(limits());
        let decoder = reader.into_decoder().map_err(|_| BAD)?;
        check_size(decoder.dimensions())?;
        let image = image::DynamicImage::from_decoder(decoder)
            .map_err(|_| BAD)?
            .into_rgba8();
        if kind == Kind::ImageSpin {
            return Ok(Playback::Spin(spin::Spin::new(image, params)));
        }
        frames.push(kind.matrix(image, params));
        delays.push(100);
    } else {
        return Err(BAD.into());
    }
    if frames.is_empty() {
        return Err(BAD.into());
    }
    Ok(match kind {
        Kind::LedFxGif => Playback::LedFx {
            frames,
            fps: number(params, "gif_fps", 10, 60).max(1),
            bounce: params["bounce"] == true,
        },
        Kind::OpenRgbGif => {
            // Qt GIF reader normalizes frame delays below 20 ms to 100 ms.
            let mut end = 0;
            let ends = delays
                .into_iter()
                .map(|delay| {
                    end += if delay < 20 { 100 } else { delay };
                    end
                })
                .collect();
            Playback::Movie {
                frames,
                ends,
                plays,
            }
        }
        Kind::WledImage => Playback::Wled(wled::Player::new(
            frames,
            delays,
            number(params, "speed", 128, 255),
        )),
        Kind::ImageSpin => return Err(BAD.into()),
    })
}
