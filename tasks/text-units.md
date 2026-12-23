model: astra
effort: high
kind: translate
write: red/text/unicode_utils.blood
write: red/text/unicode_utils/
write: red/text/text_layout.blood
write: red/text/text_position.blood
write: red/text/tab_stops.blood
write: red/text/indent.blood
check: blood check && blood lint red/text && blood test red/text -k red.text.recordings -k red.text.unicode_utils -k red.text.text_layout -k red.text.indent -k red.text.text_position

# Port red's widths, columns and layout of lines

Replace every `todo.port` in the files above with the code of the Rust lines it names, in `rust/red/src`. The signatures and tests are finished, and 511 recorded lines hold what Rust red answers. If `-k` doesn't pick the right tests, run `blood test red/text` and look at those outside `red.text.buffer` and `red.text.undo`, which other jobs write.

- Don't change a test, a fixture or `package.blood`. If one seems wrong, stop there and say why.
- **These functions run for every visible line of every frame.** Plain ASCII takes a fast path. Measuring, finding a column and laying out a line create no strings. Text gets borrowed wherever the signature allows it. Check with a small temporary program that a 200-column ASCII line and one full of CJK and emoji allocate nothing when measured, and give the numbers.
- Only `\n` ends a line, and a `\r` right before it belongs to the ending (improvement 32). There are no other improvements in this task.
- Keep the Rust's names, order and rules. What looks like a bug gets ported as it is and named in your reply, with file, line and shortest input.
- If a signature turns out clumsy or wrong, use it if you can, and say in your reply what you'd change. A private helper may be added or dropped.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.
