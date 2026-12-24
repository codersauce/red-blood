model: astra
effort: high
kind: translate
write: red/ui/text_link.blood
write: red/ui/markdown/spans.blood
write: red/ui/markdown/wrap.blood
write: red/ui/markdown/words.blood
check: blood check && blood lint red/ui && blood test red/ui -k red.ui.text_link -k "recorded links" -k "recorded plain" -k "recorded wrap" -k "plain text wraps" -k "unicode and long tokens" --timeout 120

# Links in text, spans and wrapping

Write every body that still calls `todo.port` in `red/ui/text_link.blood`, `red/ui/markdown/spans.blood` and `wrap.blood`. The Rust is `rust/red/src/ui/text_link.rs`, and in `rust/red/src/ui/markdown.rs` the functions that the stubs name, with `StyledToken` and `styled_tokens`. If `wrap.blood` gets hard to read, put the splitting into words in `markdown/words.blood`.

No improvements are included. `red/ui/fixtures/links.jsonl` and `rendered.jsonl` hold what Rust red answers.

Panels wrap long conversations again while an agent writes, so nothing here may take quadratic time in the length of the text or a line. Cut grapheme clusters with `red.text.unicode_utils`, as the rest of the port does.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. Private names must be unique in `red.ui.markdown`, because all its files share one namespace. Don't change a signature without need, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
