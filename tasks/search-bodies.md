model: ada
effort: xhigh
write: red/search/
check: blood check && blood lint red/search && blood test red/search

# Search the files of a workspace

Write the bodies of `red.search`, which you designed. `red/search/README.md` has the Rust lines and what is easy to get wrong. The Rust is 262 lines, and most of the work is in the libraries it uses, so all of it is one job: only the finished search can be compared.

- All tests have to pass as they are: 125 searches in 26 folders, and those from `freshness.rs`. `fixtures/` can't be changed. If a recorded answer seems wrong, stop there and say why.
- Keep the bug with a space in `excludesFile` in one place, as you planned. The user decides about it.
- Add tests for what the recordings don't reach: a refill boundary inside a line, a BOM and a UTF-16 pair split between two reads, a NUL after a full buffer, cancelling in the middle, and one worker alone.
- **Speed:** add `bench.blood`, which times a rare word, a missing one, a regex and a frequent word in the folder that `BENCH_FOLDER` names, and does one small search in a temporary folder if it isn't set. Everything a benchmark uses has to be in that file or the library itself, not in a file of tests. Rust needs 16 to 18 ms for the first three in red's source and 2 to 5 ms for the last, on my Mac. We may take 20% longer. If that can't be reached, say what takes the time.
- A stopped or cancelled search never leaves a worker, a file or a lock behind. Tell me how you know.
- **Then finish the package:** no dependency on `todo`, and a README for its users like `pkg/skim/README.md`: what it does, a short example that you ran, the rules that callers have to know, and the known limits. The job table and the handoff can go.
- Files stay under 500 lines, and functions stay short enough to read in one go.
