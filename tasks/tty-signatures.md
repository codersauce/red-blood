model: ada
effort: xhigh
kind: signatures
write: pkg/tty/
check: blood check && blood lint pkg/tty

# Write the types and signatures of the terminal package `tty`

red talks to the terminal through crossterm 0.27, in a modified copy: `rust/red/vendor/crossterm`, explained in `rust/red/vendor/CROSSTERM.md`. Declare the part red uses as our own package, `pkg/tty`, so that other workers can fill in the bodies file by file. It only has to run on macOS and Linux. red uses it in `rust/red/src/terminal_input.rs`, `keyboard.rs`, `terminal_output.rs`, `main.rs` and `editor.rs`.

**Parts**

- **Events:** all of crossterm's event types that Unix can produce, in `src/event.rs`, including the ones that red adds, such as `TerminalAppearance`. Modifiers and key states are sets of flags. red also sends events between two of its processes as JSON. That comes much later, but the types must allow it.
- **Key parser:** `src/event/sys/unix/parse.rs`. A function from bytes to an event, "more bytes needed" or "not an event". red only reads keys in raw mode, so a line feed is always Ctrl+J. Numbers need care: for a mouse report at position 0, the Rust wraps around to 65535, but in Blood an overflow ends the program. No input may ever do that. The replies that crossterm keeps to itself (cursor position, keyboard flags, device attributes) are results too.
- **Input buffer:** `Parser` in `src/event/source/unix.rs`, with its two waiting times and the rules for a lone Escape. Whoever calls it passes the current time, so that tests don't have to wait. One private function per rule.
- **Reading:** `src/event/source/unix/mio.rs` and `src/event/read.rs`. Wait for input, a changed window size or a wake-up from another thread, with a timeout. In red, `poll` and `read` are global. Ours can be a value that the editor owns.
- **Terminal state:** raw mode, window size, and whether the keyboard supports Kitty's protocol, with crossterm's limits on waiting for the answer.
- **Output:** functions that add the bytes of a command to a buffer: alternate screen, bracketed paste, focus reports, mouse capture, line wrap, synchronized updates, clearing, cursor position, visibility and shape, colors and attributes. Only the ones red uses. The bytes are the same as crossterm's.
- **Clean-up after a crash:** an overflow or a bad index ends a Blood program without running our code. Blood restores the terminal and prints a text that was registered in advance. Find out how that works (`std.sys.Tty`, `blood guide`, `pkg/terminal` in the Blood packages), and declare what red needs: raw mode off, and exactly the bytes that red's panic hook in `src/main.rs` writes. If only `pkg/terminal` can do it, say so.

**Not in this package:** red's own choice of a keyboard protocol, its handling of quick resizes and its drawing. They're ported with red.

**What to write**

- All types with fields, variants and doc comments, and every function that more than one file uses. Bodies call `todo.port("FILE:LINE NAME")`, naming the place in the Rust, with `todo` as a dependency (see `pkg/unicode`). Constants, derives and bodies of up to three lines can be real.
- One topic per file, such as `event`, `parse/keys`, `parse/csi`, `parse/mouse`, `parse/replies`, `input`, `reader`, `mode`, `output`, `cleanup`. The Rust parser has 906 lines, so plan its files for the workers.
- Choose the simplest types that Blood's `match` handles well.
- crossterm's licence is MIT. Put a copy into `pkg/tty/LICENSE-crossterm`.
- Leave `pkg/tty/fixtures/` alone.

Reply with: the design decisions, what the crash clean-up can and can't do, anything you tried and rejected, and how you'd split the bodies into jobs.
