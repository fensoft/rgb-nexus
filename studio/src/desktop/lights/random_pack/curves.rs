//! Effect-specific value distributions and timer intervals. Seven weights
//! are the probability curve heights (in hundredths), not discrete outcomes.
use super::{hsl, Host};
#[derive(Clone, Copy)]
struct Curve(u16, u16, [u8; 7]);
impl Curve {
    fn sample(self, h: &Host) -> f64 {
        let weights: [f64; 6] =
            std::array::from_fn(|i| (f64::from(self.2[i]) + f64::from(self.2[i + 1])).max(0.02));
        let mut n = h.random() * weights.iter().sum::<f64>();
        for (i, w) in weights.into_iter().enumerate() {
            if n <= w {
                return f64::from(self.0) + (i as f64 + n / w) * f64::from(self.1 - self.0) / 6.;
            }
            n -= w;
        }
        f64::from(self.1)
    }
}
enum Range {
    Scalar(Curve),
    Color(Curve, Curve),
    ColorMode,
}
use Range::*;
impl Range {
    fn sample(&self, h: &Host) -> [f64; 3] {
        match self {
            Scalar(c) => [c.sample(h), 0., 0.],
            Color(s, l) => [h.random() * 360., s.sample(h), l.sample(h)],
            ColorMode => [h.random(), 0., 0.],
        }
    }
}

type Spec = (Range, Curve, f64);
#[rustfmt::skip]
static SCENES:[&[Spec];8]=[
    &[ // RAINBOW
        (Scalar(Curve(5,60,[2,37,95,59,20,8,1])),Curve(5,30,[26,70,92,87,54,17,2]),0.01), // size
        (Scalar(Curve(10,90,[5,19,57,95,88,22,2])),Curve(5,20,[41,84,100,84,49,17,2]),0.01), // fade
        (Scalar(Curve(8,40,[6,65,91,82,45,17,2])),Curve(10,30,[15,50,90,90,62,22,2]),0.01), // speed
        (Scalar(Curve(10,80,[5,30,80,100,80,30,5])),Curve(10,30,[41,84,100,84,49,17,2]),0.01), // cycleSpeed
        (ColorMode,Curve(20,50,[5,30,80,100,80,30,5]),1.), // colorMode
    ],
    &[ // PASTEL
        (Scalar(Curve(20,80,[5,30,80,100,80,30,5])),Curve(10,30,[5,15,47,85,92,77,22]),0.01), // sizeRaw
        (Scalar(Curve(5,40,[12,92,92,62,29,12,1])),Curve(10,30,[5,59,91,84,55,23,5]),0.01), // speedRaw
        (Color(Curve(0,60,[5,30,80,100,80,30,5]),Curve(0,0,[100,100,100,100,100,100,100])),Curve(20,50,[5,30,80,100,80,30,5]),0.01), // bgColor
        (Color(Curve(70,90,[5,30,80,100,80,30,5]),Curve(30,60,[5,30,80,100,80,30,5])),Curve(5,30,[10,75,100,92,61,30,13]),0.01), // color1
        (Color(Curve(70,90,[5,30,80,100,80,30,5]),Curve(30,60,[5,30,80,100,80,30,5])),Curve(5,30,[41,84,100,84,49,17,2]),0.01), // color2
        (Color(Curve(70,90,[5,30,80,100,80,30,5]),Curve(30,60,[5,30,80,100,80,30,5])),Curve(5,30,[41,84,100,84,49,17,2]),0.01), // color3
        (Color(Curve(70,90,[5,30,80,100,80,30,5]),Curve(30,60,[5,30,80,100,80,30,5])),Curve(5,30,[41,84,100,84,49,17,2]),0.01), // color4
    ],
    &[ // VAPOR
        (Scalar(Curve(2,9,[0,10,49,94,30,5,0])),Curve(5,40,[35,78,93,93,64,21,5]),0.01), // barSpawn
        (Scalar(Curve(2,8,[57,95,85,38,14,6,1])),Curve(5,40,[41,84,100,84,49,17,2]),0.01), // effectSpeed
        (Scalar(Curve(5,25,[5,38,90,98,60,15,2])),Curve(10,40,[41,84,100,84,49,17,2]),0.01), // barWidth
        (Color(Curve(70,100,[5,30,80,100,80,30,5]),Curve(30,60,[5,30,80,100,80,30,5])),Curve(10,30,[5,24,71,94,91,70,36]),0.01), // lineColor
        (Color(Curve(0,100,[5,30,80,100,80,30,5]),Curve(0,0,[100,100,100,100,100,100,100])),Curve(20,60,[5,30,80,100,80,30,5]),0.01), // secondColor
        (Color(Curve(0,100,[5,30,80,100,80,30,5]),Curve(0,0,[100,100,100,100,100,100,100])),Curve(20,60,[5,30,80,100,80,30,5]),0.01), // tapBgColor
    ],
    &[ // RADAR
        (Scalar(Curve(5,25,[5,25,80,96,60,17,2])),Curve(5,20,[57,92,96,67,27,8,2]),0.01), // blipSize
        (Scalar(Curve(5,40,[13,76,95,84,44,6,1])),Curve(5,30,[41,84,100,84,49,17,2]),0.01), // speed
        (Scalar(Curve(10,50,[8,25,60,92,94,79,38])),Curve(5,20,[40,72,93,100,80,30,5]),0.01), // trail
        (Color(Curve(75,100,[5,30,80,100,80,30,5]),Curve(35,50,[5,30,80,100,80,30,5])),Curve(10,30,[5,27,61,86,94,70,39]),0.01), // fgColor
        (Color(Curve(75,100,[5,30,80,100,80,30,5]),Curve(30,70,[5,30,80,100,80,30,5])),Curve(10,50,[5,20,69,97,85,30,5]),0.01), // bColor
        (Color(Curve(75,100,[5,30,80,100,80,30,5]),Curve(40,100,[5,30,80,100,80,30,5])),Curve(10,30,[5,30,80,100,88,65,14]),0.01), // rColor
        (Color(Curve(0,0,[5,30,80,100,80,30,5]),Curve(0,0,[100,100,100,100,100,100,100])),Curve(20,60,[5,30,80,100,80,30,5]),0.01), // bgColor
    ],
    &[ // RAIN
        (Scalar(Curve(40,100,[14,33,63,92,94,78,17])),Curve(20,50,[4,9,53,86,92,87,67]),0.03), // speed
        (Scalar(Curve(5,20,[5,37,85,100,67,30,5])),Curve(10,40,[5,30,80,100,80,30,5]),0.03), // size
        (Color(Curve(70,100,[5,30,80,100,80,30,5]),Curve(0,0,[100,100,100,100,100,100,100])),Curve(10,30,[5,30,80,100,83,67,22]),0.01), // color
        (Color(Curve(0,0,[5,30,80,100,80,30,5]),Curve(0,0,[100,100,100,100,100,100,100])),Curve(20,60,[5,30,80,100,80,30,5]),0.01), // bgColor
    ],
    &[ // LIGHTSABER
        (Scalar(Curve(50,70,[0,19,64,100,63,19,0])),Curve(10,30,[5,18,48,82,95,81,44]),0.01), // speed
        (Scalar(Curve(40,80,[0,5,30,100,30,5,0])),Curve(10,30,[5,30,80,100,80,30,5]),0.01), // backgroundFade
        (Scalar(Curve(40,60,[0,5,30,100,30,5,0])),Curve(10,30,[5,30,80,100,80,30,5]),0.01), // scaleX
        (Scalar(Curve(40,60,[0,5,30,100,30,5,0])),Curve(10,30,[5,30,80,100,80,30,5]),0.01), // scaleY
        (Scalar(Curve(10,90,[0,5,30,100,30,5,0])),Curve(5,20,[50,92,95,70,32,13,2]),0.01), // posX
        (Scalar(Curve(10,90,[0,5,30,100,30,5,0])),Curve(5,20,[50,92,95,70,32,13,2]),0.01), // posY
        (Color(Curve(80,100,[5,30,80,100,80,30,5]),Curve(45,65,[5,30,80,100,80,30,5])),Curve(10,20,[5,30,80,100,80,30,5]),0.01), // saber1
        (Color(Curve(80,100,[5,30,80,100,80,30,5]),Curve(45,65,[5,30,80,100,80,30,5])),Curve(10,20,[5,30,80,100,80,30,5]),0.01), // saber2
    ],
    &[ // TERMINAL
        (Scalar(Curve(5,15,[4,10,42,90,100,79,13])),Curve(10,30,[11,78,93,96,62,18,5]),0.02), // fontSize
        (Color(Curve(50,100,[3,7,25,55,93,92,63]),Curve(45,60,[5,30,80,100,80,30,5])),Curve(10,30,[5,30,80,100,80,30,5]),0.01), // color
    ],
    &[ // SIDETOSIDE
        (Scalar(Curve(10,70,[40,87,94,55,19,6,2])),Curve(10,30,[11,47,84,100,80,25,5]),0.02), // speed
    ],
];

