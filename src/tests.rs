use super::*;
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
