model: astra
effort: high
kind: translation
write: red/plugin/panel/manager.blood
write: red/plugin/panel/sizes.blood
write: red/plugin/panel/docking.blood
write: red/plugin/panel/placement.blood
write: red/plugin/panel/restore.blood
write: red/plugin/panel/updates.blood
check: ! grep -n "todo.port" red/plugin/panel/manager.blood red/plugin/panel/sizes.blood red/plugin/panel/docking.blood red/plugin/panel/placement.blood red/plugin/panel/restore.blood red/plugin/panel/updates.blood && blood check && blood lint red/plugin

# Keep red's plugin panels: sizes, docking, places and restoring

Write every body in these six files. The declarations in `red/plugin/panel/` were written so that seven jobs can fill them in, several at the same time. The Rust is `rust/red/src/plugin/panel.rs`, and each stub names its line. The tests are there too, but many of them need the code of the other jobs, so they can't pass before everything is merged. Run those that can, and list in your reply which ones you ran and what stopped the others. Compare every branch with the Rust, because the check can't show most mistakes yet.

Improvement 24 in `IMPROVEMENTS.md` is in the signatures: `focus_panel` and `restore_panel_focus` take the real width of the terminal. Rust passes `usize::MAX` for panels at the top and bottom, which ends the editor (`BUGS.md`). No other improvement is included.

- Panels and text panels are two lists with an index by ID. The order that users can see, such as in snapshots, places and `focusable_ids_for_side`, has to be Rust's.
- A panel's saved layout, its default layout and its remembered size are three things. `docking_tests`, `sizes_tests` and `restore_tests` hold the rules.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. All files of this package share the namespace `red.plugin`, and other jobs write the neighboring files at the same time, so give new private helpers names that can't collide. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
