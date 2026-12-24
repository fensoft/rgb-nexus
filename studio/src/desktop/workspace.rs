//! Shared scene editor and engine geometry. Compile only when layout or outputs change.
use super::*;
pub(super) mod composition;
use scene::{DeviceFrame, Item, Placement, Scene, Shape, Surface};

pub(super) fn preset(family: &str, shape: Shape, index: usize) -> Placement {
    let (x, y, w, h) = match (family, shape) {
        (_, Shape::Keys) => (66, 349, 610, 389),
        ("kone" | "viper" | "g203", _) => (787, 391, 104, 286),
        ("qck" | "mp750", _) => (705, 300, 267, 535),
        ("aura", _) => (66, 140, 825, 85),
        (_, Shape::Line) => (100, 828, 796, 76),
        (_, Shape::Grid) => (350, 90, 320, 205),
        (_, Shape::Zone) => (150, 370, 476, 235),
        _ => (70 + (index as i32 % 5) * 177, 77, 105, 154),
    };
    Placement {
        x,
        y,
        w,
        h,
        ..Default::default()
    }
}

pub(super) fn reconcile(scene: &mut Arc<Scene>, live: &[Surface]) {
    for s in live {
        if s.family == "virtual" {
            continue;
        }
        let matched = scene
            .items
            .iter()
            .position(|i| i.family == s.family && i.binding == s.binding)
            .or_else(|| {
                // Across USB port changes, only follow an unambiguous serial.
                let (serial, _) = s.binding.split_once('/')?;
                let same =
                    |binding: &str| binding.split_once('/').is_some_and(|(v, _)| v == serial);
                if live
                    .iter()
                    .filter(|v| v.family == s.family && same(&v.binding))
                    .count()
                    != 1
                {
                    return None;
                }
                let mut candidates = scene
                    .items
                    .iter()
                    .enumerate()
                    .filter(|(_, i)| i.family == s.family && same(&i.binding));
                let (i, _) = candidates.next()?;
                candidates.next().is_none().then_some(i)
            })
            .or_else(|| {
                scene
                    .items
                    .iter()
                    .position(|i| i.family == s.family && i.binding.is_empty())
            });
        if let Some(i) = matched {
            let item = &scene.items[i];
            if item.binding != s.binding
                || item.count != s.count
                || item.columns != s.columns
                || (!item.custom_shape && item.shape != s.shape)
            {
                let item = &mut Arc::make_mut(scene).items[i];
                if !item.custom_shape {
                    item.shape = s.shape;
                }
                item.binding.clone_from(&s.binding);
                item.count = s.count;
                item.columns = s.columns;
            }
        } else if scene.items.len() < scene::MAX_DEVICES {
            let list = &mut Arc::make_mut(scene).items;
            let mut rect = preset(&s.family, s.shape, list.len());
            if (s.region.x, s.region.y, s.region.w, s.region.h) != (0, 0, 1000, 1000) {
                rect = s.region;
            } else {
                rect.rotation = s.region.rotation;
                rect.mirror = s.region.mirror;
                for _ in 0..list.len() {
                    if !list.iter().any(|i| i.rect == rect) {
                        break;
                    }
                    rect.x = (rect.x + 42) % (1001 - rect.w);
                    rect.y = (rect.y + 67) % (1001 - rect.h);
                }
            }
            list.push(Item {
                custom: None,
                name: String::new(),
                strip: Default::default(),
                hidden: false,
                brightness: 100,
                locked: false,
                group: 0,
                bend: 0,
                corner: false,
                unrotated: None,
                aspect: None,
                family: s.family.clone(),
                binding: s.binding.clone(),
                shape: s.shape,
                custom_shape: false,
                count: s.count,
                columns: s.columns,
                rect,
            });
        }
    }
}

