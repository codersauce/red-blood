model: astra
effort: high
kind: translate
write: red/ui/action_bar/action.blood
write: red/ui/action_bar/bar.blood
write: red/ui/action_bar/menu.blood
write: red/ui/action_bar/pack.blood
write: red/ui/confirmation/dialog.blood
write: red/ui/confirmation/layout.blood
write: red/ui/dialog.blood
write: red/ui/dialogs.blood
write: red/ui/icons.blood
write: red/ui/file_icons.blood
write: red/ui/statusline_layout/styles.blood
check: blood check && blood lint red/ui && blood test red/ui
on: ui-grid

# Port red's action bars, confirmations and icons

Replace every `todo.port` that's left in `red/ui` with the code of the Rust lines it names, in `rust/red/src/ui`. The signatures and tests are finished, and the screen grid is ported. `red/ui/fixtures` has every width of several action bars, and 80 confirmations with random keys, clicks and resizes.

- **Improvement 12:** `Dialog` is a closed enum, and shared calls go through its derived `Component`. The action menu opens above whatever dialog is open. Read the comments in `dialog.blood` and `dialogs.blood`.
- **Icons** come from `picker_file_icon`, `picker_file_icon_color` and `picker_kind_icon` in `ui/picker.rs`. Put them in the new file `file_icons.blood`, as one table with a row per file type, instead of one long `match` per question. Names win over extensions, as in the Rust.
- An action bar gets laid out on every frame. Don't copy actions to find out which ones fit.
- Don't change a test, a fixture or `package.blood`. If one seems wrong, stop there and say why.
- Keep the Rust's names, order and rules. There are no improvements in this task except where a comment names one. What looks like a bug gets ported as it is and named in your reply, with file, line and shortest input.
- If a signature turns out clumsy or wrong, use it if you can, and say in your reply what you'd change. A private helper may be added or dropped.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.
