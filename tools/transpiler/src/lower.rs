//! Translate the numeric subset used by the pack catalog. Only validated AST
//! nodes reach the emitter; in particular this is not a JS source rewriter.
use std::collections::HashMap;
use tree_sitter::{Node, Parser};

type Result<T> = std::result::Result<T, String>;
type FrameValues = Vec<(String, String)>;

#[cfg(test)]
pub fn lower(recipe: &str) -> Result<String> {
    translate(recipe, false).map(|(body, _)| body)
}

pub fn lower_optimized(recipe: &str) -> Result<(String, FrameValues)> {
    translate(recipe, true)
}

fn translate(recipe: &str, optimize: bool) -> Result<(String, FrameValues)> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_javascript::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let tree = parser.parse(recipe, None).ok_or("could not parse recipe")?;
    let root = tree.root_node();
    if root.has_error() || root.named_child_count() == 0 {
        return Err("invalid or empty JavaScript recipe".into());
    }
    let mut emitter = Emitter {
        source: recipe,
        optimize,
        frame: vec![],
        locals: HashMap::new(),
        helpers: HashMap::new(),
    };
    let mut body = String::new();
    let statements = children(root);
    // JS function declarations are hoisted. Inline a pure, parameterless
    // helper's sole return expression at each call site.
    for &node in &statements {
        if node.kind() == "function_declaration" {
            emitter.helper(node)?;
        }
    }
    for node in statements {
        if node.kind() != "function_declaration" {
            body.push_str(&emitter.statement(node)?);
        }
    }
    if body.is_empty() {
        return Err("recipe contains no statements".into());
    }
    Ok((body, emitter.frame))
}

fn field<'a>(node: Node<'a>, name: &str) -> Result<Node<'a>> {
    node.child_by_field_name(name)
        .ok_or_else(|| format!("expected {name} in {}", node.kind()))
}

fn children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}

fn only_child(node: Node<'_>) -> Result<Node<'_>> {
    match children(node).as_slice() {
        [child] => Ok(*child),
        _ => Err(format!("expected one child in {}", node.kind())),
    }
}

// Comparisons produce booleans. Keep that distinction through parentheses:
// JS strict equality never coerces a boolean to a number.
struct Expr {
    code: String,
    boolean: bool,
}

impl Expr {
    fn number(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            boolean: false,
        }
    }

    fn numeric(self) -> String {
        if self.boolean {
            format!("f64::from(u8::from({}))", self.code)
        } else {
            self.code
        }
    }

    fn condition(self) -> String {
        if self.boolean {
            self.code
        } else {
            // Both signs of zero and NaN are false.
            format!("abs({}) > 0.0", self.code)
        }
    }
}

fn input(name: &str) -> bool {
    matches!(
        name,
        "x" | "y"
            | "u"
            | "v"
            | "a"
            | "r"
            | "z"
            | "q"
            | "col"
            | "row"
            | "i"
            | "seed"
            | "j"
            | "k"
            | "t"
            | "beat"
            | "sec"
            | "hueFx"
            | "f"
            | "bass"
            | "mid"
            | "high"
            | "level"
            | "TAU"
            | "PI"
            | "h"
            | "s"
            | "b"
    )
}

