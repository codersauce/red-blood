model: ada
effort: high
kind: translation
write: red/plugin/workspace/rows.blood
write: red/plugin/workspace/actions.blood
write: red/plugin/workspace/action_list.blood
write: red/plugin/workspace/detail.blood
write: red/plugin/workspace/layout.blood
write: red/plugin/workspace/manager.blood
write: red/plugin/workspace/mouse.blood
check: blood check && blood lint red/plugin && blood test red/plugin/workspace/model_tests.blood red/plugin/workspace/detail_tests.blood --timeout 120 && blood test red/plugin/workspace -k "Workspace zoom restores" -k "Responsive layout" -k "Passive detail preview" -k "Wide continuations" --timeout 120

# Keep the state of a plugin's full-screen workspace, and move around in it

Write every body in these files, except `WorkspaceManager.render` in `manager.blood`, which the next job writes. The Rust is `rust/red/src/plugin/workspace.rs`. Changed words, highlighting and pairs are finished, in `diff`, `highlight` and `paired`. Improvements: none.

`layout.blood` computes the panes and columns once, and scrolling, clicks and drawing all use it. Rust computes them again in each place, with small differences that the comments in the files name. Keep what the user sees in Rust.

The check leaves out the tests that draw.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
