//! Physical desk guides are visual references, not extra lighting outputs.
use super::*;
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::io::{Cursor, Read};

#[derive(Default)]
pub(super) struct Room {
    input: Option<(usize, String)>,
    origin: Option<Placement>,
    error: bool,
    image: RefCell<Option<(String, Option<slint::Image>)>>,
}
const ROWS: [i32; 3] = [78, 199, 388];
// The bounding rectangle is quantized to 1/1000 of the canvas and may be
// rotated. Physical dimensions must use the unrotated high-precision axes.
fn device_mm(desk: &scene::Desk, item: &scene::Item) -> (i32, i32) {
    let [w, h] = item
        .dimensions()
        .map(|n| (n as f64 * desk.scale() / 1000.).round() as i32);
    (w, h)
}
#[test]
fn desk_size_does_not_change_physical_device_dimensions() {
    let mut scene = Arc::new(scene::Scene::default());
    workspace::reconcile(&mut scene, &[workspace::fixture("hid", 87, 1)]);
    let mut room = Room::default();
    room.input = Some((4, "360".into()));
    room.commit(&mut scene, Some(0));
    let before = device_mm(&scene.desk, &scene.items[0]);
    assert_eq!(before.0, 360);
    for width in [2100, 10000, 1670] {
        room.input = Some((0, width.to_string()));
        room.commit(&mut scene, Some(0));
        assert_eq!(device_mm(&scene.desk, &scene.items[0]), before);
        let projected = scene.desk.mm(scene.items[0].rect);
        assert!((projected.0 - 360).abs() <= ((width as f64 / 2000.).ceil() as i32));
    }
    assert!(scene.valid());
}
fn folder() -> PathBuf {
    Profile::path().with_file_name("backgrounds")
}
fn photo(path: &std::path::Path) -> std::io::Result<String> {
    import_photo(path, &folder())
}
fn import_photo(path: &std::path::Path, storage: &std::path::Path) -> std::io::Result<String> {
    use std::io::{Error, ErrorKind};
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(20 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 20 * 1024 * 1024 {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut reader = image::ImageReader::new(Cursor::new(&bytes)).with_guessed_format()?;
    if !matches!(
        reader.format(),
        Some(image::ImageFormat::Png | image::ImageFormat::Jpeg)
    ) {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let decoded = reader.decode().map_err(Error::other)?;
    let rgb = if decoded.width() > 1440 || decoded.height() > 900 {
        decoded.thumbnail(1440, 900)
    } else {
        decoded
    }
    .to_rgba8();
    let hash = format!("{:x}", Sha256::digest(&bytes));
    fs::create_dir_all(storage)?;
    rgb.save(storage.join(format!("{hash}.png")))
        .map_err(Error::other)?;
    Ok(hash)
}
#[test]
fn photo_is_copied_locally_and_rejects_non_images() {
    let dir = std::env::temp_dir().join(format!("rgb-desk-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let source = dir.join("sample.png");
    fs::write(&source, b"not png").unwrap();
    assert!(import_photo(&source, &dir).is_err());
    image::RgbImage::new(4, 3).save(&source).unwrap();
    let key = import_photo(&source, &dir).unwrap();
    assert_eq!(key.len(), 64);
    let copy = dir.join(format!("{key}.png"));
    assert_eq!(image::image_dimensions(&copy).unwrap(), (4, 3));
    fs::remove_file(copy).unwrap();
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}
impl Room {
    pub(super) fn clear_image(&mut self) {
        self.image.get_mut().take();
    }

    fn x51(s: &State, i: usize) -> bool {
        let Some(item) = s.p.scene.items.get(i) else {
            return false;
        };
        !item.locked
            && workspace::connected(item, &s.surfaces)
                .and_then(|v| v.keyboard)
                .is_some_and(|id| {
                    s.rig
                        .boards
                        .iter()
                        .any(|b| b.t.device == id && b.t.model.as_deref() == Some("tkl:smk-x51"))
                })
    }

    fn follow_monitor(scene: &mut scene::Scene, old: Placement, followers: &[usize]) {
        let next = scene.desk.monitor;
        if next == old {
            return;
        }
        for &i in followers {
            let item = &mut scene.items[i];
            item.rect = next;
            item.aspect = None;
            item.unrotated = None;
        }
    }

    fn followers(scene: &scene::Scene) -> Vec<usize> {
        let rectangle = scene::Strip::rectangle();
        scene
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| {
                (!item.locked
                    && item.shape == scene::Shape::Line
                    && item.rect == scene.desk.monitor
                    && item.strip.closed
                    && item.strip.points == rectangle.points)
                    .then_some(i)
            })
            .collect()
    }
    fn cached(&self, hash: &str) -> Option<slint::Image> {
        if hash.len() != 64 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let mut cache = self.image.borrow_mut();
        if cache.as_ref().is_none_or(|(key, _)| key != hash) {
            let bitmap = fs::read(folder().join(format!("{hash}.png")))
                .ok()
                .and_then(|b| tiny_skia::Pixmap::decode_png(&b).ok())
                .map(|map| {
                    let mut pixels = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(
                        map.width(),
                        map.height(),
                    );
                    for (dst, src) in pixels.make_mut_bytes().iter_mut().zip(map.data()) {
                        *dst = (*src as u16 * 45 / 100) as u8
                    }
                    slint::Image::from_rgba8_premultiplied(pixels)
                });
            *cache = Some((hash.into(), bitmap));
        }
        cache.as_ref().and_then(|(_, v)| v.clone())
    }
    fn commit(&mut self, scene: &mut Arc<scene::Scene>, selected: Option<usize>) {
        let Some((index, text)) = self.input.take() else {
            return;
        };
        let Ok(value) = text.parse::<u32>() else {
            return;
        };
        if value == 0 {
            return;
        }
        let scene = Arc::make_mut(scene);
        let followers = Self::followers(scene);
        let initial_monitor = scene.desk.monitor;
        let old = scene.desk.scale();
        let desk = &mut scene.desk;
        let width = index % 2 == 0;
        match index / 2 {
            0 => {
                if width {
                    desk.width_mm = value.clamp(100, 10000)
                } else {
                    desk.height_mm = value.clamp(100, 10000)
                }
                let factor = old / desk.scale();
                for item in scene.items.iter_mut().filter(|i| !i.locked) {
                    if (factor - 1.).abs() > 0.00001 {
                        edit::fit(item, edit::Size::Physical(factor));
                    }
                }
                let m = &mut desk.monitor;
                let nw = ((m.w as f64 * factor).round() as i32).clamp(1, 1000);
                let nh = ((m.h as f64 * factor).round() as i32).clamp(1, 1000);
                m.x += (m.w - nw) / 2;
                m.y += (m.h - nh) / 2;
                m.w = nw;
                m.h = nh;
                m.constrain();
                desk.show_desk = true;
            }
            1 => {
                let scale = desk.scale();
                let m = &mut desk.monitor;
                if width {
                    let n = (value as f64 / scale / 0.835).round().clamp(5., 1000.) as i32;
                    m.x += (m.w - n) / 2;
                    m.w = n;
                } else {
                    let n = (value as f64 / scale / 0.392).round().clamp(5., 1000.) as i32;
                    m.y += (m.h - n) / 2;
                    m.h = n;
                }
                m.constrain();
                desk.show_monitor = true;
            }
            _ => {
                if let Some(item) = selected
                    .and_then(|i| scene.items.get_mut(i))
                    .filter(|i| !i.locked)
                {
                    let size = item.dimensions()[usize::from(!width)] as f64;
                    edit::fit(
                        item,
                        edit::Size::Physical(value as f64 * 1000. / (desk.scale() * size)),
                    );
                }
            }
        }
        Self::follow_monitor(scene, initial_monitor, &followers);
    }
}

impl App {
    pub(super) fn room_guides(&self, c: &Canvas, p: &Profile, v: View, editor: bool) {
        let desk = &p.scene.desk;
        let (x, y, w, h) = v.bounds(desk.bounds());
        if let Some(photo) = self.stage.room.cached(&desk.image) {
            let size = photo.size();
            let scale = (w as f32 / size.width as f32).min(h as f32 / size.height as f32);
            let iw = (size.width as f32 * scale).round().max(1.) as i32;
            let ih = (size.height as f32 * scale).round().max(1.) as i32;
            c.image_asset(x + (w - iw) / 2, y + (h - ih) / 2, iw, ih, photo);
        }
        if !editor {
            return;
        }
        if desk.show_desk {
            let color = 0x465b68;
            for (x, y, w, h) in [
                (x, y, w, 2),
                (x, y + h - 2, w, 2),
                (x, y, 2, h),
                (x + w - 2, y, 2, h),
            ] {
                c.rect(x, y, w, h, 0, color);
            }
            if self.stage.tool == Tool::Desk {
                c.text(
                    x,
                    y + h + 3,
                    w,
                    21,
                    12,
                    DIM,
                    &format!("{} × {} mm", desk.width_mm, desk.height_mm),
                    true,
                );
            }
        }
        if desk.show_monitor {
            let (x, y, w, h) = v.bounds(desk.monitor);
            c.rect(
                x,
                y,
                w,
                h,
                12,
                if self.stage.tool == Tool::Desk {
                    0x51857d
                } else {
                    0x47566b
                },
            );
            if w > 10 && h > 10 {
                c.rect(x + 4, y + 4, w - 8, h - 8, 7, 0x151f2c);
                c.rect(x + w / 2 - 2, y + h - 4, 4, 3, 2, MINT);
                let (mw, mh) = desk.mm(desk.monitor);
                c.text(
                    x + 4,
                    y + h / 2 - 12,
                    w - 8,
                    24,
                    12,
                    DIM,
                    &format!("{} · {mw} × {mh} mm", tr("Écran")),
                    true,
                );
            }
        }
    }
    pub(super) fn room_panel(&self, c: &Canvas, p: &Profile, (x, y, w, h): Box2) {
        c.rect(x, y, w, h, 20, PANEL);
        let desk = &p.scene.desk;
        let i = self.stage.edit.primary(&p.scene);
        let item = i.and_then(|j| p.scene.items.get(j));
        let size = item.map_or((0, 0), |item| device_mm(desk, item));
        let name = if let Some(i) = i {
            let s = self.shared.lock().unwrap();
            device_name(i, &p.scene, &s.surfaces, &s.rig.boards)
        } else {
            tr("Appareil").into()
        };
        for (row, (title, dims)) in [
            (
                tr("Plan de travail"),
                (desk.width_mm as i32, desk.height_mm as i32),
            ),
            (tr("Écran"), desk.mm(desk.monitor)),
            (name.as_str(), size),
        ]
        .into_iter()
        .enumerate()
        {
            let top = y + ROWS[row];
            c.label(x + 13, top - 66, w - 26, 16, WHITE, title);
            c.text(
                x + 13,
                top - 33,
                w - 26,
                28,
                13,
                DIM,
                if row == 0 {
                    "Largeur × profondeur (mm)"
                } else {
                    "Largeur × hauteur (mm)"
                },
                false,
            );
            for (j, val) in [dims.0, dims.1].into_iter().enumerate() {
                let a = x + 13 + j as i32 * 119;
                let edit = self
                    .stage
                    .room
                    .input
                    .as_ref()
                    .filter(|(k, _)| *k == row * 2 + j);
                c.rect(
                    a,
                    top,
                    111,
                    35,
                    12,
                    if edit.is_some() { MINT } else { 0x394251 },
                );
                c.rect(a + 1, top + 1, 109, 33, 10, 0x10151c);
                let text = edit.map_or_else(|| format!("{val}"), |(_, s)| format!("{s}│"));
                c.text(a, top, 111, 35, 15, WHITE, &text, true);
            }
        }
        layout_art::action(c, x + 126, y + 13, 117, "Contour", desk.show_desk);
        layout_art::action(c, x + 126, y + 134, 117, "Repère", desk.show_monitor);
        c.text(
            x + 13,
            y + 239,
            230,
            25,
            12,
            DIM,
            "Glisse l’écran sur la scène.",
            false,
        );
        layout_art::action(
            c,
            x + 13,
            y + 273,
            if desk.image.is_empty() { 230 } else { 150 },
            "Importer une image",
            false,
        );
        if !desk.image.is_empty() {
            layout_art::action(c, x + 169, y + 273, 74, "Retirer", false);
        }
        c.text(
            x + 13,
            y + 430,
            230,
            26,
            13,
            DIM,
            if item.is_some_and(|i| i.locked) {
                "Appareil verrouillé"
            } else {
                "Proportions verrouillées"
            },
            false,
        );
        layout_art::action(c, x + 13, y + 466, 108, "‹", false);
        layout_art::action(c, x + 133, y + 466, 110, "›", false);
        if self.stage.room.error {
            c.label(
                x + 13,
                y + 511,
                228,
                13,
                0xffac78,
                "Image invalide (PNG ou JPEG)",
            );
        } else if i.is_some_and(|i| Room::x51(&self.shared.lock().unwrap(), i)) {
            layout_art::action(
                c,
                x + 13,
                y + 514,
                230,
                &format!("{} · 360 × 120 mm", tr("Taille du X51")),
                false,
            );
        } else {
            c.label(
                x + 13,
                y + 511,
                228,
                13,
                DIM,
                &format!("1 px ≈ {:.2} mm", desk.scale()),
            );
        }
    }
    pub(super) fn room_click(&mut self, x: i32, y: i32, v: View, panel: Box2) -> bool {
        let (dx, dy) = (x - panel.0, y - panel.1);
        let shared = self.shared.clone();
        let mut s = shared.lock().unwrap();
        let index = self.stage.edit.primary(&s.p.scene);
        self.stage.room.commit(&mut s.p.scene, index);
        if !inside(panel, x, y) {
            let desk = &s.p.scene.desk;
            if inside(v.clip, x, y)
                && desk.show_monitor
                && inside(v.bounds(desk.monitor), x, y)
                && v.pick(&s.p.scene, index, x, y).is_none()
            {
                self.drag = 9;
                self.anchor = (x, y);
                self.stage.room.origin = Some(desk.monitor);
                return true;
            }
            return false;
        }
        for (row, t) in ROWS.into_iter().enumerate() {
            if (t..t + 35).contains(&dy) && (13..243).contains(&dx) {
                if row != 2 || index.is_some_and(|i| !s.p.scene.items[i].locked) {
                    self.stage.room.input = Some((row * 2 + usize::from(dx >= 132), String::new()));
                }
                return true;
            }
        }
        if (273..309).contains(&dy) {
            let remove = dx >= 169 && !s.p.scene.desk.image.is_empty();
            drop(s);
            self.stage.room.error = false;
            let next = if remove {
                String::new()
            } else {
                match crate::platform::choose_image() {
                    Ok(Some(path)) => match photo(&path) {
                        Ok(hash) => hash,
                        Err(_) => {
                            self.stage.room.error = true;
                            return true;
                        }
                    },
                    Ok(None) => return true,
                    Err(_) => {
                        self.stage.room.error = true;
                        return true;
                    }
                }
            };
            Arc::make_mut(&mut shared.lock().unwrap().p.scene)
                .desk
                .image = next;
            self.stage.room.image.take();
            return true;
        }
        if (514..550).contains(&dy) {
            if let Some(i) = index.filter(|&i| Room::x51(&s, i)) {
                let scale = s.p.scene.desk.scale();
                let item = &mut Arc::make_mut(&mut s.p.scene).items[i];
                let physical = [360., 120.]
                    .map(|mm| (mm * 1000. / scale).round().clamp(1., 1_000_000.) as u32);
                item.aspect = Some(physical);
                item.unrotated = Some(physical);
                edit::fit(item, edit::Size::Physical(1.));
            }
        } else if (466..502).contains(&dy) {
            if let Some(i) = index {
                let n = s.p.scene.items.len();
                self.stage.edit.selected.clear();
                self.stage.edit.select(
                    &s.p.scene,
                    (i + if dx < 128 { n - 1 } else { 1 }) % n,
                    false,
                );
            }
        } else if dx >= 126 {
            let d = &mut Arc::make_mut(&mut s.p.scene).desk;
            match dy {
                13..49 => d.show_desk = !d.show_desk,
                134..170 => d.show_monitor = !d.show_monitor,
                _ => {}
            }
        }
        true
    }
    pub(super) fn room_move(&mut self, x: i32, y: i32, v: View) {
        let Some(mut m) = self.stage.room.origin else {
            return;
        };
        m.x += ((x - self.anchor.0) as f64 * 1000. / v.w).round() as i32;
        m.y += ((y - self.anchor.1) as f64 * 1000. / v.h).round() as i32;
        m.constrain();
        let mut s = self.shared.lock().unwrap();
        let scene = Arc::make_mut(&mut s.p.scene);
        let followers = Room::followers(scene);
        let old = scene.desk.monitor;
        scene.desk.monitor = m;
        Room::follow_monitor(scene, old, &followers);
    }
    pub(super) fn room_key(&mut self, ch: char) -> bool {
        use slint::platform::Key as K;
        let Some((_, text)) = &mut self.stage.room.input else {
            return false;
        };
        if ch == char::from(K::Return) {
            let mut s = self.shared.lock().unwrap();
            let primary = self.stage.edit.primary(&s.p.scene);
            self.stage.room.commit(&mut s.p.scene, primary);
            self.stage.camera = None;
        } else if ch == char::from(K::Escape) {
            self.stage.room.input = None;
        } else if ch == char::from(K::Backspace) {
            text.pop();
        } else if ch.is_ascii_digit() && text.len() < 5 {
            text.push(ch);
        }
        true
    }
}
