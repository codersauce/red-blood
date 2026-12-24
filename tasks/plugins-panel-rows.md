model: astra
effort: high
kind: translation
write: red/plugin/panel/row_panel.blood
write: red/plugin/panel/row_search.blood
write: red/plugin/panel/render/panel.blood
write: red/plugin/panel/render/rows.blood
check: ! grep -n "todo.port" red/plugin/panel/row_panel.blood red/plugin/panel/row_search.blood red/plugin/panel/render/panel.blood red/plugin/panel/render/rows.blood && blood check && blood lint red/plugin

# Rows and trees in red's plugin panels, their search, and how they're drawn

Write every body in these four files. The declarations in `red/plugin/panel/` were written so that seven jobs can fill them in, several at the same time. The Rust is `rust/red/src/plugin/panel.rs`, and each stub names its line. The tests are there too, but many of them need the code of the other jobs, so they can't pass before everything is merged. Run those that can, and list in your reply which ones you ran and what stopped the others. Compare every branch with the Rust, because the check can't show most mistakes yet.

`render_text_spans`, `text_panel_span_style` and `render_prompt_rails` in `render/rows.blood` belong to conversations and are included. Improvements: none.

- `red/plugin/tree/` is finished and holds the state of trees. `red/plugin/workspace/render_rows.blood` draws the same segments for workspaces. Its Rust differs in places, so use it as a model for style only.
- Drawing a panel may only take time for the rows that are visible.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. All files of this package share the namespace `red.plugin`, and other jobs write the neighboring files at the same time, so give new private helpers names that can't collide. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