pub(super) fn hue(h: f64) -> f64 {
    let anchors = [0., 45., 70., 170., 255., 295., 360.];
    let section = h.rem_euclid(360.) / 60.;
    let i = (section as usize).min(5);
    anchors[i] + (anchors[i + 1] - anchors[i]) * (section - i as f64)
}
pub(super) struct Param {
    spec: &'static Spec,
    current: [f64; 3],
    target: [f64; 3],
    next: f64,
}
impl Param {
    pub(super) fn scene(kind: usize, h: &Host) -> Vec<Self> {
        SCENES[kind]
            .iter()
            .map(|spec| {
                let current = spec.0.sample(h);
                Self {
                    spec,
                    current,
                    target: current,
                    next: h.now + 1000. * spec.1.sample(h),
                }
            })
            .collect()
    }
    pub(super) fn update(&mut self, h: &Host, freeze: bool) {
        if freeze && matches!(self.spec.0, Color(..)) {
            return;
        }
        if h.now >= self.next {
            self.target = self.spec.0.sample(h);
            self.next = h.now + 1000. * self.spec.1.sample(h);
        }
        for i in 0..3 {
            let mut delta = self.target[i] - self.current[i];
            if i == 0 && matches!(self.spec.0, Color(..)) {
                delta = (delta + 180.).rem_euclid(360.) - 180.;
            }
            self.current[i] += delta * self.spec.2;
        }
    }
    pub(super) fn n(&self) -> f64 {
        self.current[0]
    }
    pub(super) fn channels(&self) -> [f64; 3] {
        [
            hue(self.current[0]),
            self.current[1].round(),
            self.current[2].round(),
        ]
    }
    pub(super) fn color(&self) -> String {
        let [a, b, c] = self.channels();
        hsl(a, b, c)
    }
    pub(super) fn fresh(&self, h: &Host) -> String {
        let [a, b, c] = self.spec.0.sample(h);
        hsl(hue(a), b.round(), c.round())
    }
}
