//! Parses texts and runs queries with the tree-sitter crate, as red does. Reads pkg/langpack/fixtures/texts and red's
//! queries, so it has to run from the project's root.

use crate::Random;
use serde_json::{json, Value as Json};
use std::fs::read_to_string;
use tree_sitter::{InputEdit, Language, Node, Parser, Point, Query, QueryCursor, QueryPredicateArg, QueryProperty, StreamingIterator};

const EDITS: usize = 60;
const PIECES: &[&str] = &[
    "a", " ", "\n", "\n\n", "(", ")", "{", "}", "[", "]", "\"", "'", "`", "```\n", "# ", "- ", "//", "/*", "*/", "fn f() {}", "def f():\n    ", "é", "世界",
    "👩", "1", ",", ":", "true", "class A", "*b*", "\t", "\r\n",
];

fn languages() -> [(&'static str, &'static str, Language); 5] {
    [
        ("rust", "sample.rs", tree_sitter_rust::LANGUAGE.into()),
        ("python", "sample.py", tree_sitter_python::LANGUAGE.into()),
        ("json", "sample.json", tree_sitter_json::LANGUAGE.into()),
        ("markdown", "sample.md", tree_sitter_md::LANGUAGE.into()),
        ("markdown_inline", "sample.md", tree_sitter_md::INLINE_LANGUAGE.into()),
    ]
}

fn text_of(file: &str) -> String {
    read_to_string(format!("pkg/langpack/fixtures/texts/{file}")).unwrap()
}

fn parser_for(language: &Language) -> Parser {
    let mut parser = Parser::new();
    parser.set_language(language).unwrap();
    parser
}

/// For each language: the tree of its text, then 60 random edits, one after the other, each parsed with the old tree.
/// After each edit there's a hash of the whole tree, and what red's kinds of lookups find in it.
pub fn record_trees() {
    let mut random = Random(11);
    for (name, file, language) in languages() {
        let mut text = text_of(file);
        let mut parser = parser_for(&language);
        let mut tree = parser.parse(&text, None).unwrap();
        println!("{}", json!({"language": name, "text": file, "tree": lines(tree.root_node())}));
        for _ in 0..EDITS {
            let (start, end) = random_range(&mut random, &text, 12);
            let new_text = if random.below(4) == 0 { "" } else { random.pick(PIECES) };
            let edit = InputEdit {
                start_byte: start,
                old_end_byte: end,
                new_end_byte: start + new_text.len(),
                start_position: point(&text, start),
                old_end_position: point(&text, end),
                new_end_position: Point::new(0, 0),
            };
            text.replace_range(start..end, new_text);
            let edit = InputEdit { new_end_position: point(&text, edit.new_end_byte), ..edit };
            tree.edit(&edit);
            tree = parser.parse(&text, Some(&tree)).unwrap();
            let lookups: Vec<_> = (0..4).map(|_| lookup(&mut random, &text, tree.root_node())).collect();
            let hash = hash(&lines(tree.root_node()).join("\n"));
            println!("{}", json!({"start": start, "end": end, "new_text": new_text, "hash": format!("{hash:016x}"), "lookups": lookups}));
        }
    }
}

/// The smallest named node around a random range, and its relatives: parent, first and last child, and siblings.
fn lookup(random: &mut Random, text: &str, root: Node) -> Json {
    let (start, end) = random_range(random, text, 30);
    let found = root.named_descendant_for_byte_range(start, end);
    let around = found.map(|node| {
        let children = node.child_count();
        [Some(node), node.parent(), node.child(0), node.child(children.wrapping_sub(1)), node.next_sibling(), node.prev_named_sibling(),
            node.child_by_field_name("name"), node.child_by_field_name("body")].map(|node| node.map(show))
    });
    json!({"start": start, "end": end, "found": around})
}

fn random_range(random: &mut Random, text: &str, longest: usize) -> (usize, usize) {
    let boundary = |mut at: usize| {
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        at
    };
    let start = random.below(text.len() + 1);
    let end = (start + random.below(longest)).min(text.len());
    (boundary(start), boundary(end).max(boundary(start)))
}

fn point(text: &str, byte: usize) -> Point {
    let line_start = text[..byte].rfind('\n').map_or(0, |at| at + 1);
    Point::new(text[..byte].matches('\n').count(), byte - line_start)
}