pub(super) fn connected<'a>(item: &Item, live: &'a [Surface]) -> Option<&'a Surface> {
    if item.family == "virtual" || item.custom.is_some() {
        return None;
    }
    live.iter()
        .find(|s| s.family == item.family && s.binding == item.binding)
}
pub(super) fn identify(
    packet: &mut scene::Batch,
    surface: &Surface,
    elapsed: Duration,
    level: i32,
) {
    let white = if elapsed.as_millis() % 1000 < 500 {
        (255 * level.clamp(0, 100) / 100 * i32::from(surface.gain) / 100) as u8
    } else {
        0
    };
    let frame = DeviceFrame {
        device: surface.device,
        revision: surface.revision,
        probe: None,
        colors: vec![[white; 3]; surface.count],
    };
    replace_route(packet, surface.keyboard, frame);
}

/// The bridge gives a canvas address priority over its legacy keyboard
/// route. Replace that route rather than claiming a second packet slot.
fn replace_route(packet: &mut scene::Batch, keyboard: Option<u64>, frame: DeviceFrame) {
    if let Some(slot) = packet
        .devices
        .iter_mut()
        .find(|f| f.device == frame.device || Some(f.device) == keyboard)
    {
        *slot = frame;
    } else if packet.devices.len() < scene::MAX_DEVICES {
        packet.devices.push(frame);
    }
}

pub(super) const BACKDROP_LEN: usize = 40 * 20;

/// Always append after hardware samples so no device indices change.
pub(super) fn append_backdrop(points: &mut models::Points) {
    points.extend((0..BACKDROP_LEN as u16).map(|i| [4 + (i % 40) * 8, 5 + (i / 40) * 10]));
}

/// Script kernels may be stateful. The legacy keyboard and connected tiles
/// are real outputs; simulated tiles and the backdrop must never add iterations.
pub(super) fn output_sites(
    points: &models::Points,
    legacy: usize,
    tiles: &[Tile],
    enabled: bool,
) -> models::Points {
    let mut sites = points[..legacy].to_vec();
    if enabled {
        for tile in tiles.iter().filter(|t| t.target.is_some()) {
            if let (Some(first), Some(last)) = (tile.samples.first(), tile.samples.last()) {
                sites.extend_from_slice(&points[first.start..last.start + last.len]);
            }
        }
    }
    sites
}

pub(super) struct Sample {
    paint: Option<[u8; 3]>,
    pub center: [u16; 2],
    start: usize,
    len: usize,
}
impl Sample {
    pub fn color(&self, frame: &[[u8; 3]], gain: u8) -> [u8; 3] {
        if let Some(rgb) = self.paint {
            return rgb.map(|c| (c as u16 * gain as u16 / 100) as u8);
        }
        let Some(slice) = frame.get(self.start..self.start + self.len) else {
            return [0; 3];
        };
        if slice.len() == 1 && gain == 100 {
            return slice[0];
        }
        let mut sum = [0u32; 3];
        for rgb in slice {
            for (v, c) in sum.iter_mut().zip(rgb) {
                *v += *c as u32;
            }
        }
        sum.map(|v| ((v * gain as u32) / (100 * self.len as u32)) as u8)
    }
}
pub(super) struct Tile {
    pub samples: Vec<Sample>,
    pub gain: u8,
    target: Option<(u64, u64, Option<u64>)>,
}
impl Tile {
    /// Do not use the bridge's keyboard-only probe: it applies full white
    /// after brightness processing. Overlay one dimmed LED on a normal frame.
    pub fn blink(
        &self,
        packet: &mut scene::Batch,
        colors: &[[u8; 3]],
        led: usize,
        elapsed: Duration,
        level: i32,
    ) {
        let Some((device, _, keyboard)) = self.target else {
            return;
        };
        if led >= self.samples.len() {
            return;
        }
        let value = if elapsed.as_millis() % 700 < 350 {
            (255 * level.clamp(0, 100) * i32::from(self.gain) / 10_000) as u8
        } else {
            0
        };
        if let Some(frame) = packet.devices.iter_mut().find(|f| f.device == device) {
            if let Some(color) = frame.colors.get_mut(led) {
                *color = [value; 3];
            }
        } else if let Some(mut frame) = self.frame(colors, None) {
            frame.colors[led] = [value; 3];
            replace_route(packet, keyboard, frame);
        }
    }

