model: astra
kind: translate
write: pkg/skim/
check: blood check && blood lint pkg/skim && blood test pkg/skim

# Port the fuzzy matcher of the pickers

Fill in `pkg/skim/skim.blood`. The Rust is in `third_party/fuzzy-matcher/skim.rs`, from `SkimScoreConfig` (line 284) on, and `util.rs`. Only `SkimMatcherV2` with its default settings is needed: smart case, no element limit, so no `simple_match`, no debug output and no other configurations. The scores decide the order of rows in red's pickers, so they have to be the same.

- **The matcher reuses its cells without clearing all of them,** and in a few searches with doubled letters that changes a score. It's a known bug that we keep. So keep one buffer of cells between calls, and grow and shrink it as `ScoreMatrix::new` does with `resize`. The tests ask one matcher about many rows, one after the other, to check it.
- **Speed:** a picker scores thousands of rows for every key press. In Rust, a row takes 126 ns for the pattern `ed`, 80 ns for `editor`, 38 ns for `zzz` and 50 ns for `src rend`, with the paths from `show_speed` in `tools/recorder/crates/src/skim.rs`. Write the same measurement as `bench_*` functions in `pkg/skim/bench.blood`, and take at most 1.5 times as long. After the first row, a call to `score` allocates nothing.
- The private field in `Matcher` is a placeholder. The public names are final.
- Write a short `pkg/skim/README.md`: what it does, an example, and where it comes from. Copy the licence file to `pkg/skim/LICENSE`.

In your reply, give the four times.
