//! Inspect the same script bodies passed to QuickJS, including dormant callbacks.
//! No filesystem, network or module loader is exposed by the canvas host.
mod indices;
mod reviews;
use super::SCRIPT;
use indices::{numeric, IndexFacts};
use tree_sitter::Node;

// Iterative traversal also works for deeply nested imported scripts.
fn nodes(root: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    let mut cursor = root.walk();
    let mut done = false;
    std::iter::from_fn(move || {
        if done {
            return None;
        }
        let current = cursor.node();
        if !cursor.goto_first_child() {
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    done = true;
                    break;
                }
            }
        }
        Some(current)
    })
}

const UNKNOWN: &str = "Accès dynamique non vérifiable";
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(in crate::desktop) enum Category {
    Visual,
    Audio,
    Reactive,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::desktop) enum Trigger {
    Keyboard,
    Mouse,
    Sensor,
    Screen,
    Game,
    Event,
}

pub(in crate::desktop) fn classify(html: &str) -> (Category, Vec<Trigger>) {
    let mut inputs = Vec::new();
    let category = inspect(html, |input| {
        if !inputs.contains(&input) {
            inputs.push(input);
        }
    })
    .0;
    if category == Category::Visual {
        inputs.clear();
    }
    (category, inputs)
}
pub(in crate::desktop) fn check(html: &str) -> Result<&'static str, &'static str> {
    inspect(html, |_| {}).1
}

// Only the byte-identical built-in wrapper is trusted. Its clock functions
// and optional audio dispatch are not dependencies of every pattern. An audio
// hook changes the suffix and therefore always gets the full inspection.
fn pattern(src: &str) -> Option<&str> {
    static WRAPPERS: std::sync::LazyLock<[(String, String); 2]> = std::sync::LazyLock::new(|| {
        let plain = format!(
            "\n{}\n",
            include_str!("../../../runtime/pixelblaze.js")
                .replace("\r\n", "\n")
                .replace("/*CONTROLS*/", "")
        );
        let extended = super::super::store::with_pixel_helpers(&plain);
        [plain, extended].map(|template| {
            let (before, after) = template.split_once("/*SOURCE*/").unwrap();
            (before.into(), after.into())
        })
    });
    WRAPPERS
        .iter()
        .find_map(|(before, after)| src.strip_prefix(before)?.strip_suffix(after))
}

