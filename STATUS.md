# Where the work stands

For a session that starts fresh. Last updated 2026-12-23, late evening. Update it at every stop and before the context runs out. `PLAN.md` holds the plan, this file only what's in progress.

## In short

- **Phases 3a and 3b** are finished, reviewed and merged. **3c is under way**, and 3d follows without a stop. Stop when phase 3 is finished, or when a decision is needed.
- **Try it:** `blood build red.main --release -o red-blood`, then `./red-blood FILE`. It opens, moves, searches, splits and quits. It can't edit yet.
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

1. The questions in `QUESTIONS.md`.
2. The public repo: `tools/public-copy COMMIT FOLDER` builds the copy. Show the user the file list, and ask before the first push. Then come the checks on Linux x86-64.
3. **3c, bodies:** the jobs `edit-core`, `edit-vim` (both Ada), `edit-insert`, `edit-repeat`, `edit-save` and `edit-file-watch` run since 2026-12-23. Merge `edit-core` first, because the others call it. Ada reviews `edit-save`. Then remove the nine 3c entries from `later.tsv`, connect `red/onboarding/preferences` to the editor, and switch on `FileWatching` in `red.config.disabled`.
4. **3d:** the signatures in `red/session` are merged. Their reply, `.jobs/signatures-session/01-reply.md`, has the order of work. Still missing: the editor's side in `red/editor/session`, the tests and the bodies.

## How to check everything

- `blood check`, `blood lint red`, `blood test vimlet`, `blood test red`
- `tools/play-recordings` has to end with 274 passed, 0 failed, 65 left for later. `red/fixtures/later.tsv` says why for each of the 65.
- `tools/play-recordings --3c` plays what 3c has to pass: 789 recordings, and 0 may fail in the end.
- Don't run `play-recordings`, `blood build` and `blood test` for the same package at the same time. One of them stops with "superseded".
- `tools/compare-keys --runs 2000 --from 20000`: 1,992 passed on 2026-12-23. The other eight stop at `0`, `^` or `$` in a partly scrolled line, a known difference.
- `tools/check-linux` for Linux arm64. It skips the tests of packages that still contain `todo.port`, such as `red/editor`, and lists them as not finished.

## Learned, not written down elsewhere

- **Signatures change under parallel jobs.** After every merge run `blood check` on `main`: two jobs that pass on their own can disagree, as with `PendingFiletype`.
- **Workers get the last commit.** Merge and commit what a job needs before you start it.
- **A job that OpenAI stops as a security risk** isn't sent again in other words. The main session does that work itself, as with the review of `red/system`. There, `clipboard`, `logger`, `perf`, `framing` and `utils` haven't been compared line by line yet.
- **A package that provides C-backed services in tests** needs `ffi: Ffi {}`, and every `Dep` on it `allow_ffi: true`.
- **Tests of dialogs and file types** need a fixed clock and `HOME`, because Rust red had both while recording.
- `blood check` accepts two borrowed-text expressions that the test build then refuses with `BorrowedWrite`. It still needs a small test and a row in `BUGS.md`.
- Run red's own tests only through the recorder, which gives them an empty home folder. The user's config is never committed.
