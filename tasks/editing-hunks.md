model: astra
effort: high
kind: translate
write: red/editing/line_hunks.blood
write: red/editing/diff.blood
write: red/editing/motion.blood
write: red/editing/keyboard.blood
write: red/editing/register.blood
check: blood check && blood lint red/editing && blood test red/editing -k "recorded" -k "hunk" -k "diff" -k "keyboard" -k "word" -k "anchor"

# Port red's line differences, motions and keyboard setup

Replace every `todo.port` in the files above with the code of the Rust lines it names, in `rust/red/src`. The signatures and tests are finished. `red/editing/fixtures/hunks.jsonl` has 400 pairs of texts, and `motions.jsonl` every motion from every position of 8 texts.

- **The differences come from the crate `similar` 2.6.0,** whose source is in `third_party/similar`. Port what red uses into the new file `diff.blood`: Myers' algorithm with its deadline, for lines and for characters, with the steps that `TextDiff` and `capture_diff` add before and after. The result has to be the same, not only a valid difference. Leave the rest of the crate out. A line of a document ends at `\n` here, but find out how `diff_lines` splits text at a lone `\r`, and keep whatever the recordings show.
- **It runs while the user types,** each time a program changes a file. Two equal texts of 10 MB, and two that differ in one line, take no longer than in Rust. Compare lines by hash or by number, not as text over and over. Say what you measured.
- **`motion`** asks vimlet, and only translates positions. It never copies the text. Some tests need `red.text.buffer`, which another job is writing. If its bodies are still missing in your copy, those tests can't pass yet. Test your code with a small program that uses a rope directly, and list the tests that are left.
- **`keyboard`** uses `pkg/tty`. Read its README first.
- `red/editing/window` is another job. Its tests may fail.
- Don't change a test, a fixture or `package.blood`. If one seems wrong, stop there and say why.
- Keep the Rust's names, order and rules. There are no improvements in this task. What looks like a bug gets ported as it is and named in your reply, with file, line and shortest input.
- If a signature turns out clumsy or wrong, use it if you can, and say in your reply what you'd change. A private helper may be added or dropped.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.