/// FNV-1a with 64 bits.
fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325, |hash, byte| (hash ^ byte as u64).wrapping_mul(0x100000001b3))
}

/// One line for each node, indented by its depth: the field it's in, the node, and its rows and columns.
fn lines(root: Node) -> Vec<String> {
    let (mut cursor, mut all, mut depth) = (root.walk(), Vec::new(), 0);
    loop {
        let node = cursor.node();
        let field = cursor.field_name().map_or(String::new(), |field| format!("{field}: "));
        let (from, to) = (node.start_position(), node.end_position());
        all.push(format!("{}{field}{} {}:{}-{}:{}", " ".repeat(depth), show(node), from.row, from.column, to.row, to.column));
        if cursor.goto_first_child() {
            depth += 1;
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return all;
            }
            depth -= 1;
        }
    }
}

/// `kind start-end`, with the kind in quotes if the node has no name, and marks for errors.
fn show(node: Node) -> String {
    let kind = if node.is_named() { node.kind().to_string() } else { format!("{:?}", node.kind()) };
    let mark = [(node.is_missing(), " missing"), (node.is_extra(), " extra"), (node.has_error(), " error")];
    let marks: String = mark.iter().filter(|(set, _)| *set).map(|(_, mark)| *mark).collect();
    format!("{kind} {}-{}{marks}", node.start_byte(), node.end_byte())
}

#[derive(Default, Clone)]
struct Limits {
    bytes: Option<(usize, usize)>,
    rows: Option<(usize, usize)>,
    matches: Option<u32>,
    /// Stop when tree-sitter asks for the first time. It asks after every 100 steps.
    stop: bool,
}

pub fn record_queries() {
    let red = |path: &str| read_to_string(format!(".rust/red-plain/src/queries/{path}")).unwrap();
    let vendored = |path: &str| read_to_string(format!("third_party/grammars/{path}")).unwrap();
    for (name, file, language) in languages() {
        let text = text_of(file);
        let ask = |query: &str, limits: Limits| println!("{}", answer(name, file, &language, &text, query, limits));
        let all = Limits::default();
        let real = match name {
            "rust" => vec![vendored("rust/queries/highlights.scm"), vendored("rust/queries/injections.scm"), red("textobjects/rust.scm"), red("indents/rust.scm")],
            "python" => vec![vendored("python/queries/highlights.scm"), red("highlights/python.scm"), red("textobjects/python.scm"), red("indents/python.scm")],
            "json" => vec![vendored("json/queries/highlights.scm"), red("textobjects/json.scm"), red("indents/json.scm")],
            "markdown" => {
                let folder = "markdown/tree-sitter-markdown/queries";
                vec![vendored(&format!("{folder}/highlights.scm")), vendored(&format!("{folder}/injections.scm")), red("textobjects/markdown.scm")]
            }
            _ => {
                let folder = "markdown/tree-sitter-markdown-inline/queries";
                vec![vendored(&format!("{folder}/highlights.scm")), vendored(&format!("{folder}/injections.scm"))]
            }
        };
        for query in &real {
            ask(query, all.clone());
            ask(query, Limits { bytes: Some((200, 420)), ..all.clone() });
            ask(query, Limits { rows: Some((5, 9)), ..all.clone() });
            ask(query, Limits { matches: Some(1), ..all.clone() });
            ask(query, Limits { stop: true, ..all.clone() });
        }
        if name == "rust" {
            for query in CONDITIONS.iter().chain(MISTAKES) {
                ask(query, all.clone());
            }
        }
    }
}

