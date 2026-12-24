model: astra
effort: high
kind: translation
write: red/plugin/panel/text_panel/search.blood
write: red/plugin/panel/text_panel/search_input.blood
write: red/plugin/panel/text_panel/scrollback.blood
write: red/plugin/panel/text_panel/motions.blood
write: red/plugin/panel/text_panel/words.blood
write: red/plugin/panel/keys.blood
check: ! grep -n "todo.port" red/plugin/panel/text_panel/search.blood red/plugin/panel/text_panel/search_input.blood red/plugin/panel/text_panel/scrollback.blood red/plugin/panel/text_panel/motions.blood red/plugin/panel/text_panel/words.blood red/plugin/panel/keys.blood && blood check && blood lint red/plugin && ! blood test red/plugin/panel --timeout 120 2>&1 | grep '^  fail' | grep -v 'not ported yet'

# Search, motions and reading keys in red's conversations

Write every body in these six files. The Rust is `rust/red/src/plugin/panel.rs`, and each stub names its line. The panels themselves, their sizes, the rows, the view, the geometry and the layout are written already, so read them first and use what's there. Two other jobs fill in the rest at the same time. The tests are there too, but many need the other jobs' code, so they can't pass yet. Run those that can (`blood test red/plugin/panel --timeout 120`), and list in your reply which ones you ran and what stopped the others. Compare every branch with the Rust, because the check can't show most mistakes yet.

Improvements 24 and 28 in `IMPROVEMENTS.md` are included, and no other one.

- **Every move** goes through the view's `viewport`, the only place that knows the scroll position and whether the view follows new text. Rust keeps both a second time and sometimes forgets to copy them back.
- **Offsets** count graphemes from the start of the conversation. A row knows its first one, and `text_layout_line` returns the row's cells with offsets from the start of their block. Look at `text_panel/layout.blood` for how to add them up.
- **Search results** stay until the text or the search changes. `prepare_text_panel_matches` fills them, and painting only borrows them.
- Counts, pending `f`, `[` and `g`, visual mode, and what Escape ends first have to stay in Rust's order. `keys.blood` returns the same events as Rust, with the same names.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. All files of this package share the namespace `red.plugin`, and other jobs write the neighboring files at the same time, so give new private helpers names that can't collide. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
