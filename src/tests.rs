use super::*;

#[test]
fn desk_keeps_one_scale_for_all_axes_and_preserves_known_dimensions() {
    let desk = scene::Desk::default();
    let mut r = scene::Placement::default();
    r.w = 216;
    r.h = 153;
    let (w, h) = desk.mm(r);
    assert!((w - 360).abs() <= 1 && (h - 120).abs() <= 1);
    assert!(desk.valid());
    assert!(!scene::Desk {
        image: "../other".into(),
        ..desk
    }
    .valid());
}

#[test]
fn canvas_wire_respects_per_output_limits() {
    let surface = scene::Surface {
        device: scene::CANVAS_ID + 7,
        revision: 1,
        keyboard: None,
        family: "wled".into(),
        binding: "fixture".into(),
        count: 4096,
        columns: 128,
        serpentine: true,
        shape: scene::Shape::Grid,
        region: scene::Placement::default(),
        gain: 100,
    };
    let mut device = scene::DeviceFrame {
        device: surface.device,
        revision: 1,
        colors: vec![[1; 3]; 4096],
        probe: None,
    };
    assert!(surface.accepts(&device));
    device.colors[4095] = [99, 0, 9];
    let mut batch = scene::Batch {
        legacy: [[0; 3]; 87],
        devices: vec![device],
    };
    let mut bytes = Vec::new();
    batch.write_to(&mut bytes).unwrap();
    assert_eq!(
        scene::Batch::read_from(&mut bytes.as_slice()).unwrap(),
        batch
    );
    batch.devices[0].probe = Some(0);
    assert!(!surface.accepts(&batch.devices[0]));
    batch.devices[0].colors.push([0; 3]);
    assert!(batch.write_to(&mut Vec::new()).is_err());
}

#[test]
fn canvas_rotation_mirror_grid_and_bounds() {
    use scene::*;
    let mut rect = Placement {
        x: 100,
        y: 200,
        w: 500,
        h: 300,
        rotation: 0,
        mirror: false,
    };
    assert_eq!(rect.project(0., 0.), [32, 40]);
    rect.mirror = true;
    assert_eq!(rect.project(0., 0.), [192, 40]);
    rect.rotation = 90;
    assert_eq!(rect.project(0., 0.), [32, 40]);
    assert_eq!(rect.project(1., 1.), [192, 100]);
    assert_eq!(site(4, 8, 4, true), (1., 1.));
    assert_eq!(site(0, 1, 1, false), (0.5, 0.5));
    rect.x = 999;
    assert!(!rect.valid());
    assert_eq!(Placement::default().project(1., 1.), [319, 199]);
}
#[test]
fn v2_wire_preserves_each_led_and_rejects_bad_frames() {
    use crate::scene::*;
    for n in [87, 104, 105, 512] {
        let frame = DeviceFrame {
            device: 42,
            revision: 7,
            colors: (0..n).map(|i| [i as u8, (i >> 8) as u8, 17]).collect(),
            probe: Some(n - 1),
        };
        let batch = Batch {
            legacy: [[9; 3]; 87],
            devices: vec![frame],
        };
        let mut bytes = Vec::new();
        batch.write_to(&mut bytes).unwrap();
        assert_eq!(Batch::read_from(&mut bytes.as_slice()).unwrap(), batch);
        bytes.pop();
        assert!(Batch::read_from(&mut bytes.as_slice()).is_err());
        let mut bad = batch.clone();
        bad.devices[0].probe = Some(n);
        assert!(bad.write_to(&mut Vec::new()).is_err());
        bad.devices[0].colors = vec![[0; 3]; 513];
        assert!(bad.write_to(&mut Vec::new()).is_err());
    }
    assert!(Batch::read_from(&mut [255u8; 32].as_slice()).is_err());
}
#[test]
fn catalogue() {
    let mut seen = std::collections::HashSet::new();
    let mut ids = std::collections::HashSet::new();
    assert!(EFFECTS.len() >= 50);
    for e in EFFECTS {
        assert!(ids.insert(e.id));
        let frames: Vec<_> = (0..41).map(|i| e.render(i as f32 * 0.137)).collect();
        assert!(frames.iter().any(|f| f != &frames[0]), "static {}", e.id);
        assert!(seen.insert(frames), "duplicate {}", e.id);
    }
}
#[test]
fn wire() {
    let f = EFFECTS[0].render(1.);
    assert_eq!(decode(&packet(&f)), Some(f));
    assert_eq!(decode(&[2, 1, 3]), None);
    let g = grid(&f);
    assert_eq!(g[1], f[0]);
    assert_eq!(g[127], f[86]);
    assert_eq!(g.iter().filter(|p| **p != [0; 3]).count(), 87);
}
