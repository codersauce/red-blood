model: ada
effort: xhigh
kind: signatures
write: pkg/rope/
check: blood check && blood lint pkg/rope

# Design the text buffer `rope` and write its signatures

red keeps every open file in a Ropey rope (version 1.6.1). Blood has nothing like it, so we write our own package, `pkg/rope`. Other people then write tests and code against it, so settle its types and signatures now. This is the piece that everything else in the editor builds on.

**What it has to do**

- Hold UTF-8 text that changes in place: insert a text at a character, remove a range of characters.
- Convert between bytes, characters (Unicode scalar values), lines and UTF-16 units, in every direction red uses.
- Hand out borrowed parts: a slice, a line, the chunk around a byte. A slice counts from its own start and can be sliced again. `vimlet.TextSource` (`vimlet/text.blood`) reads a text through `len_bytes` and `chunk_at`. The adapter to it belongs to red, not here.
- Walk over characters, lines and chunks from any position, forwards and backwards.
- Turn into a `str`, compare with a `str` and with another rope, and copy itself quickly. red keeps a few real copies. Ropey shares memory between copies, and we don't.
- **Lines end where Ropey ends them:** at `\n`, `\r`, `\r\n` as one, U+000B, U+000C, U+0085, U+2028 and U+2029. `\r\n` counts once even when it's split between two blocks or put together by an edit. A slice that begins or ends between `\r` and `\n` counts the half it has as a line break.
- **Positions:** converting a byte in the middle of a character gives that character, and the same for the second UTF-16 unit. A position past the end ends the program, except in the functions that return an `Option`, as in Ropey.

**What red calls today,** found by the compiler. `Rope`: `from_str`, `len_bytes`, `len_chars`, `len_lines`, `line_to_char`, `try_line_to_char`, `line_to_byte`, `char_to_line`, `byte_to_line`, `char_to_byte`, `byte_to_char`, `try_byte_to_char`, `char`, `get_char`, `line`, `get_line`, `slice`, `get_slice`, `byte_slice`, `get_byte_slice`, `chars`, `chars_at`, `lines_at`, `chunks`, `insert`, `insert_char`, `remove`. `RopeSlice`: the same conversions, `slice`, `byte_slice`, `chars`, `chars_at`, `line`, `get_line`, `lines`, `lines_at`, `chunks`, `chunk_at_byte`, `as_str`, `len_utf16_cu`, `char_to_utf16_cu`, `utf16_cu_to_char`, `try_utf16_cu_to_char`. Iterators: `prev`, `reverse`, `reversed`. Look in `rust/red/src/buffer.rs`, `rust/red/src/editor/file_vim/apply.rs` and `rust/red/src/editing/motion.rs` to see how. Keep a name where it's clear. Offer one good way where Ropey has several.

**Speed** decides whether this design is used at all. These are Ropey's times on red's `src/editor.rs` (2 MB, 51,000 lines). We may take twice as long at most:

| | Ropey |
|---|---|
| Open the text | 394 µs |
| Copy it into a string | 53 µs |
| An insert or removal of 5 characters anywhere | 165 ns |
| Typing one character after another in one place | 60 ns |
| Line to character, character to line | 115 ns |
| Character to byte, byte to character, reading one character | 57 to 71 ns |
| Copying one line | 196 ns |
| Walking over all characters, each | 1.7 ns |

The plan's idea is text in blocks inside one buffer, with a tree of counts over the blocks. **Don't take it for granted.** Before you write the signatures, build small versions outside the project and time them on `rust/red/src/editor.rs`, with memory and time limits. Compare at least two designs. Files up to 10 MB have to stay quick, and a line can be very long.

**What to write**

- All public types and functions with doc comments, and private types with fields. Every body calls `todo.port("rope NAME")`, which needs `todo` as a dependency in `pkg/rope/package.blood` (see `pkg/unicode`). Getters of up to three lines can be real.
- Split it into files by topic, such as `rope`, `edit`, `convert`, `slice`, `iterate`, `tree`. Say in each file's first comment what it holds.
- Fields are private. Name the limits, such as the size of a block, and say what they were chosen for.
- Leave `pkg/rope/fixtures/` alone.

Reply with: the design and the ones you rejected, each with its measured times; what you couldn't express like Ropey; and which of the times above are at risk.
