//! Infer storage shapes, callback targets and function signatures.
use super::*;

impl<'a> Compiler<'a> {
    fn define(&mut self, name: String, node: N<'a>) -> Result<()> {
        let args = if let Some(params) = node.child_by_field_name("parameters") {
            children(params)
                .into_iter()
                .map(|n| self.name(n))
                .collect::<Result<Vec<_>>>()?
        } else {
            vec![self.name(field(node, "parameter")?)?]
        };
        let body = field(node, "body")?;
        self.functions.insert(
            name,
            FnDef {
                args,
                body,
                ret: Ty::Num,
            },
        );
        Ok(())
    }
    pub(super) fn collect(&mut self, root: N<'a>) -> Result<()> {
        let mut nodes = vec![];
        walk(root, |n| nodes.push(n));
        let mut assignments = vec![];
        for &n in &nodes {
            match n.kind() {
                "function_declaration" => self.define(self.name(field(n, "name")?)?.into(), n)?,
                "variable_declarator"
                | "assignment_expression"
                | "augmented_assignment_expression" => {
                    let decl = n.kind() == "variable_declarator";
                    let lhs = field(n, if decl { "name" } else { "left" })?;
                    let rhs = n.child_by_field_name(if decl { "value" } else { "right" });
                    if lhs.kind() == "identifier" {
                        let name = self.name(lhs)?;
                        self.globals.insert(name);
                        if let Some(value) = rhs {
                            assignments.push((name, value));
                        }
                    } else if lhs.kind() == "subscript_expression"
                        && rhs.is_some_and(|v| self.constructor(v))
                    {
                        let mut obj = field(lhs, "object")?;
                        let mut ty = Ty::Grid;
                        while obj.kind() == "subscript_expression" {
                            ty = ty.container();
                            obj = field(obj, "object")?;
                        }
                        let name = self.name(obj)?;
                        let slot = self.types.entry(name).or_default();
                        *slot = (*slot).max(ty);
                    }
                }
                "subscript_expression" => {
                    let obj = field(n, "object")?;
                    if obj.kind() == "identifier" {
                        let name = self.name(obj)?;
                        let mut head = n;
                        let mut dim = Ty::Array;
                        while let Some(p) = head.parent().filter(|p| {
                            p.kind() == "subscript_expression"
                                && p.child_by_field_name("object") == Some(head)
                        }) {
                            dim = dim.container();
                            head = p;
                        }
                        let ty = self.types.entry(name).or_default();
                        *ty = (*ty).max(dim);
                    }
                }
                "update_expression" => {
                    let obj = field(n, "argument")?;
                    if obj.kind() == "identifier" {
                        self.globals.insert(self.name(obj)?);
                    }
                }
                "class_declaration"
                | "with_statement"
                | "import_statement"
                | "new_expression"
                | "try_statement"
                | "generator_function_declaration" => {
                    return Err(format!("unsupported {}", n.kind()))
                }
                _ => {}
            }
        }
        for &(name, val) in &assignments {
            if matches!(val.kind(), "arrow_function" | "function_expression") {
                self.define(name.into(), val)?;
            }
        }
        for &n in &nodes {
            if n.kind() != "assignment_expression" {
                continue;
            }
            let lhs = field(n, "left")?;
            if lhs.kind() != "subscript_expression" {
                continue;
            }
            let rhs = field(n, "right")?;
            let fun = if matches!(rhs.kind(), "arrow_function" | "function_expression") {
                let method = format!("callback_{}", rhs.start_byte());
                self.define(method.clone(), rhs)?;
                method
            } else if rhs.kind() == "identifier" && self.functions.contains_key(self.text(rhs)) {
                self.name(rhs)?.to_string()
            } else {
                continue;
            };
            let table = self.name(field(lhs, "object")?)?;
            let list = self.tables.entry(table).or_default();
            self.callbacks.insert(rhs.start_byte(), list.len());
            list.push(fun);
        }
        // Function arrays become finite numeric selectors with static match
        // arms. The selector cannot name a property or arbitrary Rust code.
        for &(name, val) in &assignments {
            if val.kind() == "array" {
                let items = children(val);
                if items.iter().any(|n| {
                    matches!(n.kind(), "arrow_function" | "function_expression")
                        || self.functions.contains_key(self.text(*n))
                }) {
                    let mut list = vec![];
                    for (i, n) in items.into_iter().enumerate() {
                        if n.kind() == "identifier" {
                            list.push(self.name(n)?.into());
                        } else if matches!(n.kind(), "arrow_function" | "function_expression") {
                            let key = format!("table_{name}_{i}");
                            self.define(key.clone(), n)?;
                            list.push(key);
                        } else {
                            return Err("mixed callback table".into());
                        }
                    }
                    self.tables.insert(name, list);
                }
            }
        }
        for &(name, val) in &assignments {
            if val.kind() == "subscript_expression" {
                let obj = self.text(field(val, "object")?);
                if self.tables.contains_key(obj) {
                    self.selectors.insert(name, obj);
                }
            }
        }
        // Specialize callbacks passed as arguments or assigned to variables.
        // Tags start at one, since a function is truthy in a JavaScript guard.
        let mut refs = vec![];
        for &(name, val) in &assignments {
            if val.kind() == "identifier" && self.functions.contains_key(self.text(val)) {
                refs.push((name, val));
            } else if val.kind() == "ternary_expression" {
                let yes = field(val, "consequence")?;
                let no = field(val, "alternative")?;
                if [yes, no]
                    .iter()
                    .all(|&v| v.kind() == "identifier" && self.functions.contains_key(self.text(v)))
                {
                    refs.extend([(name, yes), (name, no)]);
                }
            }
        }
        for &n in &nodes {
            if n.kind() != "call_expression" {
                continue;
            }
            let Some(f) = self.functions.get(self.text(field(n, "function")?)) else {
                continue;
            };
            for (&param, arg) in f.args.iter().zip(children(field(n, "arguments")?)) {
                if (arg.kind() == "identifier" && self.functions.contains_key(self.text(arg)))
                    || matches!(arg.kind(), "arrow_function" | "function_expression")
                {
                    refs.push((param, arg));
                }
            }
        }
        for (binding, value) in refs {
            let method = if value.kind() == "identifier" {
                self.name(value)?.into()
            } else {
                let key = format!("lambda_{}", value.start_byte());
                self.define(key.clone(), value)?;
                key
            };
            let list = self
                .tables
                .entry(binding)
                .or_insert_with(|| vec![String::new()]);
            self.callbacks.insert(value.start_byte(), list.len());
            list.push(method);
            self.selectors.insert(binding, binding);
        }
        for &n in &nodes {
            if n.kind() != "assignment_expression" {
                continue;
            }
            let lhs = field(n, "left")?;
            let rhs = self.text(field(n, "right")?);
            if lhs.kind() == "subscript_expression" && self.selectors.contains_key(rhs) {
                if let Some(list) = self.tables.get(rhs).cloned() {
                    self.tables.insert(self.name(field(lhs, "object")?)?, list);
                }
            }
        }
        // Propagate fixed buffer types through aliases and helper returns.
        for _ in 0..8 {
            for &n in &nodes {
                if n.kind() == "assignment_expression" {
                    let left = field(n, "left")?;
                    let right = field(n, "right")?;
                    if left.kind() == "subscript_expression" && self.infer(right) > Ty::Num {
                        let obj = field(left, "object")?;
                        if obj.kind() == "identifier" {
                            let ty = self.infer(right).container();
                            let slot = self.types.entry(self.text(obj)).or_default();
                            *slot = (*slot).max(ty);
                        }
                    }
                }
                if n.kind() != "call_expression" {
                    continue;
                }
                let target = field(n, "function")?;
                let name = self.text(target);
                let args = children(field(n, "arguments")?);
                if target.kind() == "member_expression" {
                    let obj = self.text(field(target, "object")?);
                    if matches!(
                        self.text(field(target, "property")?),
                        "mapTo" | "forEach" | "mutate"
                    ) {
                        let slot = self.types.entry(obj).or_default();
                        *slot = (*slot).max(Ty::Array);
                    }
                    if self.text(field(target, "property")?) == "mapTo" && args.len() == 2 {
                        let dst = self.text(args[0]);
                        let mut shape = Ty::Num;
                        walk(field(args[1], "body")?, |v| {
                            if v.kind() == "return_statement" {
                                if let Ok(val) = first(v) {
                                    shape = shape.max(self.infer(val));
                                }
                            }
                        });
                        let slot = self.types.entry(dst).or_default();
                        *slot = (*slot).max(shape.container());
                    }
                    if let Some(&func) = args
                        .last()
                        .filter(|x| matches!(x.kind(), "arrow_function" | "function_expression"))
                    {
                        let params = func
                            .child_by_field_name("parameters")
                            .map(children)
                            .unwrap_or_default();
                        let inner = field(func, "body")?;
                        if let Some(p) = params.get(2) {
                            let kind = self.ty(obj);
                            let slot = self.types.entry(self.text(*p)).or_default();
                            *slot = (*slot).max(kind);
                        }
                        if self.constructor(inner)
                            || params
                                .get(2)
                                .is_some_and(|p| self.ty(self.text(*p)) >= Ty::Grid)
                        {
                            self.types.insert(obj, Ty::Grid);
                        }
                        if let Some(v) = params.first() {
                            if self.ty(self.text(*v)) == Ty::Array {
                                self.types.insert(obj, Ty::Grid);
                            }
                        }
                    }
                }
                let targets = if target.kind() == "subscript_expression" {
                    self.tables
                        .get(self.text(field(target, "object")?))
                        .cloned()
                        .unwrap_or_default()
                } else {
                    vec![name.to_owned()]
                };
                for callee in targets {
                    if let Some(def) = self.functions.get(&callee) {
                        for (&param, &arg) in def.args.iter().zip(&args) {
                            let t = self.infer(arg);
                            let inherited = self.ty(param);
                            if inherited > Ty::Num
                                && arg.kind() == "identifier"
                                && self
                                    .functions
                                    .values()
                                    .any(|f| f.args.contains(&self.text(arg)))
                            {
                                let slot = self.types.entry(self.text(arg)).or_default();
                                *slot = (*slot).max(inherited);
                            }
                            let slot = self.types.entry(param).or_default();
                            *slot = (*slot).max(t);
                        }
                    }
                }
            }
            for &(name, val) in &assignments {
                let t = self.infer(val);
                if t > self.ty(name) {
                    self.types.insert(name, t);
                }
            }
            for f in self.functions.keys().cloned().collect::<Vec<_>>() {
                let mut ret = Ty::Num;
                walk(self.functions[&f].body, |n| {
                    if n.kind() == "return_statement" {
                        if let Ok(expr) = first(n) {
                            ret = ret.max(self.infer(expr))
                        }
                    }
                });
                self.functions.get_mut(&f).unwrap().ret = ret;
            }
        }
        Ok(())
    }
    fn constructor(&self, n: N) -> bool {
        n.kind() == "array"
            || n.kind() == "call_expression"
                && n.child_by_field_name("function")
                    .is_some_and(|f| self.text(f) == "array")
    }
    pub(super) fn infer(&self, n: N) -> Ty {
        match n.kind() {
            "identifier" => self.ty(self.text(n)),
            "array" => children(n)
                .into_iter()
                .map(|item| self.infer(item))
                .max()
                .unwrap_or_default()
                .container(),
            "call_expression" => match n.child_by_field_name("function").map(|f| self.text(f)) {
                Some("array") => Ty::Array,
                Some(f) => self.functions.get(f).map_or(Ty::Num, |f| f.ret),
                _ => Ty::Num,
            },
            "subscript_expression" => self
                .infer(n.child_by_field_name("object").unwrap())
                .element(),
            _ => Ty::Num,
        }
    }
}
