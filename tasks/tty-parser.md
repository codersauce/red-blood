model: astra
kind: translate
write: pkg/tty/parse/
write: pkg/tty/event.blood
write: pkg/tty/input.blood
write: pkg/tty/output.blood
check: blood check && blood lint pkg/tty && blood test pkg/tty

# Port the terminal's key parser, input buffer and output commands

Fill in every `todo.port` in the files above. Each names its place in the Rust, under `rust/red/vendor/crossterm/src`. The signatures are final. If one can't work, say why in your reply instead of changing it. This task includes no improvements.

- `pkg/tty/recordings_tests.blood` compares 4,067 inputs, 500 streams with pauses, and 26 commands with red's modified crossterm. Its answers come from an optimized build, where numbers wrap around instead of ending the program. In Blood an overflow or a bad index ends the program, and these bytes come from outside. So **no input may ever trap**, however broken it is. Check every index and every calculation with that in mind.
- red only reads keys in raw mode, so a line feed is always Ctrl+J.
- crossterm gives Caps Lock and Num Lock the same bit, and reads only the first byte of the keyboard flags. Keep both.
- Split long functions into named steps. The functional keys make a long table, so choose a form that is easy to check against the Rust.
- `advance` runs for every byte of a paste, and a paste can have megabytes. The Rust looks at the whole buffer for each byte in a few places. Keep the work per byte constant.
- Before you finish, send at least a million random byte strings of up to 20 bytes through `parse_event` and `Parser.advance`, half of them beginning with `ESC [`. Use a memory and time limit, and leave that program out of the project.

In your reply, name the calculations where the Rust can wrap around.
