//! Translate constant tables, phase increments and static rectangles from the
//! syntax tree. The surrounding state machine is selected by reviewed revision.
use tree_sitter::Node;
mod pixels;
mod scenes;

fn children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut walk = node.walk();
    node.named_children(&mut walk)
        .filter(|n| !n.is_extra())
        .collect()
}
fn find<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    if node.kind() == kind {
        return Some(node);
    }
    children(node).into_iter().find_map(|n| find(n, kind))
}
fn literal(source: &str, node: Node<'_>) -> Option<String> {
    if node.kind() != "number" {
        return None;
    }
    let v = source[node.byte_range()].parse::<f64>().ok()?;
    v.is_finite().then(|| format!("{v:?}"))
}
fn table(source: &str, root: Node<'_>, name: &str) -> Option<String> {
    let decl = children(root).into_iter().flat_map(children).find(|d| {
        d.kind() == "variable_declarator"
            && d.child_by_field_name("name")
                .is_some_and(|n| &source[n.byte_range()] == name)
    })?;
    let array = decl.child_by_field_name("value")?;
    if array.kind() != "array" {
        return None;
    }
    let values = children(array)
        .into_iter()
        .map(|n| literal(source, n))
        .collect::<Option<Vec<_>>>()?;
    if values.is_empty() {
        return None;
    }
    Some(format!("[{}]", values.join(",")))
}
fn step(source: &str, root: Node<'_>) -> Option<String> {
    let update = find(root, "augmented_assignment_expression")?;
    if &source[update.child_by_field_name("left")?.byte_range()] != "t"
        || update.child(1)?.kind() != "+="
    {
        return None;
    }
    let rhs = update.child_by_field_name("right")?;
    if rhs.kind() != "binary_expression" || rhs.child(1)?.kind() != "/" {
        return None;
    }
    let prop = &source[rhs.child_by_field_name("left")?.byte_range()];
    if !matches!(prop, "speed" | "drift") {
        return None;
    }
    let div = literal(source, rhs.child_by_field_name("right")?)?;
    Some(format!("self.phase+=h.num({prop:?})/{div};"))
}

fn rectangles(source: &str, root: Node<'_>) -> Option<String> {
    let mut values = std::collections::BTreeMap::new();
    let mut color = None;
    let mut out = String::new();
    for stmt in children(root) {
        if stmt.kind() == "variable_declaration" {
            for d in children(stmt) {
                let value = d.child_by_field_name("value")?;
                if let Some(v) = literal(source, value) {
                    values.insert(&source[d.child_by_field_name("name")?.byte_range()], v);
                }
            }
            continue;
        }
        let expr = stmt.named_child(0)?;
        if expr.kind() == "assignment_expression"
            && &source[expr.child_by_field_name("left")?.byte_range()] == "ctx.fillStyle"
        {
            let value = expr.child_by_field_name("right")?;
            if value.kind() != "string" {
                return None;
            }
            color = Some(&source[value.named_child(0)?.byte_range()]);
        } else if expr.kind() == "call_expression" {
            let name = &source[expr.child_by_field_name("function")?.byte_range()];
            if name == "console.clear" {
                continue;
            }
            if name != "ctx.fillRect" {
                return None;
            }
            let args = children(expr.child_by_field_name("arguments")?)
                .into_iter()
                .map(|v| {
                    literal(source, v).or_else(|| values.get(&source[v.byte_range()]).cloned())
                })
                .collect::<Option<Vec<_>>>()?;
            if args.len() != 4 {
                return None;
            }
            out += &format!("c.fill_rect({},{:?});\n", args.join(","), color?);
        } else {
            return None;
        }
    }
    Some(out)
}

