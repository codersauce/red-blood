model: astra
effort: high
kind: translation
write: red/plugin/panel/render/text_panel.blood
write: red/plugin/panel/render/composer.blood
write: red/plugin/panel/render/header.blood
write: red/plugin/panel/render/hints.blood
write: red/plugin/panel/render/picker.blood
write: red/plugin/panel/render/preview.blood
write: red/plugin/panel/config.blood
check: ! grep -n "todo.port" red/plugin/panel/render/text_panel.blood red/plugin/panel/render/composer.blood red/plugin/panel/render/header.blood red/plugin/panel/render/hints.blood red/plugin/panel/render/picker.blood red/plugin/panel/render/preview.blood red/plugin/panel/config.blood && blood check && blood lint red/plugin && ! blood test red/plugin/panel --timeout 120 2>&1 | grep '^  fail' | grep -v 'not ported yet'

# Drawing conversations and pickers in red's plugin panels

Write every body in these seven files. The Rust is `rust/red/src/plugin/panel.rs`, and each stub names its line. The panels themselves, their sizes, the rows, the view, the geometry and the layout are written already, so read them first and use what's there. Two other jobs fill in the rest at the same time. The tests are there too, but many need the other jobs' code, so they can't pass yet. Run those that can (`blood test red/plugin/panel --timeout 120`), and list in your reply which ones you ran and what stopped the others. Compare every branch with the Rust, because the check can't show most mistakes yet.

Improvements 24 and 28 in `IMPROVEMENTS.md` are included, and no other one.

- **`render_text_panel` (`:6358`) decides what's right.** `text_panel_geometry` was written from it. Draw into the rectangles that it returns, in Rust's order, because later parts cover earlier ones in tiny panes. If a rectangle doesn't match what the Rust draws, that's a mistake in `text_panel/geometry.blood`: don't work around it, but describe it in your reply with the size and the shortest content.
- **Only what's visible gets drawn.** A frame's cost may not depend on the length of the conversation. Borrow the rows and the search results, and don't copy them.
- **Two sets of links:** `text_layout_line` has link numbers from the start of the block. `text_panel_link_id` turns them into the ones that `selected_link` holds.
- What's left out first when there's little room (labels, details, hints, actions) has to stay in Rust's order for every width, also with wide characters.
- `config.blood` only misses the conversion of an action into one for the user interface (`:267`).

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. All files of this package share the namespace `red.plugin`, and other jobs write the neighboring files at the same time, so give new private helpers names that can't collide. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
