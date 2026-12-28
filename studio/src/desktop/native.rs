mod autonomy;
pub(super) use autonomy::{check as admission, classify, Category, Trigger};
#[cfg(test)]
pub(super) fn autonomy(html: &str) -> Result<(), &'static str> {
    admission(html).map(|_| ())
}
use super::*;
use regex::Regex;
use rquickjs::{CatchResultExt, Context, Function, Runtime};
use sha2::{Digest, Sha256};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::LazyLock,
};
static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<(meta|canvas)\b([^>]*)>").unwrap());
static ATTR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)([\w-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#).unwrap()
});
static SCRIPT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<script\b[^>]*>(.*?)</script\s*>").unwrap());
#[cfg(test)]
thread_local! {
    static EVAL_CALLS: Cell<usize> = const { Cell::new(0) };
}
pub fn metadata(html: &str, values: &Value) -> (Vec<Value>, Value, Vec<Value>) {
    let mut fields = Vec::new();
    let mut props = json!({});
    let mut canvases = vec![];
    for tag in TAG.captures_iter(html) {
        let mut f = json!({});
        for a in ATTR.captures_iter(&tag[2]) {
            let value = (2..5).find_map(|i| a.get(i)).unwrap().as_str();
            f[a[1].to_lowercase()] = json!(value.replace("&amp;", "&").replace("&quot;", "\""));
        }
        if tag[1].eq_ignore_ascii_case("canvas") {
            canvases.push(json!({"id":f["id"]}));
            continue;
        }
        let Some(key) = f["property"].as_str().map(str::to_owned) else {
            continue;
        };
        if matches!(key.as_str(), "__proto__" | "constructor" | "prototype") {
            continue;
        }
        let d = f["default"].as_str().unwrap_or("");
        let initial = match f["type"]
            .as_str()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str()
        {
            "boolean" => json!(d == "1" || d.eq_ignore_ascii_case("true")),
            "hue" | "number" => json!(d.parse::<f64>().unwrap_or_default()),
            "combobox" | "list" => {
                let entries = f["values"].as_str().unwrap_or("").split(',').map(str::trim);
                json!(if entries.clone().any(|e| e == d) {
                    d
                } else {
                    entries.take(1).next().unwrap_or("")
                })
            }
            _ => json!(d),
        };
        props[&key] = values.get(&key).unwrap_or(&initial).clone();
        f["initial"] = initial;
        fields.push(f);
    }
    (fields, props, canvases)
}
pub struct Renderer {
    ctx: Context,
    _rt: Runtime,
    deadline: Rc<Cell<Instant>>,
    surface: canvas::Surface,
    dense_points: Option<RefCell<models::Points>>,
    raster_sites: Option<canvas::RasterSites>,
    pub audio: Rc<Cell<bool>>,
}
impl Renderer {
    fn eval(&self, src: &str) -> Result<(), String> {
        #[cfg(test)]
        EVAL_CALLS.with(|calls| calls.set(calls.get() + 1));
        self.ctx.with(|ctx| {
            let mut options = rquickjs::context::EvalOptions::default();
            options.strict = false;
            let result = ctx
                .eval_with_options::<(), _>(src, options)
                .catch(&ctx)
                .map_err(|e| e.to_string());
            result?;
            while Instant::now() < self.deadline.get() && ctx.execute_pending_job() {}
            Ok(())
        })
    }
    pub fn load(html: &str, values: &Value) -> Result<Self, String> {
        Self::load_at(html, values, None)
    }
    pub fn load_at(
        html: &str,
        values: &Value,
        initial: Option<&models::Points>,
    ) -> Result<Self, String> {
        // This exact effect redraws an opaque background each frame and never
        // reads or copies the canvas. Other scripts retain the full framebuffer.
        let sparse = format!("{:x}", Sha256::digest(html.as_bytes()))
            == "479d49c19163bbc8d9b379c301551544b3c5802c67a69fdef44e6bafa16a97d3";
        Self::load_at_with_culling(html, values, initial, sparse)
    }
    fn load_at_with_culling(
        html: &str,
        values: &Value,
        initial: Option<&models::Points>,
        sparse: bool,
    ) -> Result<Self, String> {
        Self::create(html, values, initial, sparse, None, || false)
    }

