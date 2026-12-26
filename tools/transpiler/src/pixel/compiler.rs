//! Translate only the pattern body, never the canvas compatibility shim.
use super::{builtins, Result};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
use tree_sitter::{Node, Parser};
type N<'a> = Node<'a>;

fn children(n: N) -> Vec<N> {
    let mut c = n.walk();
    n.named_children(&mut c)
        .filter(|x| x.kind() != "comment")
        .collect()
}
fn field<'a>(n: N<'a>, key: &str) -> Result<N<'a>> {
    n.child_by_field_name(key)
        .ok_or_else(|| format!("{} lacks {key}", n.kind()))
}
fn first(n: N) -> Result<N> {
    children(n)
        .first()
        .copied()
        .ok_or_else(|| format!("missing child in {}", n.kind()))
}
fn walk<'a>(n: N<'a>, mut visit: impl FnMut(N<'a>)) {
    let mut c = n.walk();
    loop {
        let item = c.node();
        if item.is_named() {
            visit(item)
        }
        if c.goto_first_child() {
            continue;
        }
        while !c.goto_next_sibling() {
            if !c.goto_parent() {
                return;
            }
        }
    }
}
fn is_statement(lhs: N) -> bool {
    lhs.parent().is_some_and(|p| {
        p.kind() == "variable_declarator"
            || p.parent()
                .is_some_and(|n| n.kind() == "expression_statement")
    })
}
fn ident(name: &str) -> Result<&str> {
    if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
        Err(format!("unsupported identifier {name:.32}"))
    } else {
        Ok(name)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
enum Ty {
    #[default]
    Num,
    Array,
    Grid,
    Volume,
    Tensor,
}
impl Ty {
    fn rust(self) -> &'static str {
        match self {
            Self::Num => "f64",
            Self::Array => "Buffer",
            Self::Grid => "Grid",
            Self::Volume => "Volume",
            Self::Tensor => "Tensor",
        }
    }
    fn zero(self) -> &'static str {
        if self == Self::Num {
            "f64::NAN"
        } else {
            "Default::default()"
        }
    }
    fn element(self) -> Self {
        match self {
            Self::Grid => Self::Array,
            Self::Volume => Self::Grid,
            Self::Tensor => Self::Volume,
            _ => Self::Num,
        }
    }
    fn container(self) -> Self {
        match self {
            Self::Num => Self::Array,
            Self::Array => Self::Grid,
            Self::Grid => Self::Volume,
            _ => Self::Tensor,
        }
    }
}
struct FnDef<'a> {
    args: Vec<&'a str>,
    body: N<'a>,
    ret: Ty,
}
struct Compiler<'a> {
    src: &'a str,
    globals: Set<&'a str>,
    types: Map<&'a str, Ty>,
    functions: Map<String, FnDef<'a>>,
    locals: Set<&'a str>,
    clock: bool,
    callbacks: Map<usize, usize>,
    tables: Map<&'a str, Vec<String>>,
    selectors: Map<&'a str, &'a str>,
    calls: Map<String, Set<String>>,
    current: String,
}

mod analysis;
mod emit;
mod expressions;
mod scope;
mod statements;
use scope::scope_bindings;

pub(super) fn compile(source: &str, audio: bool, helpers: bool) -> Result<(String, bool)> {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_javascript::LANGUAGE.into())
        .map_err(|e| e.to_string())?;
    let tree = parser.parse(source, None).ok_or("parse failure")?;
    let scoped = scope_bindings(source, tree.root_node());
    let source = scoped.as_str();
    let tree = parser.parse(source, None).ok_or("parse failure")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("invalid JavaScript syntax".into());
    }
    let mut c = Compiler {
        src: source,
        globals: Set::new(),
        types: Map::new(),
        functions: Map::new(),
        locals: Set::new(),
        clock: false,
        callbacks: Map::new(),
        tables: Map::new(),
        selectors: Map::new(),
        calls: Map::new(),
        current: "<init>".into(),
    };
    c.collect(root)?;
    if audio {
        c.globals.extend([
            "frequencyData",
            "energyAverage",
            "maxFrequencyMagnitude",
            "maxFrequency",
        ]);
        c.types.insert("frequencyData", Ty::Array);
    }
    if helpers {
        c.globals.extend(["livecount", "secondcolor", "timer"]);
    }
    c.emit(root, audio, helpers)
}