const CONDITIONS: &[&str] = &[
    r#"((identifier) @a (#eq? @a "words"))"#,
    r#"((identifier) @a (#not-eq? @a "words"))"#,
    r#"((identifier) @a (#eq? @a "é世"))"#,
    r#"((field_initializer (field_identifier) @a (_) @b) (#eq? @a @b))"#,
    r#"((field_initializer (field_identifier) @a (_) @b) (#not-eq? @a @b))"#,
    r#"((call_expression function: (_) @a arguments: (arguments (_)* @b)) (#eq? @b "word"))"#,
    r#"((arguments (_)+ @a) (#eq? @a "n"))"#,
    r#"((arguments (_)+ @a) (#any-eq? @a "0"))"#,
    r#"((arguments (_)+ @a) (#any-not-eq? @a "0"))"#,
    r#"((arguments (_)+ @a) (#any-match? @a "^[0-9]"))"#,
    r#"((arguments (_)+ @a) (#any-not-match? @a "^[0-9]"))"#,
    r#"((arguments (_)* @a) @b (#eq? @a "missing"))"#,
    r#"((arguments (_)* @a) @b (#any-eq? @a "missing"))"#,
    r#"((identifier) @a (#match? @a "^[A-Z][A-Z_]*$"))"#,
    r#"((identifier) @a (#not-match? @a "^[a-z]"))"#,
    r#"((line_comment) @a (#match? @a "Größe.*👩"))"#,
    r#"((line_comment) @a (#match? @a "(?i)COUNTS\\s\\w+"))"#,
    r#"((line_comment) @a (#match? @a "^//[^/]{1,4}o\\b"))"#,
    r#"((string_literal) @a (#match? @a "\\{:\\?\\}"))"#,
    r#"((block_comment) @a (#match? @a "(?s)block.*comment"))"#,
    r#"((block_comment) @a (#match? @a "block.*comment"))"#,
    r#"((block_comment) @a (#match? @a "(?m)^ +comment"))"#,
    r#"((identifier) @a (#any-of? @a "word" "text" "n"))"#,
    r#"((identifier) @a (#not-any-of? @a "word" "text" "n"))"#,
    r#"((identifier) @a (#any-of? @a))"#,
    r#"((identifier) @a (#eq? @a "words") (#match? @a "^w"))"#,
    r#"((identifier) @a (#set! key "value") (#set! alone) (#set! @a on "capture") (#eq? @a "c"))"#,
    r#"((identifier) @a (#is? local) (#is-not? definition "x") (#eq? @a "c"))"#,
    r#"((identifier) @a (#offset! @a 0 1 0 -1) (#custom? @a "b") (#eq? @a "c"))"#,
    r#"[(line_comment) (block_comment)] @a "fn" @b (ERROR) @c (MISSING) @d"#,
    r#"(match_arm pattern: (_) @a value: (_) @b) . (match_arm) @c"#,
    r#"(function_item name: (identifier) @name !return_type) @without"#,
    r#"(block . (_) @first) (block (_) @last .)"#,
    r#"(_ (_ (identifier) @a . "," @b))"#,
    "; only a comment\n",
    "",
];

const MISTAKES: &[&str] = &[
    "(identifer) @a",
    "(function_item\n  nam: (identifier) @é)",
    "(function_item (identifier) @a) (#eq? @b \"x\")",
    "((identifier) @a\n (#eq? @b \"x\"))",
    "((identifier) @a",
    "(identifier)) @a",
    "\n\n  (é) @a",
    "\"no such token\" @a",
    "\"a \\\" quote\" @a",
    "(identifier (block)) @a",
    "((identifier) @a (#eq? @a))",
    "((identifier) @a (#eq? \"a\" @a))",
    "((identifier) @a\n(#match? @a))",
    "((identifier) @a\n(#match? \"a\" \"b\"))",
    "((identifier) @a (#match? @a @a))",
    "((identifier) @a (#match? @a \"(\"))",
    "((identifier) @a (#any-of? \"a\" \"b\"))",
    "((identifier) @a (#any-of? @a @a))",
    "((identifier) @a (#any-of?))",
    "((identifier) @a (#set!))",
    "((identifier) @a (#set! a b c))",
    "((identifier) @a (#set! @a @a))",
    "((identifier) @a (@a \"x\"))",
];