    pub(super) fn simulated(
        html: &str,
        values: &Value,
        initial: Option<&models::Points>,
        epoch_ms: u64,
        cancelled: impl Fn() -> bool + 'static,
    ) -> Result<Self, String> {
        Self::create(html, values, initial, false, Some(epoch_ms), cancelled)
    }

    fn create(
        html: &str,
        values: &Value,
        initial: Option<&models::Points>,
        sparse: bool,
        epoch_ms: Option<u64>,
        cancelled: impl Fn() -> bool + 'static,
    ) -> Result<Self, String> {
        let rt = Runtime::new().map_err(|e| e.to_string())?;
        rt.set_memory_limit(48 * 1024 * 1024);
        rt.set_max_stack_size(512 * 1024);
        let deadline = Rc::new(Cell::new(Instant::now() + Duration::from_millis(650)));
        let guard = deadline.clone();
        rt.set_interrupt_handler(Some(Box::new(move || {
            cancelled() || Instant::now() > guard.get()
        })));
        let ctx = Context::full(&rt).map_err(|e| e.to_string())?;
        let surface = canvas::surface();
        let raster_sites = sparse.then(|| Rc::new(RefCell::new(None)));
        ctx.with(|c| canvas::bind(&c, &surface, raster_sites.clone()))
            .map_err(|e| e.to_string())?;
        let (fields, props, canvases) = metadata(html, values);
        // Aliases and computed names reach the same getter. Comments and
        // dormant branches must not open the system audio device.
        let audio = Rc::new(Cell::new(false));
        let signal = audio.clone();
        ctx.with(|c| {
            c.globals().set(
                "__audioRead",
                rquickjs::function::Func::from(move || signal.set(true)),
            )
        })
        .map_err(|e| e.to_string())?;
        let mut r = Self {
            ctx,
            _rt: rt,
            deadline,
            surface,
            dense_points: None,
            raster_sites,
            audio,
        };
        r.eval(&format!(
            "globalThis.__canvases={};globalThis.__fields={};",
            json!(canvases),
            json!(fields)
        ))?;
        r.eval(include_str!("../../runtime/canvas.js"))?;
        // Install before any user code, including top-level start = Date.now().
        // Only autonomous simulations get this clock; calendars stay live.
        if let Some(epoch) = epoch_ms {
            r.eval(&format!(
                "Date.now = ((now) => () => {epoch} + Math.floor(now()))(performance.now);"
            ))?;
        }
        if html.contains("perlinNoise3d") {
            r.eval(include_str!("../../runtime/noise.js"))?
        }
        let init = format!("Object.assign(globalThis,{},{{rgbPower:100}});", props);
        r.eval(&init)?;
        for cap in SCRIPT.captures_iter(html) {
            let mut code = cap[1].to_owned();
            // Only specialize dense pixel kernels. Leave event and particle loops intact.
            if code.contains("putImageData")
                || code.contains("fillRect(x, y, 1, 1)")
                || code.contains("const totalPixels = width * height;")
            {
                static X: LazyLock<Regex> = LazyLock::new(|| {
                    Regex::new(r"for\s*\(\s*(let|var)\s+x\s*=\s*0\s*;\s*x\s*<\s*(canvasWidth|W|320|width)\s*;\s*x\+\+\s*\)").unwrap()
                });
                static Y: LazyLock<Regex> = LazyLock::new(|| {
                    Regex::new(r"for\s*\(\s*(let|var)\s+y\s*=\s*0\s*;\s*y\s*<\s*(canvasHeight|H|200|height)\s*;\s*y\+\+\s*\)").unwrap()
                });
                static I: LazyLock<Regex> = LazyLock::new(|| {
                    Regex::new(r"for\s*\(\s*(let|var)\s+i\s*=\s*0\s*;\s*i\s*<\s*(?:canvasWidth\s*\*\s*canvasHeight|totalPixels)\s*;\s*i\+\+\s*\)").unwrap()
                });
                let grid = X.is_match(&code) && Y.is_match(&code);
                if (grid || I.is_match(&code)) && r.dense_points.is_none() {
                    r.dense_points = Some(RefCell::new(Vec::new()));
                    if let Some(points) = initial {
                        r.set_sites(points)?;
                    } else {
                        r.set_sites(&models::centers(&layout(), &Profile::default()))?;
                    }
                }
                if grid {
                    code = X.replace_all(&code, "for ($1 x of __xs)").into_owned();
                    code = Y.replace_all(&code, "for ($1 y of __ys)").into_owned();
                    static ROW: LazyLock<Regex> = LazyLock::new(|| {
                        Regex::new(
                            r"(for \((?:let|var) y of __ys\)\s*\{?\s*for \((?:let|var) x of )__xs",
                        )
                        .unwrap()
                    });
                    static COL: LazyLock<Regex> = LazyLock::new(|| {
                        Regex::new(
                            r"(for \((?:let|var) x of __xs\)\s*\{?\s*for \((?:let|var) y of )__ys",
                        )
                        .unwrap()
                    });
                    code = ROW.replace_all(&code, "${1}__rows[y]").into_owned();
                    code = COL.replace_all(&code, "${1}__cols[x]").into_owned();
                }
                code = I.replace_all(&code, "for ($1 i of __indices)").into_owned();
            }
            r.eval(&code)?
        }
        r.eval(&init)?;
        r.eval("__ready()")?;
        Ok(r)
    }
    pub fn dense(&self) -> bool {
        self.dense_points.is_some()
    }
    /// A one-shot pixel script cannot paint new sites by resampling the
    /// previous bitmap. Don't restart a live animation or a mere reorder.
    pub fn needs_reload(&self, points: &models::Points) -> bool {
        let Some(old) = &self.dense_points else {
            return false;
        };
        if !self.needs_sites(points) {
            return false;
        }
        self.deadline
            .set(Instant::now() + Duration::from_millis(360));
        if !self
            .ctx
            .with(|ctx| ctx.eval::<bool, _>("__idle()").unwrap_or(false))
        {
            return false;
        }
        let mut painted = vec![false; 320 * 200];
        for &[x, y] in old.borrow().iter() {
            painted[y as usize * 320 + x as usize] = true;
        }
        points
            .iter()
            .any(|&[x, y]| !painted[y as usize * 320 + x as usize])
    }
    pub fn needs_sites(&self, points: &models::Points) -> bool {
        self.dense_points
            .as_ref()
            .is_some_and(|old| *old.borrow() != *points)
            || self
                .raster_sites
                .as_ref()
                .is_some_and(|old| old.borrow().as_ref() != Some(points))
    }
    fn set_sites(&self, points: &models::Points) -> Result<(), String> {
        let Some(old) = &self.dense_points else {
            return Ok(());
        };
        if self.needs_sites(points) {
            // Membership, not the number of devices, bounds the JS work to
            // at most 320×200 pixels. Preserve raster order for both axes.
            let mut used = vec![false; 320 * 200];
            for &[x, y] in points {
                used[320 * y as usize + x as usize] = true;
            }
            let indices: Vec<_> = used
                .iter()
                .enumerate()
                .filter_map(|(i, &v)| v.then_some(i))
                .collect();
            self.eval(&format!("__sites({})", json!(indices)))?;
            old.borrow_mut().clone_from(points);
        }
        Ok(())
    }
    pub fn tick(&self, t: f64, audio: &Value, tap: Option<[u16; 2]>) -> Result<Frame, String> {
        let points = models::centers(&layout(), &Profile::default());
        Ok(self.tick_at(t, audio, tap, &points)?[..87]
            .try_into()
            .unwrap())
    }
    pub fn resample(&self, points: &models::Points) -> models::Preview {
        canvas::sample(&self.surface, points)
    }
    pub fn tick_at(
        &self,
        t: f64,
        audio: &Value,
        tap: Option<[u16; 2]>,
        points: &models::Points,
    ) -> Result<models::Preview, String> {
        self.deadline
            .set(Instant::now() + Duration::from_millis(360));
        self.set_sites(points)?;
        if let Some(sites) = &self.raster_sites {
            let mut last = sites.borrow_mut();
            if last.as_ref() != Some(points) {
                *last = Some(points.clone());
            }
        }
        self.ctx.with(|ctx| {
            let result = (|| {
                let tick: Function = ctx.globals().get("__tick")?;
                let audio = ctx.json_parse(audio.to_string())?;
                tick.call::<_, ()>((t, audio, tap.map(|p| p.to_vec())))
            })()
            .catch(&ctx)
            .map_err(|e| e.to_string());
            result?;
            while Instant::now() < self.deadline.get() && ctx.execute_pending_job() {}
            Ok::<_, String>(())
        })?;
        Ok(canvas::sample(&self.surface, points))
    }
}
pub fn has_script(src: &str) -> bool {
    SCRIPT
        .captures_iter(src)
        .any(|cap| !cap[1].trim().is_empty())
}
pub(super) fn pack_fields(info: &compiled::EffectInfo) -> Vec<Value> {
    info.parameters.iter().map(|p|{
        let mut field=json!({"property":p.key,"type":p.kind,"label":p.label,"default":p.default.to_string()});
        if p.kind=="text"{ field["initial"]=json!("");field["default"]=json!(""); }else if p.kind=="boolean"{
            field["default"]=json!((p.default!=0).to_string());
            field["initial"]=json!(p.default!=0);
        }else{
            field["initial"]=json!(f64::from(p.default));
            field["min"]=json!(p.min.to_string());
            field["max"]=json!(p.max.to_string());
        }
        field
    }).collect()
}
pub(super) fn pack_clock(info: &compiled::EffectInfo) -> [u8; 2] {
    if !info.clock {
        return [0, 0];
    }
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    [
        (seconds % 60) as u8,
        (crate::platform::local_minute() % 60) as u8,
    ]
}