fn inspect(
    html: &str,
    mut record: impl FnMut(Trigger),
) -> (Category, Result<&'static str, &'static str>) {
    let mut parser = tree_sitter::Parser::new();
    if parser
        .set_language(&tree_sitter_javascript::LANGUAGE.into())
        .is_err()
    {
        return (Category::Visual, Err(UNKNOWN));
    }
    let mut found = false;
    let mut calendar = false;
    let mut malformed = false;
    let single = SCRIPT.captures_iter(html).take(2).count() == 1;
    let mut decision = Ok(());
    let mut engine = false;
    let mut audio = false;
    let mut audio_level = false;
    let mut sensor = false;
    let mut interaction = false;
    for script in SCRIPT.captures_iter(html) {
        found = true;
        let body = pattern(&script[1]);
        let src = body.unwrap_or(&script[1]);
        let Some(tree) = parser.parse(src, None) else {
            malformed = true;
            continue;
        };
        if tree.root_node().has_error() {
            malformed = true;
        }
        let facts = IndexFacts::new(tree.root_node(), src, body.is_some(), single);
        for node in nodes(tree.root_node()) {
            // Collect all capabilities before choosing a category: some audio
            // effects also register a click handler, often before reading audio.
            if matches!(
                node.kind(),
                "identifier"
                    | "property_identifier"
                    | "shorthand_property_identifier"
                    | "shorthand_property_identifier_pattern"
                    | "string_fragment"
            ) {
                let name = &src[node.byte_range()];
                let literal = node.kind() == "string_fragment";
                let key = literal
                    && node
                        .parent()
                        .and_then(|n| n.parent())
                        .is_some_and(|p| p.kind() == "subscript_expression");
                if !literal || key {
                    match name {
                        "Date"
                            if !literal && !session_time(node, src) && !unused_clock(node, src) =>
                        {
                            calendar = true
                        }
                        "engine" => engine = true,
                        "audio" => audio = true,
                        "getAudioLevel" | "getAudioRMS" => audio_level = true,
                        "getSensorValue" | "sensors" => {
                            sensor = true;
                            record(Trigger::Sensor);
                        }
                        "onCanvasTapped" | "tapEffects" | "onclick" | "onkeydown" | "onkeyup"
                        | "onmousedown" => {
                            interaction = true;
                            record(if matches!(name, "onkeydown" | "onkeyup") {
                                Trigger::Keyboard
                            } else {
                                Trigger::Mouse
                            });
                        }
                        "addEventListener" => {
                            let event = node
                                .parent()
                                .and_then(|p| {
                                    if p.kind() == "member_expression" {
                                        p.parent()
                                    } else {
                                        Some(p)
                                    }
                                })
                                .and_then(|c| c.child_by_field_name("arguments"))
                                .and_then(|args| args.named_child(0));
                            if !event.is_some_and(|e| {
                                e.kind() == "string"
                                    && matches!(
                                        src[e.byte_range()].trim_matches(['\'', '"']),
                                        "load" | "DOMContentLoaded" | "resize" | "contextrestored"
                                    )
                            }) {
                                interaction = true;
                                record(
                                    match event
                                        .map(|e| src[e.byte_range()].trim_matches(['\'', '"']))
                                    {
                                        Some("keydown" | "keyup" | "keypress") => Trigger::Keyboard,
                                        Some(
                                            "click" | "mousedown" | "mouseup" | "mousemove"
                                            | "pointerdown",
                                        ) => Trigger::Mouse,
                                        _ => Trigger::Event,
                                    },
                                );
                            }
                        }
                        "clockHour" | "clockMinute" | "clockSecond" | "clockWeekday"
                            if body.is_some() =>
                        {
                            calendar = true;
                        }
                        _ => {}
                    }
                }
            }
            if decision.is_ok() {
                decision = check_node(node, src, &facts)
            }
        }
    }
    if audio_level || engine && audio {
        return (Category::Audio, Err("Audio"));
    }
    if sensor {
        return (Category::Reactive, Err("Capteurs"));
    }
    // A review can resolve local indexing, never an actual external clock,
    // a sensor, audio, or an unparseable revision. Inspect the entire script:
    // an earlier resize handler or computed index can mask a calendar read.
    if !found || malformed {
        return (Category::Visual, Err(UNKNOWN));
    }
    if calendar && interaction {
        return (Category::Reactive, Err("Interaction et horloge"));
    }
    if calendar {
        return (Category::Visual, Err("Horloge externe"));
    }
    if interaction || engine || decision.is_err() {
        if let Some(reason) = reviews::approved(html, interaction) {
            return (Category::Visual, Ok(reason));
        }
    }
    if interaction {
        return (Category::Reactive, Err("Interaction"));
    }
    if engine && decision.is_ok() {
        decision = Err("Accès moteur non vérifié")
    }
    (Category::Visual, decision.map(|_| "Animation autonome"))
}

