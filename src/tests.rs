use super::*;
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
