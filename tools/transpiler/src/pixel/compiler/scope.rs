//! Lexical resolution for functions and lambda parameters.
use super::*;
// Disambiguate local bindings before inferring array shapes. For example
// 'angle' may be a scalar function parameter and a global buffer.
pub(super) fn scope_bindings(src: &str, root: N) -> String {
    let mut names: Map<usize, Set<&str>> = Map::new();
    let mut ids = vec![];
    walk(root, |node| {
        if node.kind() != "identifier" {
            return;
        }
        let mut scopes = vec![];
        let mut p = node.parent();
        while let Some(n) = p {
            if matches!(
                n.kind(),
                "function_declaration" | "function_expression" | "arrow_function"
            ) {
                scopes.push(n.start_byte());
            }
            p = n.parent();
        }
        let Some(&scope) = scopes.first() else { return };
        let parent = node.parent().unwrap();
        let name = &src[node.byte_range()];
        if parent.kind() == "formal_parameters"
            || parent.child_by_field_name("parameter") == Some(node)
            || (parent.kind() == "variable_declarator"
                && parent.child_by_field_name("name") == Some(node))
        {
            names.entry(scope).or_default().insert(name);
        }
        ids.push((node.byte_range(), scopes));
    });
    // Some generated palette factories reuse an undeclared scratch name.
    // Localize it only when each use is in an allocating factory and the
    // freshly allocated result is returned unconditionally.
    let mut scratch = Map::<&str, Set<usize>>::new();
    walk(root, |n| {
        if n.kind() != "function_declaration" {
            return;
        }
        let Some(block) = n.child_by_field_name("body") else {
            return;
        };
        let stmts = children(block);
        let Some(start) = stmts.first().and_then(|n| first(*n).ok()) else {
            return;
        };
        let Some(end) = stmts.last().filter(|n| n.kind() == "return_statement") else {
            return;
        };
        if start.kind() != "assignment_expression" {
            return;
        }
        let Some(left) = start
            .child_by_field_name("left")
            .filter(|n| n.kind() == "identifier")
        else {
            return;
        };
        let name = &src[left.byte_range()];
        if start
            .child_by_field_name("right")
            .is_some_and(|v| src[v.byte_range()].starts_with("array("))
            && first(*end).is_ok_and(|v| &src[v.byte_range()] == name)
        {
            scratch.entry(name).or_default().insert(n.start_byte());
        }
    });
    for (name, scopes) in scratch {
        if scopes.len() > 1
            && ids
                .iter()
                .filter(|(range, _)| &src[range.clone()] == name)
                .all(|(_, list)| list.first().is_some_and(|scope| scopes.contains(scope)))
        {
            for scope in scopes {
                names.entry(scope).or_default().insert(name);
            }
        }
    }
    let mut text = src.to_owned();
    for (range, scopes) in ids.into_iter().rev() {
        let name = &src[range.clone()];
        if let Some(scope) = scopes
            .into_iter()
            .find(|k| names.get(k).is_some_and(|s| s.contains(name)))
        {
            text.replace_range(range, &format!("l{scope}_{name}"));
        }
    }
    text
}
