//! Lower scalar expressions, intrinsics, inline callbacks and finite dispatch tables.
use super::*;

impl<'a> Compiler<'a> {
    pub(super) fn invoke(&mut self, name: &str, args: Vec<String>) -> Result<String> {
        if let Some(def) = self.functions.get(name) {
            if self.functions.contains_key(&self.current) {
                self.calls
                    .entry(self.current.clone())
                    .or_default()
                    .insert(name.to_string());
            }
            let mut vars = vec![];
            let mut decl = String::new();
            for (i, key) in def.args.iter().enumerate() {
                let ty = self.ty(key);
                let value = args.get(i).map_or(ty.zero(), String::as_str);
                // Literals cannot borrow the kernel or change between arguments.
                // Keep bindings for every other expression, in evaluation order.
                if ty == Ty::Num && value.parse::<f64>().is_ok() {
                    vars.push(value.to_owned());
                    continue;
                }
                decl += &format!("let arg_{i}:{}={value};", ty.rust());
                vars.push(format!("arg_{i}"));
            }
            let call = format!("self.f_{name}({})", vars.join(","));
            return Ok(if decl.is_empty() {
                call
            } else {
                format!("({{{decl}{call}}})")
            });
        }
        Err(format!("unknown helper {name:.42}"))
    }

    fn call(&mut self, n: N<'a>, expected: Ty) -> Result<String> {
        let target = field(n, "function")?;
        let name = self.text(target);
        let params = children(field(n, "arguments")?);
        if name == "arraySortBy" && params.len() == 2 {
            let owner = self.expr(params[0], Ty::Array)?;
            let sort = self.invoke(self.name(params[1])?, vec!["left".into(), "right".into()])?;
            return Ok(format!(
                "({{let items={owner};items.sort_by(|left,right|{sort});f64::NAN}})"
            ));
        }
        let map_to = name.ends_with(".mapTo");
        if name == "arrayMutate"
            || (target.kind() == "member_expression"
                && matches!(
                    self.text(field(target, "property")?),
                    "mutate" | "forEach" | "mapTo"
                ))
        {
            let (arr, callback) = if map_to && params.len() == 2 {
                (field(target, "object")?, params[1])
            } else if name == "arrayMutate" && params.len() == 2 {
                (params[0], params[1])
            } else if params.len() == 1 {
                (field(target, "object")?, params[0])
            } else {
                return Err("bad array callback".into());
            };
            let args = if let Some(p) = callback.child_by_field_name("parameters") {
                children(p)
            } else {
                vec![field(callback, "parameter")?]
            };
            let body = field(callback, "body")?;
            let typ = self.infer(arr);
            let owner = self.expr(arr, typ)?;
            let previous = self.locals.clone();
            let mut vars = String::new();
            for (i, p) in args.into_iter().enumerate() {
                let id = self.name(p)?;
                self.locals.insert(id);
                let value = match i {
                    0 => {
                        if typ == Ty::Grid {
                            "items.row(ix as f64)"
                        } else {
                            "items.get(ix as f64)"
                        }
                    }
                    1 => "ix as f64",
                    2 => "items.clone()",
                    _ => return Err("callback arity".into()),
                };
                vars += &format!("let mut v_{id}={value};");
            }
            let dest = if map_to { params[0] } else { arr };
            let result = self.infer(dest).element();
            let output = if map_to {
                self.expr(dest, self.infer(dest))?
            } else {
                "items.clone()".into()
            };
            let eval = if body.kind() == "statement_block" {
                let code = self.stmt(body, result)?;
                format!("(||->{}{{{code} {} }})()", result.rust(), result.zero())
            } else {
                self.expr(body, result)?
            };
            let work = if name.ends_with(".forEach") {
                format!("let _={eval};")
            } else {
                format!("let next={eval};dest.set(ix as f64,next);")
            };
            self.locals = previous;
            return Ok(format!("({{let items={owner};let dest={output};for ix in 0..items.length() as usize{{{vars}{work}}}f64::NAN}})"));
        }
        if name == "array" {
            if params.len() != 1 || expected == Ty::Num {
                return Err("unresolved array type".into());
            }
            return Ok(format!(
                "{}::zeros({})",
                expected.rust(),
                self.expr(params[0], Ty::Num)?
            ));
        }
        if name == "setPalette" && params.len() == 1 {
            return Ok(format!(
                "({{self.palette=Some({});f64::NAN}})",
                self.expr(params[0], Ty::Array)?
            ));
        }
        if let Some(i) = ["clockHour", "clockMinute", "clockSecond", "clockWeekday"]
            .iter()
            .position(|&s| s == name)
        {
            self.clock = true;
            return Ok(format!("self.clock[{i}]"));
        }
        if target.kind() == "member_expression" && self.text(field(target, "property")?) == "sum" {
            return Ok(format!(
                "({}).sum()",
                self.expr(field(target, "object")?, Ty::Array)?
            ));
        }
        let mut args = vec![];
        for (i, arg) in params.into_iter().enumerate() {
            let ty = self
                .functions
                .get(name)
                .and_then(|f| f.args.get(i))
                .map_or_else(
                    || {
                        if target.kind() == "subscript_expression"
                            || self.selectors.contains_key(name)
                        {
                            self.infer(arg)
                        } else {
                            Ty::Num
                        }
                    },
                    |a| self.ty(a),
                );
            args.push(self.expr(arg, ty)?);
        }
        let table = if target.kind() == "subscript_expression" {
            Some((
                self.text(field(target, "object")?),
                self.expr(target, Ty::Num)?,
            ))
        } else if let Some(&tab) = self.selectors.get(name) {
            Some((tab, self.place(name)?))
        } else {
            None
        };
        if let Some((table, index)) = table {
            let funcs = self
                .tables
                .get(table)
                .ok_or_else(|| format!("dynamic call {table:.32}"))?
                .clone();
            let mut arms = String::new();
            for (i, f) in funcs.iter().enumerate() {
                if f.is_empty() {
                    continue;
                }
                arms += &format!("{i}=>{},", self.invoke(f, args.clone())?);
            }
            return Ok(format!("(match ({index}) as usize {{{arms}_=>f64::NAN}})"));
        }
        if self.functions.contains_key(name) {
            return self.invoke(name, args);
        }
        builtins::call(name, &args).ok_or_else(|| format!("unsupported call {name:.40}"))
    }

