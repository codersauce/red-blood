model: ada
effort: xhigh
kind: signatures
write: vimlet/
check: blood check && blood lint vimlet

# Write the types and signatures of vimlet in Blood

vimlet is a Vim engine of 6,000 lines without any screen or file. Declare all of it in Blood, so that other workers can fill in the bodies independently, file by file. The Rust is in `rust/vimlet/src`.

**What to write**

- Every type with its fields, variants and doc comments, public or not. Trivial derives and constants are finished code, not signatures.
- Every function with its final signature. That includes the private helpers that more than one file uses. A private helper that only one file needs can wait for whoever fills in that file.
- Each body calls `todo.port("FILE:LINE NAME")`, naming the place in the Rust, such as `todo.port("vimlet/src/registers.rs:41 write")`. Bodies of up to three lines, such as a getter, can be ported right away.
- Leave out `guide/`, the Ropey feature and anything that only serves Rust.

**Files** (the number is the line where the part starts in the Rust file)

- `vimlet`: what `lib.rs` says about the library, shortened to what a Blood user needs
- `text`, `types`, `registers`, `command_line`
- `motion/types` 9, `motion/resolver` 196, `motion/resolve` 358, `motion/operator` 607 from `motion.rs`; `motion/block`, `motion/objects`
- `engine/pending` 31, `engine/state` 157, `engine/session` 373, `engine/resume` 767 from `engine/mod.rs`
- `engine/keys` 8, `engine/actions` 135, `engine/operations` 350 from `engine/api.rs`
- `engine/edits/resolve` 12, `engine/edits/operator` 275 from `engine/edits.rs`
- `engine/parser`, `engine/execute`, `engine/insert`, `engine/put`, `engine/visual`, `engine/playback`, `engine/macro_transaction`

All of them share one package and the namespace `vimlet`, so private names have to be unique across files. Put a function into the file whose topic it belongs to, even if that moves it by a few lines.

**Decisions that matter most**

- **The text belongs to the host.** Red's text is a large buffer in chunks, and most tests use a plain string. Rust passes `&dyn TextSource` and `&dyn Geometry` inside `DocumentView`. Blood has no trait objects. Find the simplest design where a host brings its own text and widths, nothing copies the text, and most functions stay easy to read. Generic traits are the first candidate. Try it in a small test program before you commit to it, including a text source made of chunks and calls through several functions. Explain in your reply what you tried and what you rejected.
- **`TextSource` returns borrowed text** (`Cow<str>`) for a slice, and only allocates when the slice crosses a chunk. Keep that if Blood can express it. If not, say what it costs.
- **Who owns what:** `Session` and `EditingState` are separate in Rust, and the host passes both. Keep that.
- **Private fields** stay private. The host's side of the API has to be enough for red, which uses vimlet in `rust/red/src/editor/file_vim.rs` and `rust/red/src/editing/textarea.rs`. Read both.
- `usize` becomes `u64`, `char` becomes `std.text.Char`.

`unicode.text_width` in `pkg/unicode` gives the width of a grapheme like the crate `unicode-width`. Someone else is filling it in at the moment. `std.text` has the grapheme functions.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, and with anything in the Rust that you couldn't express.
