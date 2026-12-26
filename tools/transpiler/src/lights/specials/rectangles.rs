//! Evaluate constant numeric expressions in the flag drawing routines.
//! Only simple rectangles are admitted. Stars and other shapes use typed
//! kernels; network/image-loader branches stay on the original renderer.
use std::collections::BTreeMap;
use tree_sitter::Node;
fn children(n: Node<'_>) -> Vec<Node<'_>> {
    let mut walk = n.walk();
    n.named_children(&mut walk)
        .filter(|n| !n.is_extra())
        .collect()
}
fn eval(s: &str, n: Node<'_>, vars: &BTreeMap<&str, f64>) -> Option<f64> {
    let value = match n.kind() {
        "number" => s[n.byte_range()].parse().ok()?,
        "identifier" | "member_expression" => *vars.get(&s[n.byte_range()])?,
        "parenthesized_expression" => eval(s, n.named_child(0)?, vars)?,
        "binary_expression" => {
            let a = eval(s, n.child_by_field_name("left")?, vars)?;
            let b = eval(s, n.child_by_field_name("right")?, vars)?;
            match n.child_by_field_name("operator")?.kind() {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                "/" => a / b,
                _ => return None,
            }
        }
        _ => return None,
    };
    value.is_finite().then_some(value)
}

fn geometry(s: &str, body: Node<'_>) -> Option<String> {
    let mut vars = BTreeMap::from([
        ("width", 320.),
        ("canvas.width", 320.),
        ("canvas.height", 200.),
    ]);
    let mut color = None;
    let mut code = String::new();
    for stmt in children(body) {
        if stmt.kind() == "variable_declaration" {
            for decl in children(stmt) {
                let name = &s[decl.child_by_field_name("name")?.byte_range()];
                if name == "ctx" {
                    continue;
                }
                let v = eval(s, decl.child_by_field_name("value")?, &vars)?;
                vars.insert(name, v);
            }
            continue;
        }
        let expr = stmt.named_child(0)?;
        match expr.kind() {
            "assignment_expression" => {
                let left = &s[expr.child_by_field_name("left")?.byte_range()];
                let right = expr.child_by_field_name("right")?;
                match left {
                    "ctx.fillStyle" if right.kind() == "string" => {
                        color = Some(&s[right.named_child(0)?.byte_range()])
                    }
                    "canvas.width" | "canvas.height" => {
                        let v = eval(s, right, &vars)?;
                        vars.insert(left, v);
                    }
                    _ => return None,
                }
            }
            "call_expression"
                if &s[expr.child_by_field_name("function")?.byte_range()] == "ctx.fillRect" =>
            {
                let args = children(expr.child_by_field_name("arguments")?)
                    .into_iter()
                    .map(|n| eval(s, n, &vars))
                    .collect::<Option<Vec<_>>>()?;
                let [x, y, w, h] = args.as_slice() else {
                    return None;
                };
                code += &format!("c.fill_rect({x:?},{y:?},{w:?},{h:?},{:?});\n", color?);
            }
            _ => return None,
        }
    }
    if code.is_empty() || vars["canvas.width"] != 320. {
        return None;
    }
    Some(format!("{{{code}{:?}}}", vars["canvas.height"]))
}

pub(super) fn lower(s: &str, root: Node<'_>) -> Option<String> {
    let mut arms = String::new();
    let mut countries = vec![];
    for function in children(root)
        .into_iter()
        .filter(|n| n.kind() == "function_declaration")
    {
        let name = &s[function.child_by_field_name("name")?.byte_range()];
        let Some(country) = name
            .strip_prefix("draw")
            .and_then(|n| n.strip_suffix("Flag"))
        else {
            continue;
        };
        let Some(shape) = geometry(s, function.child_by_field_name("body")?) else {
            continue;
        };
        let key = if country == "UAE" {
            "United Arab Emirates"
        } else {
            country
        };
        countries.push(key);
        arms += &format!("{key:?}=>{shape},\n");
    }
    if countries.len() != 16 {
        return None;
    }
    Some(format!("const RECT_FLAGS:&[&str]=&{countries:?};\nfn rectangles(c:&mut Canvas,flag:&str)->f64{{match flag{{{arms}_=>unreachable!()}}}}\n{}",part!("specials/world.rs")))
}

#[test]
fn arithmetic_is_constant_only() {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_javascript::LANGUAGE.into())
        .unwrap();
    for (js, expected) in [
        ("320 / 2 + 5", Some(165.)),
        ("320 / 0", None),
        ("window.x + 5", None),
        ("f()", None),
    ] {
        let tree = parser.parse(js, None).unwrap();
        let e = tree
            .root_node()
            .named_child(0)
            .unwrap()
            .named_child(0)
            .unwrap();
        assert_eq!(eval(js, e, &BTreeMap::new()), expected);
    }
}

#[test]
fn rectangle_plan_preserves_paint_order_and_rejects_live_geometry() {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_javascript::LANGUAGE.into())
        .unwrap();
    let code="var unit=width/4;ctx.fillStyle='#ff0000';ctx.fillRect(0,0,width,canvas.height);ctx.fillStyle='white';ctx.fillRect(unit,0,2*unit,200);";
    let lower = |parser: &mut tree_sitter::Parser, src: &str| {
        let tree = parser.parse(src, None).unwrap();
        geometry(src, tree.root_node())
    };
    let plan = lower(&mut parser, code).unwrap();
    assert!(plan.contains("80.0,0.0,160.0,200.0"));
    assert!(plan.find("#ff0000").unwrap() < plan.find("white").unwrap());
    assert!(lower(&mut parser, &code.replace("width/4", "Date.now()")).is_none());
    assert!(lower(&mut parser, &code.replace("fillRect", "drawImage")).is_none());
}
