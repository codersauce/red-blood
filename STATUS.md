# Where the work stands

For a session that starts fresh. Last updated 2026-12-23, evening. Update it at every stop and before the context runs out. `PLAN.md` holds the plan, this file only what's in progress.

## In short

- **Phase 3a** (text, windows, config, UI, brackets, file types) is finished, reviewed and merged.
- **Phase 3b** (open, move, search): the code is merged and works. Reviews and measurements are left. After 3b, stop with the comparison that `PLAN.md` describes.
- **Backup:** `tools/push` after merges. Since 2026-12-23 it pushes `main` over HTTPS with GitHub's command-line login, which the user approved because 1Password refuses the SSH key while they're away. The remote, the Git config and the SSH settings stay as they are.

## 3b so far

- All code is merged, and `./red-blood` starts the full editor (`red.program`). Build it with `blood build red.main --release -o red-blood`. The small preview is gone.
- `tools/play-recordings` plays red's recordings. **274 of the 339 pass**, each step in full and with only the changed rows painted. The other 65 need something that comes later: 50 use Helix mode, which the port leaves out as planned, 9 enter insert mode (3c), 4 show Markdown, 1 needs a syntax motion and 1 completes a command. The selection stays as it is until the user agrees to change it, so four tests in `red.editor` fail.
- The fixes from the 3a reviews are merged, with 22 new recordings of configs with wrong values.

## Next

1. Reviews of Astra's 3b code by Ada (`tasks/review-editor-*.md`, answers in `.jobs/NAME/01-reply.md`), then fix what they find.
2. Speed against Rust red: start, a key press, Ctrl-D and searching in a big file.
3. All checks on macOS and with `tools/check-linux` (Linux arm64).
4. Rebuild the public copy with `tools/public-copy`, show the user the file list, and ask before the first push.
5. Stop with the comparison table, the forecast and the best ideas.

## For the user, at the next stop

- May the 3b check leave out the 65 recordings that need later steps or Helix?
- May the port fix the wrong order of lines in an agent's edit (`BUGS.md`, top)? Its recordings come from Rust red and would change.
- May the port report a misspelled action in a key group, instead of ending as Rust red 0.17.0 does (`BUGS.md`, top)?
- `sentences.jsonl` changed 131 texts, not 124 as announced, and there are 417 new recordings of line endings that Neovim confirmed.
- The public file list, the comparison table, an updated forecast, and the best three to five ideas.

## Learned, not written down elsewhere

- **Signatures change under parallel jobs.** After every merge run `blood check` on `main`: two jobs that pass on their own can disagree, as with `PendingFiletype`.
- **Workers get the last commit.** Merge and commit what a job needs before you start it.
- **A job that OpenAI stops as a security risk** isn't sent again in other words. The main session does that work itself, as with the review of `red/system`. There, `clipboard`, `logger`, `perf`, `framing` and `utils` haven't been compared line by line yet.
- **A package that provides C-backed services in tests** needs `ffi: Ffi {}`, and every `Dep` on it `allow_ffi: true`.
- **Tests of dialogs and file types** need a fixed clock and `HOME`, because Rust red had both while recording.
- `blood check` accepts two borrowed-text expressions that the test build then refuses with `BorrowedWrite`. It still needs a small test and a row in `BUGS.md`.
- Run red's own tests only through the recorder, which gives them an empty home folder. The user's config is never committed.
