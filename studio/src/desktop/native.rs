use super::*;
use regex::Regex;
use rquickjs::{CatchResultExt, Context, Runtime};
use std::{cell::Cell, rc::Rc, sync::LazyLock};
static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<(meta|canvas)\b([^>]*)>").unwrap());
static ATTR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)([\w-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#).unwrap()
});
static SCRIPT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<script\b[^>]*>(.*?)</script\s*>").unwrap());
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
    pub audio: bool,
}
impl Renderer {
    fn eval(&self, src: &str) -> Result<(), String> {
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
        let r = Self {
            ctx,
            _rt: rt,
            deadline,
            surface,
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
                if X.is_match(&code) && Y.is_match(&code) {
                    code = X.replace_all(&code, "for ($1 x of __xs)").into_owned();
                    code = Y.replace_all(&code, "for ($1 y of __ys)").into_owned();
                }
                code = I.replace_all(&code, "for ($1 i of __indices)").into_owned();
            }
            r.eval(&code)?
        }
        r.eval(&init)?;
        r.eval("__ready()")?;
        Ok(r)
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
        self.eval(&format!("__tick({t},{audio},{})", json!(tap)))?;
        Ok(canvas::sample(&self.surface, points))
    }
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
