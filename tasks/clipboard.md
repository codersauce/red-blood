model: astra
kind: translate-unproven
write: pkg/clipboard/
check: blood check && blood lint pkg/clipboard && blood test pkg/clipboard

# Read and write the system clipboard

red copies and pastes text through the crate `arboard`. Create `pkg/clipboard` with what red uses (`NativeClipboardProvider` in `rust/red/src/clipboard.rs`): connect, read text, write text, for the clipboard and for Linux's primary selection. Copying through the terminal (`clipboard/transport.rs`) isn't part of this. It gets ported with the editor.

**Never touch the real clipboard while you work or in a test.** Tests run on people's own computers.

- **On macOS,** use `NSPasteboard` as `third_party/arboard/osx.rs` does: the first item that has text, and "no text" apart from an error. A small Objective-C or C file is fine, with an autorelease pool around each call and nothing kept that isn't released. `generalPasteboard` can be missing when nobody is logged in, and that must be an error. Tests use a pasteboard of their own, from `pasteboardWithUniqueName`, and release it.
- **On Linux,** call helper programs: `wl-copy` and `wl-paste` under Wayland, otherwise `xclip`, otherwise `xsel`. Connecting fails with a clear message if there's no display or no helper. That's a planned difference from `arboard`, which speaks X11 itself. The programs stay in the background to serve the text, so don't wait for them to end or for their output to close, and leave no zombies behind. An empty clipboard is "no text", not an error. Give up after 2 seconds.
- Write that part so that it works on macOS too, and test it with small fake programs in a temporary folder: which one gets chosen for which environment, their exact arguments, texts of 1 MB, texts with zero bytes and without a line end at the end, a helper that hangs, one that fails, and one that stays in the background with its output open.
- Texts are UTF-8. Say what happens with a clipboard that holds something else.
- Reading may take a while. Say in the comments that the editor has to call it outside of its main loop.

Split it into files that each do one thing. `README.md` with an example, and the licence. `pkg/skim` shows the form.

Reply with what only a test on a real Linux desktop can show.
