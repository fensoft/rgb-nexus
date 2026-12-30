//! Two independently rotating light bars. Each step gives an exclusive
//! end tick and the two (dx, dy, angular velocity) triples.
use super::{disc, hsl, wash, Canvas, Host, Param};
type Step = (u8, [f64; 3], [f64; 3]);
#[rustfmt::skip]
const MOVES:[&[Step];5]=[
    &[
        (10,[-1.,0.,0.1],[1.,0.,-0.1]),
        (40,[0.;3],[0.;3]),
        (50,[-7.,-3.,0.1],[1.,-8.,0.3]),
        (60,[5.,-7.,0.05],[-1.,6.,-0.5]),
        (70,[0.,9.5,-0.25],[-1.,1.5,0.3]),
    ],
    &[
        (20,[-3.,0.,0.2],[2.,-5.,0.1]),
        (25,[10.,-10.,0.],[-10.,10.,0.]),
        (40,[1.,-1.,-0.8],[-1.,1.,-0.8]),
        (50,[-1.,1.,0.4],[1.,-1.,0.4]),
        (75,[0.,2.,0.2],[0.,2.,-0.03]),
    ],
    &[
        (15,[-1.,-5.,-0.09],[1.,-5.,0.09]),
        (25,[0.,5.,0.85],[0.,5.,-0.85]),
    ],
    &[
        (20,[-4.,-3.,0.431],[3.,0.,-0.04]),
        (35,[-2.,0.5,0.],[0.,-1.,0.]),
        (40,[40.,0.,-0.1],[-5.,0.,0.15]),
        (50,[0.;3],[0.;3]),
        (60,[-20.,0.,0.08],[-4.,3.,-0.3]),
        (65,[0.;3],[0.;3]),
        (75,[10.,8.,-0.3],[0.,0.,0.4]),
    ],
    &[
        (15,[-2.,-5.,-0.1],[-2.,0.,-0.04]),
        (25,[2.,5.,0.45],[10.,-5.,-0.15]),
        (35,[-1.,-1.,0.],[1.,-1.,0.]),
        (43,[5.,0.,-0.45],[-20.,0.,0.09]),
        (55,[-2.,0.,0.1],[15.,0.,0.]),
        (63,[-3.,9.,-0.3],[-25.,0.,-0.1]),
        (68,[1.,-3.,0.],[10.,0.,0.]),
        (75,[4.,-6.,0.32],[9.,8.,0.365]),
    ],
];
const START: [[f64; 3]; 2] = [[100., 140., 0.], [220., 140., 0.]];
pub(super) struct Duel {
    last: f64,
    entrance: f64,
    exit: f64,
    flash: f64,
    contact: bool,
    bars: [[f64; 3]; 2],
    pattern: usize,
    tick: Option<u8>,
}
impl Duel {
    pub(super) fn new(h: &Host) -> Self {
        Self {
            last: h.now,
            entrance: 220.,
            exit: 0.,
            flash: 0.,
            contact: false,
            bars: START,
            pattern: 0,
            tick: None,
        }
    }
    pub(super) fn locked(&self) -> bool {
        self.contact || self.flash > 0.
    }
    pub(super) fn draw(&mut self, c: &mut Canvas, h: &Host, p: &[Param], exit: bool) -> bool {
        if self.tick.is_none() {
            let i = (h.random() * 5.) as usize;
            self.pattern = if i != self.pattern {
                i
            } else if i == 4 {
                3
            } else {
                i + 1
            };
            self.tick = Some(0);
            self.bars = START;
        }
        let dt = h.now - self.last;
        if dt >= 0. && dt < 2000. / p[0].n() {
            return false;
        }
        self.last = h.now;
        self.entrance = (self.entrance - 3.5).max(0.);
        if exit {
            self.exit += 3.5;
            self.flash = 0.;
        } else {
            wash(c, p[1].n() / 100.);
        }
        if self.flash > 0. {
            let [a, b, _] = p[6].channels();
            let [u, v, _] = p[7].channels();
            c.alpha = self.flash;
            c.fill_rect(0., 0., 320., 200., "white");
            c.fill_rect(0., 0., 320., 200., &hsl((a + u) / 2., (b + v) / 2., 50.));
            c.alpha = 1.;
            self.flash = (self.flash - 0.04).max(0.);
        }
        let tick = self.tick.unwrap();
        let contact = matches!((self.pattern, tick), (0, 10..=39) | (3, 40..=49));
        if contact && !self.contact && !exit && self.entrance == 0. {
            self.flash = 0.2;
        }
        self.contact = contact;
        let step = MOVES[self.pattern].iter().find(|step| tick < step.0);
        self.tick = step.map(|_| tick + 1);
        let mut delta = step.map(|&(_, a, b)| [a, b]).unwrap_or_default();
        if self.pattern == 0 && contact {
            for d in &mut delta {
                d[1] = (h.now / 100.).sin();
            }
        }
        c.save();
        let sx = p[2].n();
        let sy = p[3].n();
        c.translate(
            -160. + p[4].n() * 3.2 + (50. - sx) * 3.1,
            -100. + p[5].n() * 2. + (50. - sy) * 2.4,
        );
        c.scale(sx / 50., sy / 50.);
        for (i, [x, y, theta]) in self.bars.iter_mut().enumerate() {
            let [dx, dy, spin] = delta[i];
            *x += dx;
            *y += dy;
            let shift = (self.entrance + self.exit) * if i == 0 { -1. } else { 1. };
            c.save();
            c.translate(*x + shift, *y);
            c.rotate(*theta);
            let col = p[6 + i].color();
            c.fill_rect(-7.5, -100., 15., 100., &col);
            disc(c, 0.5, -100., 7.5, &col);
            c.restore();
            *theta += spin;
        }
        c.restore();
        self.exit > 240.
    }
}