    pub(super) fn expr(&mut self, n: N<'a>, expected: Ty) -> Result<String> {
        let text = self.text(n);
        if matches!(
            n.kind(),
            "identifier" | "function_expression" | "arrow_function"
        ) {
            if let Some(id) = self.callbacks.get(&n.start_byte()) {
                return Ok(format!("{id}.0"));
            }
        }
        match n.kind() {
            "number" => {
                let value = if let Some(hex) =
                    text.strip_prefix("0x").or_else(|| text.strip_prefix("0X"))
                {
                    u32::from_str_radix(hex, 16).ok().map(f64::from)
                } else if let Some(bin) = text.strip_prefix("0b") {
                    u32::from_str_radix(bin, 2).ok().map(f64::from)
                } else {
                    text.parse::<f64>().ok()
                };
                Ok(format!(
                    "{:?}",
                    value.filter(|v| v.is_finite()).ok_or("bad number")?
                ))
            }
            "true" => Ok("1.0".into()),
            "false" => Ok("0.0".into()),
            "undefined" | "null" => Ok("f64::NAN".into()),
            "identifier" => {
                if self.locals.contains(text) || self.globals.contains(text) {
                    let ty = self.ty(text);
                    if ty == Ty::Array && expected == Ty::Num && text == "frequencyData" {
                        return Ok("f64::NAN".into());
                    }
                    if ty != expected {
                        return Err(format!(
                            "type conflict {text} ({ty:?} vs {expected:?}) at {} in {}",
                            n.start_position().row + 1,
                            self.current
                        ));
                    }
                    let place = self.place(text)?;
                    return Ok(if ty == Ty::Num {
                        place
                    } else {
                        format!("{place}.clone()")
                    });
                }
                Ok(match text {
                    "pixelCount" => "132.0",
                    "PI" => "PI",
                    "PI2" => "TAU",
                    "E" => "std::f64::consts::E",
                    "NaN" | "undefined" => "f64::NAN",
                    "Infinity" => "f64::INFINITY",
                    _ => return Err(format!("unknown identifier {text:.40}")),
                }
                .into())
            }
            "member_expression" => {
                let key = self.text(field(n, "property")?);
                let obj = field(n, "object")?;
                if self.text(obj) == "window" && self.current == "<init>" {
                    let i = key
                        .strip_prefix("pb")
                        .and_then(|n| n.parse::<usize>().ok())
                        .ok_or("unknown window field")?;
                    return Ok(format!("controls[{i}]"));
                }
                if key == "length" {
                    return Ok(format!("({}).length()", self.expr(obj, self.infer(obj))?));
                }
                match text {
                    "Math.PI" => Ok("PI".into()),
                    "Math.E" => Ok("std::f64::consts::E".into()),
                    _ => Err(format!("member access {text:.45}")),
                }
            }
            "array" => {
                if expected == Ty::Num {
                    return Err("array in scalar position".into());
                }
                let mut values = vec![];
                for item in children(n) {
                    values.push(self.expr(item, expected.element())?);
                }
                Ok(format!(
                    "{}::from_vec(vec![{}])",
                    expected.rust(),
                    values.join(",")
                ))
            }
            "subscript_expression" => {
                let obj = field(n, "object")?;
                let idx = self.expr(field(n, "index")?, Ty::Num)?;

                let ty = self.infer(obj);
                if ty == Ty::Num || ty.element() != expected {
                    return Err(format!(
                        "unsupported array {text:.40} ({ty:?} vs {expected:?}) at {} in {}",
                        n.start_position().row + 1,
                        self.current
                    ));
                }
                let arr = self.expr(obj, ty)?;
                let op = if ty > Ty::Array { "row" } else { "get" };
                Ok(format!("({arr}).{op}({idx})"))
            }
            "call_expression" => self.call(n, expected),
            "parenthesized_expression" => self.expr(first(n)?, expected),
            "binary_expression" => {
                let a = self.expr(field(n, "left")?, Ty::Num)?;
                let b = self.expr(field(n, "right")?, Ty::Num)?;
                let op = field(n, "operator")?.kind();
                builtins::binary(op, &a, &b).ok_or_else(|| format!("unsupported {op}"))
            }
            "unary_expression" => {
                let a = self.expr(field(n, "argument")?, Ty::Num)?;
                let op = field(n, "operator")?.kind();
                builtins::unary(op, &a).ok_or_else(|| format!("unsupported unary {op}"))
            }
            "ternary_expression" => {
                let cond = self.expr(field(n, "condition")?, Ty::Num)?;
                let yes = self.expr(field(n, "consequence")?, expected)?;
                let no = self.expr(field(n, "alternative")?, expected)?;
                Ok(format!("(if pb::truth({cond}){{{yes}}}else{{{no}}})"))
            }
            "assignment_expression" | "augmented_assignment_expression" => self.assign(
                field(n, "left")?,
                field(n, "right")?,
                n.child_by_field_name("operator").map_or("=", |n| n.kind()),
            ),
            "update_expression" => {
                let arg = field(n, "argument")?;
                let op = field(n, "operator")?;
                let sign = if op.kind() == "++" { "+" } else { "-" };
                let old = op.start_byte() > arg.start_byte();
                if arg.kind() == "subscript_expression" {
                    let obj = self.expr(field(arg, "object")?, Ty::Array)?;
                    let key = self.expr(field(arg, "index")?, Ty::Num)?;
                    let value = if old { "old" } else { "new" };
                    return Ok(format!("({{let buf={obj};let key={key};let old=buf.get(key);let new=buf.set(key,old {sign} 1.0);{value}}})"));
                }
                let v = self.place(self.name(arg)?)?;
                let value = if old { "old" } else { &v };
                Ok(format!("({{let old={v};{v}{sign}=1.0;{value}}})"))
            }
            "sequence_expression" => {
                let mut list = vec![];
                for v in children(n) {
                    list.push(self.expr(v, self.infer(v))?)
                }
                Ok(format!("({{{}}})", list.join(";")))
            }
            _ => Err(format!("unsupported expression {}: {text:.38}", n.kind())),
        }
    }
}