    pub fn frame(&self, colors: &[[u8; 3]], probe: Option<(u64, usize)>) -> Option<DeviceFrame> {
        let (device, revision, keyboard) = self.target?;
        let probe = probe
            .filter(|&(id, i)| Some(id) == keyboard && i < self.samples.len())
            .map(|p| p.1);
        Some(DeviceFrame {
            device,
            revision,
            probe,
            colors: self
                .samples
                .iter()
                .map(|s| s.color(colors, self.gain))
                .collect(),
        })
    }
}
pub(super) fn keyboard_preview(
    frame: &mut [[u8; 3]],
    tiles: &[Tile],
    boards: &[bindings::Board],
    selected: Option<u64>,
) {
    let Some(board) = boards
        .iter()
        .find(|b| Some(b.t.device) == selected)
        .or_else(|| boards.first())
    else {
        return;
    };
    let Some(tile) = tiles
        .iter()
        .find(|t| t.target.is_some_and(|(_, _, k)| k == Some(board.t.device)))
    else {
        return;
    };
    if board.t.zones > 0 {
        for (i, &cell) in CELLS.iter().enumerate() {
            let zone = (cell % 22 - 1) * board.t.zones / 17;
            if let Some(dot) = tile.samples.get(zone) {
                frame[i] = dot.color(frame, tile.gain);
            }
        }
    } else {
        for (dot, &key) in tile.samples.iter().zip(&board.keys) {
            if let Some(i) = key.filter(|&k| k < frame.len()) {
                frame[i] = dot.color(frame, tile.gain);
            }
        }
    }
}
// Accept artwork only if it can actually be decoded. Bounds are checked
// before allocating a raster, including for layout and settings imports.
pub(super) fn valid_scene(scene: &Scene) -> bool {
    scene.valid()
        && scene
            .items
            .iter()
            .filter_map(|item| item.custom.as_ref())
            .all(|custom| {
                custom.png.is_empty()
                    || custom
                        .png_bytes()
                        .is_some_and(|bytes| tiny_skia::Pixmap::decode_png(&bytes).is_ok())
            })
}

