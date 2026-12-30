//! Lightloom Shader Waves (CC0), fragment equations evaluated at LED centres.
//! Gabriele Russo, MrMoraleDev/Lightloom, dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1.
use super::*;

pub(super) static INFO: Info = Info {
    key: "ffb85c34bb6a6b4cab1f5a39284617dc283bad0f76470393dbceb2395e2aba9c",
    title: "Shader Waves",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Waves>::default(),
};

#[derive(Clone, Default)]
struct Waves {
    previous: f64,
    phase: f64,
}

impl Snapshot for Waves {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}

fn pixel(x: u16, y: u16, t: f64, hue: f64, spread: f64) -> [u8; 3] {
    // WebGL's origin is at bottom left, unlike the Studio canvas.
    let x = (f64::from(x) + 0.5) / 320.;
    let y = 1. - (f64::from(y) + 0.5) / 200.;
    let w =
        0.5 * (12. * x + t).sin() + 0.5 * (9. * y - 1.3 * t).sin() + (7. * (x + y) + 0.7 * t).sin();
    let h = hue / 360. + w * spread * 0.004;
    let v = 0.55 + 0.45 * (2. * w + t).sin();
    [0., 2. / 3., 1. / 3.].map(|offset| {
        let p = ((h + offset).rem_euclid(1.) * 6. - 3.).abs();
        byte(255. * v * (p - 1.).clamp(0., 1.))
    })
}

impl Light for Waves {
    fn draw(&mut self, canvas: &mut Canvas, h: &Host) {
        if self.previous != 0. {
            self.phase += ((h.time - self.previous) / 1000.).clamp(0., 0.1) * h.num("speed") / 12.;
        }
        self.previous = h.time;
        let (hue, spread) = (h.num("hue"), h.num("spread"));
        for &[x, y] in h.points {
            canvas.put(x.into(), y.into(), pixel(x, y, self.phase, hue, spread));
        }
    }
}

#[test]
fn shader_primary_hues_and_motion() {
    let [r, g, b] = pixel(20, 40, 0., 0., 0.);
    assert!(r > 0 && g == 0 && b == 0);
    assert_eq!(pixel(20, 40, 0., 120., 0.), [0, r, 0]);
    assert_ne!(pixel(20, 40, 0., 200., 30.), pixel(20, 40, 1., 200., 30.));
}
