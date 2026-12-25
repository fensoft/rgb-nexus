use super::*;
use regex::Regex;
use rquickjs::{CatchResultExt, Context, Function, Runtime};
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
    pub audio: bool,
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
        let rt = Runtime::new().map_err(|e| e.to_string())?;
        rt.set_memory_limit(48 * 1024 * 1024);
        rt.set_max_stack_size(512 * 1024);
        let deadline = Rc::new(Cell::new(Instant::now() + Duration::from_millis(650)));
        let guard = deadline.clone();
        rt.set_interrupt_handler(Some(Box::new(move || Instant::now() > guard.get())));
        let ctx = Context::full(&rt).map_err(|e| e.to_string())?;
        let surface = canvas::surface();
        ctx.with(|c| canvas::bind(&c, &surface))
            .map_err(|e| e.to_string())?;
        let (fields, props, canvases) = metadata(html, values);
        let mut r = Self {
            ctx,
            _rt: rt,
            deadline,
            surface,
            dense_points: None,
            audio: html.contains("engine.audio") || html.contains("engine?.audio"),
        };
        r.eval(&format!(
            "globalThis.__canvases={};globalThis.__fields={};",
            json!(canvases),
            json!(fields)
        ))?;
        r.eval(include_str!("../../runtime/canvas.js"))?;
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
pub fn probe(src: &str) -> Result<Frame, String> {
    let r = Renderer::load(src, &Value::Null)?;
    let signal =
        json!({"freq":(0..200).map(|i|50+i%170).collect::<Vec<_>>(),"level":-12,"density":0.55});
    let mut best = [[0; 3]; 87];
    let mut score = 0;
    for i in 0..12 {
        let f = r.tick(
            16. + i as f64 * 50.,
            &signal,
            (i == 1).then_some([160, 100]),
        )?;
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
        let m = market::Market::new();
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
