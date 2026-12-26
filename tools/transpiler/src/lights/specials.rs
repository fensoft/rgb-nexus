//! Revisions that depend on the precise compatibility host lifecycle.
use tree_sitter::Node;
mod rectangles;
fn binding<'a>(root: Node<'_>, source: &'a str, key: &str) -> Option<&'a str> {
    let mut walk = root.walk();
    for stmt in root.named_children(&mut walk) {
        let Some(decl) = stmt.named_child(0) else {
            continue;
        };
        if decl.kind() == "variable_declarator"
            && &source[decl.child_by_field_name("name")?.byte_range()] == key
        {
            return Some(&source[decl.child_by_field_name("value")?.byte_range()]);
        }
    }
    None
}
pub(super) fn lower(id: &str, source: &str, root: Node<'_>) -> Option<String> {
    match id {
        "cf90a7b5" => rectangles::lower(source, root),
        "24b3ee37" => Some(part!("specials/xmas.rs").into()),
        "c10ef760" => Some(part!("specials/clock.rs").into()),
        "12ec5bde" => {
            // A new instance is created on settings changes. This revision
            // also has identical saved and initial accents, so no tween.
            let value = binding(root, source, "savedAccent")?;
            if value != binding(root, source, "previousAccent")? {
                return None;
            }
            let accent = serde_json::from_str::<String>(value).ok()?;
            Some(format!(
                "const ACCENT:&str={accent:?};\n{}",
                part!("specials/windows.rs")
            ))
        }
        "2e62bed2" => {
            let initial = binding(root, source, "gMatrix")?;
            let columns: Vec<Vec<[f64; 3]>> =
                serde_json::from_str(binding(root, source, initial)?).ok()?;
            let mut out = String::from("const COLUMNS:&[&[[f64;3]]]=&[");
            for col in columns {
                out += &format!("&{col:?},");
            }
            out += "];\n";
            out += part!("specials/users.rs");
            Some(out)
        }
        _ => None,
    }
}
