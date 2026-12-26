//! Numeric operators and intrinsics from pixelblaze.js and pixel_helpers.js.
//! The caller supplies already-lowered Rust expressions, never source text.

fn boolean(condition: &str) -> String {
    format!("(if {condition} {{ 1.0 }} else {{ 0.0 }})")
}

pub(super) fn unary(op: &str, a: &str) -> Option<String> {
    Some(match op {
        "+" => format!("({a})"),
        "-" => format!("(-({a}))"),
        "!" => boolean(&format!("!pb::truth({a})")),
        "~" => format!("f64::from(!pb::int({a}))"),
        _ => return None,
    })
}

pub(super) fn binary(op: &str, a: &str, b: &str) -> Option<String> {
    Some(match op {
        "+" | "-" | "*" | "/" | "%" => format!("(({a}) {op} ({b}))"),
        "**" => power(a, b),
        "==" | "===" => boolean(&format!("({a}) == ({b})")),
        "!=" | "!==" => boolean(&format!("({a}) != ({b})")),
        "<" | "<=" | ">" | ">=" => boolean(&format!("({a}) {op} ({b})")),
        // JS returns one of the operands (not a boolean). Bind the first
        // once and keep the second inside the selected branch.
        "&&" | "||" => {
            let not = if op == "||" { "!" } else { "" };
            format!("({{ let __lhs = {a}; if {not}pb::truth(__lhs) {{ {b} }} else {{ __lhs }} }})")
        }
        "&" | "|" | "^" => format!("f64::from(pb::int({a}) {op} pb::int({b}))"),
        // wrapping_shl/shr masks the shift count to five bits, as JS does.
        "<<" => format!("f64::from(pb::int({a}).wrapping_shl(pb::int({b}) as u32))"),
        ">>" => format!("f64::from(pb::int({a}).wrapping_shr(pb::int({b}) as u32))"),
        ">>>" => format!("f64::from((pb::int({a}) as u32).wrapping_shr(pb::int({b}) as u32))"),
        _ => return None,
    })
}

fn power(a: &str, b: &str) -> String {
    // Unlike powf, JS does not return 1 for 1 ** NaN or (±1) ** Infinity.
    format!("({{ let (__x, __y): (f64, f64) = ({a}, {b}); if __x.abs() == 1.0 && !__y.is_finite() {{ f64::NAN }} else {{ pow(__x, __y) }} }})")
}

fn variadic(name: &str, args: &[String]) -> String {
    let (function, identity) = match name {
        "min" => ("min", "f64::INFINITY"),
        "max" => ("max", "f64::NEG_INFINITY"),
        _ => ("hypot", "0.0"),
    };
    let Some((first, rest)) = args.split_first() else {
        return identity.into();
    };
    let initial = if function == "hypot" && rest.is_empty() {
        format!("abs({first})")
    } else {
        first.clone()
    };
    rest.iter()
        .fold(initial, |a, b| format!("{function}({a}, {b})"))
}

