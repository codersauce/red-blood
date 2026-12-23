//! The library's root, without what can only stand at the top of a file. main.rs includes it, and so sees the inside.

fn main() {
    let source = "../../../third_party/pulldown-cmark/lib.rs";
    println!("cargo:rerun-if-changed={source}");
    let is_kept = |line: &&str| {
        let is_module = line.starts_with("mod ") || line.starts_with("pub mod ");
        !(line.starts_with("//!") || line.starts_with("#![") || is_module || *line == "#[cfg(feature = \"html\")]")
    };
    let text = std::fs::read_to_string(source).unwrap();
    let kept: Vec<&str> = text.lines().take_while(|line| *line != "#[cfg(test)]").filter(is_kept).collect();
    std::fs::write(format!("{}/root.rs", std::env::var("OUT_DIR").unwrap()), kept.join("\n")).unwrap();
}