fn answer(name: &str, file: &str, language: &Language, text: &str, source: &str, limits: Limits) -> Json {
    let mut row = json!({"language": name, "text": file, "query": source});
    let fields = row.as_object_mut().unwrap();
    let mut add = |name: &str, value: Json| fields.insert(name.to_string(), value);
    add("bytes", json!(limits.bytes));
    add("rows", json!(limits.rows));
    add("limit", json!(limits.matches));
    add("stop", json!(limits.stop));
    let query = match Query::new(language, source) {
        Ok(query) => query,
        Err(error) => {
            add("error", json!({"kind": format!("{:?}", error.kind), "row": error.row, "column": error.column, "offset": error.offset,
                "message": error.message, "shown": error.to_string()}));
            return row;
        }
    };
    let property = |p: &QueryProperty| json!([p.key, p.value, p.capture_id]);
    let argument = |argument: &QueryPredicateArg| match argument {
        QueryPredicateArg::Capture(id) => json!(id),
        QueryPredicateArg::String(text) => json!(text),
    };
    let patterns = (0..query.pattern_count()).map(|pattern| {
        let conditions = query.property_predicates(pattern).iter().map(|(p, positive)| json!([property(p), positive]));
        let others = query.general_predicates(pattern).iter();
        json!({
            "settings": query.property_settings(pattern).iter().map(property).collect::<Vec<_>>(),
            "conditions": conditions.collect::<Vec<_>>(),
            "others": others.map(|p| json!([p.operator, p.args.iter().map(argument).collect::<Vec<_>>()])).collect::<Vec<_>>(),
        })
    });
    add("captures", json!(query.capture_names()));
    add("patterns", patterns.collect::<Vec<_>>().into());

    let tree = parser_for(language).parse(text, None).unwrap();
    let mut cursor = QueryCursor::new();
    if let Some((from, to)) = limits.bytes {
        cursor.set_byte_range(from..to);
    }
    if let Some((from, to)) = limits.rows {
        cursor.set_point_range(Point::new(from, 0)..Point::new(to, 0));
    }
    if let Some(most) = limits.matches {
        cursor.set_match_limit(most);
    }
    let mut progress = |_: &tree_sitter::QueryCursorState| limits.stop;
    let options = tree_sitter::QueryCursorOptions::new().progress_callback(&mut progress);
    let mut found = Vec::new();
    let mut matches = cursor.matches_with_options(&query, tree.root_node(), text.as_bytes(), options);
    while let Some(one) = matches.next() {
        let captures: Vec<_> = one.captures.iter().map(|c| json!([c.index, c.node.start_byte(), c.node.end_byte()])).collect();
        found.push(json!([one.pattern_index, captures]));
    }
    drop(matches);
    add("matches", found.into());
    add("exceeded", json!(cursor.did_exceed_match_limit()));
    row
}

/// How long tree-sitter needs for a file of 660 KB: to parse it, again after typing a letter, and to color it with
/// the query that red uses, all of it or the 50 rows on the screen.
pub fn show_speed() {
    let (_, _, language) = languages().into_iter().find(|(name, ..)| *name == "rust").unwrap();
    let mut text = text_of("sample.rs").repeat(600);
    let mut parser = parser_for(&language);
    show_time("parse", 3, || drop(parser.parse(&text, None).unwrap()));

    let mut tree = parser.parse(&text, None).unwrap();
    let at = text.len() / 2 + text[text.len() / 2..].find("fn ").unwrap() + 3;
    let start_position = point(&text, at);
    let new_end_position = Point::new(start_position.row, start_position.column + 1);
    show_time("parse again after a letter", 100, || {
        text.insert(at, 'x');
        tree.edit(&InputEdit {
            start_byte: at, old_end_byte: at, new_end_byte: at + 1,
            start_position, old_end_position: start_position, new_end_position,
        });
        tree = parser.parse(&text, Some(&tree)).unwrap();
    });
    let query = read_to_string("third_party/grammars/rust/queries/highlights.scm").unwrap();
    let query = Query::new(&language, &query).unwrap();
    let middle = tree.root_node().end_position().row / 2;
    for (name, rows, times) in [("color all", 0..usize::MAX, 1), ("color 50 rows", middle..middle + 50, 200)] {
        let mut captures = 0;
        show_time(name, times, || {
            let mut cursor = QueryCursor::new();
            if rows.end != usize::MAX {
                cursor.set_point_range(Point::new(rows.start, 0)..Point::new(rows.end, 0));
            }
            let mut matches = cursor.matches(&query, tree.root_node(), text.as_bytes());
            captures = 0;
            while let Some(found) = matches.next() {
                captures += found.captures.len();
            }
        });
        println!("  {captures} captures");
    }
}

/// The best of ten rounds.
fn show_time(name: &str, times: u32, mut work: impl FnMut()) {
    let best = (0..10).map(|_| {
        let began = std::time::Instant::now();
        (0..times).for_each(|_| work());
        began.elapsed() / times
    });
    println!("{name}: {:?}", best.min().unwrap());
}
