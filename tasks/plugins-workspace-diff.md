model: astra
effort: high
kind: translation
write: red/plugin/workspace/diff.blood
write: red/plugin/workspace/word_diff.blood
write: red/plugin/workspace/highlight.blood
write: red/plugin/workspace/paired.blood
check: blood check && blood lint red/plugin && blood test red/plugin/workspace -k "Word highlights cover" -k "Blank line insertion" -k "A reindented guard" -k "Unrelated lines" -k "Replacement alignment" -k "Changed phrases" -k "Unicode ranges" -k "Excessive change" -k "Pairs replacements" -k "Backslash content" -k "Missing final newlines" -k "A longer removed run" -k "A removed run without" --timeout 120

# Changed words, highlighting and paired lines of a workspace's diff

Write every body in `red/plugin/workspace/diff.blood`, `highlight.blood` and `paired.blood`. The Rust is `rust/red/src/plugin/workspace/diff.rs` and `workspace/paired.rs`, and in `rust/red/src/plugin/workspace.rs` the lines that the stubs name. Improvements: none.

- Rust finds changed words with the crate `similar`. `red/editing/diff.blood` has its line diff. If words need something else, put it in `word_diff.blood`, and don't change `red/editing`. Rust's limits for the size of a block and its deadline stay.
- No test here reaches `highlight.blood`. The drawing comes later and is compared with 48 recorded walks. Read your code against the Rust once more before you finish, above all the byte offsets.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