impl<'a> Compiler<'a> {
    fn text(&self, n: N) -> &'a str {
        &self.src[n.byte_range()]
    }
    fn name(&self, n: N) -> Result<&'a str> {
        if n.kind() != "identifier" {
            return Err(format!("expected identifier not {}", n.kind()));
        }
        ident(self.text(n))
    }
    fn ty(&self, name: &str) -> Ty {
        self.types.get(name).copied().unwrap_or_default()
    }
    fn place(&self, name: &str) -> Result<String> {
        ident(name)?;
        if self.locals.contains(name) {
            Ok(format!("v_{name}"))
        } else if self.globals.contains(name) {
            Ok(format!("self.v_{name}"))
        } else {
            Err(format!("unresolved binding {name}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_external_code_and_recursion() {
        for body in [
            "eval('x')",
            "window[k]",
            "fn()",
            "while(x)continue",
            "return render(1)",
            "fetch('x')",
        ] {
            assert!(
                compile(&format!("function render(i){{{body}}}"), false, false).is_err(),
                "{body}"
            );
        }
    }
    #[test]
    fn guarded_recursion_never_permits_indirect_cycles() {
        for name in ["fractal", "emix"] {
            let js=format!("function {name}(x){{if(x>0)return {name}(x-1);return x}}function render(i){{hsv({name}(i),1,1)}}");
            let (code, _) = compile(&js, false, false).unwrap();
            assert!(code.contains("self.depth>=16 || self.fuel==0"));
            assert!(code.contains("self.depth-=1"));
            let cycle = format!(
                "function {name}(x){{return render(x)}}function render(i){{return {name}(i)}}"
            );
            assert!(compile(&cycle, false, false).is_err());
        }
    }
    #[test]
    fn ternary_callbacks_are_limited_to_known_functions() {
        let js="function a(i){return i}function b(i){return 1-i}var pick=pixelCount?a:b;function render(i){hsv(pick(i),1,1)}";
        assert!(compile(js, false, false).is_ok());
        assert!(compile(&js.replace("?a:b", "?a:window.unknown"), false, false).is_err());
    }
    #[test]
    fn typed_numeric_state_and_buffer_access() {
        let (source,_)=compile("var a=array(pixelCount);function beforeRender(dt){for(i=0;i<pixelCount;i++)a[i]+=dt} function render(i){hsv(time(.1),1,a[i])}",false,false).unwrap();
        assert!(source.contains("v_a:Buffer") && source.contains("self.pb.time"));
    }

    #[test]
    fn init_is_not_a_privileged_user_function() {
        for js in [
            "function init(){return init()} function render(i){init()}",
            "function init(){f()}function f(){init()} function render(i){init()}",
        ] {
            assert!(compile(js, false, false).is_err());
        }
    }
}

#[test]
fn literal_calls_and_static_buffer_writes_do_not_need_temporary_blocks() {
    let (code,_)=compile("var a=array(4);function put(i,v){a[i]=v} put(1,0x24);a[2]=7;function render(i){hsv(a[i],1,1)}",false,false).unwrap();
    assert!(code.contains("self.f_put(1.0,36.0)"));
    assert!(code.contains(".set(2.0,7.0)"));
}

#[test]
fn nested_calls_still_evaluate_nonliteral_arguments_once_in_order() {
    let (code,_)=compile("function next(x){return x+1}function put(i,v,w){return i+v+w}function render(i){hsv(put(next(1),5,next(2)),1,1)}",false,false).unwrap();
    assert_eq!(code.matches("self.f_next(").count(), 2);
    assert!(code.find("self.f_next(1.0)").unwrap() < code.find("self.f_next(2.0)").unwrap());
    assert!(code.contains("self.f_put(arg_0,5.0,arg_2)"));
}

#[test]
fn shared_font_only_matches_the_complete_unchanged_table() {
    let mut js =
        "function storeCharacter(n,a,b,c,d,e,f,g,h){return n+a} function render(i){hsv(i,1,1)}\n"
            .to_owned();
    for (i, row) in super::ascii::GLYPHS.iter().enumerate() {
        js += &format!(
            "storeCharacter({},{});\n",
            i + 32,
            row.map(|v| v.to_string()).join(",")
        );
    }
    let lower = |s: &str| compile(s, false, false).unwrap().0;
    assert!(lower(&js).contains("ascii::GLYPHS"));
    assert!(
        !lower(&js.replacen("storeCharacter(32,0", "storeCharacter(32,1", 1))
            .contains("ascii::GLYPHS")
    );
}