pub fn probe(src: &str) -> Result<Frame, String> {
    // Previews during installation use exactly the same backend as playback.
    let mut effect =
        compiled::for_source(src).and_then(|info| compiled::Instance::new(info, &Value::Null));
    let mut light = lights::Instance::new(src, &Value::Null);
    let js = if effect.is_none() && light.is_none() {
        Some(Renderer::load(src, &Value::Null)?)
    } else {
        None
    };
    let points = models::centers(&layout(), &Profile::default());
    let signal =
        json!({"freq":(0..200).map(|i|50+i%170).collect::<Vec<_>>(),"level":-12,"density":0.55});
    let mut best = [[0; 3]; 87];
    let mut score = 0;
    for i in 0..12 {
        let time = 16. + i as f64 * 50.;
        let f: Frame = if let Some(native) = &mut effect {
            native
                .frame(time, &signal, pack_clock(native.info), &points[..87])
                .try_into()
                .unwrap()
        } else if let Some(light) = &mut light {
            light.frame(
                time,
                &signal,
                (i == 1).then_some([160, 100]),
                &points,
                false,
            )[..87]
                .try_into()
                .unwrap()
        } else {
            js.as_ref()
                .unwrap()
                .tick(time, &signal, (i == 1).then_some([160, 100]))?
        };
        let n = f.iter().flatten().map(|&x| x as usize).sum::<usize>();
        if n > score {
            score = n;
            best = f
        }
    }
    Ok(best)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unverified_scripts_keep_the_full_framebuffer() {
        let render = Renderer::load("<canvas></canvas><script></script>", &Value::Null).unwrap();
        assert!(render.raster_sites.is_none());
    }
    #[test]
    fn sparse_raster_detects_changed_sites_for_paused_remaps() {
        let render = Renderer::load_at_with_culling(
            "<canvas></canvas><script></script>",
            &Value::Null,
            None,
            true,
        )
        .unwrap();
        let first = vec![[10, 10]];
        render.tick_at(0., &Value::Null, None, &first).unwrap();
        assert!(!render.needs_sites(&first));
        assert!(render.needs_sites(&vec![[100, 100]]));
    }
    #[test]
    fn clipped_raster_matches_full_frames_when_output_sites_change() {
        let html = r#"<canvas></canvas><script>
            const c = document.querySelector('canvas').getContext('2d');
            function draw(t) {
                c.globalCompositeOperation = 'source-over';
                c.fillStyle = '#102040'; c.fillRect(0, 0, 320, 200);
                c.strokeStyle = '#ff00ff'; c.lineWidth = 2;
                c.beginPath(); c.moveTo(0, 0); c.lineTo(20, 0); c.stroke();
                c.save(); c.translate(160, 100); c.rotate(t / 1000);
                c.globalCompositeOperation = 'lighter'; c.strokeStyle = '#ea6020';
                c.lineWidth = 3; c.beginPath(); c.moveTo(-110, -35); c.lineTo(115, 25); c.stroke();
                c.restore();
                const g = c.createRadialGradient(160, 100, 0, 160, 100, 72);
                g.addColorStop(0, 'rgba(0,200,255,0.8)'); g.addColorStop(1, 'rgba(0,0,20,0)');
                c.fillStyle = g; c.beginPath(); c.arc(160, 100, 72, 0, Math.PI * 2); c.fill();
                requestAnimationFrame(draw);
            }
            requestAnimationFrame(draw);
        </script>"#;
        let full = Renderer::load_at_with_culling(html, &Value::Null, None, false).unwrap();
        let clipped = Renderer::load_at_with_culling(html, &Value::Null, None, true).unwrap();
        let first = vec![[0, 0], [100, 80], [160, 100], [200, 120], [319, 199]];
        let second = vec![[50, 40], [160, 100], [220, 100], [0, 199], [319, 0]];
        for (time, points) in [(0., &first), (33., &first), (66., &second), (99., &second)] {
            assert_eq!(
                clipped.tick_at(time, &Value::Null, None, points).unwrap(),
                full.tick_at(time, &Value::Null, None, points).unwrap()
            );
        }
    }
    #[test]
    #[ignore = "requires the locally installed Audio Cercle effect"]
    fn local_audio_cercle_matches_full_raster() {
        canvas::SPARSE_FILL_CALLS.with(|calls| calls.set(0));
        let html =
            store::load("market:479d49c19163bbc8d9b379c301551544b3c5802c67a69fdef44e6bafa16a97d3")
                .unwrap();
        let full = Renderer::load_at_with_culling(&html, &Value::Null, None, false).unwrap();
        let clipped = Renderer::load_at(&html, &Value::Null, None).unwrap();
        assert!(clipped.raster_sites.is_some());
        let mut points: models::Points = (0..100)
            .map(|i| [((i * 97) % 320) as u16, ((i * 43) % 200) as u16])
            .collect();
        for frame in 0..60 {
            if frame == 30 {
                points.reverse();
                points[0] = [159, 99];
            }
            let audio = json!({"freq": (0..200).map(|i| (i * 3 + frame * 7) % 256).collect::<Vec<_>>(), "level": -12, "density": 0.4});
            assert_eq!(
                clipped
                    .tick_at(frame as f64 * 33.3, &audio, None, &points)
                    .unwrap(),
                full.tick_at(frame as f64 * 33.3, &audio, None, &points)
                    .unwrap(),
                "frame {frame}"
            );
        }
        assert!(canvas::SPARSE_FILL_CALLS.with(|calls| calls.get()) > 0);
    }
    #[test]
    fn animation_tick_passes_audio_and_taps_without_evaluating_new_code() {
        let render = Renderer::load(
            r#"<canvas></canvas><script>
                const c = document.querySelector('canvas').getContext('2d');
                let tapped = 0;
                globalThis.onCanvasTapped = x => tapped = x;
                requestAnimationFrame(t => {
                    c.fillStyle = `rgb(${engine.audio.freq[0]},${tapped},${t})`;
                    c.fillRect(0, 0, 320, 200);
                });
            </script>"#,
            &Value::Null,
        )
        .unwrap();
        let before = EVAL_CALLS.with(|calls| calls.get());
        let pixels = render
            .tick_at(44., &json!({"freq": [17]}), Some([22, 0]), &vec![[1, 1]])
            .unwrap();
        assert_eq!(pixels[0], [17, 22, 44]);
        assert_eq!(EVAL_CALLS.with(|calls| calls.get()), before);
    }
    #[test]
    fn performance_clock_uses_the_layer_time_not_wall_time() {
        let renderer = Renderer::load(
            r#"<canvas></canvas><script>
        const c = document.querySelector("canvas").getContext("2d");
        function paint(t) {
            c.fillStyle='rgb('+Math.round(performance.now())+',0,0)';
            c.fillRect(0,0,320,200);
            requestAnimationFrame(paint);
        }
        requestAnimationFrame(paint);
        </script>"#,
            &Value::Null,
        )
        .unwrap();
        for t in [50, 180, 180] {
            assert_eq!(
                renderer.tick(t as f64, &Value::Null, None).unwrap()[0],
                [t, 0, 0]
            );
        }
    }
    #[test]
    fn finished_dense_script_repaints_new_output_sites_but_not_reorders() {
        let src = r#"<canvas></canvas><script>
            const ctx = document.querySelector("canvas").getContext("2d");
            requestAnimationFrame(() => {
                for (let y=0;y<200;y++) for (let x=0;x<320;x++) {
                    ctx.fillStyle = '#00ff88';
                    ctx.fillRect(x, y, 1, 1);
                }
            });
        </script>"#;
        let initial = vec![[20, 50], [30, 60]];
        let moved = vec![[70, 10], [30, 60]];
        let render = Renderer::load_at(src, &Value::Null, Some(&initial)).unwrap();
        assert!(!render.needs_reload(&moved));
        render.tick_at(1., &Value::Null, None, &initial).unwrap();
        assert!(!render.needs_reload(&vec![[30, 60], [20, 50]]));
        assert!(render.needs_reload(&moved));
        let render = Renderer::load_at(src, &Value::Null, Some(&moved)).unwrap();
        assert_eq!(
            render.tick_at(2., &Value::Null, None, &moved).unwrap()[0],
            [0, 255, 136]
        );
    }

    #[test]
    fn dense_script_tracks_moved_pixels_and_samples_duplicates_once() {
        let src = r#"<canvas></canvas><script>
            const ctx = document.querySelector("canvas").getContext("2d");
            function draw() {
                let count = 0;
                for (let y=0;y<200;y++) {
                    for (let x=0;x<320;x++) {
                        ctx.fillStyle = 'rgb(' + x + ',' + y + ',' + (++count) + ')';
                        ctx.fillRect(x, y, 1, 1);
                    }
                }
                requestAnimationFrame(draw);
            }
            requestAnimationFrame(draw);
        </script>"#;
        let render = Renderer::load(src, &Value::Null).unwrap();
        let mut points = vec![[5, 6], [7, 8], [5, 6]];
        let colors = render.tick_at(1., &Value::Null, None, &points).unwrap();
        assert_eq!(colors, [[5, 6, 1], [7, 8, 2], [5, 6, 1]]);
        points[1] = [25, 30];
        let colors = render.tick_at(2., &Value::Null, None, &points).unwrap();
        assert_eq!(colors[1], [25, 30, 2]);
    }

    #[test]
    fn linear_pixel_script_includes_backdrop_sites() {
        let src = r#"<canvas></canvas><script>
            const ctx = document.querySelector("canvas").getContext("2d");
            const width = 320, height = 200;
            const totalPixels = width * height;
            requestAnimationFrame(() => {
                const image = ctx.createImageData(width, height);
                for (let i=0;i<totalPixels;i++) {
                    image.data[i*4] = i % width;
                    image.data[i*4+1] = Math.floor(i / width);
                    image.data[i*4+3] = 255;
                }
                ctx.putImageData(image, 0, 0);
            });
        </script>"#;
        let render = Renderer::load(src, &Value::Null).unwrap();
        let mut points = vec![[17, 91]];
        workspace::append_backdrop(&mut points);
        let colors = render.tick_at(1., &Value::Null, None, &points).unwrap();
        assert_eq!(colors[0], [17, 91, 0]);
        assert_eq!(colors[1], [4, 5, 0]);
        assert_eq!(colors[800], [255, 195, 0]);
    }
    #[test]
    fn bounds() {
        assert!(Renderer::load("<script>while(true){}</script>", &Value::Null).is_err());
    }
    #[test]
    fn colors() {
        let r=Renderer::load(r#"<canvas></canvas><script>let c=document.querySelector('canvas').getContext('2d');c.fillStyle='#ff0088';c.fillRect(0,0,320,200)</script>"#,&Value::Null).unwrap();
        assert_eq!(r.tick(0., &Value::Null, None).unwrap()[0], [255, 0, 136]);
    }
    #[test]
    #[ignore = "local installed catalog"]
    fn audit() {
        let m = market::Market::without_native_modules();
        let report = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/native-audit.tsv");
        fs::create_dir_all(report.parent().unwrap()).unwrap();
        let mut n = 0;
        let mut ok = 0;
        let mut times = vec![];
        let mut log = String::new();
        for row in m.rows {
            let Some(id) = row.local else { continue };
            n += 1;
            let start = Instant::now();
            let test = store::load(&id).and_then(|src| probe(&src));
            let ms = start.elapsed().as_millis();
            times.push(ms);
            let state = match test {
                Ok(f) => {
                    ok += 1;
                    if f == [[0; 3]; 87] {
                        "dark".into()
                    } else {
                        "ok".into()
                    }
                }
                Err(e) => e.replace('\n', " "),
            };
            log += &format!(
                "{}\t{}\t{}\t{}\t{}\n",
                row.repo, row.title, ms, state, row.key
            );
            if n % 50 == 0 {
                fs::write(&report, &log).unwrap();
            }
        }
        fs::write(&report, log).unwrap();
        times.sort();
        println!(
            "rendered {ok}/{n}, 12 frames p50 {}ms p95 {}ms",
            times[n / 2],
            times[n * 95 / 100]
        );
        assert_eq!(n, ok);
    }
}

#[test]
#[ignore = "render installed cache candidates in the isolated QuickJS host without live devices"]
fn smoke_test_installed_loop_candidates() {
    fn exercise(src: &str, points: &models::Points) -> Result<(), String> {
        let r = Renderer::simulated(src, &Value::Null, Some(points), 1_700_000_000_000, || false)?;
        for t in [0., 34., 68., 1050., 15000., 301000.] {
            let frame = r.tick_at(t, &Value::Null, None, points)?;
            if frame.len() != points.len() || r.audio.get() {
                return Err("invalid samples or audio access".into());
            }
            if r.ctx
                .with(|ctx| ctx.eval::<bool, _>("typeof globalThis.onCanvasTapped !== 'undefined'"))
                .unwrap_or(true)
            {
                return Err("tap handler or unverifiable global".into());
            }
        }
        Ok(())
    }
    let m = market::Market::without_native_modules();
    let mut failures = vec![];
    let mut tested = 0;
    let points = models::centers(&layout(), &Profile::default());
    for row in m.rows.iter().flat_map(|r| r.variants()) {
        let Some(id) = row.local.as_ref().filter(|id| id.starts_with("market:")) else {
            continue;
        };
        let html = store::load_installed(id).unwrap();
        if compiled::for_source(&html).is_some()
            || lights::for_source(&html).is_some()
            || admission(&html).is_err()
        {
            continue;
        }
        tested += 1;
        if let Err(e) = exercise(&html, &points) {
            failures.push((&row.title, e));
        }
    }
    println!(
        "QuickJS: {} of {tested} candidates rendered",
        tested - failures.len()
    );
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn simulated_clock_preserves_epoch_and_runs_timers_in_effect_time() {
    let renderer = Renderer::simulated(
        r#"<canvas></canvas><script>
        const start=Date.now(); let timer=0,stamp=0;
        setTimeout(()=>timer=Date.now()-start,5000);
        requestAnimationFrame(t=>stamp=t);
        </script>"#,
        &Value::Null,
        None,
        1_700_000_000_000,
        || false,
    )
    .unwrap();
    renderer.tick(5123., &Value::Null, None).unwrap();
    renderer.ctx.with(|ctx| {
        assert!(ctx
            .eval::<bool, _>(
                "start===1700000000000 && timer===5123 && stamp===5123 && performance.now()===5123"
            )
            .unwrap())
    });
}

#[test]
fn pixelblaze_sort_direction_matches_quickjs() {
    let renderer = Renderer::load(
        "<script>const items=[60,19,68]; items.sort((a,b)=>a<b?-1:0);</script>",
        &Value::Null,
    )
    .unwrap();
    let result = renderer
        .ctx
        .with(|ctx| ctx.eval::<Vec<u32>, _>("items").unwrap());
    let buf = compiled::patterns::Buffer::from_vec(vec![60., 19., 68.]);
    buf.sort_by(|x, y| if x < y { -1. } else { 0. });
    assert_eq!(
        result,
        (0..3).map(|i| buf.get(i as f64) as u32).collect::<Vec<_>>()
    );
}

#[test]
#[ignore = "requires installed and promoted Lightscripts"]
fn native_lightscript_install_preview_never_evaluates_javascript() {
    let source =
        store::load("market:b745446be6ac5d34b8babf13ae43b41a48e4dba62fe041051a07208e2dafb99c")
            .unwrap();
    let before = EVAL_CALLS.with(|calls| calls.get());
    assert_eq!(probe(&source).unwrap(), [[255, 0, 0]; 87]);
    assert_eq!(EVAL_CALLS.with(|calls| calls.get()), before);
    probe(&(source + " ")).unwrap();
    assert!(EVAL_CALLS.with(|calls| calls.get()) > before);
}