pub(super) fn lower(id: &str, source: &str, root: Node<'_>) -> Option<String> {
    match id {
        "59800493" => return tide(source, root),
        "b8dc8058" => return Some(part!("visual/explosion.rs").into()),
        "8967b5da" => return Some(part!("visual/black_hole.rs").into()),
        "e2f8fddb" => return Some(part!("visual/bubbles.rs").into()),
        "69228e03" => return Some(part!("visual/stack.rs").into()),
        "ec0904aa" => return Some(part!("visual/lollipop.rs").into()),
        "3c0814e3" => return Some(part!("visual/drift.rs").into()),
        _ => {}
    }
    if id == "b745446b" {
        let speeds = table(source, root, "SPEED_MS_VALUES")?;
        return Some(format!(
            "const MILLISECONDS:&[f64]=&{speeds};\n{}",
            part!("visual/cycle.rs")
        ));
    }
    let mut prefix = String::new();
    if id == "63af365d" {
        return Some(palette(source, root, 5)? + part!("visual/fire.rs"));
    }
    if id == "9909818a" {
        return Some(part!("visual/fire_grid.rs").into());
    }
    if id == "a080e623" {
        prefix += &palette(source, root, 3)?;
    }
    if matches!(id, "050d0ccf" | "0edc3af7") {
        prefix += part!("visual/noise.rs");
        prefix += &format!("const HUE:bool={};", id == "050d0ccf");
    }
    let mut init = String::new();
    let mut state = "";
    let mut update = String::new();
    let body = match id {
        "9f74a80b" => {
            init = rectangles(source, root)?;
            ""
        }
        "9d49774c" | "af3f1876" => return Some(part!("visual/solid.rs").into()),
        "b5a0d038" => {
            r#"
            c.alpha=1.;c.fill_rect(0.,0.,320.,200.,"black");
            if h.flag("breathe"){c.alpha=0.15+0.85*(0.5+0.5*(h.time/1000.*n("rate")*0.6).sin());}
            c.fill_rect(0.,0.,320.,200.,h.text("color"));"#
        }
        "094c9e02" => {
            r#"
            let period=n("period").max(1.)*1000.;
            let level=if h.flag("breathe"){0.5-0.5*((h.time%period)/period*2.*PI).cos()}else{1.};
            let [r,g,b]=hex(h.text("color")).map(|v|(v*level).round());
            c.fill_rect(0.,0.,320.,200.,&rgb(r,g,b));"#
        }
        // The compatibility host does not call on*Changed at startup.
        "40895d2c" => {
            r#"
            let k=0.5-0.5*(h.time/1000./4.*PI*2.).cos();
            c.fill_rect(0.,0.,320.,200.,&rgb((255.*k).round(),0.,(64.*k).round()));"#
        }
        "b09688e8" => {
            r#"
            let min=n("minimum")/100.;
            c.fill_rect(0.,0.,320.,200.,"black");
            c.alpha=min+(1.-min)*(0.5-0.5*(t*PI*2.).cos());
            let color=if h.flag("cycle"){hsl(t*60.%360.,100.,50.)}else{h.text("color").into()};
            c.fill_rect(0.,0.,320.,200.,&color);c.alpha=1.;"#
        }
        "109a1ce2" => {
            r#"
            c.fill_rect(0.,0.,320.,200.,h.text("background"));
            let vertical=h.flag("vertical");
            let pos=(0.5-0.5*(t*PI*2.).cos())*if vertical{200.}else{320.};
            let stops=[(0.,"transparent"),(0.5,h.text("color")),(1.,"transparent")];
            let size=n("size");
            let g=if vertical{linear(0.,pos-size,0.,pos+size,&stops)}else{linear(pos-size,0.,pos+size,0.,&stops)};
            c.fill_rect(0.,0.,320.,200.,&g);"#
        }
        "4b40f945" => {
            r#"
            let a=n("angle")*PI/180.;let (x,y)=(a.cos()*200.,a.sin()*200.);
            let (first,last)=(h.text("colorA"),h.text("colorB"));
            let stops=if n("drift")>0.{vec![(0.,first),((0.5+0.4*(t%1.*PI*2.).sin()).clamp(0.01,0.99),last),(1.,first)]}else{vec![(0.,first),(1.,last)]};
            c.fill_rect(0.,0.,320.,200.,&linear(160.-x,100.-y,160.+x,100.+y,&stops));"#
        }
        "4b94bf62" => {
            state = "next:f64,";
            init = "self.next=10.;".into();
            r#"
            if h.time<self.next{return;}self.next=h.time+10.;
            let (x,y,r)=(n("X"),n("Y"),n("rot"));
            let g=linear(x,r+y,360.+x,360.-r+y,&[(0.,h.text("color1")),(0.25,h.text("color2")),(0.5,h.text("color3")),(0.75,h.text("color4")),(1.,h.text("color5"))]);
            c.fill_rect(0.,0.,360.,360.,"black");c.fill_rect(0.,0.,360.,360.,&g);"#
        }
        "dca65a47" => {
            state = "hue:f64,";
            r#"
            self.phase+=n("speed");
            if self.phase>320.{self.phase%=320.;self.hue=(self.hue+n("hue_step"))%360.;}
            c.fill_rect(self.phase,0.,320.,200.,&hsl(self.hue,100.,50.));
            c.fill_rect(0.,0.,self.phase,200.,&hsl((self.hue+n("hue_step"))%360.,100.,50.));"#
        }
        "806b0450" => {
            state = "hue:f64,falling:bool,hold:f64,";
            init = "self.hue=h.random()*360.;".into();
            r#"
            if !self.falling{self.phase+=n("speed")*0.001;
                if self.phase>=1.{self.falling=true;self.phase=1.;self.hold=n("holdDuration");}
            }else if self.hold>0.{self.hold-=1.;}else{
                self.phase-=n("speed")*0.001;
                if self.phase<=0.{self.falling=false;self.hue=h.random()*360.;}
            }
            c.fill_rect(0.,0.,320.,200.,&hsl(self.hue,100.,50.*self.phase));"#
        }
        _ => {
            if let Some(code) = pixels::lower(id, &mut prefix) {
                code
            } else {
                scenes::lower(id, &mut state, &mut init)?
            }
        }
    };
    if matches!(
        id,
        "b09688e8"
            | "109a1ce2"
            | "4b40f945"
            | "81ba4481"
            | "c9ae501d"
            | "ee56701a"
            | "a98581be"
            | "e2bb5897"
    ) {
        update = step(source, root)?;
    }
    if children(root)
        .iter()
        .any(|n| source[n.byte_range()].trim_end_matches(';') == "frame()")
        && !body.is_empty()
    {
        init += "self.draw(c,h);";
    }
    Some(format!(
        r#"
        {prefix}
        #[derive(Default)]struct Kernel{{phase:f64,last:f64,{state}}}
        impl Light for Kernel{{
            fn init(&mut self,c:&mut Canvas,h:&Host){{{init}}}
            fn draw(&mut self,c:&mut Canvas,h:&Host){{
                use std::f64::consts::{{PI,TAU}};
                let n=|key:&str|h.num(key);
                let dt=if self.last==0.{{0.}}else{{((h.time-self.last)/1000.).min(0.1)}};
                let elapsed=(h.time-self.last)/1000.;
                self.last=h.time;
                {update}
                let t=self.phase;
                {body}
            }}
        }}"#
    ))
}
#[test]
fn phase_lowering_requires_a_numeric_divisor() {
    let mut p = tree_sitter::Parser::new();
    p.set_language(&tree_sitter_javascript::LANGUAGE.into())
        .unwrap();
    for (js, valid) in [
        ("t+=speed/40;", true),
        ("t+=speed/call();", false),
        ("t+=audio/2;", false),
    ] {
        assert_eq!(
            step(js, p.parse(js, None).unwrap().root_node()).is_some(),
            valid
        );
    }
}
fn palette(source: &str, root: Node<'_>, len: usize) -> Option<String> {
    let obj = children(root)
        .into_iter()
        .flat_map(children)
        .filter_map(|d| d.child_by_field_name("value"))
        .find(|v| v.kind() == "object")?;
    let mut arms = vec![];
    for pair in children(obj) {
        let key = &source[pair.child_by_field_name("key")?.byte_range()];
        let channels: Vec<[u8; 3]> =
            serde_json::from_str(&source[pair.child_by_field_name("value")?.byte_range()]).ok()?;
        if channels.len() != len {
            return None;
        }
        arms.push((key, channels));
    }
    let mut output = format!("fn palette(key:&str)->[[u8;3];{len}]{{match key{{");
    for (key, channels) in arms.iter().skip(1) {
        output += &format!("{key:?}=>{channels:?},");
    }
    output += &format!("_=>{:?},}}}}", arms.first()?.1);
    Some(output)
}

fn tide(source: &str, root: Node<'_>) -> Option<String> {
    let decl = children(root).into_iter().flat_map(children).find(|d| {
        d.child_by_field_name("name")
            .is_some_and(|n| &source[n.byte_range()] == "ribbons")
    })?;
    let mut rows = vec![];
    for object in children(decl.child_by_field_name("value")?) {
        let mut row = [0.; 4];
        let entries = children(object);
        if entries.len() != 4 {
            return None;
        }
        for (i, pair) in entries.into_iter().enumerate() {
            if &source[pair.child_by_field_name("key")?.byte_range()]
                != ["offset", "scale", "width", "opacity"][i]
            {
                return None;
            }
            row[i] = source[pair.child_by_field_name("value")?.byte_range()]
                .parse::<f64>()
                .ok()?;
        }
        rows.push(row);
    }
    Some(format!(
        "const RIBBONS:[[f64;4];{}]={rows:?};\n{}",
        rows.len(),
        part!("visual/tide.rs")
    ))
}
