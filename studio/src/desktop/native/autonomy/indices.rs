//! Proofs for numeric computed properties; reject unresolved keys.
use super::{nodes, static_receiver, Node};

// Do not infer the result of a user-defined function from its name. Math
// must only be used as the receiver of direct calls, and Pixelblaze's floor
// binding must never be reassigned, shadowed or passed around.
pub(super) struct IndexFacts {
    pub(super) pixel: bool,
    math: bool,
    floor: bool,
    entry: [usize; 3],
}
const RENDER: [&str; 3] = ["render", "render2D", "render3D"];
impl IndexFacts {
    pub(super) fn new(root: Node<'_>, src: &str, pixel: bool, single: bool) -> Self {
        let mut f = Self {
            pixel,
            math: single,
            floor: pixel,
            entry: [0; 3],
        };
        for n in nodes(root) {
            if !matches!(
                n.kind(),
                "identifier"
                    | "property_identifier"
                    | "shorthand_property_identifier"
                    | "shorthand_property_identifier_pattern"
            ) {
                continue;
            }
            let name = &src[n.byte_range()];
            let called = |func: Node<'_>| {
                func.parent().is_some_and(|p| {
                    p.kind() == "call_expression" && p.child_by_field_name("function") == Some(func)
                })
            };
            if name == "Math" {
                f.math &= static_receiver(n) && n.parent().is_some_and(called);
            }
            if name == "floor" && n.kind() != "property_identifier" {
                f.floor &= called(n);
            }
            if let Some(i) = RENDER.iter().position(|&s| s == name) {
                f.entry[i] += 1;
            }
        }
        f
    }
}

// Arithmetic that coerces its operands cannot synthesize a property name.
// Addition is different: both sides must be numeric to rule out concatenation.
pub(super) fn numeric(node: Node<'_>, src: &str, depth: u8, facts: &IndexFacts) -> bool {
    if depth == 0 {
        return false;
    }
    let child = |field: &str| {
        node.child_by_field_name(field)
            .is_some_and(|n| numeric(n, src, depth - 1, facts))
    };
    match node.kind() {
        "number" | "update_expression" => true,
        "parenthesized_expression" => node
            .named_child(0)
            .is_some_and(|n| numeric(n, src, depth - 1, facts)),
        "binary_expression" => match node.child_by_field_name("operator").map(|op| op.kind()) {
            Some("-" | "*" | "/" | "%" | "**" | "<<" | ">>" | ">>>" | "&" | "|" | "^") => true,
            Some("+") => child("left") && child("right"),
            _ => false,
        },
        "call_expression" => {
            node.child_by_field_name("function")
                .is_some_and(|func| match &src[func.byte_range()] {
                    "Math.floor" | "Math.round" | "Math.ceil" | "Math.trunc" => facts.math,
                    "floor" => facts.floor,
                    _ => false,
                })
        }
        "identifier" => numeric_binding(node, src, depth - 1, facts),
        _ => false,
    }
}

// Follow local constants, numeric counters and verified renderer inputs. Do not assume that a variable is numeric just because it is called i.
fn numeric_binding(node: Node<'_>, src: &str, depth: u8, facts: &IndexFacts) -> bool {
    let name = &src[node.byte_range()];
    let mut parent = node.parent();
    while let Some(scope) = parent {
        match scope.kind() {
            "statement_block" | "program" => {
                let mut cursor = scope.walk();
                for decl in scope
                    .named_children(&mut cursor)
                    .take_while(|d| d.end_byte() <= node.start_byte())
                {
                    if decl.kind() != "lexical_declaration" {
                        continue;
                    }
                    let mut declarations = decl.walk();
                    for var in decl.named_children(&mut declarations) {
                        let Some(id) = var.child_by_field_name("name") else {
                            continue;
                        };
                        if id.kind() != "identifier" {
                            if nodes(id).any(|n| &src[n.byte_range()] == name) {
                                return false;
                            }
                            continue;
                        }
                        if &src[id.byte_range()] == name {
                            return decl.child(0).is_some_and(|n| n.kind() == "const")
                                && var
                                    .child_by_field_name("value")
                                    .is_some_and(|v| numeric(v, src, depth, facts));
                        }
                    }
                }
            }
            "for_statement" => {
                let Some(init) = scope.child_by_field_name("initializer") else {
                    return false;
                };
                let var = match init.kind() {
                    "lexical_declaration" | "variable_declaration" => init.named_child(0),
                    "assignment_expression" if facts.pixel => Some(init),
                    _ => None,
                };
                let Some(var) = var else { return false };
                let field = if var.kind() == "assignment_expression" {
                    ("left", "right")
                } else {
                    ("name", "value")
                };
                if var
                    .child_by_field_name(field.0)
                    .is_some_and(|n| &src[n.byte_range()] == name)
                {
                    return var
                        .child_by_field_name(field.1)
                        .is_some_and(|v| v.kind() == "number")
                        && counter_is_numeric(
                            if init.kind() == "lexical_declaration" {
                                scope
                            } else {
                                root(scope)
                            },
                            var,
                            src,
                            name,
                        );
                }
                return false;
            }
            "function_declaration" if facts.pixel => {
                // Only the verified wrapper may call this entry point. Its
                // first argument is the integer LED index.
                let Some(id) = scope.child_by_field_name("name") else {
                    return false;
                };
                let Some(i) = RENDER.iter().position(|&s| s == &src[id.byte_range()]) else {
                    return false;
                };
                let Some(args) = scope.child_by_field_name("parameters") else {
                    return false;
                };
                return facts.entry[i] == 1
                    && args
                        .named_child(0)
                        .is_some_and(|n| n.kind() == "identifier" && &src[n.byte_range()] == name)
                    && counter_is_numeric(scope, args, src, name);
            }
            "subscript_expression"
            | "binary_expression"
            | "parenthesized_expression"
            | "member_expression"
            | "arguments"
            | "call_expression"
            | "expression_statement"
            | "assignment_expression"
            | "variable_declarator"
            | "lexical_declaration"
            | "if_statement"
            | "else_clause"
            | "return_statement"
            | "augmented_assignment_expression"
            | "ternary_expression" => {}
            _ => return false,
        }
        parent = scope.parent();
    }
    false
}

fn root(mut node: Node<'_>) -> Node<'_> {
    while let Some(p) = node.parent() {
        node = p
    }
    node
}

fn counter_is_numeric(scope: Node<'_>, var: Node<'_>, src: &str, name: &str) -> bool {
    for n in nodes(scope) {
        if matches!(
            n.kind(),
            "identifier" | "shorthand_property_identifier_pattern"
        ) && &src[n.byte_range()] == name
            && n.parent() != Some(var)
        {
            let Some(p) = n.parent() else { return false };
            if p.kind() == "augmented_assignment_expression"
                && p.child_by_field_name("right")
                    .is_some_and(|v| v.kind() == "number")
            {
                continue;
            }
            if (p.kind() == "assignment_expression"
                && p.child_by_field_name("right")
                    .is_some_and(|v| v.kind() == "number"))
                || (p.kind() == "variable_declarator"
                    && p.child_by_field_name("value")
                        .is_some_and(|v| v.kind() == "number"))
            {
                continue;
            }
            let read =
                p.kind() == "assignment_expression" && p.child_by_field_name("right") == Some(n);
            if !read
                && !matches!(
                    p.kind(),
                    "binary_expression"
                        | "subscript_expression"
                        | "update_expression"
                        | "arguments"
                        | "ternary_expression"
                )
            {
                return false;
            }
        }
    }
    true
}
