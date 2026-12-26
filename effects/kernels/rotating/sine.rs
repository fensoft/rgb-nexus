#[derive(Default)]
struct Kernel {
    phase: f64,
    bg_hue: f64,
    wave_hue: f64,
    first: bool,
    bg: [f64; 3],
    wave: [f64; 3],
}
impl Kernel {
    fn step(&mut self, c: &mut Canvas, h: &Host) {
        const FADE: [f64; 10] = [0.025, 0.033, 0.05, 0.075, 0.1, 0.2, 0.3, 0.4, 0.5, 1.];
        let [hue, s, l] = self.bg;
        c.alpha = FADE[(h.num("fadeRate") as usize).clamp(1, 10) - 1];
        c.fill_rect(0., 0., 320., 200., &hsl(hue + self.bg_hue, s, l));
        c.alpha = 1.;
        let rainbow = h.flag("rainbow");
        let segment = 50. - h.num("rainbowGranularity") + 1.;
        let amplitude = h.num("amplitude");
        let period = 100. - h.num("frequency") + 1.;
        c.width = h.num("waveThickness");
        c.begin();
        for x in 0..320 {
            let x = f64::from(x);
            let y = amplitude * ((x + self.phase) / period).sin() + 100.;
            c.line_to(x, y);
            if rainbow && x % segment == 0. {
                c.stroke(&hsl((x - segment) / 320. * 360. + self.wave_hue, 100., 50.));
                c.begin();
                c.line_to(x, y);
            }
        }
        let [hue, s, l] = if rainbow {
            [(320. - 320. % segment) / 320. * 360., 100., 50.]
        } else {
            self.wave
        };
        c.stroke(&hsl(hue + self.wave_hue, s, l));
        let direction = if h.flag("reverse") { -1. } else { 1. };
        self.phase += direction * (h.num("speed") / 10.) % 320.;
        self.bg_hue = (self.bg_hue + h.num("colorCycleSpeedBackground") / 20.) % 360.;
        self.wave_hue = (self.wave_hue + h.num("colorCycleSpeedWave") / 20.) % 360.;
    }
}
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.bg = channels(h.text("backgroundColor"));
        self.wave = channels(h.text("waveColor"));
        self.first = true;
        let [hue, s, l] = self.bg;
        c.fill_rect(0., 0., 320., 200., &hsl(hue, s, l));
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        // The script schedules onEngineReady as a RAF callback, and the host
        // also calls it on load. The two RAF chains continue independently.
        if self.first {
            self.first = false;
            let [hue, s, l] = self.bg;
            c.fill_rect(0., 0., 320., 200., &hsl(hue, s, l));
        } else {
            self.step(c, h);
        }
        self.step(c, h);
    }
}
