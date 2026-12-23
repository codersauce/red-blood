//! The tables of red's file type detection, one row per line, to compare ours with. They are private in the crate, so
//! this compiles its generated file a second time, with types that can show themselves.

use serde_json::{json, Value as Json};

const SOURCE: &str = ".rust/red-plain/crates/red-filetype/src/generated.rs";

macro_rules! mixed {
    ($expr:literal, $required:literal) => { Pattern::Regex($expr, $required) };
}

#[path = "../../../../.rust/red-plain/crates/red-filetype/src/generated.rs"]
mod generated;
use generated::Handler;

#[derive(Clone, Copy)]
enum Action {
    Fixed(&'static str),
    Check(Handler),
    Or(&'static [Handler], &'static str),
    First(&'static Pattern, &'static str, Option<&'static str>),
    StripExtension,
    StripTildes,
}

enum Target {
    Path,
    Name,
    Under(&'static str),
}

enum Pattern {
    Equal(&'static str),
    Prefix(&'static str),
    Suffix(&'static str),
    Contains(&'static str),
    Regex(&'static str, &'static str),
}

type PathGroup = (Pattern, &'static [(Target, Pattern, Action)]);

pub fn record() {
    let source = std::fs::read_to_string(SOURCE).unwrap();
    for (table, find) in [("filename", generated::filename as fn(&str) -> Option<Action>), ("extension", generated::extension)] {
        for key in keys(&source, table) {
            println!("{}", json!([table, key, action(find(&key).unwrap())]));
        }
    }
    for (table, groups) in [("early", generated::EARLY), ("late", generated::LATE)] {
        for (parent, rules) in groups {
            println!("{}", json!([table, pattern(parent), rules.len()]));
            for (target, test, act) in *rules {
                println!("{}", json!(["rule", place(target), pattern(test), action(*act)]));
            }
        }
    }
    for (test, filetype) in generated::INTERPRETERS {
        println!("{}", json!(["interpreter", pattern(test), filetype]));
    }
    for (first, through, test, filetype) in generated::TEXT {
        println!("{}", json!(["text", first, through, pattern(test), filetype]));
    }
}

/// The strings left of each `=>` in a function that is a single `match`.
fn keys(source: &str, function: &str) -> Vec<String> {
    let start = source.find(&format!("fn {function}(")).unwrap();
    let body = &source[start..start + source[start..].find("\n}").unwrap()];
    let left = body.lines().filter_map(|line| line.split_once(" => ")).map(|(left, _)| left);
    left.flat_map(|left| left.split(" | ")).filter(|key| key.trim() != "_").map(|key| serde_json::from_str(key.trim()).unwrap()).collect()
}

fn action(action: Action) -> Json {
    match action {
        Action::Fixed(id) => json!(["Fixed", id]),
        Action::Check(handler) => json!(["Check", format!("{handler:?}")]),
        Action::Or(handlers, id) => json!(["Or", handlers.iter().map(|handler| format!("{handler:?}")).collect::<Vec<_>>(), id]),
        Action::First(test, yes, no) => json!(["First", pattern(test), yes, no]),
        Action::StripExtension => json!(["StripExtension"]),
        Action::StripTildes => json!(["StripTildes"]),
    }
}

fn place(target: &Target) -> Json {
    match target {
        Target::Path => json!(["Path"]),
        Target::Name => json!(["Name"]),
        Target::Under(variable) => json!(["Under", variable]),
    }
}

fn pattern(pattern: &Pattern) -> Json {
    match pattern {
        Pattern::Equal(text) => json!(["Equal", text]),
        Pattern::Prefix(text) => json!(["Prefix", text]),
        Pattern::Suffix(text) => json!(["Suffix", text]),
        Pattern::Contains(text) => json!(["Contains", text]),
        Pattern::Regex(expression, required) => json!(["Regex", expression, required]),
    }
}
