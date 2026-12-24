# Questions for the next stop

Nothing waits for these. Each has a recommendation, which the work follows until you decide.

1. **May a count before Ctrl-Z suspend only once?** After `3` and Ctrl-Z, Rust red stops three times in a row, so you'd type `fg` three times. The port stops once and drops the rest of the count. I built it that way, because copying Rust red made the port stop again before it read Ctrl-C. *Recommendation: yes.* If not, the main loop has to remember the rest of the count.
2. **May 3c start?** `PLAN.md` has the comparison and the forecast under "3. First editor" and "Forecast".
3. **May the first push to the public repo go ahead?** You see its file list first.

## Decided

On 2026-12-23 you said yes to all six questions from phase 2:

1. `require` may stop with a clear error inside a `table.sort` or `string.gsub` function.
2. Two recordings of Lua errors were corrected.
3. The port searches the workspace without an index, unless searching feels slow.
4. An `excludesFile` with a space in its path counts, and one recording was corrected.
5. Correcting a wrong expectation of my own in `pkg/cmark` was fine.
6. A public repo, `fcoury/red-blood-libs`, may hold one fresh commit with `pkg`, `vimlet`, `red`, `third_party`, `tools/linux`, `tools/limited`, `tools/check-tty` and the workspace files, under the MIT licence and with GitHub's noreply address. You see the final list of files before the first push, and I ask before every later one.

Also decided that day: only a line feed ends a line (improvement 32), and a color such as `#1éé1` gets reported as invalid.
