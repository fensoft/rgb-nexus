//! Original 100 × 146 shell: the thumb waist, rear flare, split switches,
//! wheel, light pipes and palm badge all rotate as a single physical object.
use super::*;

pub(super) fn draw(art: &mut Art, colors: &[u32]) {
    let (left, logo, right) = (
        colors[0],
        colors[colors.len() / 2],
        colors[colors.len() - 1],
    );
    let detailed = art.w.min(art.h) >= 47.;
    art.pose = art.pose.pre_scale(art.w / 100., art.h / 146.);
    art.static_layer(2, |art| {
        let mut shell = PathBuilder::new();
        shell.move_to(47., 1.);
        shell.cubic_to(75., 1., 88., 11., 92., 32.);
        shell.cubic_to(95., 53., 90., 55., 96., 78.);
        shell.cubic_to(104., 110., 94., 143., 56., 145.);
        shell.cubic_to(23., 147., 3., 130., 2., 108.);
        shell.cubic_to(1., 90., 12., 76., 9., 57.);
        shell.cubic_to(4., 28., 10., 2., 47., 1.);
        shell.close();
        let shell = shell.finish().unwrap();
        art.fill(
            &shell,
            gradient(
                (2., 74.),
                (97., 74.),
                &[0x333b47, 0x0d1119, 0x06080c, 0x111720, 0x2d3746],
            ),
        );
        art.stroke(&shell, 1.35, solid(0x515e71));

        let mut palm = PathBuilder::new();
        palm.move_to(15., 52.);
        palm.cubic_to(42., 62., 60., 63., 87., 52.);
        palm.cubic_to(85., 74., 96., 85., 89., 109.);
        palm.cubic_to(80., 143., 27., 145., 14., 112.);
        palm.cubic_to(9., 95., 23., 75., 15., 52.);
        palm.close();
        let palm = palm.finish().unwrap();
        art.fill(
            &palm,
            radial(
                41.,
                71.,
                77.,
                &[(0x4a5362, 255), (0x2c3440, 255), (0x0d1119, 255)],
            ),
        );
        art.stroke(&palm, 1.3, solid(0x131821));
    });

    // Recessed, independently illuminated side rails.
    for (start, curve, color) in [
        ((15., 59.), [21., 86., -3., 101., 22., 126.], left),
        ((87., 58.), [87., 77., 105., 102., 81., 125.], right),
    ] {
        let [a, b, c, d, x, y] = curve;
        let mut p = PathBuilder::new();
        p.move_to(start.0, start.1);
        p.cubic_to(a, b, c, d, x, y);
        let path = p.finish().unwrap();
        art.stroke(&path, 6., solid(0x0b0f14));
        art.stroke(
            &path,
            if detailed { 3. } else { 4.2 },
            gradient(
                start,
                (x, y),
                &[mix(color, 0x0c1118, 48), color, mix(color, 0xffffff, 12)],
            ),
        );
    }

    let mut primary = PathBuilder::new();
    primary.move_to(46., 3.);
    primary.cubic_to(18., 4., 6., 20., 12., 51.);
    primary.quad_to(24., 57., 43., 58.);
    primary.line_to(46., 43.);
    primary.line_to(46., 3.);
    primary.close();
    let mut secondary = PathBuilder::new();
    secondary.move_to(51., 3.);
    secondary.cubic_to(81., 4., 91., 19., 89., 50.);
    secondary.quad_to(75., 57., 56., 58.);
    secondary.line_to(51., 43.);
    secondary.close();
    for (button, x, edge) in [(primary, 31., 6.), (secondary, 66., 90.)] {
        let button = button.finish().unwrap();
        art.fill(
            &button,
            gradient((edge, 25.), (x, 50.), &[0x5c6675, 0x3a4351, 0x252c39]),
        );
        art.stroke(&button, 1.35, solid(0x11161e));
    }
    let well = rounded(38.5, 12., 21., 38., 10.5);
    art.fill(&well, solid(0x090d13));
    art.stroke(&well, 1.5, solid(0x515c6b));
    let wheel = rounded(41., 15., 16., 31., 8.);
    art.fill(
        &wheel,
        gradient(
            (41., 17.),
            (57., 17.),
            &[left, mix(left, 0xffffff, 30), left],
        ),
    );
    art.fill(
        &rounded(44.5, 16.5, 9., 28., 4.5),
        gradient((45., 17.), (45., 44.), &[0x202636, 0x526074, 0x171d24]),
    );
    if detailed {
        for j in 0..7 {
            art.fill(
                &rounded(45., 20. + j as f32 * 3.4, 8., 1.4, 0.65),
                solid(0x12161f),
            );
        }
        // Two tactile thumb switches sit above the waist.
        for j in 0..2 {
            let switch = rounded(8., 42. + j as f32 * 12., 5., 10., 2.);
            art.fill(&switch, solid(0x545e6d));
            art.stroke(&switch, 1.2, solid(0x0a0e14));
        }
    }
    art.fill(&rounded(45., 52., 9., 15., 4.), solid(0x0b0f16));
    art.fill(&rounded(46., 53., 7., 11., 3.), solid(0x38414f));
    art.fill(&rounded(47., 56., 5., 2., 1.), solid(logo));

    if art.pad > 0 {
        art.disc(
            52.,
            100.,
            27.,
            radial(52., 100., 27., &[(logo, 97), (logo, 38), (logo, 0)]),
        );
        art.disc(
            49.,
            30.,
            18.,
            radial(49., 30., 18., &[(left, 60), (left, 20), (left, 0)]),
        );
    }
    // A cut lightning monogram, readable even in the miniature preview.
    let mut mark = PathBuilder::new();
    mark.move_to(38., 110.);
    mark.line_to(44., 90.);
    mark.line_to(50., 90.);
    mark.line_to(57., 101.);
    mark.line_to(61., 90.);
    mark.line_to(67., 90.);
    mark.line_to(60., 111.);
    mark.line_to(55., 111.);
    mark.line_to(48., 99.);
    mark.line_to(44., 110.);
    mark.close();
    let mark = mark.finish().unwrap();
    art.fill(
        &mark,
        gradient(
            (43., 90.),
            (60., 110.),
            &[mix(logo, 0xffffff, 33), logo, logo],
        ),
    );
}
