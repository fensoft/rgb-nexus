//! Native, memory-only media effects. No path, URL, or capture input is read here.
//! LedFx · GPL-3.0 · https://github.com/LedFx/LedFx · db4b144a5b833207e5330e427ea190d9918b0ab4
//! ledfx/effects/gifplayer.py (Shaun Eccles-Smith), gifbase.py; imagespin.py (atod).
//! OpenRGB · GPL-2.0-or-later · https://gitlab.com/OpenRGBDevelopers/OpenRGBEffectsPlugin
//! 64928a4bccd1efdd05b366de38601c96b6bd59d7 · Effects/GifPlayer/GifPlayer.cpp (morg).
//! WLED · EUPL-1.2-or-later · https://github.com/wled/WLED · cfd79d91833149bd5f35764eff814a64296c2ccd
//! wled00/image_loader.cpp (Christian Schwinne and contributors), FX.cpp, FX_2Dfcn.cpp.
use super::{models, Frame, Value};
use image::{
    imageops::{self, FilterType},
    ImageFormat, RgbaImage,
};
use serde_json::json;
use std::io::Cursor;
mod decode;
mod spin;
#[cfg(test)]
mod tests;
mod wled;

pub(super) const MAX_BYTES: usize = 8 * 1024 * 1024;
const WIDTH: usize = 22;
const HEIGHT: usize = 6;
type Matrix = [[u8; 3]; WIDTH * HEIGHT];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    LedFxGif,
    ImageSpin,
    OpenRgbGif,
    WledImage,
}

pub(super) fn registered() -> impl Iterator<Item = (&'static str, Kind)> {
    [
        (
            "e2ebc2834b5abbc8dd1b02538a41482f2919ddcec88613a57a38fbbe2d7f9996",
            Kind::LedFxGif,
        ),
        (
            "d836e678caa7bfad98aed299d825d211679c3cf62b5c7e9dfb0d84216d5242bd",
            Kind::ImageSpin,
        ),
        (
            "bd83bb366285d5ba77b62c67ce9fd875c4cd13c18e46ef28372b481994e8c61b",
            Kind::OpenRgbGif,
        ),
        (
            "ad0107684e3e1543a319fc857f43e5de147d8c79ca3eb2d7d291bc91be042b58",
            Kind::WledImage,
        ),
    ]
    .into_iter()
}

fn number(params: &Value, key: &str, default: u32, max: u32) -> u32 {
    params[key]
        .as_f64()
        .unwrap_or(default as f64)
        .clamp(0., max as f64) as u32
}

impl Kind {
    pub fn fields(self) -> Vec<Value> {
        let mut fields =
            vec![json!({"property":"media","label":"Image / GIF","type":"media","initial":""})];
        let slider = |key: &str, label: &str, min: u32, max: u32, initial: u32| json!({"property":key,"type":"number","label":label,"min":min.to_string(),"max":max.to_string(),"initial":initial});
        let toggle = |key: &str, label: &str| json!({"property":key,"type":"boolean","label":label,"initial":false});
        match self {
            Self::LedFxGif=>fields.extend([
                slider("gif_fps","Frames per second",1,60,10),toggle("bounce","Bounce"),
                json!({"property":"resize_method","label":"Resize","type":"combobox","values":"Nearest,Bilinear,Bicubic,Lanczos","initial":"Bicubic"}),
            ]),
            Self::OpenRgbGif=>{},
            Self::WledImage=>fields.extend([slider("speed","Speed",0,255,128),slider("blur","Blur",0,255,0)]),
            Self::ImageSpin=>fields.extend([
                toggle("spin","Spin"),toggle("clip","Keep corners"),toggle("bilinear","Smooth picture"),
                toggle("album_art","Album art (no audio)"),
                slider("min_size","Smallest size (%)",0,100,30),slider("multiplier","Reactivity (%)",0,100,50),
                json!({"property":"frequency_range","type":"combobox","label":"Frequency range","values":"Beat,Bass,Lows (beat+bass),Mids,High","initial":"Lows (beat+bass)"}),
            ]),
        }
        fields
    }

    pub fn preview(self) -> Frame {
        // A generated color chart, never a user's media.
        let chart = RgbaImage::from_fn(44, 12, |x, y| {
            image::Rgba([
                (250 - 5 * x) as u8,
                (35 + 18 * y) as u8,
                (30 + 5 * x) as u8,
                255,
            ])
        });
        let pixels = if self == Self::ImageSpin {
            spin::Spin::new(chart, &json!({"album_art":true})).draw(0.)
        } else {
            self.matrix(chart, &Value::Null)
        };
        rgb_hub::CELLS.map(|i| pixels[i])
    }

