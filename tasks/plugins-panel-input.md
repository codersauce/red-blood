model: astra
effort: high
kind: translation
write: red/plugin/panel/keymap.blood
write: red/plugin/panel/text_input.blood
write: red/plugin/panel/composer_keys.blood
write: red/plugin/panel/mouse.blood
write: red/plugin/panel/focus.blood
write: red/plugin/panel/cursor.blood
check: ! grep -n "todo.port" red/plugin/panel/keymap.blood red/plugin/panel/text_input.blood red/plugin/panel/composer_keys.blood red/plugin/panel/mouse.blood red/plugin/panel/focus.blood red/plugin/panel/cursor.blood && blood check && blood lint red/plugin && ! blood test red/plugin/panel --timeout 120 2>&1 | grep '^  fail' | grep -v 'not ported yet'

# Prompts, mouse, focus and the cursor in red's plugin panels

Write every body in these six files. The Rust is `rust/red/src/plugin/panel.rs`, and each stub names its line. The panels themselves, their sizes, the rows, the view, the geometry and the layout are written already, so read them first and use what's there. Two other jobs fill in the rest at the same time. The tests are there too, but many need the other jobs' code, so they can't pass yet. Run those that can (`blood test red/plugin/panel --timeout 120`), and list in your reply which ones you ran and what stopped the others. Compare every branch with the Rust, because the check can't show most mistakes yet.

Improvement 24 in `IMPROVEMENTS.md` is included, and no other one.

**One geometry.** `text_panel_geometry` says what each row and column shows, and it follows what red draws. Rust computes this again in `:1585, 1598, 4994, 5533, 5639, 5851` and gets it wrong in small ways: it counts a row of shortcuts as text, forgets the picker's header, its markers and the preview, and accepts clicks in the margins. Ask the geometry instead. Where the result differs from the Rust line for that reason, say it in a short comment, and list it in your reply with the smallest example.

- **Taking a part out of the panel and putting it back** is fine where Blood doesn't allow two exclusive loans at once, but every way out of the function has to put it back.
- **Focus** uses the real width of the terminal. Rust asks for an endless width in a pane at the top or bottom, and crashes with a prompt card in it.
- The order in which keys are offered to the search, the picker, the shortcuts, the prompt and the text has to stay Rust's. So do the names of all events that plugins get.
- A double click needs the same item twice within the same time as in Rust. The time comes from the caller or from `std.sys.Clock`, as the signatures say.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. All files of this package share the namespace `red.plugin`, and other jobs write the neighboring files at the same time, so give new private helpers names that can't collide. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
