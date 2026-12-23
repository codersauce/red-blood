model: astra
write: red/filetype/handlers/
write: red/filetype/contents.blood
write: red/filetype/README.md
write: red/filetype/package.blood
write: red/filetype/bench.blood
check: blood check && blood lint red/filetype && blood test red/filetype

# Detect file types from the text

Write the bodies in `red/filetype/handlers/` and `contents.blood`, the last part of `red.filetype`. `red/filetype/README.md` has the Rust lines, and "Handlers and contents" what is easy to get wrong. The Rust is `rust/red/crates/red-filetype/src/handlers.rs` (720 lines) and `contents.rs` (317).

- The check replays all 10,352 recordings and 3,000 first lines. `FILETYPE_FIRST=contents` starts with one group, and each run shows the first five differences. If a recorded answer seems wrong, stop there and say why.
- The detector and the tables are done, and match the Rust in every recording that needs no handler. If one gives a wrong answer, tell me instead of working around it.
- Keep the Rust's order of checks. One match arm per handler, as in the Rust, and helper functions where an arm gets long. Split `dispatch.blood` when it gets over 500 lines.
- Copy the regexes exactly. Rust's `r#"…"#` strings contain quotes, and Blood interpolates `$name` in normal strings.
- Read each line of the document only as often as the Rust does, because that decides whether `pending` is set.
- **Then finish the package:** no dependency on `todo`, a `bench.blood` with the cases of `show_speed` in `tools/recorder/crates/src/filetype.rs`, and a README for its users like `pkg/skim/README.md`: what it does, a short example that you ran, the rules that callers have to know, how to run `make-tables`, and where it comes from. The job tables and the handoff can go. The limits are 50 µs for a document and 5 ms for a new detector.
- Everything a benchmark uses has to be in `bench.blood` or the library itself, not in a file of tests.
