model: astra
effort: high
kind: translation
write: red/editor/plugins/drawing.blood
write: red/editor/plugins/drawing_tests.blood
check: ! grep -n "todo.port" red/editor/plugins/drawing.blood && blood check && blood lint red/editor && blood test red/editor/plugins --timeout 120

# Draw what plugins put over and beside the text

Write the bodies in `red/editor/plugins/drawing.blood`: decorations in the text, signs beside the line numbers, floating overlays, and bars at the top of a window. The Rust is `rust/red/src/editor/rendering.rs`: 1632, 2004, 2690, 3024 and 3173, `rust/red/src/editor/surfaces.rs`, `editor/mouse.rs:318`, and in `rust/red/src/editor.rs` 5464 and 10779 to 10840. `red/plugin/{decoration,gutter,overlay,window_bar}.blood` have the finished managers. This task includes improvement **7**, and nothing else.

- **Which rows get painted again** is the hard part. Rust has three flags for it (`needs_render`, `needs_editor_windows_render`, `needs_motion_render`). Here it's a `Damage`, and `plan_plugin_rows` adds the rows of a changed window. Painting too little leaves old marks behind. The player of recordings compares every partial paint with a full one.
- Decorations have to fit wrapped lines, scrolled lines, tabs, wide characters and empty lines, and several can cover one place. The order decides which wins.
- A bar takes a row from its window, so text, cursor, clicks and the height for scrolling have to agree. `plugin_bar_height` is the only place that says so.
- `red/editor/rendering/{content,gutter,window_bar,overlays,frame}.blood` will call these functions. I connect them after the merge. Say in your reply what each call needs, with file and line.
- `red/editor/panes/surfaces.blood` already has `anchored_view`. If `red/editor` or `red/ui` has more of `surfaces.rs`, use that and delete the declaration here. The same goes for a declaration that nothing of this phase needs.

Recordings: `decorations`, `signs`, `overlays`, `window_bars`, and all of `bundled.jsonl` (the plugins `indent_guides` and `barbecue`).

**What every part has to know**

- The declarations and their comments decide. They were written by Ada and reviewed. The Rust line in each `todo.port` says where the body comes from, but the numbers in there can be off by up to 30 lines.
- `Runtime` stays outside of `Editor`. Functions without a `Runtime` parameter only note what plugins have to hear.
- **You can't run the recordings with plugins yet,** because nothing is connected. Read the ones named below in `red/fixtures/plugins/requests.jsonl` anyway: they show the answers and screens of Rust red. After the merge they decide. Test what works on its own, with expected values from there or from the Rust.
- Other jobs write the other files in `red/editor/plugins/` at the same time. If you call one of their functions, it still ends in `todo.port`. All files of `red.editor` share one namespace, so give new private helpers names that can't collide.
- Don't connect anything in files that this task doesn't let you write. If a signature has to change, change it and say so in your reply.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40, and comments only where the code can't say it. If a test is wrong, don't work around it, but say why in your reply. No `todo.port` may remain in the files you write, except where this task says so.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
