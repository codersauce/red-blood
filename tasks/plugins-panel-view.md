model: astra
effort: high
kind: translation
write: red/plugin/panel/text_panel/types.blood
write: red/plugin/panel/text_panel/view.blood
write: red/plugin/panel/text_panel/composer.blood
write: red/plugin/panel/text_panel/content.blood
write: red/plugin/panel/text_panel/geometry.blood
check: ! grep -n "todo.port" red/plugin/panel/text_panel/types.blood red/plugin/panel/text_panel/view.blood red/plugin/panel/text_panel/composer.blood red/plugin/panel/text_panel/content.blood red/plugin/panel/text_panel/geometry.blood && blood check && blood lint red/plugin

# One view and one geometry for conversations in red's plugin panels

Write every body in these five files. The declarations in `red/plugin/panel/` were written so that seven jobs can fill them in, several at the same time. The Rust is `rust/red/src/plugin/panel.rs`, and each stub names its line. The tests are there too, but many of them need the code of the other jobs, so they can't pass before everything is merged. Run those that can, and list in your reply which ones you ran and what stopped the others. Compare every branch with the Rust, because the check can't show most mistakes yet.

Improvement 24 in `IMPROVEMENTS.md` is included, and no other one:

- **One view:** a view holds everything that the conversation and the session picker each have for themselves. Entering and leaving the picker swaps the whole view.
- **One geometry:** `text_panel_geometry` says for a panel of a given size what each row and column shows. **What `render_text_panel` draws decides** (`panel.rs:6358`), for every size, also when there's no room. Seven Rust functions compute parts of it today and disagree in small ways (`:1585, 1598, 4994, 5533, 5639, 5851, 6358`). Clicks, drags, links and the cursor will ask this geometry, so they hit what's drawn. Where a function here differs from its Rust line for that reason, say it in a short comment, and list it in your reply with the smallest example.
- Navigation keeps Rust's number of rows (`:1585`), which is at least one. If that number differs from the drawn rows in more than this, follow the drawing and list it.

The prompt is `red.ui.PromptBuffer`. Another session is writing its bodies right now, so code that creates a prompt can't run yet.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. All files of this package share the namespace `red.plugin`, and other jobs write the neighboring files at the same time, so give new private helpers names that can't collide. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
