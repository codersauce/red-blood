# Where the work stands

For a session that starts fresh. Last updated 2026-12-24, after midnight. Update it at every stop and before the context runs out. `PLAN.md` holds the plan, this file only what's in progress.

## In short

- **Phases 3a and 3b** are finished, reviewed and merged. **3c and 3d are written and merged,** and what's left of them is under "Open". Stop when phase 3 is finished, or when a decision is needed.
- **Try it:** `blood build red.main --release -o red-blood`, then `./red-blood FILE`. It edits, saves, notices changes on disk, and `--resume` brings the edits back after a crash.
- **Backup:** `tools/push` after merges. It pushes `main` over HTTPS with GitHub's command-line login, which the user approved. The remote, the Git config and the SSH settings stay as they are.

## The second session

Since 2026-12-23, another session works on phase 5, "Syntax", in `~/code/red-port.syntax` on branch `phase-5`: `red/syntax`, the formatter, language packs and `red plugin install`. It keeps its state in `STATUS-syntax.md`, and its jobs start with `syntax-`.

- **This session owns `main`,** the general documents and the backup. The other one doesn't merge or push. When one of its areas is ready, the user sends the commit. Then this session reviews the merge, runs the full checks, merges and pushes.
- **Hands off** its worktree, its branch and its `job/syntax-*` branches.
- **Jobs:** the jail allows 20 at once. This session keeps to 6, because the other one has 6 of its own.
- **The jail's pins and packages** are shared, so ask the user before changing them.
- **Changes here that could break its work,** in `red/syntax` or a shared file, get a line below:
  - `package.lock` has the package `watch` since "Join saving and the file watcher to the editor's state". The jail already had it.
  - `red/syntax` is unchanged so far.

## Open

1. **The public repo** `fcoury/red-blood-libs` exists since 2026-12-24, with one commit, `91547cc`. **[Its first run on Linux x86-64](https://github.com/fcoury/red-blood-libs/actions/runs/51500171102) passed:** all 260 tests, the memory checks of Lua and `langpack`, `embed_check`, and the 25 scenarios of `tools/check-tty`. Nothing was skipped. Ask the user before every later push, and collect fixes until then.
   - **What that run doesn't cover:** it's the libraries as of `76b7862`. Later changes to them, and all of `red`, haven't run on x86-64 yet.
   - **For the next approved push:** GitHub warned that `actions/checkout@v4` uses the outdated Node 20. `tools/linux/workflow.yml` has `v7` now, which hasn't run yet.
2. **3c, recordings:** mark the last 38 Helix recordings as left out, then give the 47 recordings of improvement 9 new expected values, each checked against Neovim where it applies. The user approved both. Each gets a commit of its own, and the 47 are listed at the stop.
3. **3d:** two tests under "Crashes" in `PLAN.md`, comparing the session files with Rust red's, and the cost of the journal while typing.
4. **Reviews:** OpenAI refused Ada's reviews of saving, capturing and restoring sessions as a security risk. Another Claude model reviewed the change for full disks instead, and the main session reads the rest itself.
5. **For the syntax session:** `resident memory stays bounded over 20000 edits and questions` and `rust indents after edits agree with Rust` pass, but can hit the 30-second limit when the Mac is very busy.

## Killing the editor while someone types

`tools/crash-red --runs 200 --from SEED --at-once N` starts the port, types random keys, kills it or makes it trap, and resumes. Rust red's replay program says what the text has to be.

**The 3 of 200 runs that seemed to lose their last edits, with 24 editors at once** (seeds 5038, 5040 and 5149): those keys had not reached the journal before the kill, because red hadn't started on them yet. No key that red had finished was lost.

- **How the tool measures it now:** the killed editor is a copy of the port that writes a mark before and after each key. Right before the kill the tool stops the editor, and counts the bytes that still wait in the terminal. The text that comes back has to hold every key with an "after" mark, and may hold none without a "before" mark.
- **What that shows:** 200 runs with 24 at once, including the same three seeds, passed. In 53 of them, 1,578 typed keys hadn't been started, and 1,506 bytes of them still waited in the terminal. The other 660 runs, with 8 to 32 at once, show the same. One of those lost an edit through a mistake in dot, which is fixed, and one ended late, see below.
- **What was wrong before:** the old check expected every key typed more than 0.25 seconds before the kill. A Mac that runs 24 editors is slower than that.
- **What I can't show:** the journals of the three original runs weren't kept. In a repeat of them with the old check, the text that came back was always at least as new as the last screen that red had drawn.
- **Seeds 20091 and 41041** were reported as not ending within four seconds. The tool didn't really wait that long: once the terminal had closed, its 200 waits took about 30 ms, and red needs up to 65 ms to end on a busy Mac. It waits up to ten seconds now. 300 more runs with 16 at once passed. The two original runs can't be checked any more.

## How to check everything

- `blood check`, `blood lint red`, `blood test vimlet`, `blood test red`
- `tools/play-recordings` has to end with 283 passed, 0 failed, 56 left for later. `red/fixtures/later.tsv` says why for each of the 56.
- `tools/play-recordings --3c` plays what 3c has to pass: 789 recordings, and 0 may fail in the end.
- Don't run `play-recordings`, `blood build` and `blood test` for the same package at the same time. One of them stops with "superseded".
- `tools/compare-keys --runs 2000 --from 20000`: 1,992 passed on 2026-12-23. The other eight stop at `0`, `^` or `$` in a partly scrolled line, a known difference.
- `tools/compare-keys --edit` types random keys that also change the text.
- `tools/crash-red` kills the editor, see above. `tools/check-recovery` runs the other three tests under "Crashes" in `PLAN.md`, except for the detached session of phase 9.
- `tools/check-linux` for Linux arm64. It skips the tests of packages that still contain `todo.port`, such as `red/editor`, and lists them as not finished.

## Learned, not written down elsewhere

- **Signatures change under parallel jobs.** After every merge run `blood check` on `main`: two jobs that pass on their own can disagree, as with `PendingFiletype`.
- **Workers get the last commit.** Merge and commit what a job needs before you start it.
- **A job that OpenAI stops as a security risk** isn't sent again in other words. The main session does that work itself, as with the review of `red/system`. There, `clipboard`, `logger`, `perf`, `framing` and `utils` haven't been compared line by line yet.
- **A package that provides C-backed services in tests** needs `ffi: Ffi {}`, and every `Dep` on it `allow_ffi: true`.
- **Tests of dialogs and file types** need a fixed clock and `HOME`, because Rust red had both while recording.
- `blood check` accepts two borrowed-text expressions that the test build then refuses with `BorrowedWrite`. It still needs a small test and a row in `BUGS.md`.
- Run red's own tests only through the recorder, which gives them an empty home folder. The user's config is never committed.
