model: astra
effort: high
kind: translate
write: red/syntax/explore/
check: blood check && blood lint red/syntax && tools/limited --gb 6 --seconds 300 -- blood test red/syntax -k red.syntax.explore

# Port code exploring without its panel

Fill in the bodies in `red/syntax/explore/`. The Rust is `rust/red/src/explore/` (`mod.rs`, `analyze.rs`, `index.rs`). The panel (`editor/explore_ui.rs`) comes in a later phase.

- `red/syntax/document.blood` owns the tree of an open buffer (improvement 15 in `IMPROVEMENTS.md`), and `ParseJob` takes it to a worker thread. Files that aren't open get parsed by the worker that scans them.
- `git` is started in one private function, without a shell, with the Rust's arguments. Improvement 3 replaces it in phase 4. A review base or a file name that starts with `-` must not be read as an option.
- The scan reads at most 400 files in the Rust's order. The Rust uses the crate `ignore`. `red/search/ignore.blood` reads `.gitignore` as that crate does. Use it, and say where the scan differs.
- A bug in a file of the workspace, such as broken UTF-8 or a link in a circle, never ends the scan.

The tests are in `red/syntax/recorded/` and `explore_tests.blood`, and the recordings in `red/syntax/fixtures`. All tests of exploring pass at the end. Don't change them.

Measure the analysis of `fixtures/real/main.rs`, and a scan of the 400 first files of `rust/red`.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- The signatures are reviewed. A private helper may be added or dropped. If a signature turns out wrong, use it if you can and say in your reply what you would change.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
