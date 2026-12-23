model: astra
effort: high
kind: translate
write: red/theme/
write: red/assets/
check: blood check && blood lint red/theme red/assets && blood test red/theme red/assets

# Port red's themes and assets

Replace every `todo.port` in `red/theme` and `red/assets` with the code of the Rust lines it names, in `rust/red/src`. The signatures and tests are finished. This task has no improvements, except for one bug: cut letters in a color such as `#1éé1` are an error here, and end the program in Rust. The tests say so.

- All tests have to pass as they are, among them 134 themes, 460 colors and 89 imports recorded from Rust red. Don't change a test, a fixture or `package.blood`. If one seems wrong, stop there and say why.
- Keep the Rust's names, order and rules. Error texts are red's and serde's, letter by letter, where a recording has them. Find the smallest general way to get serde's texts. A table that lists the recorded cases isn't one.
- `Theme.get_style` gets called for every token on the screen. Look scopes up without building lists or strings.
- If a signature turns out clumsy or wrong, use it if you can, and say in your reply what you'd change. A private helper may be added or dropped.
- Remove the dependency on `todo` in your reply's wish list, not in the file, if nothing calls it any more.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.

Reply with anything that differs from the Rust, and bugs you noticed in it, with file, line and shortest input.