pub(super) fn compile(
    scene: &Scene,
    live: &[Surface],
    boards: &[bindings::Board],
    points: &mut models::Points,
) -> Vec<Tile> {
    compile_with_level(scene, live, boards, points, 100)
}
pub(super) fn compile_with_level(
    scene: &Scene,
    live: &[Surface],
    boards: &[bindings::Board],
    points: &mut models::Points,
    level: i32,
) -> Vec<Tile> {
    let keys = points.clone();
    // Effects can use the sample index as a phase or random seed. Append
    // virtual points after every hardware sample, then restore UI order.
    let mut order: Vec<_> = scene.items.iter().enumerate().collect();
    order.sort_by_key(|(_, item)| item.custom.is_some());
    let mut tiles: Vec<_> = order
        .into_iter()
        .map(|(index, item)| {
            let surface = connected(item, live);
            let board =
                surface.and_then(|s| boards.iter().find(|b| Some(b.t.device) == s.keyboard));
            let target = surface.map(|s| (s.device, s.revision, s.keyboard));
            let rect = item.rect;
            let n = item.count;
            let mut samples = Vec::with_capacity(n);
            for i in 0..n {
                let paint = scene
                    .zones
                    .color(index, i)
                    .map(|rgb| rgb.map(|c| (c as i32 * level.clamp(0, 100) / 100) as u8));
                if let Some(custom) = &item.custom {
                    let [u, v] = custom.point(i);
                    let center = rect.pixel(item.local(u, v));
                    samples.push(Sample {
                        paint,
                        center,
                        start: points.len(),
                        len: 1,
                    });
                    points.push(center);
                    continue;
                }
                if i > 0 && item.shape == Shape::Point {
                    let prev: &Sample = &samples[0];
                    samples.push(Sample {
                        paint,
                        center: prev.center,
                        start: prev.start,
                        len: prev.len,
                    });
                    continue;
                }
                let (u, v) = match item.shape {
                    Shape::Keys => {
                        let key = board
                            .and_then(|b| b.keys.get(i).copied().flatten())
                            .or_else(|| board.is_none().then_some(i));
                        if let Some(&[x, y]) = key.and_then(|k| keys.get(k)) {
                            (x as f32 / 320., y as f32 / 200.)
                        } else {
                            let cell = board
                                .and_then(|b| b.t.leds.get(i))
                                .map_or(i % 132, |v| v.1 as usize);
                            ((cell % 22) as f32 / 21., (cell / 22) as f32 / 5.)
                        }
                    }
                    Shape::Point => (0.5, 0.5),
                    Shape::Line => scene::site(i, n, n, false),
                    Shape::Grid => scene::site(
                        i,
                        n,
                        if item.columns == n {
                            (n as f32).sqrt().ceil() as usize
                        } else {
                            item.columns
                        },
                        surface.is_some_and(|s| s.serpentine),
                    ),
                    Shape::Zone => ((i as f32 + 0.5) / n as f32, 0.5),
                };
                let center = rect.pixel(if item.shape == Shape::Line {
                    item.line_point(u)
                } else {
                    item.local(u, v)
                });
                let start = points.len();
                if item.shape == Shape::Zone {
                    for row in 0..3 {
                        for col in 0..3 {
                            points.push(rect.pixel(item.local(
                                (i as f32 + (col as f32 + 0.5) / 3.) / n as f32,
                                (row as f32 + 0.5) / 3.,
                            )));
                        }
                    }
                } else {
                    points.push(center);
                }
                samples.push(Sample {
                    paint,
                    center,
                    start,
                    len: points.len() - start,
                });
            }
            (
                index,
                Tile {
                    samples,
                    gain: (surface.map_or(100, |s| s.gain) as u16 * item.brightness as u16 / 100)
                        as u8,
                    target,
                },
            )
        })
        .collect();
    tiles.sort_unstable_by_key(|(index, _)| *index);
    tiles.into_iter().map(|(_, tile)| tile).collect()
}

pub(super) fn fixture(family: &str, count: usize, i: u64) -> Surface {
    Surface {
        device: scene::CANVAS_ID + i,
        revision: 1,
        keyboard: (family == "hid").then_some(i),
        family: family.into(),
        binding: format!("local-{i}"),
        count,
        columns: count,
        serpentine: false,
        shape: match family {
            "hid" => Shape::Keys,
            "kone" => Shape::Point,
            _ => Shape::Line,
        },
        region: Placement::default(),
        gain: 100,
    }
}
#[test]
fn custom_sites_preserve_address_order_rotation_and_paint_without_a_route() {
    let mut scene = Arc::new(Scene::default());
    let live = [fixture("virtual", 2, 1)];
    reconcile(&mut scene, &live);
    assert!(scene.items.is_empty());
    reconcile(&mut scene, &[fixture("wled", 2, 1)]);
    let s = Arc::make_mut(&mut scene);
    s.items[0].family = "virtual".into();
    s.items[0].binding.clear();
    s.items[0].shape = Shape::Grid;
    s.items[0].custom = Some(scene::Custom {
        points: vec![[1000, 0], [125, 750]],
        ..Default::default()
    });
    s.items[0].rect = Placement {
        rotation: 90,
        ..Default::default()
    };
    s.zones.paint(0, 1, Some([40, 50, 60]));
    let mut points = Vec::new();
    let tiles = compile(s, &live, &[], &mut points);
    assert_eq!(points, [[0, 0], [240, 175]]);
    assert!(tiles[0].frame(&[[7; 3]; 2], None).is_none());
    assert_eq!(tiles[0].samples[0].color(&[[7; 3]; 2], 100), [7; 3]);
    assert_eq!(tiles[0].samples[1].color(&[[7; 3]; 2], 100), [40, 50, 60]);
    assert!(output_sites(&points, 0, &tiles, true).is_empty());
}

