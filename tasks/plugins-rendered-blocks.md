model: astra
effort: high
kind: translate
write: red/ui/markdown/renderer.blood
write: red/ui/markdown/lines.blood
write: red/ui/markdown/blocks.blood
write: red/ui/markdown/table.blood
write: red/ui/markdown/table_layout.blood
check: blood check && blood lint red/ui && blood test red/ui -k red.ui.markdown -k "recorded markdown" --timeout 120

# Markdown blocks, lists and tables

Write every body in `red/ui/markdown/renderer.blood`, `lines.blood` and `table.blood` that still calls `todo.port`. The Rust is in `rust/red/src/ui/markdown.rs`, at the lines that the stubs name. The start and the end of a block may move to `blocks.blood`, and measuring and drawing a table to `table_layout.blood`, if that keeps the files short.

No improvements are included. `pkg/cmark` is the port of `pulldown-cmark`, so its events match the Rust ones. Set the same options. `red/ui/fixtures/rendered.jsonl` holds what Rust red answers.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. Private names must be unique in `red.ui.markdown`, because all its files share one namespace. Don't change a signature without need, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
