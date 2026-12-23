use super::*;
#[cfg(not(nexus_slint))]
use windows_sys::Win32::UI::Controls::Dialogs::*;
#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub w: i32,
    pub h: i32,
}
impl Layout {
    pub fn panel(self) -> i32 {
        self.w - 280
    }
    pub fn width(self) -> i32 {
        self.panel() - 242
    }
    pub fn cols(self) -> i32 {
        self.width() / 190
    }
    pub fn pitch(self) -> i32 {
        self.width() / self.cols()
    }
    pub fn board(self) -> i32 {
        self.width().min(1000)
    }
    pub fn board_x(self) -> i32 {
        212 + (self.width() - self.board()) / 2
    }
    pub fn bar(self) -> i32 {
        88 + self.board() * 280 / 866
    }
    pub fn grid(self) -> i32 {
        self.bar() + 72
    }
    pub fn count(self) -> usize {
        (self.cols() * ((self.h - 98 - self.grid()) / 46).max(1)) as usize
    }
    pub fn empty_hint_y(self) -> i32 {
        self.grid() + 8
    }
    pub(super) fn field_nav(self) -> i32 {
        self.h - 100
    }
    pub fn fields(self) -> usize {
        ((self.field_nav() - 212) / 58).max(1) as usize
    }
    pub fn card(self, x: i32, y: i32) -> Option<(usize, bool)> {
        let (dx, dy) = (x - 212, y - self.grid());
        let pitch = self.pitch();
        if dx < 0 || dy < 0 || dx >= pitch * self.cols() || dx % pitch >= pitch - 7 || dy % 46 >= 42
        {
            return None;
        }
        let idx = (dy / 46 * self.cols() + dx / pitch) as usize;
        (idx < self.count()).then_some((idx, dx % pitch >= pitch - 33 && dy % 46 < 25))
    }
}
#[cfg(any(not(nexus_slint), test))]
pub(super) fn viewport(w: i32, h: i32) -> (i32, i32, i32, i32) {
    let width = w.min(h * W / H).max(1);
    let height = h.min(w * H / W).max(1);
    if w >= W && h >= H {
        (0, 0, w, h)
    } else {
        ((w - width) / 2, (h - height) / 2, width, height)
    }
}
fn prop(f: &Value, k: &str) -> f64 {
    f[k].as_str()
        .and_then(|v| v.parse().ok())
        .unwrap_or(if k == "max" {
            if kind(f) == "hue" {
                360.
            } else {
                100.
            }
        } else {
            0.
        })
}
pub(super) fn kind(f: &Value) -> String {
    f["type"].as_str().unwrap_or("").to_ascii_lowercase()
}
pub(super) fn current<'a>(p: &'a Profile, f: &'a Value) -> &'a Value {
    p.params[&p.script]
        .get(f["property"].as_str().unwrap_or(""))
        .unwrap_or(&f["initial"])
}
fn slider(f: &Value, x: i32) -> Value {
    let (a, b) = (prop(f, "min"), prop(f, "max"));
    let step = prop(f, "step");
    let step = if step > 0. { step } else { 1. };
    let v = a + ((b - a) * x.clamp(0, 230) as f64 / 230. / step).round() * step;
    json!(v.min(b).max(a))
}
impl App {
    pub(super) fn sync_fields(&mut self) {
        let script = {
            let s = self.shared.lock().unwrap();
            if s.p.mode != 2 {
                return;
            }
            s.p.script.clone()
        };
        if self.schema == script {
            return;
        }
        self.fields.clear();
        self.field_page = 0;
        if let Ok(html) = store::load(&script) {
            self.fields = native::metadata(&html, &Value::Null).0;
        }
        self.schema = script;
    }
    pub(super) unsafe fn draw_fields(&self, c: &Canvas, p: &Profile) {
        let x = self.layout.panel() + 1;
        let per = self.layout.fields();
        if self.schema != p.script || self.fields.is_empty() {
            c.label(
                x,
                215,
                244,
                15,
                DIM,
                if self.schema != p.script {
                    "…"
                } else {
                    "Sans paramètres"
                },
            );
            return;
        }
        for (j, f) in self
            .fields
            .iter()
            .skip(per * self.field_page)
            .take(per)
            .enumerate()
        {
            let y = 212 + j as i32 * 58;
            let v = current(p, f);
            c.rect(x, y, 245, 52, 8, PANEL);
            let name = f["label"].as_str().or(f["property"].as_str()).unwrap_or("");
            c.text(
                x + 7,
                y + 3,
                if v.is_number() { 171 } else { 231 },
                21,
                14,
                WHITE,
                name,
                false,
            );
            let mut label = match v {
                Value::Bool(b) => {
                    if *b {
                        "● ON".into()
                    } else {
                        "○ OFF".into()
                    }
                }
                Value::Number(n) => format!("{}", n.as_f64().unwrap_or_default()),
                _ => format!("{}  ▾", v.as_str().unwrap_or("")),
            };
            if let Some((key, buf)) = &self.editing_field {
                if f["property"] == *key {
                    label = format!("{buf}│ ↵");
                }
            }
            if kind(f) == "sensor" {
                label = v.as_str().unwrap_or("—").into();
            }
            if let Some(n) = v.as_f64() {
                let a = prop(f, "min");
                let b = prop(f, "max");
                let w = ((n - a) / (b - a) * 230.).clamp(0., 230.) as i32;
                c.rect(x + 7, y + 35, 230, 4, 3, 0x354151);
                c.rect(x + 7, y + 35, w, 4, 3, MINT);
                c.rect(x + 7 + w.clamp(0, 224), y + 32, 6, 10, 4, WHITE);
                c.rect(x + 183, y + 6, 59, 15, 4, PANEL);
                c.text(x + 183, y + 6, 59, 15, 12, MINT, &label, true);
            } else {
                if kind(f) == "color" {
                    if let Ok(col) = u32::from_str_radix(
                        label
                            .trim_start_matches('#')
                            .split_whitespace()
                            .next()
                            .unwrap_or(""),
                        16,
                    ) {
                        c.rect(x + 203, y + 29, 32, 14, 5, col);
                    }
                }
                c.text(x + 7, y + 27, 227, 19, 14, MINT, &label, false);
            }
        }
        let pages = self.fields.len().div_ceil(per);
        if pages > 1 {
            let y = self.layout.field_nav();
            c.button(x, y, 38, "‹", false);
            c.text(
                x + 38,
                y,
                169,
                36,
                14,
                DIM,
                &format!("{} / {}", self.field_page + 1, pages),
                true,
            );
            c.button(x + 207, y, 38, "›", false);
        }
    }
    #[cfg(not(nexus_slint))]
    pub(super) unsafe fn field_click(&mut self, h: HWND, x: i32, y: i32) -> bool {
        let p = self.shared.lock().unwrap().p.clone();
        if p.mode != 2 {
            return false;
        }
        if self.schema != p.script || self.fields.is_empty() {
            return true;
        }
        let per = self.layout.fields();
        let pages = self.fields.len().div_ceil(per);
        let dx = x - self.layout.panel() - 1;
        if !(0..245).contains(&dx) {
            return true;
        }
        let nav = self.layout.field_nav();
        if pages > 1 && (nav..nav + 36).contains(&y) {
            if dx >= 207 {
                self.field_page = (self.field_page + 1) % pages
            } else if dx < 38 {
                self.field_page = (self.field_page + pages - 1) % pages
            }
            return true;
        }
        let row = (y - 212) / 58;
        if y < 212 || row >= per as i32 || (y - 212) % 58 >= 52 {
            return true;
        }
        let idx = self.field_page * per + row as usize;
        let Some(f) = self.fields.get(idx).cloned() else {
            return true;
        };
        let val = current(&p, &f);
        let key = f["property"].as_str().unwrap_or("");
        let v = match kind(&f).as_str() {
            "textfield" | "text" => {
                self.editing_field = Some((key.into(), val.as_str().unwrap_or("").into()));
                return true;
            }
            "boolean" => json!(val != true),
            "number" | "hue" => {
                self.drag = 10 + idx as i32;
                return false;
            }
            "color" => {
                let mut colors = COLORS.map(rgb);
                let mut cc: CHOOSECOLORW = zeroed();
                cc.lStructSize = size_of::<CHOOSECOLORW>() as u32;
                cc.hwndOwner = h;
                cc.lpCustColors = colors.as_mut_ptr();
                cc.Flags = CC_RGBINIT | CC_FULLOPEN;
                cc.rgbResult = rgb(u32::from_str_radix(
                    val.as_str().unwrap_or("").trim_start_matches('#'),
                    16,
                )
                .unwrap_or_default());
                if ChooseColorW(&mut cc) == 0 {
                    return true;
                }
                json!(format!("#{:06x}", rgb(cc.rgbResult)))
            }
            "list" | "combobox" => {
                let options: Vec<_> = f["values"]
                    .as_str()
                    .unwrap_or("")
                    .split(',')
                    .map(str::trim)
                    .collect();
                let menu = CreatePopupMenu();
                for (i, o) in options.iter().enumerate() {
                    AppendMenuW(
                        menu,
                        MF_STRING | if val == *o { MF_CHECKED } else { 0 },
                        i + 1,
                        wide(o).as_ptr(),
                    );
                }
                let mut pt = zeroed();
                GetCursorPos(&mut pt);
                let n = TrackPopupMenu(menu, TPM_RETURNCMD, pt.x, pt.y, 0, h, null());
                DestroyMenu(menu);
                if n <= 0 {
                    return true;
                }
                json!(options[n as usize - 1])
            }
            _ => return true,
        };
        self.shared.lock().unwrap().p.params[&p.script][key] = v;
        true
    }
    pub(super) fn adjust_field(&self, p: &mut Profile, x: i32) {
        let idx = (self.drag - 10) as usize;
        if let Some(f) = self.fields.get(idx) {
            if p.script == self.schema {
                p.params[&p.script][f["property"].as_str().unwrap()] =
                    slider(f, x - self.layout.panel() - 8);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid() {
        for l in [Layout { w: 1100, h: 720 }, Layout { w: 1920, h: 1009 }] {
            for i in 0..l.count() as i32 {
                let x = 212 + i % l.cols() * l.pitch();
                let y = l.grid() + i / l.cols() * 46;
                assert_eq!(l.card(x + 10, y + 10), Some((i as usize, false)));
                assert_eq!(l.card(x + l.pitch() - 20, y + 8), Some((i as usize, true)));
                assert!(y + 42 <= l.h - 98);
            }
            assert!(l.count() >= 18);
            assert!(l.fields() >= 7);
            assert_eq!(viewport(l.w, l.h), (0, 0, l.w, l.h));
        }
    }
    #[test]
    fn lighting_clearance() {
        for w in [1100, 1366, 1920, 2560, 3840] {
            for h in 720..=2160 {
                let l = Layout { w, h };
                assert!(l.empty_hint_y() >= l.bar() + 70);
                assert!(l.empty_hint_y() + 32 <= h - 94);
                let last_bottom = 212 + (l.fields() as i32 - 1) * 58 + 52;
                assert!(last_bottom + 6 <= l.field_nav());
                assert!(l.field_nav() + 36 <= h - 58);
            }
        }
    }
    #[test]
    fn limits() {
        let f = json!({"type":"number","min":"-5","max":"5","step":"0.5"});
        assert_eq!(slider(&f, 115), json!(0.0));
        assert_eq!(slider(&f, 350), json!(5.0));
    }
}
