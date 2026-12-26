use super::*;
use image::{
    codecs::gif::{GifEncoder, Repeat},
    Delay, Frame as GifFrame, Rgba,
};

fn animation() -> Vec<u8> {
    let mut raw = vec![];
    {
        let mut writer = GifEncoder::new(&mut raw);
        writer.set_repeat(Repeat::Infinite).unwrap();
        for (r, ms) in [(50, 70), (100, 130), (150, 200)] {
            let rgba = RgbaImage::from_pixel(2, 2, Rgba([r, 0, 0, 255]));
            writer
                .encode_frame(GifFrame::from_parts(
                    rgba,
                    0,
                    0,
                    Delay::from_numer_denom_ms(ms, 1),
                ))
                .unwrap();
        }
    }
    raw
}

#[test]
fn smooth_spin_does_not_bleed_invisible_colors_and_album_rotation_is_time_based() {
    let checker = RgbaImage::from_fn(44, 12, |x, _| {
        if x % 2 == 0 {
            Rgba([255, 0, 0, 0])
        } else {
            Rgba([0, 0, 255, 255])
        }
    });
    let mut spin = spin::Spin::new(
        checker,
        &json!({"album_art":true,"spin":true,"bilinear":true}),
    );
    let first = spin.draw(0.);
    assert!(first.iter().all(|c| c[0] == 0));
    assert!(first.iter().any(|c| c[2] >= 120));
    let quarter = spin.draw(90000. / 62.);
    assert_ne!(first, quarter);
    assert_eq!(quarter[0], [0; 3]);
}

#[test]
fn bounded_jpeg_decode_and_wled_horizontal_blur() {
    let mut raw = Cursor::new(Vec::new());
    image::RgbImage::from_pixel(8, 8, image::Rgb([240, 240, 240]))
        .write_to(&mut raw, ImageFormat::Jpeg)
        .unwrap();
    let mut player = Kind::OpenRgbGif
        .instance(&Value::Null, raw.get_ref())
        .unwrap();
    assert!(player.frame(0., &[[0, 0]])[0]
        .iter()
        .all(|&v| v.abs_diff(240) <= 2));
    let mut source = RgbaImage::new(22, 6);
    source.put_pixel(1, 0, Rgba([255, 0, 0, 255]));
    let blurred = wled::matrix(&source, 20);
    assert_eq!(&blurred[..3], &[[9, 0, 0], [234, 0, 0], [9, 0, 0]]);
    assert_eq!(blurred[23], [0; 3]);
}

#[test]
fn players_have_distinct_clocks_and_bounce_does_not_repeat_endpoints() {
    let raw = animation();
    let mut led = Kind::LedFxGif
        .instance(&json!({"bounce":true}), &raw)
        .unwrap();
    let mut qt = Kind::OpenRgbGif.instance(&Value::Null, &raw).unwrap();
    let mut wled = Kind::WledImage.instance(&json!({"speed":0}), &raw).unwrap();
    let sample = |player: &mut Instance, t: f64| player.frame(t, &[[0, 0]])[0][0];
    for (t, a, b, c) in [
        (0., 50, 50, 50),
        (70., 50, 100, 50),
        (100., 100, 100, 50),
        (140., 100, 100, 100),
        (200., 150, 150, 100),
        (300., 100, 150, 100),
        (400., 50, 50, 150),
    ] {
        assert_eq!(
            [
                sample(&mut led, t),
                sample(&mut qt, t),
                sample(&mut wled, t)
            ],
            [a, b, c],
            "at {t}"
        );
    }
    assert_eq!(sample(&mut led, 1500.), 100);
}

#[test]
fn still_images_are_centered_with_alpha_and_not_enlarged() {
    let mut raw = Cursor::new(Vec::new());
    RgbaImage::from_pixel(2, 2, Rgba([200, 100, 50, 128]))
        .write_to(&mut raw, ImageFormat::Png)
        .unwrap();
    let mut player = Kind::ImageSpin
        .instance(&json!({"album_art":true}), raw.get_ref())
        .unwrap();
    assert!(!player.needs_audio());
    assert_eq!(
        player.frame(0., &[[0, 0], [150, 80], [319, 199]]),
        [[0; 3], [100, 50, 25], [0; 3]]
    );
    let mut reactive = Kind::ImageSpin
        .instance(&json!({"min_size":0}), raw.get_ref())
        .unwrap();
    assert!(reactive.needs_audio());
    assert_eq!(reactive.frame(0., &[[150, 80]]), [[0; 3]]);
    reactive.set_audio(&json!({"freq":vec![255;200]}));
    assert_eq!(reactive.frame(100., &[[150, 80]]), [[100, 50, 25]]);
}

#[test]
fn rejects_empty_corrupt_and_excessive_input_and_never_uses_a_path() {
    let mut huge = animation();
    huge[6..10].fill(255);
    for (_, kind) in registered() {
        assert!(kind
            .instance(&json!({"media":"/tmp/test.gif"}), &[])
            .is_err());
        assert!(kind.instance(&Value::Null, &huge).is_err());
        assert!(kind.instance(&Value::Null, b"GIF89a").is_err());
        assert!(kind
            .instance(&Value::Null, &vec![0; MAX_BYTES + 1])
            .is_err());
        assert!(kind.preview().iter().any(|&rgb| rgb != [0; 3]));
        assert_eq!(kind.fields()[0]["type"], "media");
    }
}

#[test]
fn decoding_stops_when_layer_is_replaced() {
    let calls = std::cell::Cell::new(0);
    let result = Kind::LedFxGif.decode(&Value::Null, &animation(), || {
        calls.set(calls.get() + 1);
        calls.get() > 2
    });
    assert!(result.is_err());
    assert_eq!(calls.get(), 3);
}
