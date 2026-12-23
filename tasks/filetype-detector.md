model: ada
effort: xhigh
write: red/filetype/filetype.blood
write: red/filetype/detector.blood
write: red/filetype/matching.blood
write: red/filetype/document.blood
write: red/filetype/context.blood
write: red/filetype/config.blood
write: red/filetype/modeline.blood
check: blood check && blood lint red/filetype && blood test 'red.filetype.recordings that need no handler agree for strings and ropes'

# Detect file types, apart from the handlers and content rules

Write the bodies of these seven files. You designed them: `red/filetype/README.md` has the Rust lines and the rules, in "Host and lifetime contract" and "Detector". The tables are done.

- The check replays the 4,858 recordings that Rust answers without calling `handle` or `contents`, each as a string and as a rope. The rest needs the next job, so leave those two calls and the bodies in `handlers/` and `contents.blood` alone.
- Those recordings don't reach `LocalFiles`. Add a small test for it with real files in a temporary folder: an executable, `configure.ac` in both folders, Hare sources at the depth limit, and a dangling link.
- Also add a test that a detector with new settings and an old `Work` gives the same answers as with a new `Work`, and one for the foreground budgets with a rope: 8,192 bytes, 2,048 characters and 100 lines.
- Keep the Rust's order of steps, so that both can be compared.
- Measure a known extension, an unknown name, and a new detector, as `show_speed` in `tools/recorder/crates/src/filetype.rs` does. The limits are 50 µs, 50 µs and 5 ms.
- Files stay under 500 lines, and functions stay short enough to read in one go.
