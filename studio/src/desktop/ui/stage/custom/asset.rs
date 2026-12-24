//! Device templates contain only artwork, local addresses and natural size.
//! Never serialize a whole Item (bindings, lock, position, group, etc.).
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use layouts::storage::{atomic_write, check_path, Result};
use resvg::usvg::{self, roxmltree};
use std::{
    io::{Cursor, Read},
    path::Path,
};
use tiny_skia::{Pixmap, Transform};

const INVALID: &str = "Modèle invalide";
const IMAGE: &str = "Silhouette invalide";
const MODEL_BYTES: usize = 512 * 1024;
const IMAGE_BYTES: usize = 12 * 1024 * 1024;

fn read(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let mut bytes = vec![];
    fs::File::open(path)
        .and_then(|f| f.take(limit as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| "Import impossible")?;
    if bytes.len() > limit {
        return Err("Fichier trop volumineux");
    }
    Ok(bytes)
}

pub(super) fn template(item: &Item) -> Value {
    json!({"format": "rgb-nexus/device", "version": 1, "name": item.name,
           "size": item.dimensions(), "custom": item.custom})
}

pub(super) fn parse(mut v: Value) -> Result<Item> {
    if v["format"] != "rgb-nexus/device" || v["version"] != 1 {
        return Err(INVALID);
    }
    let name = v["name"].as_str().ok_or(INVALID)?;
    if name.chars().count() > 48 || name.chars().any(char::is_control) {
        return Err(INVALID);
    }
    let mut item = fresh();
    item.name = name.to_owned();
    let size: [u32; 2] = serde_json::from_value(v["size"].take()).map_err(|_| INVALID)?;
    let custom: Custom = serde_json::from_value(v["custom"].take()).map_err(|_| INVALID)?;
    if !size.iter().all(|n| (1..=1_000_000).contains(n))
        || !custom.valid()
        || (!custom.png.is_empty() && decode(&custom).is_none())
    {
        return Err(INVALID);
    }
    item.count = custom.points.len();
    item.custom = Some(custom);
    set_size(&mut item, size);
    Ok(item)
}

pub(super) fn load(path: &Path) -> Result<Item> {
    check_path(path)?;
    parse(serde_json::from_slice(&read(path, MODEL_BYTES)?).map_err(|_| INVALID)?)
}

pub(super) fn save(path: &Path, item: &Item) -> Result<()> {
    check_path(path)?;
    atomic_write(path, &template(item), MODEL_BYTES).map_err(|_| "Export impossible")
}

pub(super) fn silhouette(path: &Path) -> Result<(Arc<str>, [u32; 2])> {
    rasterize(&read(path, IMAGE_BYTES)?)
}

fn svg(bytes: &[u8]) -> Result<Pixmap> {
    // Parse plain XML only, with no DTD expansion, SVGZ decompression,
    // filesystem references or embedded image decoders.
    if bytes.len() > 2 * 1024 * 1024 {
        return Err("Fichier trop volumineux");
    }
    let doc = roxmltree::Document::parse_with_options(
        std::str::from_utf8(bytes).map_err(|_| IMAGE)?,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: 20_000,
        },
    )
    .map_err(|_| IMAGE)?;
    let options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_string: Box::new(|_, _| None),
            resolve_data: Box::new(|_, _, _| None),
        },
        ..Default::default()
    };
    let tree = usvg::Tree::from_xmltree(&doc, &options).map_err(|_| IMAGE)?;
    let (w, h) = (tree.size().width(), tree.size().height());
    let factor = Custom::MAX_EDGE as f32 / w.max(h);
    let extent = |n: f32| (n * factor).round().clamp(1., Custom::MAX_EDGE as f32) as u32;
    let mut map = Pixmap::new(extent(w), extent(h)).ok_or(IMAGE)?;
    resvg::render(
        &tree,
        Transform::from_scale(factor, factor),
        &mut map.as_mut(),
    );
    Ok(map)
}

pub(super) fn rasterize(bytes: &[u8]) -> Result<(Arc<str>, [u32; 2])> {
    let edge = Custom::MAX_EDGE;
    let mut rgba = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        let mut reader =
            image::ImageReader::with_format(Cursor::new(bytes), image::ImageFormat::Png);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(8192);
        limits.max_image_height = Some(8192);
        limits.max_alloc = Some(96 * 1024 * 1024);
        reader.limits(limits);
        let image = reader.decode().map_err(|_| IMAGE)?;
        if image.width().max(image.height()) > edge {
            image.thumbnail(edge, edge).into_rgba8()
        } else {
            image.into_rgba8()
        }
    } else {
        let pixmap = svg(bytes)?;
        image::RgbaImage::from_fn(pixmap.width(), pixmap.height(), |x, y| {
            let p = pixmap.pixel(x, y).unwrap().demultiply();
            image::Rgba([p.red(), p.green(), p.blue(), p.alpha()])
        })
    };
    let size = [rgba.width(), rgba.height()];
    if rgba.pixels().all(|p| p[3] == 0) {
        return Err(IMAGE);
    }
    loop {
        let mut encoded = Cursor::new(vec![]);
        rgba.write_to(&mut encoded, image::ImageFormat::Png)
            .map_err(|_| IMAGE)?;
        let png = STANDARD.encode(encoded.into_inner());
        if png.len() <= Custom::MAX_PNG {
            return Ok((png.into(), size));
        }
        // A photograph does not compress like a vector outline: shrink until
        // it fits the same portable budget, regardless of source format.
        let smaller = |n: u32| (n * 3 / 4).max(1);
        rgba = image::imageops::thumbnail(&rgba, smaller(rgba.width()), smaller(rgba.height()));
    }
}

pub(super) fn decode(custom: &Custom) -> Option<Pixmap> {
    Pixmap::decode_png(&custom.png_bytes()?).ok()
}