pub(super) fn call(name: &str, args: &[String]) -> Option<String> {
    // Only the Math imports from the compatibility layer have both forms.
    // In particular Math.random() and random(n) have different semantics.
    let math = name.strip_prefix("Math.").unwrap_or(name);
    let (target, arity) = match math {
        "min" | "max" | "hypot" => return Some(variadic(math, args)),
        "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "abs" | "sqrt" | "floor" | "ceil"
        | "exp" | "log2" | "trunc" => (format!("f64::{math}"), 1),
        "log" => ("f64::ln".into(), 1),
        "atan2" => ("atan2".into(), 2),
        "round" => ("pb::round".into(), 1),
        "pow" => ("pow".into(), 2),
        "sign" => ("sign".into(), 1),
        _ => {
            let spec = match name {
                "Math.random" => ("self.pb.random", 0),
                "Math.imul" => ("imul", 2),
                "hypot3" => return Some(variadic("hypot", args)),
                "wave" => ("wave", 1),
                "mod" => ("pb::modulo", 2),
                "frac" => ("pb::frac", 1),
                "triangle" => ("pb::triangle", 1),
                "square" => ("pb::square", 2),
                "mix" => ("pb::mix", 3),
                "smoothstep" => ("pb::smoothstep", 3),
                "clamp" => ("pb::clamp", 3),
                "time" => ("self.pb.time", 1),
                "buttonPressed" => ("self.pb.button_pressed", 0),
                "random" => ("self.pb.random", 1),
                "prng" => ("self.pb.prng", 1),
                "prngSeed" => ("self.pb.prng_seed", 1),
                "setPerlinWrap" => ("self.pb.set_perlin_wrap", 3),
                "perlin" => ("self.pb.perlin", 3),
                "perlinFbm" => ("self.pb.perlin_fbm", 6),
                "perlinRidge" => ("self.pb.perlin_ridge", 7),
                "perlinTurbulence" => ("self.pb.perlin_turbulence", 6),
                "resetTransform" => ("self.pb.reset_transform", 0),
                "translate" => ("self.pb.translate", 2),
                "rotateX" => ("self.pb.rotate_x", 1),
                "rotateY" => ("self.pb.rotate_y", 1),
                "rotate" | "rotateZ" => ("self.pb.rotate", 1),
                "scale" => ("self.pb.scale", 2),
                "translate3D" => ("self.pb.translate3d", 3),
                "scale3D" => ("self.pb.scale3d", 3),
                "rgb" => ("self.pb.rgb", 3),
                "hsv" => ("self.pb.hsv", 3),
                "paint" => ("self.pb.paint", 2),
                _ => return None,
            };
            (spec.0.to_owned(), spec.1)
        }
    };

    // JS evaluates arguments once, in order, even those it ignores. A
    // tuple also avoids borrowing the receiver before a nested mutable call.
    let capture = args.len() > arity
        || (matches!(name, "scale" | "scale3D") && args.len() == 1)
        || (target.starts_with("self.pb.") && args.iter().any(|a| a.contains("self.")));
    let mut values: Vec<String> = if capture {
        (0..args.len()).map(|i| format!("__arg{i}")).collect()
    } else {
        args.to_vec()
    };
    let mut prefix = String::new();
    if capture {
        prefix = format!("let ({},) = ({},); ", values.join(", "), args.join(", "));
    }
    values.truncate(arity);
    while values.len() < arity {
        let default = match (name, values.len()) {
            ("square", 1) => "0.5",
            ("clamp", 1) | ("perlin", 1 | 2) => "0.0",
            ("clamp", 2) | ("paint", 1) | ("prng", 0) => "1.0",
            ("scale" | "scale3D", 1) => &values[0],
            _ => "f64::NAN",
        };
        values.push(default.to_owned());
    }
    if name == "Math.random" {
        values.push("1.0".into());
    }
    let code = match target.as_str() {
        "pow" => power(&values[0], &values[1]),
        "imul" => format!(
            "f64::from(pb::int({}).wrapping_mul(pb::int({})))",
            values[0], values[1]
        ),
        // JS preserves signed zero; Rust's signum returns ±1 for ±0.
        "sign" => format!(
            "({{ let __v: f64 = {}; if __v == 0.0 {{ __v }} else {{ __v.signum() }} }})",
            values[0]
        ),
        _ => format!("{target}({})", values.join(", ")),
    };
    if matches!(
        name,
        "prngSeed"
            | "setPerlinWrap"
            | "resetTransform"
            | "translate"
            | "rotate"
            | "rotateZ"
            | "scale"
            | "translate3D"
            | "scale3D"
            | "rgb"
            | "hsv"
            | "paint"
    ) {
        Some(format!("({{ {prefix}{code}; f64::NAN }})"))
    } else if capture {
        Some(format!("({{ {prefix}{code} }})"))
    } else {
        Some(code)
    }
}
#[cfg(test)]
mod tests {
    use super::{binary, call, unary};

    fn emit(name: &str, args: &[&str]) -> String {
        call(
            name,
            &args.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        )
        .unwrap()
    }

    #[test]
    fn only_known_operators_and_callees_are_accepted() {
        for name in [
            "std::process::exit",
            "Math.wave",
            "Math.random.value",
            "array",
            "eval",
            "()",
        ] {
            assert!(call(name, &[]).is_none());
        }
        assert!(binary("+; unreachable!()", "a", "b").is_none());
        assert!(unary("delete", "a").is_none());
    }

    #[test]
    fn defaults_distinguish_math_and_pixelblaze_functions() {
        assert_eq!(emit("Math.sin", &["a"]), emit("sin", &["a"]));
        assert_eq!(emit("clamp", &["a"]), emit("clamp", &["a", "0.0", "1.0"]));
        assert_eq!(emit("square", &["a"]), emit("square", &["a", "0.5"]));
        assert_eq!(emit("prng", &[]), emit("prng", &["1.0"]));
        assert_eq!(emit("Math.random", &[]), emit("random", &["1.0"]));
        assert_ne!(emit("random", &[]), emit("Math.random", &[]));
        assert_eq!(emit("perlin", &["x"]), emit("perlin", &["x", "0.0", "0.0"]));
        assert_eq!(emit("min", &[]), "f64::INFINITY");
        assert_eq!(emit("max", &[]), "f64::NEG_INFINITY");
    }

    #[test]
    fn evaluates_side_effects_once_in_argument_order() {
        for code in [
            emit("scale", &["first()"]),
            emit("sin", &["first()", "second()"]),
            emit("rgb", &["first()", "second()", "third()", "extra()"]),
            binary("&&", "first()", "second()").unwrap(),
            binary("||", "first()", "second()").unwrap(),
        ] {
            assert_eq!(code.matches("first()").count(), 1, "{code}");
            if code.contains("second()") {
                assert!(code.find("first()") < code.find("second()"), "{code}");
            }
        }
        assert!(emit("sin", &["first()", "second()"]).contains("second()"));
        assert!(emit("rgb", &["a", "b", "c", "extra()"]).contains("extra()"));
    }
}