    #[cfg(test)]
    pub fn instance(self, params: &Value, raw: &[u8]) -> Result<Instance, String> {
        self.decode(params, raw, || false)
    }
    pub fn decode(
        self,
        params: &Value,
        raw: &[u8],
        cancelled: impl Fn() -> bool,
    ) -> Result<Instance, String> {
        let playback = decode::load(self, params, raw, cancelled)?;
        Ok(Instance {
            playback,
            started: None,
        })
    }

    fn matrix(self, mut frame: RgbaImage, params: &Value) -> Matrix {
        if self == Self::WledImage {
            return wled::matrix(&frame, number(params, "blur", 0, 255) as u8);
        }
        // LedFx composites on black before resampling. OpenRGB's QMovie
        // presents the composed GIF canvas, scaled with Qt's fast transform.
        for pixel in frame.pixels_mut() {
            let [r, g, b, a] = pixel.0;
            let [r, g, b] = on_black([r, g, b, a]);
            pixel.0 = [r, g, b, 255];
        }
        let filter = if self == Self::OpenRgbGif {
            FilterType::Nearest
        } else {
            match params["resize_method"].as_str() {
                Some("Nearest") => FilterType::Nearest,
                Some("Bilinear") => FilterType::Triangle,
                Some("Lanczos") => FilterType::Lanczos3,
                _ => FilterType::CatmullRom,
            }
        };
        let scaled = imageops::resize(&frame, WIDTH as u32, HEIGHT as u32, filter);
        std::array::from_fn(|i| {
            let [r, g, b, _] = scaled.get_pixel((i % WIDTH) as u32, (i / WIDTH) as u32).0;
            [r, g, b]
        })
    }
}
fn on_black([r, g, b, a]: [u8; 4]) -> [u8; 3] {
    [r, g, b].map(|v| ((u16::from(v) * u16::from(a) + 127) / 255) as u8)
}

enum Playback {
    Spin(spin::Spin),
    LedFx {
        frames: Vec<Matrix>,
        fps: u32,
        bounce: bool,
    },
    Movie {
        frames: Vec<Matrix>,
        ends: Vec<u64>,
        plays: Option<u64>,
    },
    Wled(wled::Player),
}

pub(super) struct Instance {
    playback: Playback,
    started: Option<f64>,
}
impl Instance {
    pub fn needs_audio(&self) -> bool {
        matches!(&self.playback,Playback::Spin(s) if s.needs_audio())
    }
    pub fn set_audio(&mut self, audio: &Value) {
        if let Playback::Spin(s) = &mut self.playback {
            s.set_audio(audio);
        }
    }
    pub fn frame(&mut self, t: f64, points: &[[u16; 2]]) -> models::Preview {
        if self.started.is_some_and(|s| t < s) {
            self.started = None;
        }
        let elapsed = (t - *self.started.get_or_insert(t)).max(0.);
        let drawn;
        let matrix = match &mut self.playback {
            Playback::Spin(s) => {
                drawn = s.draw(elapsed);
                &drawn
            }
            Playback::LedFx {
                frames,
                fps,
                bounce,
            } => {
                let steps = (elapsed * f64::from(*fps) / 1000.) as usize;
                let count = frames.len();
                let index = if *bounce && count > 1 {
                    let period = 2 * (count - 1);
                    let step = steps % period;
                    step.min(period - step)
                } else {
                    steps % count
                };
                &frames[index]
            }
            Playback::Movie {
                frames,
                ends,
                plays,
            } => {
                let cycle = ends[ends.len() - 1];
                let ms = elapsed as u64;
                let index = if plays.is_some_and(|n| ms / cycle >= n) {
                    frames.len() - 1
                } else {
                    ends.partition_point(|&end| end <= ms % cycle)
                };
                &frames[index]
            }
            Playback::Wled(player) => player.frame(elapsed as u64),
        };
        points
            .iter()
            .map(|&[x, y]| {
                let col = ((usize::from(x.min(319)) + 1) * WIDTH - 1) / 320;
                let row = ((usize::from(y.min(199)) + 1) * HEIGHT - 1) / 200;
                matrix[row * WIDTH + col]
            })
            .collect()
    }
}
