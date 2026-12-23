model: ada
effort: high
kind: review

# Review: scrolling, motions, search and selections in the editor

Compare `red/editor/scroll`, `red/editor/motions`, `red/editor/actions/{motions,text_motions,scrolling,search}.blood`, `red/editor/search` and `red/editor/selection.blood` with the Rust lines that their comments and `git log -p` of the old stubs name, mostly `rust/red/src/editor.rs`. Improvement 8 is included: rows come from `red/editor/scroll/rows.blood`.

274 of red's recordings already pass (`blood run red/play_recordings.blood`, see `red/editor/recordings`), so look at what they don't show: counts, wrapped lines longer than the window, `scrolloff` with small windows, tabs and wide characters, empty files, the last line, several windows on one document, search history, smart case, and a search with nothing found. Play your own key sequences in a scratch test, and work out from the Rust what has to happen.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