#[test]
fn dense_workspace_keeps_all_16384_addresses_independent() {
    let mut scene = Arc::new(Scene::default());
    let live: Vec<_> = (1..=4)
        .map(|i| {
            let mut s = fixture("wled", 4096, i);
            s.shape = Shape::Grid;
            s.columns = 64;
            s
        })
        .collect();
    reconcile(&mut scene, &live);
    let mut points = Vec::new();
    let tiles = compile(&scene, &live, &[], &mut points);
    assert_eq!(points.len(), 16384);
    let colors: Vec<_> = (0..points.len())
        .map(|i| [i as u8, (i >> 8) as u8, 41])
        .collect();
    assert_eq!(tiles.len(), 4);
    for (tile, expected) in tiles.iter().zip(colors.chunks_exact(4096)) {
        assert_eq!(tile.frame(&colors, None).unwrap().colors, expected);
    }
}

#[test]
fn curved_strip_and_rotated_grid_drive_the_same_samples_as_the_canvas() {
    let mut scene = Arc::new(Scene::default());
    let live = [fixture("wled", 3, 1), fixture("aura", 4, 2)];
    reconcile(&mut scene, &live);
    let items = &mut Arc::make_mut(&mut scene).items;
    items[0].rect = Placement::default();
    items[0].bend = -100;
    items[1].rect = Placement {
        rotation: 45,
        ..Default::default()
    };
    items[1].shape = Shape::Grid;
    items[1].unrotated = Some([100000, 50000]);
    let mut points = Vec::new();
    let tiles = compile(&scene, &live, &[], &mut points);
    assert_eq!(points[..3], [[0, 100], [160, 0], [319, 100]]);
    assert_eq!(points[3..], [[0, 133], [213, 0], [107, 199], [319, 67]]);
    append_backdrop(&mut points);
    assert_eq!(points.len(), 807);
    assert_eq!(points[7], [4, 5]);
    assert_eq!(points[806], [316, 195]);
    let frame: Vec<_> = points
        .iter()
        .map(|&[x, y]| [(x / 2) as u8, y as u8, 0])
        .collect();
    assert_eq!(
        tiles[0].frame(&frame, None).unwrap().colors,
        [[0, 100, 0], [80, 0, 0], [159, 100, 0]]
    );
    assert_eq!(tiles[1].frame(&frame, None).unwrap().colors.len(), 4);
}

#[test]
fn script_sites_exclude_offline_devices_disabled_tiles_and_backdrop() {
    let mut scene = Arc::new(Scene::default());
    let live = [fixture("wled", 3, 1), fixture("aura", 5, 2)];
    reconcile(&mut scene, &live);
    let mut points = vec![[12, 17]];
    let tiles = compile(&scene, &live[1..], &[], &mut points);
    append_backdrop(&mut points);
    assert_eq!(output_sites(&points, 1, &tiles, false), [[12, 17]]);
    let sites = output_sites(&points, 1, &tiles, true);
    assert_eq!(sites.len(), 6);
    assert_eq!(sites[0], [12, 17]);
    assert_eq!(sites[1..], points[4..9]);
}

