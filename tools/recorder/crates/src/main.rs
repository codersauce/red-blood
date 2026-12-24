//! Prints what the Rust libraries answer, for the fixtures of the packages that replace them. `record-crates` runs it.

mod filetype;
mod filetype_tables;
mod jsonc;
mod lua;
mod minisign;
mod search;
mod skim;
mod syntax;
mod unicode;
mod wrap;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("filetypes") => filetype::record(),
        Some("filetype-tables") => filetype_tables::record(),
        Some("interpreters") => filetype::record_interpreters(),
        Some("filetype-speed") => filetype::show_speed(),
        Some("search") => search::record(),
        Some("search-refusals") => search::record_refusals(),
        Some("search-speed") => search::show_speed(),
        Some("skim") => skim::record(),
        Some("skim-history") => skim::show_history(),
        Some("skim-speed") => skim::show_speed(),
        Some("lua-slow-pattern") => lua::show_slow_pattern(),
        Some("minisign") => minisign::record(),
        Some("syntax-speed") => syntax::show_speed(),
        Some("lua-speed") => lua::show_speed(),
        Some("lua-modules") => lua::record_modules(),
        Some("syntax-trees") => syntax::record_trees(),
        Some("syntax-queries") => syntax::record_queries(),
        Some("lua") => lua::record(),
        Some("wrap-final-hyphen") => wrap::show_final_hyphen(),
        Some("wrap-speed") => wrap::show_speed(),
        Some("wrap") => wrap::record(),
        Some("jsonc") => jsonc::record(),
        Some("break-classes") => unicode::break_classes(),
        Some("line-breaks") => unicode::line_breaks(),
        Some("identifiers") => unicode::identifiers(),
        Some("alphanumeric") => unicode::alphanumeric(),
        Some("word-kinds") => unicode::word_kinds(),
        Some("word-ends") => unicode::word_ends(),
        Some("old-widths") => unicode::old_widths(),
        other => panic!("unknown library {other:?}"),
    }
}

/// The same numbers every time, so that the fixtures only change when a library does.
struct Random(u64);

impl Random {
    fn below(&mut self, most: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % most as u64) as usize
    }

    fn pick<'a>(&mut self, choices: &[&'a str]) -> &'a str {
        choices[self.below(choices.len())]
    }

    fn text(&mut self, pieces: &[&str], count: usize) -> String {
        (0..count).map(|_| self.pick(pieces)).collect()
    }
}

fn quote(text: &str) -> String {
    let mut quoted = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            c if (c as u32) < 0x20 => quoted.push_str(&format!("\\u{:04x}", c as u32)),
            c => quoted.push(c),
        }
    }
    quoted + "\""
}

fn list(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(","))
}
