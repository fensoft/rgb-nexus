//! Preserve assignment values, loop increments, continue and local returns.
use super::*;

impl<'a> Compiler<'a> {
    pub(super) fn assign(&mut self, lhs: N<'a>, rhs: N<'a>, op: &str) -> Result<String> {
        let combine = |old: &str, value: String| -> Result<String> {
            if op == "=" {
                Ok(value)
            } else {
                builtins::binary(op.trim_end_matches('='), old, &value)
                    .ok_or_else(|| format!("unsupported assignment {op}"))
            }
        };
        if lhs.kind() == "identifier" {
            let name = self.name(lhs)?;
            if matches!(rhs.kind(), "arrow_function" | "function_expression") {
                return Ok("0.0".into());
            }
            if self.tables.contains_key(name) && rhs.kind() == "array" {
                let numbers = (0..children(rhs).len())
                    .map(|i| format!("{i}.0"))
                    .collect::<Vec<_>>()
                    .join(",");
                return Ok(format!(
                    "({{{}=Buffer::from_vec(vec![{numbers}]);0.0}})",
                    self.place(name)?
                ));
            }
            let place = self.place(name)?;
            let ty = self.ty(name);
            let value = combine(&place, self.expr(rhs, ty)?)?;
            if is_statement(lhs) {
                return Ok(format!("{place} = {value}"));
            }
            let result = if ty == Ty::Num {
                place.clone()
            } else {
                format!("{place}.clone()")
            };
            Ok(format!("({{{place}={value};{result}}})"))
        } else if lhs.kind() == "subscript_expression" {
            let obj = field(lhs, "object")?;
            let ty = self.infer(obj);
            if ty == Ty::Num || (ty == Ty::Grid && op != "=") {
                return Err(format!(
                    "unknown indexed assignment in {}: {} {op}",
                    self.current,
                    self.text(lhs)
                ));
            }
            let buf = self.expr(obj, ty)?;
            let key = field(lhs, "index")?;
            let index = self.expr(key, Ty::Num)?;
            let value = if let Some(tag) = self.callbacks.get(&rhs.start_byte()) {
                format!("{tag}.0")
            } else {
                combine("buf.get(key)", self.expr(rhs, ty.element())?)?
            };
            if op == "="
                && key.kind() == "number"
                && (rhs.kind() == "number" || self.callbacks.contains_key(&rhs.start_byte()))
            {
                return Ok(format!("({buf}).set({index},{value})"));
            }
            Ok(format!(
                "({{let buf={buf};let key={index};let val={value};buf.set(key,val)}})"
            ))
        } else {
            Err(format!("unsupported assignment target {}", lhs.kind()))
        }
    }

    pub(super) fn stmt(&mut self, n: N<'a>, ret: Ty) -> Result<String> {
        let mut code = String::new();
        match n.kind() {
            "statement_block" | "else_clause" => {
                for item in children(n) {
                    code += &self.stmt(item, ret)?;
                }
            }
            "empty_statement" | "comment" | "function_declaration" => {}
            "expression_statement" => {
                let item = first(n)?;
                let value = self.expr(item, self.infer(item))?;
                if matches!(
                    item.kind(),
                    "assignment_expression" | "augmented_assignment_expression"
                ) && field(item, "left")?.kind() == "identifier"
                {
                    code += &format!("{value};\n");
                } else {
                    code += &format!("let _={value};\n");
                }
            }
            "variable_declaration" | "lexical_declaration" => {
                for decl in children(n) {
                    if let Some(v) = decl.child_by_field_name("value") {
                        code += &format!("{};\n", self.assign(field(decl, "name")?, v, "=")?);
                    }
                }
            }
            "if_statement" => {
                let cond = self.expr(field(n, "condition")?, Ty::Num)?;
                let yes = self.stmt(field(n, "consequence")?, ret)?;
                code += &format!("if pb::truth({cond}) {{\n{yes}}}");
                if let Some(no) = n.child_by_field_name("alternative") {
                    code += &format!("else{{\n{}}}", self.stmt(no, ret)?);
                }
                code += "\n";
            }
            "for_statement" | "while_statement" => {
                if let Some(init) = n.child_by_field_name("initializer") {
                    if init.kind().ends_with("declaration") {
                        code += &self.stmt(init, ret)?;
                    } else if init.kind() != "empty_statement" {
                        code += &format!("let _={};\n", self.expr(init, Ty::Num)?);
                    }
                }
                let cond = self.expr(field(n, "condition")?, Ty::Num)?;
                let body = self.stmt(field(n, "body")?, ret)?;
                code += "{let mut initial=true;while self.fuel>0 {self.fuel-=1;\n";
                if let Some(incr) = n.child_by_field_name("increment") {
                    code += &format!(
                        "if !initial{{let _={};}}initial=false;\n",
                        self.expr(incr, Ty::Num)?
                    );
                }
                code += &format!("if !pb::truth({cond}){{break;}}\n{body}}}}}\n");
            }
            "return_statement" => {
                let v = if let Ok(val) = first(n) {
                    self.expr(val, ret)?
                } else {
                    ret.zero().into()
                };
                code += &format!("return {v};\n");
            }
            "continue_statement" => code += "continue;\n",
            "break_statement" => code += "break;\n",
            _ => return Err(format!("unsupported statement {}", n.kind())),
        }
        Ok(code)
    }
}