#[test]
fn led_test_preserves_every_other_channel_and_respects_all_three_dimmers() {
    let mut surface = fixture("hid", 3, 5);
    surface.gain = 80;
    let mut scene = Arc::new(Scene::default());
    reconcile(&mut scene, &[surface.clone()]);
    Arc::make_mut(&mut scene).items[0].brightness = 50;
    let tiles = compile(&scene, &[surface.clone()], &[], &mut Vec::new());
    let base = [[15, 20, 25], [70; 3], [30; 3]];
    let other = DeviceFrame {
        device: 19,
        revision: 1,
        colors: vec![[20; 3]],
        probe: None,
    };
    let mut packet = scene::Batch {
        legacy: [[7; 3]; 87],
        devices: vec![
            other.clone(),
            DeviceFrame {
                device: 5,
                ..other.clone()
            },
        ],
    };
    let tile = &tiles[0];
    tile.blink(&mut packet, &base, 1, Duration::ZERO, 50);
    assert!(packet.valid());
    assert_eq!(packet.devices.len(), 2);
    assert_eq!(packet.devices[0], other);
    assert!(surface.accepts(&packet.devices[1]));
    assert_eq!(packet.devices[1].probe, None);
    assert_eq!(packet.devices[1].colors, [[6, 8, 10], [51; 3], [12; 3]]);
    assert_eq!(packet.legacy, [[7; 3]; 87]);
    tile.blink(&mut packet, &base, 1, Duration::from_millis(400), 50);
    assert_eq!(packet.devices[1].colors, [[6, 8, 10], [0; 3], [12; 3]]);
    let before = packet.clone();
    tile.blink(&mut packet, &base, 3, Duration::ZERO, 50);
    assert_eq!(packet, before);
}

#[test]
fn identification_replaces_only_the_requested_surface_or_its_keyboard_route() {
    let keyboard = fixture("hid", 3, 1);
    let strip = fixture("wled", 4, 2);
    let other = DeviceFrame {
        device: strip.device,
        revision: 1,
        colors: vec![[12; 3]; 4],
        probe: None,
    };
    let mut packet = scene::Batch {
        legacy: [[3; 3]; 87],
        devices: vec![
            DeviceFrame {
                device: 1,
                revision: 3,
                colors: vec![[56; 3]; 3],
                probe: None,
            },
            other.clone(),
        ],
    };
    identify(&mut packet, &keyboard, Duration::ZERO, 100);
    assert!(packet.valid());
    assert_eq!(packet.devices.len(), 2);
    assert_eq!(packet.devices[1], other);
    assert!(keyboard.accepts(&packet.devices[0]));
    assert_eq!(packet.devices[0].colors, [[255; 3]; 3]);
    assert_eq!(packet.legacy, [[3; 3]; 87]);
    identify(&mut packet, &keyboard, Duration::from_millis(650), 100);
    assert_eq!(packet.devices[0].colors, [[0; 3]; 3]);
    assert_eq!(packet.devices[1], other);
    packet.devices.clear();
    let mut strip = strip;
    strip.gain = 50;
    identify(&mut packet, &strip, Duration::ZERO, 60);
    assert_eq!(packet.devices.len(), 1);
    assert!(strip.accepts(&packet.devices[0]));
    assert_eq!(packet.devices[0].colors, [[76; 3]; 4]);
    identify(&mut packet, &strip, Duration::ZERO, 0);
    assert_eq!(packet.devices[0].colors, [[0; 3]; 4]);
    strip.gain = 0;
    identify(&mut packet, &strip, Duration::ZERO, 100);
    assert_eq!(packet.devices[0].colors, [[0; 3]; 4]);
}

