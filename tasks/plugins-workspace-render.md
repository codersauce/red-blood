model: astra
effort: high
kind: translation
write: red/plugin/workspace/render_frame.blood
write: red/plugin/workspace/render_rows.blood
write: red/plugin/workspace/render_detail.blood
write: red/plugin/workspace/render_paired.blood
write: red/plugin/workspace/render_code.blood
write: red/plugin/workspace/highlight.blood
write: red/plugin/workspace/diff.blood
write: red/plugin/workspace/manager.blood
check: blood check && blood lint red/plugin && blood test red/plugin/workspace --timeout 120

# Draw a plugin's full-screen workspace

Write every body in `red/plugin/workspace/` that still calls `todo.port`, all of it drawing and highlighting. The state, the movement and the layout are finished in `rows`, `actions`, `detail`, `layout` and `paired`, and the drawing uses their geometry. `WorkspaceManager.render` goes into `render_frame.blood`. The Rust is `rust/red/src/plugin/workspace.rs` and `workspace/diff.rs`. Improvements: none.

- `walks_tests.blood` compares every row and style with 48 recorded walks.
- Rust finds changed words with the crate `similar`. `red/editing/diff.blood` has its line diff. If words need something else, put it next to that in a file of its own under `red/plugin/workspace/`, and don't change `red/editing`.
- Large diffs get scrolled, so the time for a frame may only depend on what's visible.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
