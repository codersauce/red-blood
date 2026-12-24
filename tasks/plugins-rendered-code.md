model: astra
effort: high
kind: translate
write: red/ui/markdown/code.blood
write: red/ui/markdown/diff.blood
write: red/ui/markdown/diff_lines.blood
check: blood check && blood lint red/ui && blood test red/ui -k "recorded code" -k "recorded source" -k "recorded diff" -k "line local highlighting" -k "line style sweep" --timeout 120

# Source code and diffs in panels

Write every body in `red/ui/markdown/code.blood` and `diff.blood` that still calls `todo.port`. The Rust is in `rust/red/src/ui/markdown.rs`, at the lines that the stubs name. If `diff.blood` needs long functions, put the painting of one hunk in `diff_lines.blood`.

No improvements are included. `red/ui/fixtures/rendered.jsonl` holds what Rust red answers. The port already has the line diff that Rust gets from `similar`, in `red/editing/diff.blood` and `line_hunks.blood`, and the colors in `red.theme.DiffPalette`. Use them. If one lacks something, say what in your reply rather than writing a second diff.

Highlighting a file must not visit all its captures for every line. That's what the sweep is for, and its test counts the visits.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. Private names must be unique in `red.ui.markdown`, because all its files share one namespace. Don't change a signature without need, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