#[test]
fn canvas_device_replug_and_duplicate_paths() {
    let mut scene = Arc::new(Scene::default());
    let mut device = fixture("hid", 87, 1);
    device.binding = "serial/path1".into();
    reconcile(&mut scene, &[device.clone()]);
    Arc::make_mut(&mut scene).items[0].rect.x = 225;
    device.binding = "serial/path2".into();
    reconcile(&mut scene, &[device.clone()]);
    assert_eq!(scene.items.len(), 1);
    assert_eq!(scene.items[0].rect.x, 225);
    let mut twin = device.clone();
    twin.binding = "serial/path3".into();
    twin.device += 1;
    reconcile(&mut scene, &[twin, device]);
    assert_eq!(scene.items.len(), 2);
    assert_eq!(scene.items[0].binding, "serial/path2");
}
#[test]
fn canvas_refreshes_capabilities_and_uses_actual_keyboard_colors() {
    let mut p = Profile::default();
    let mut strip = fixture("wled", 1, 2);
    strip.shape = Shape::Point;
    let mut kb = fixture("hid", 2, 1);
    kb.gain = 50;
    reconcile(&mut p.scene, &[kb.clone(), strip.clone()]);
    strip.shape = Shape::Grid;
    strip.count = 60;
    strip.columns = 10;
    reconcile(&mut p.scene, &[kb.clone(), strip.clone()]);
    assert_eq!(p.scene.items[1].shape, Shape::Grid);
    let mut rig = bindings::Rig::default();
    rig.update(vec![scene::Topology {
        device: 1,
        revision: 7,
        stable: None,
        name: "k".into(),
        model: None,
        zones: 0,
        leds: vec![(0, 24), (1, 1)],
    }]);
    let mut points = models::centers(&layout(), &p);
    let tiles = compile(&p.scene, &[kb, strip], &rig.boards, &mut points);
    let frame: Vec<_> = points
        .iter()
        .map(|&[x, y]| [(x / 2) as u8, y as u8, 0])
        .collect();
    let mut preview = frame.clone();
    keyboard_preview(&mut preview, &tiles, &rig.boards, Some(1));
    let sent = tiles[0].frame(&frame, None).unwrap();
    assert_eq!(preview[17], sent.colors[0]);
    assert_eq!(preview[0], sent.colors[1]);
}
#[test]
fn paint_uses_the_same_address_and_brightness_on_screen_and_on_device() {
    let mut scene = Arc::new(Scene::default());
    let mut strip = fixture("aura", 4, 1);
    strip.gain = 80;
    reconcile(&mut scene, &[strip.clone()]);
    let s = Arc::make_mut(&mut scene);
    s.items[0].brightness = 50;
    s.items[0].strip.reverse = true;
    s.items[0].hidden = true;
    s.zones.paint(0, 0, Some([200, 100, 50]));
    s.zones.paint(0, 3, Some([0; 3]));
    let mut points = vec![];
    let tiles = compile_with_level(s, &[strip], &[], &mut points, 50);
    let f = vec![[100; 3]; points.len()];
    let tile = &tiles[0];
    let packet = tile.frame(&f, None).unwrap();
    assert_eq!(packet.colors, [[40, 20, 10], [40; 3], [40; 3], [0; 3]]);
    assert_eq!(tile.samples[0].color(&f, tile.gain), packet.colors[0]);
    assert!(tile.samples[0].center[0] > tile.samples[3].center[0]);
}

#[test]
fn continuous_scene_and_reversed_strip_match_after_reload() {
    let mut p = Profile::default();
    let live = [
        fixture("hid", 87, 1),
        fixture("kone", 1, 2),
        fixture("aura", 16, 3),
    ];
    reconcile(&mut p.scene, &live);
    let list = &mut Arc::make_mut(&mut p.scene).items;
    list[0].rect = Placement {
        x: 0,
        w: 400,
        ..Default::default()
    };
    list[1].rect = Placement {
        x: 400,
        w: 200,
        ..Default::default()
    };
    list[2].rect = Placement {
        x: 600,
        w: 400,
        mirror: true,
        ..Default::default()
    };
    let render = |p: &Profile| {
        let mut points = models::centers(&layout(), p);
        let tiles = compile(&p.scene, &live, &[], &mut points);
        let frame: Vec<_> = points
            .iter()
            .map(|&[x, _]| [((x as f32 / 320.) * 255.) as u8, 0, 0])
            .collect();
        let data: Vec<_> = tiles
            .iter()
            .map(|t| t.frame(&frame, None).unwrap())
            .collect();
        assert!(data[0].colors.iter().all(|c| c[0] < data[1].colors[0][0]));
        assert!(data[2].colors.iter().all(|c| c[0] > data[1].colors[0][0]));
        assert!(data[2].colors[0][0] > data[2].colors[15][0]);
        for (t, d) in tiles.iter().zip(&data) {
            for (dot, color) in t.samples.iter().zip(&d.colors) {
                assert_eq!(dot.color(&frame, t.gain), *color);
            }
        }
        data
    };
    assert_eq!(render(&p), render(&Profile::parse(&p.encode())));
}
