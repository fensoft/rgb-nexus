//! Emit per-instance fields, initialization, frame updates, and rendering.
use super::*;

// Compare the already-typed initialization statements, not script names
// or raw JS. The loop calls the pattern's own packing routine in order.
// A custom font or even one changed argument keeps its original calls.
fn share_ascii(init: &mut String) {
    use super::super::ascii::GLYPHS;
    use std::fmt::Write;
    if !init.contains("self.f_storeCharacter(") {
        return;
    }
    let mut table = String::new();
    for (i, glyph) in GLYPHS.iter().enumerate() {
        let rows = glyph.map(|byte| format!("{byte}.0")).join(",");
        writeln!(table, "let _=self.f_storeCharacter({}.0,{rows});", i + 32).unwrap();
    }
    if let Some(start) = init.find(&table) {
        init.replace_range(
            start..start + table.len(),
            r#"
            for (i, glyph) in crate::compiled::ascii::GLYPHS.iter().enumerate() {
                let [a,b,c,d,e,f,g,h] = glyph.map(f64::from);
                self.f_storeCharacter((i+32) as f64,a,b,c,d,e,f,g,h);
            }
        "#,
        );
    }
}

impl<'a> Compiler<'a> {
    pub(super) fn emit(
        &mut self,
        root: N<'a>,
        audio: bool,
        helpers: bool,
    ) -> Result<(String, bool)> {
        let entry = ["render2D", "render3D", "render"]
            .into_iter()
            .find(|f| self.functions.contains_key(*f))
            .ok_or("missing renderer")?;
        let mut fields = String::new();
        let mut init = String::new();
        if helpers {
            init += "self.v_livecount=0.;self.v_secondcolor=0.;self.v_timer=0.;\n";
        }
        for n in children(root) {
            if n.kind() != "function_declaration" {
                init += &self.stmt(n, Ty::Num)?;
            }
        }
        share_ascii(&mut init);
        self.current = "<before>".into();
        let mut before = String::new();
        if audio {
            before+="(self.v_frequencyData,self.v_energyAverage,self.v_maxFrequencyMagnitude,self.v_maxFrequency)=patterns::spectrum(ctx);\n";
        }
        if self.functions.contains_key("beforeRender") {
            before += &self.invoke("beforeRender", vec!["dt".into()])?;
            before += ";";
        }
        self.current = "<draw>".into();
        let draw = self.invoke(entry, ["index", "x", "y", "z"].map(str::to_string).to_vec())?;
        let mut methods = String::new();
        for name in self.functions.keys().cloned().collect::<Vec<_>>() {
            self.current = name.clone();
            let f = &self.functions[&name];
            let body = f.body;
            let args = f.args.clone();
            let ret = f.ret;
            self.locals = args.iter().copied().collect();
            let mut vars = Set::new();
            walk(body, |n| {
                if n.kind() == "variable_declarator" {
                    if let Some(id) = n.child_by_field_name("name") {
                        vars.insert(self.text(id));
                    }
                }
            });
            let params = args
                .iter()
                .map(|&a| format!("mut v_{a}:{}", self.ty(a).rust()))
                .collect::<Vec<_>>()
                .join(",");
            methods += &format!("fn f_{name}(&mut self,{params})->{}{{\n", ret.rust());
            if matches!(name.as_str(), "subdivide" | "fractal" | "emix") {
                methods+="if self.depth>=16 || self.fuel==0{return f64::NAN;}self.fuel-=1;self.depth+=1;let value=(||{";
            }
            for var in vars {
                ident(var)?;
                if self.locals.insert(var) {
                    let t = self.ty(var);
                    methods += &format!("let mut v_{var}:{}={};\n", t.rust(), t.zero());
                }
            }
            if body.kind() == "statement_block" {
                methods += &self.stmt(body, ret)?;
                methods += ret.zero();
            } else {
                methods += &self.expr(body, ret)?;
            }
            if matches!(name.as_str(), "subdivide" | "fractal" | "emix") {
                methods += "})();self.depth-=1;value";
            }
            methods += "\n}\n";
        }
        // Recursive subdivision has a separately enforced depth limit.
        let mut graph = self.calls.clone();
        for name in ["subdivide", "fractal", "emix"] {
            if let Some(calls) = graph.get_mut(name) {
                calls.remove(name);
            }
        }
        while !graph.is_empty() {
            let count = graph.len();
            let keys = graph.keys().cloned().collect::<Set<_>>();
            for calls in graph.values_mut() {
                calls.retain(|key| keys.contains(key));
            }
            graph.retain(|_, calls| !calls.is_empty());
            if graph.len() == count {
                return Err("recursive function graph".into());
            }
        }
        // Do not store function arguments or scratch locals in persistent
        // state. Only fields referenced by the lowered program are needed.
        let generated = format!("{init}\n{before}\n{draw}\n{methods}");
        let used = generated
            .split("self.v_")
            .skip(1)
            .filter_map(|s| {
                s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .next()
            })
            .collect::<Set<_>>();
        let mut defaults = String::new();
        for &name in &self.globals {
            if !used.contains(name) {
                continue;
            }
            let ty = self.ty(name);
            fields += &format!("v_{name}:{},\n", ty.rust());
            if ty == Ty::Num {
                defaults += &format!("self.v_{name}=f64::NAN;\n");
            }
        }
        let code = format!(
            r#"
#[derive(Default)]
struct Kernel{{pb:pb::Runtime,palette:Option<Buffer>,clock:[f64;4],fuel:u32,depth:u8,
{fields}}}
impl Program for Kernel{{
fn runtime(&self)->&pb::Runtime{{&self.pb}}
fn initialize(&mut self,controls:&[f64],clock:[f64;4]){{self.clock=clock;self.fuel=1000000;{defaults}{init}}}
fn advance(&mut self,dt:f64,ctx:&Context,clock:[f64;4]){{self.fuel=1000000;self.clock=clock;{before} if let Some(p)=&self.palette{{p.palette(&self.pb);}} }}
fn draw(&mut self,index:f64,x:f64,y:f64,z:f64){{{draw};}}
}}
impl Kernel{{{methods}}}
"#
        );
        Ok((code, self.clock))
    }
}