fn arity(name: &str) -> Option<usize> {
    match name {
        "abs" | "sin" | "cos" | "floor" | "sqrt" | "fract" | "tri" | "wave" | "clamp" | "rand"
        | "band" => Some(1),
        "min" | "max" | "pow" | "hypot" | "atan2" | "pulse" => Some(2),
        "noise" => Some(3),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Local {
    Value,
    Zero,
    Counter,
}

struct Emitter<'a> {
    source: &'a str,
    locals: HashMap<&'a str, Local>,
    helpers: HashMap<&'a str, String>,
    optimize: bool,
    frame: FrameValues,
}

impl<'a> Emitter<'a> {
    fn text(&self, node: Node<'_>) -> &'a str {
        &self.source[node.byte_range()]
    }

    fn new_name(&self, node: Node<'_>) -> Result<&'a str> {
        let name = self.text(node);
        if node.kind() != "identifier"
            || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || input(name)
            || arity(name).is_some()
            || matches!(name, "hist" | "Date")
            || self.locals.contains_key(name)
            || self.helpers.contains_key(name)
        {
            return Err(format!("invalid or shadowed recipe binding {name}"));
        }
        Ok(name)
    }

    fn helper(&mut self, node: Node<'_>) -> Result<()> {
        let name = self.new_name(field(node, "name")?)?;
        let ret = only_child(field(node, "body")?)?;
        if field(node, "parameters")?.named_child_count() != 0
            || ret.kind() != "return_statement"
            || node.child(0).is_none_or(|n| n.kind() != "function")
        {
            return Err("expected a synchronous, parameterless numeric helper".into());
        }
        let value = self.expr(only_child(ret)?)?;
        if value.boolean {
            return Err("expected a numeric helper result".into());
        }
        self.helpers.insert(name, format!("({})", value.code));
        Ok(())
    }

    fn statement(&mut self, node: Node<'_>) -> Result<String> {
        match node.kind() {
            "expression_statement" => {
                let assignment = only_child(node)?;
                let op = match assignment.kind() {
                    "assignment_expression" => "=",
                    "augmented_assignment_expression"
                        if field(assignment, "operator")?.kind() == "+=" =>
                    {
                        "+="
                    }
                    _ => return Err(format!("unsupported statement: {}", self.text(node))),
                };
                let name = self.text(field(assignment, "left")?);
                let target = match name {
                    "h" | "s" | "b" => name.to_owned(),
                    _ => match self.locals.get_mut(name) {
                        Some(value) if *value != Local::Counter => {
                            *value = Local::Value;
                            format!("local_{name}")
                        }
                        _ => return Err(format!("cannot assign to {name}")),
                    },
                };
                let rhs = self.expr(field(assignment, "right")?)?.numeric();
                Ok(format!("{target} {op} {rhs};\n"))
            }
            "lexical_declaration" if field(node, "kind")?.kind() == "let" => {
                let mut code = String::new();
                for decl in children(node) {
                    let name = self.new_name(field(decl, "name")?)?;
                    let init = field(decl, "value")?;
                    let value = self.expr(init)?;
                    if value.boolean {
                        return Err("expected a numeric local".into());
                    }
                    code.push_str(&format!("let mut local_{name} = {};\n", value.code));
                    self.locals.insert(
                        name,
                        if self.text(init) == "0" {
                            Local::Zero
                        } else {
                            Local::Value
                        },
                    );
                }
                Ok(code)
            }
            "if_statement" if node.child_by_field_name("alternative").is_none() => {
                let condition = self
                    .expr(only_child(field(node, "condition")?)?)?
                    .condition();
                let body = self.block(field(node, "consequence")?, None)?;
                Ok(format!("if {condition} {{\n{body}}}\n"))
            }
            "for_statement" | "while_statement" => self.bounded_loop(node),
            _ => Err(format!("unsupported recipe statement: {}", self.text(node))),
        }
    }

    fn block(&mut self, node: Node<'_>, final_increment: Option<&str>) -> Result<String> {
        if node.kind() != "statement_block" {
            return Err("expected a braced block".into());
        }
        let mut statements = children(node);
        if let Some(name) = final_increment {
            let last = statements.pop().ok_or("missing loop increment")?;
            self.check_increment(only_child(last)?, name)?;
        }
        let outer = self.locals.clone();
        let mut body = String::new();
        for statement in statements {
            body.push_str(&self.statement(statement)?);
        }
        // Declarations stay in this block; assignments to enclosing bindings
        // must still invalidate a proven zero initializer.
        self.locals.retain(|name, _| outer.contains_key(name));
        Ok(body)
    }

    fn check_increment(&self, node: Node<'_>, name: &str) -> Result<()> {
        if node.kind() != "update_expression"
            || field(node, "operator")?.kind() != "++"
            || self.text(field(node, "argument")?) != name
        {
            return Err(format!("expected increment of {name}"));
        }
        Ok(())
    }

    // Only monotone, zero-based loops with a literal upper bound are
    // supported. Do not emit an arbitrary JS while on the rendering thread.
    fn bounded_loop(&mut self, node: Node<'_>) -> Result<String> {
        let is_for = node.kind() == "for_statement";
        let condition = field(node, "condition")?;
        let test = if is_for {
            condition
        } else {
            only_child(condition)?
        };
        let bound = if field(test, "operator")?.kind() == "&&" {
            field(test, "left")?
        } else {
            test
        };
        let name = self.text(field(bound, "left")?);
        let limit = self
            .text(field(bound, "right")?)
            .parse::<u16>()
            .map_err(|_| "expected a literal loop bound")?;
        if field(bound, "operator")?.kind() != "<" || bound.kind() != "binary_expression" {
            return Err("expected a strict loop bound".into());
        }
        if is_for {
            let init = field(node, "initializer")?;
            let decl = only_child(init)?;
            if init.kind() != "lexical_declaration"
                || field(init, "kind")?.kind() != "let"
                || self.new_name(field(decl, "name")?)? != name
                || self.text(field(decl, "value")?) != "0"
                || bound != test
            {
                return Err("expected a zero-based for loop".into());
            }
            self.check_increment(field(node, "increment")?, name)?;
        } else if self.locals.get(name) != Some(&Local::Zero) {
            return Err("expected a zero-initialized counter".into());
        }
        self.locals.insert(name, Local::Counter);
        let condition = self.expr(test)?.condition();
        let body = self.block(field(node, "body")?, (!is_for).then_some(name))?;
        if is_for {
            self.locals.remove(name);
            Ok(format!(
                "for step in 0..{limit} {{\nlet local_{name} = f64::from(step);\n{body}}}\n"
            ))
        } else {
            self.locals.insert(name, Local::Value);
            Ok(format!(
                "while {condition} {{\n{body}local_{name} += 1.0;\n}}\n"
            ))
        }
    }

    fn expr(&mut self, node: Node<'_>) -> Result<Expr> {
        let text = self.text(node);
        match node.kind() {
            "number" => {
                let value = text
                    .parse::<f64>()
                    .map_err(|_| format!("unsupported number {text}"))?;
                if !value.is_finite() {
                    return Err("expected a finite number".into());
                }
                Ok(Expr::number(format!("{value:?}")))
            }
            "identifier" if input(text) => Ok(Expr::number(text)),
            "identifier" if self.locals.contains_key(text) => {
                Ok(Expr::number(format!("local_{text}")))
            }
            "parenthesized_expression" => {
                let mut value = self.expr(only_child(node)?)?;
                value.code = format!("({})", value.code);
                Ok(value)
            }
            "unary_expression" => {
                let value = self.expr(field(node, "argument")?)?.numeric();
                match field(node, "operator")?.kind() {
                    "+" => Ok(Expr::number(value)),
                    "-" => Ok(Expr::number(format!("-{value}"))),
                    _ => Err(format!("unsupported unary expression: {text}")),
                }
            }
            "binary_expression" => self.binary(node),
            "ternary_expression" => {
                let condition = self.expr(field(node, "condition")?)?.condition();
                let yes = self.expr(field(node, "consequence")?)?;
                let no = self.expr(field(node, "alternative")?)?;
                if yes.boolean != no.boolean {
                    return Err("mixed-type conditional".into());
                }
                Ok(Expr {
                    code: format!("if {condition} {{ {} }} else {{ {} }}", yes.code, no.code),
                    boolean: yes.boolean,
                })
            }
            "call_expression" => self.call(node),
            "subscript_expression" => self.index(node),
            _ => Err(format!("unsupported recipe expression: {text}")),
        }
    }

    fn binary(&mut self, node: Node<'_>) -> Result<Expr> {
        let op = field(node, "operator")?.kind();
        let left = field(node, "left")?;
        let right = field(node, "right")?;
        if op == "/" && self.text(left) == "new Date().getMinutes()" && self.text(right) == "60" {
            return Ok(Expr::number("minute"));
        }
        let a = self.expr(left)?;
        let b = self.expr(right)?;
        let code = match op {
            "**" => {
                return Ok(Expr::number(format!(
                    "pow({}, {})",
                    a.numeric(),
                    b.numeric()
                )))
            }
            "+" | "-" | "*" | "/" | "%" => {
                return Ok(Expr::number(format!(
                    "{} {op} {}",
                    a.numeric(),
                    b.numeric()
                )))
            }
            "<" | ">" | "<=" | ">=" => format!("{} {op} {}", a.numeric(), b.numeric()),
            "===" if a.boolean != b.boolean => "false".to_owned(),
            "===" if a.boolean => format!("({}) == ({})", a.code, b.code),
            "===" => format!("{} == {}", a.code, b.code),
            "&&" | "||" if a.boolean && b.boolean => format!("{} {op} {}", a.code, b.code),
            _ => return Err(format!("unsupported operator: {op}")),
        };
        Ok(Expr {
            code,
            boolean: true,
        })
    }

    // Never lift a point-, history- or local-dependent call. Inspect the
    // entire subtree first so a lifted expression never refers to frame_N.
    fn frame_only(&self, node: Node<'_>) -> bool {
        match node.kind() {
            "number" => true,
            "identifier" => matches!(
                self.text(node),
                "t" | "k" | "beat" | "sec" | "level" | "bass" | "mid" | "high" | "hueFx"
            ),
            "call_expression" => {
                let Ok(fun) = field(node, "function") else {
                    return false;
                };
                let name = self.text(fun);
                arity(name).is_some()
                    && name != "band"
                    && field(node, "arguments")
                        .is_ok_and(|args| children(args).iter().all(|n| self.frame_only(*n)))
            }
            "unary_expression"
            | "binary_expression"
            | "parenthesized_expression"
            | "ternary_expression" => children(node).iter().all(|n| self.frame_only(*n)),
            _ => false,
        }
    }

    fn call(&mut self, node: Node<'_>) -> Result<Expr> {
        let fun = field(node, "function")?;
        let args = field(node, "arguments")?;
        if fun.kind() != "identifier" || args.kind() != "arguments" || node.named_child_count() != 2
        {
            return Err(format!("unsupported call: {}", self.text(node)));
        }
        let name = self.text(fun);
        if let Some(value) = self.helpers.get(name) {
            if args.named_child_count() == 0 {
                return Ok(Expr::number(value.clone()));
            }
        }
        let arity = arity(name).ok_or_else(|| format!("unknown function: {name}"))?;
        let lift = self.optimize && self.frame_only(node);
        let optimize = self.optimize;
        self.optimize &= !lift;
        let mut values = children(args)
            .into_iter()
            .map(|arg| self.expr(arg).map(Expr::numeric))
            .collect::<Result<Vec<_>>>()?;
        self.optimize = optimize;
        if name == "pulse" && values.len() == 1 {
            values.push("0.1".into());
        }
        if values.len() != arity {
            return Err(format!("wrong argument count for {name}"));
        }
        let code = format!("{name}({})", values.join(", "));
        if !lift {
            return Ok(Expr::number(code));
        }
        if let Some((id, _)) = self.frame.iter().find(|(_, value)| *value == code) {
            return Ok(Expr::number(id.clone()));
        }
        let id = format!("frame_{}", self.frame.len());
        self.frame.push((id.clone(), code));
        Ok(Expr::number(id))
    }

    fn index(&mut self, node: Node<'_>) -> Result<Expr> {
        if node.named_child_count() != 2 {
            return Err("expected a direct index expression".into());
        }
        let object = field(node, "object")?;
        let index = self.expr(field(node, "index")?)?.numeric();
        let array = match object.kind() {
            "identifier" if self.text(object) == "hist" => "hist".to_owned(),
            "array" if object.child_count() == 2 * object.named_child_count() + 1 => {
                let values = children(object)
                    .into_iter()
                    .map(|n| self.expr(n).map(Expr::numeric))
                    .collect::<Result<Vec<_>>>()?;
                format!("[{}]", values.join(", "))
            }
            "string" => {
                let text = self.text(object);
                let digits = &text[1..text.len() - 1];
                if !digits.bytes().all(|d| d.is_ascii_digit()) {
                    return Err("expected a digit string".into());
                }
                let values = digits.chars().map(|c| format!("{c}.0")).collect::<Vec<_>>();
                format!("[{}]", values.join(", "))
            }
            _ => return Err(format!("unsupported indexed value: {}", self.text(object))),
        };
        Ok(Expr::number(format!(
            "{array}.get(({index}) as usize).copied().unwrap_or(f64::NAN)"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::{lower, lower_optimized};

    #[test]
    fn rejects_syntax_outside_the_recipe_language() {
        for recipe in [
            "b=;",
            "b=unknown",
            "b=process.exit()",
            "b=sin(1,2)",
            "h+=eval('x')",
            "b=hist.constructor",
            "x=0",
            "while(1){b=1}",
            "let n=0;while(n<2){n=0}",
            "function recur(){return recur()}b=recur()",
            "b=[1,,2][1]",
            "b=hist?.[0]",
            "if(x<1){let hidden=1}b=hidden",
            "let n=0;while(n<100){n=0;n++}",
            "for(let n=0;n<3;n++){n=1}",
            "let n=0;for(let p=0;p<2;p++){n=-1}while(n<4){n++}",
            "let Date=0;b=new Date().getMinutes()/60",
        ] {
            assert!(lower(recipe).is_err(), "unexpectedly accepted {recipe}");
        }
    }

    #[test]
    fn lowers_pack_constructs() {
        for recipe in [
            "b=+(x>.5)===(fract(t*4)>.5)?1:.06",
            "s=+(j<.92);b=s?.36:1",
            "b=+('0101'[floor(fract(t)*4)])",
            "h+=mixHue();function mixHue(){return .3*wave(q+t)+.5*wave(q*3-t)}",
            "b=0;for(let n=0;n<8;n++){if(n>b){b=n}}",
            "let n=0;while(n<18&&x<4){n++}b=n",
            "b=new Date().getMinutes()/60",
        ] {
            assert!(!lower(recipe).unwrap().is_empty(), "{recipe}");
        }
    }
    #[test]
    fn frame_calls_are_maximal_independent_and_reused() {
        let (body, frame) = lower_optimized(
            "b=pulse(x-wave(t+sin(beat)),.1)+wave(t+sin(beat));h+=noise(q,t,level)",
        )
        .unwrap();
        assert_eq!(frame.len(), 1);
        let (name, init) = &frame[0];
        assert_eq!(body.matches(name.as_str()).count(), 2);
        assert!(init.contains("wave(") && init.contains("sin("));
        assert!(!init.contains("frame_"));
    }
}
