model: astra
effort: high
kind: translate-unproven
write: red/editor/rendering/
write: red/editor/scroll/
write: red/editor/display_layout/
write: red/editor/motions/ranges.blood
write: red/editor/geometry/
write: red/editor/construct.blood
write: red/editor/search/
write: red/editor/fixes_drawing_tests.blood
check: blood check && blood lint red

# Fix what a review found in drawing, scrolling and search

No improvement is included beyond 7 and 8, which are already in. Tests go to `red/editor/fixes_drawing_tests.blood`.

1. **The status line shows an old read-only mark** for up to two seconds, because `rendering/statusline/bar.blood:148` keeps the permission together with the Git branch. Rust asks at every frame (`src/editor/rendering.rs:861`). One system call for each frame that draws the status line is fine.
2. **Rows of untouched lines get laid out again after an edit** (improvement 8). `scroll/rows.blood:206` has a function that drops only the changed lines, and nobody calls it. Rows depend on a line's text and the settings, not on the document's revision, so an edit in one line must keep the others, also when lines get inserted above. Keep the cache's size limited.
3. **Dead code:** `scroll/view.blood` and `scroll/wrapped.blood` keep helpers that the walker replaced, one of them with a wrong result. Remove what nobody calls. Say clearly in `scroll/rows.blood` which value is a row's index and which is a count, since that has already caused one bug.
4. **Patterns that Rust reads differently:** `a{0,4097}` works in Rust and not here, and `\0` is an error in Rust and not here. For `[z-a]` Rust underlines `z-a` and says that the start has to come before the end. If `regex` or the parser it uses can't do one of these, say so and leave it.
5. **Rules in two places:** `rendering/statusline/indentation.blood:33` repeats what `construct.blood:190` says about languages and widths. Use one.
6. **A frame costs 0.9 ms** in a window of 200 by 60 while scrolling, and Rust's takes 0.65 with syntax colors. The spans of `RED_PERF=trace` say: prepare 52 µs, windows 184, compare 137, encode 79, flush 78, and about 300 that no span covers. Find those 300 first. Measure with a release build before and after, and make the frame cheaper without making the code harder to read.

**Prove each fix** with a test in the file named above. Take what has to happen from the Rust's code, and name its line in the test. After your work, `blood run red/play_recordings.blood` still has to say `274 passed`. Read only its last line, since it lists every failure.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
