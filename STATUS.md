# Where the work stands

For a session that starts fresh. Last updated 2026-12-23, evening. Update it at every stop and before the context runs out. `PLAN.md` holds the plan, this file only what's in progress.

## In short

- **Phase 3a** (text, windows, config, UI, brackets, file types): the code is finished and merged, with no `todo.port` left. Open: fixes from its reviews, below.
- **Phase 3b** (open, move, search): signatures are merged, and workers are filling them in. It's finished when all **339 recordings** that only open, move and search pass, of 1,118 in total. After 3b, stop with the comparison that `PLAN.md` describes.
- **Backup:** `tools/push` after merges. Since 2026-12-23 it pushes `main` over HTTPS with GitHub's command-line login, which the user approved because 1Password refuses the SSH key while they're away. The remote, the Git config and the SSH settings stay as they are.

## Merged for 3b

All signatures in `red/editor`, startup and options; opening documents, windows, splits and messages (`editor-documents`); the command line (`editor-colon`); the replay of red's recordings (`red/editor/recordings`, `red/play_recordings.blood`). `./red-blood` still starts the small preview, `red.preview`.

## Jobs

Each job NAME has its task in `tasks/NAME.md` and its result on the branch `job/NAME`, with replies in `.jobs/NAME/`. `git branch --list 'job/*'` also shows old branches from earlier phases, which are merged or replaced.

| Job | Model | State |
|---|---|---|
| `editor-rows`, then `editor-vim`, `editor-frame`, `editor-loop` | Ada | first one running, the others wait in a queue (two at a time) |
| `editor-moves`, `editor-input`, `editor-search`, `editor-draw-text`, then `editor-draw-bars` | Astra | first four running, the last waits (four at a time) |
| `review-editing` | Ada | running, answer goes to `.jobs/review-editing/01-reply.md` |

The queues are background scripts of this session. If they're gone, start what has no reply yet with `tools/codex-job run tasks/NAME.md`.

## Next

1. Read each reply and diff, merge, `tools/codex-job clean NAME`, then `blood check`, `blood lint` and the tests. Ada's work gets reviewed by the main session, Astra's by Ada.
2. Close the gaps that the replay found: reading a whole config from JSON (50 recordings use Helix's settings, which the port leaves out), a clipboard for tests (`with_clipboard`), and access to registers, background work and drawing. Write `tools/play-recordings`, which starts the replay through `tools/limited`. Workers can't write to `tools/`.
3. Play the 339 recordings until all pass, and compare partial with full painting. Then set `USE_EDITOR` in `red/main.blood` and remove `red.preview`.
4. Fix what the 3a reviews found (`.jobs/review-config`, `review-syntax`, `review-ui`, each with `01-reply.md`):
   - config: numbers like `nan` and dates become text before they're checked; a binding left over from a table with a mistake gets the wrong kind; language servers on the inherited `PATH` aren't looked up; recovery takes quadratic memory. Reviewers guessed what Rust does with lists in place of tables, so `tools/recorder/red_parts/config.rs` is getting new cases, written to `red/config/fixtures/leftovers.jsonl` by `tools/recorder/record-parts config`. Existing recordings must not change.
   - syntax: a bracket search can keep far too much memory in a file full of brackets; a damaged `language-tools.json` must be ignored; reload has to use `Filetypes.clear()`, never a new `Filetypes`; `%` groups accept other regex sizes than Rust.
   - ui: comparing equal frames takes 23–45 µs, above the 20 µs target; `dump_diff` shows the old character; a dialog at an extreme position ends the program. Two bugs that Rust shares belong in `BUGS.md`: a menu too small to show its action still runs it, and an action bar can overwrite the cell next to it.
5. Run all checks on macOS and with `tools/check-linux` (Linux arm64).
6. Rebuild the public copy with `tools/public-copy`, show the user the file list, and ask before the first push.

## For the user, at the next stop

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
