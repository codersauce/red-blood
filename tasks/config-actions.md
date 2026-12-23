model: astra
effort: high
kind: translate
write: red/config/action/
write: red/config/keymap.blood
write: red/config/command.blood
write: red/config/editing_model.blood
write: red/config/schema/names.blood
write: red/config/notification/
check: blood check && blood lint red/config && blood test red/config -k "action" -k "keymap" -k "command" -k "notification" -k "mapping"

# Port red's actions, key bindings, commands and notifications

Replace every `todo.port` in the files above with the code of the Rust lines it names, in `rust/red/src`. The signatures and tests are finished. This task has no improvements.

- **Actions as JSON.** 379 actions in 18 families have to read and write exactly as serde does, including its error texts with every variant's name in Rust's order. `red/config/fixtures/actions.jsonl` has 26 recorded cases. The derived names in `Wire` exist so that no list has to be written by hand. Keep the per-family functions short, and prefer what a derive can do to a long `match`.
- **Looking up a key binding** happens for every key press. It creates no strings and copies no action.
- `red/config/recordings_tests.blood` also needs the loading of config files, which another job writes later. Its tests still fail. Tests that fail only because of that are fine. List them. If `-k` picks some of those, run the rest by name.
- Don't change a test, a fixture or `package.blood`. If one seems wrong, stop there and say why.
- Keep the Rust's names, order and rules. What looks like a bug gets ported as it is and named in your reply, with file, line and shortest input.
- If a signature turns out clumsy or wrong, use it if you can, and say in your reply what you'd change. A private helper may be added or dropped.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.