fn check_node(node: Node<'_>, src: &str, facts: &IndexFacts) -> Result<(), &'static str> {
    match node.kind() {
        "this" if !static_receiver(node) => return Err("Objet global ambigu"),
        "with_statement" | "import" | "computed_property_name" | "super" => return Err(UNKNOWN),
        "subscript_expression" => {
            // A computed property can resolve to constructor, even on a
            // harmless object. Only provably numeric indices are safe.
            let key = node.child_by_field_name("index").ok_or(UNKNOWN)?;
            let object = node.child_by_field_name("object").ok_or(UNKNOWN)?;
            if matches!(object.kind(), "this" | "identifier")
                && matches!(
                    &src[object.byte_range()],
                    "this" | "window" | "globalThis" | "self"
                )
            {
                return Err("Propriété globale dynamique");
            }
            if !numeric(key, src, 12, facts) {
                return Err("Index ou clé non vérifié");
            }
        }
        "identifier"
        | "property_identifier"
        | "shorthand_property_identifier"
        | "shorthand_property_identifier_pattern" => {
            let name = &src[node.byte_range()];
            if name.contains('\\') {
                return Err(UNKNOWN);
            }
            match name {
                "audio" => return Err("Audio ou capteurs"),
                "constructor"
                    if node.parent().is_some_and(|p| {
                        p.kind() == "method_definition"
                            && p.child_by_field_name("name") == Some(node)
                    }) => {}
                "Intl" | "Temporal" => return Err("Horloge externe"),
                "window" | "globalThis" | "self" => {
                    let parent = node.parent().ok_or(UNKNOWN)?;
                    if parent.kind() != "member_expression"
                        || parent.child_by_field_name("object") != Some(node)
                        || !parent.child_by_field_name("property").is_some_and(|p| {
                            let field = &src[p.byte_range()];
                            (facts.pixel
                                && field
                                    .strip_prefix("pb")
                                    .is_some_and(|n| n.parse::<u32>().is_ok()))
                                || matches!(
                                    field,
                                    "onload"
                                        | "requestAnimationFrame"
                                        | "cancelAnimationFrame"
                                        | "performance"
                                        | "innerWidth"
                                        | "innerHeight"
                                        | "devicePixelRatio"
                                )
                        })
                    {
                        return Err("Accès global non vérifié");
                    }
                }
                "eval" | "Function" | "constructor" | "prototype" | "__proto__" | "Reflect"
                | "Proxy" | "Object" | "arguments" | "caller" | "callee" | "__tick" | "__ready"
                | "navigator" | "fetch" | "WebSocket" | "screen" | "XMLHttpRequest"
                | "getDisplayMedia" | "getUserMedia" => return Err(UNKNOWN),
                _ => {}
            }
        }
        // Destructuring can extract a constructor via a quoted key.
        "object_pattern" => {
            let mut children = node.walk();
            if node
                .named_children(&mut children)
                .any(|n| n.kind() != "shorthand_property_identifier_pattern")
            {
                return Err(UNKNOWN);
            }
        }
        _ => {}
    }
    Ok(())
}

// Some generators always bind a clock fraction alongside the animation time.
// Admit only a local const with a known initializer and no other occurrence
// of the binding, including closures. Escaped identifiers and eval are denied
// separately by the tree walk.
fn unused_clock(node: tree_sitter::Node<'_>, src: &str) -> bool {
    let mut current = node;
    while let Some(parent) = current.parent() {
        if parent.kind() == "variable_declarator" {
            let Some(name) = parent.child_by_field_name("name") else {
                return false;
            };
            let Some(decl) = parent.parent() else {
                return false;
            };
            if decl.kind() != "lexical_declaration"
                || !src[decl.byte_range()].starts_with("const ")
                || decl.parent().is_none_or(|n| n.kind() != "statement_block")
                || name.kind() != "identifier"
                || parent.child_by_field_name("value") != Some(current)
                || &src[current.byte_range()] != "new Date().getSeconds()/60"
            {
                return false;
            }
            let binding = &src[name.byte_range()];
            return src
                .split(|c: char| !c.is_alphanumeric() && !matches!(c, '_' | '$'))
                .filter(|word| *word == binding)
                .count()
                == 1;
        }
        current = parent;
    }
    false
}

fn static_receiver(node: Node<'_>) -> bool {
    node.parent().is_some_and(|p| {
        p.kind() == "member_expression" && p.child_by_field_name("object") == Some(node)
    })
}

// Date.now() supplies the original phase during capture. The cache belongs to
// this worker only. Do not extend that policy to calendars or aliases of Date.
fn session_time(node: Node<'_>, src: &str) -> bool {
    let Some(member) = node.parent() else {
        return false;
    };
    static_receiver(node)
        && member
            .child_by_field_name("property")
            .is_some_and(|p| &src[p.byte_range()] == "now")
        && member.parent().is_some_and(|p| {
            p.kind() == "call_expression" && p.child_by_field_name("function") == Some(member)
        })
}
