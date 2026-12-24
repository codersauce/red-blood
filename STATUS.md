# Where the work stands

For a session that starts fresh. Last updated 2026-12-24, in the night. Update it at every stop and before the context runs out. `PLAN.md` holds the plan, this file only what's in progress.

## Files I'm changing

Current at every start of an area. The other sessions read this first, and I read `STATUS-syntax.md` before I start one.

- `red/editor/geometry`, `scroll`, `motions`, `actions/scrolling.blood`, `selection.blood`, `marks.blood`, `events/finish.blood`, `run_loop.blood`: the view and cursor differences below
- `red/ui`, `red/editing`, `red/assets/plugin_contract`, `red/system/workspace_paths` (new), `red/search/walk.blood`: the first jobs of phase 4

## Decided overnight

On 2026-12-24 the user let me decide some things alone until morning. Each one is listed here with its reason and commit.

- **After `O` or Enter below a partly scrolled line, the port shows the first line from its start.** Rust red keeps the old offset and starts the first line in its middle (`BUGS.md`). Following it would copy a drawing bug. Text and cursor are the same. The port has done this since 3b, so there is no commit of its own.
- **`gv` after `U`, `~` or `r` in the middle of a line selects the same characters again,** as Neovim does. Rust red takes one more, so `veUgvd` deletes a character too many. At the end of a line the port did this already. Commit 263d06e.
- **`tools/crash-red` asks Rust red about `:w` too.** One run of 200 seemed to come back with another text. Rust red gives the same text once it gets the same keys: `2gp`, Escape leaves a count waiting, and `:w` uses it up. The check is stricter now, not looser. Commit 3764e04.

## Questions for you

They also wait in `QUESTIONS.md`.

1. **May I list the 23 recordings of 3c that wait for later areas in `later.tsv`,** each with its reason? They need syntax trees (16), comments (4), a macro (1) and Markdown (2). Until then `tools/play-recordings --3c` ends with failures that everyone has to know by heart. Phase 4 makes the comments and the macro pass anyway.
2. **The public repo:** one fix is waiting, the newer checkout action. I'd collect more before I ask for a second push.

## In short

- **Phase 3 is finished,** with all of 3a to 3d merged and checked. Its results are below. **Phase 4, "Everyday editing", is running.**
- **Try it:** `blood build red.main --release -o red-blood`, then `./red-blood FILE`. It edits, saves, notices changes on disk, and `--resume` brings the edits back after a crash.
- **Backup:** `tools/push` after merges. It pushes `main` over HTTPS with GitHub's command-line login, which the user approved. The remote, the Git config and the SSH settings stay as they are.

## Results of phase 3

### Checks on the final state

| Check | Result |
|---|---|
| Tests on macOS | red 1,814, vimlet 19, tty 20, langpack 5, grammars 1, all passed, 1 skipped |
| Linux arm64 | All packages passed except two tests on a busy Mac: one archive test ran past its 30 seconds and is split now, and in one a missing language server was reported as "Broken pipe". Port syntax looks into that one. `red/editor` doesn't run there yet, because it still has unported parts. |
| Recordings of 3a and 3b | 283 of 283 |
| Recordings of 3c | 727 of 751. The other 24 need later areas, except one, see below. |
| Killing the editor while someone types | 200 of 200 runs brought everything back, 80 of them after a trap |
| The other crash tests in `PLAN.md` | RECOVERY |
| Session files next to Rust red's | SESSIONS |
| Random editing keys next to Rust red | KEYS |

### The changed recordings

45 recordings got new values in the commit for improvement 9, because red's own actions now do what the same keys do. Most of them fill the registers `-`, `1` and `"` now, or leave Visual mode after deleting or pasting. `red/fixtures/as-keys.tsv` has the list.

- **39 agree with Neovim** in text, line, mode and registers.
- **4 can't be compared:** three use two buffers (`test_buffer_delete_requires_force_for_dirty_buffer`, `test_dirty_isolated_per_buffer`, `test_undo_history_is_per_buffer`), and the first step of `test_visual_line_selection_uses_buffer_lines_after_scrolling` has no key.
- **2 differ from Neovim,** as Rust red's keys do too: after undoing a deleted block, the cursor is one line lower (`test_undo_visual_char_line_and_block_delete-2`), and Enter on an untouched indented line leaves one line less (`untouched_generated_indent_is_removed_on_escape_and_carried_across_enter-2`).

The 45 by name:

- `delete_word_action_preserves_line_breaks_and_deletes_through_eof`, and `-2` to `-6`
- `visual_paste_matches_selection_and_register_kinds`, and `-2` to `-9`
- `deleting_default_register_writes_system_clipboard`, `dot_repeats_trailing_actions_from_a_compound_visual_indent_mapping`
- `test_buffer_delete_requires_force_for_dirty_buffer`, `test_change_line`, `test_change_word`, `test_delete_at_end_of_file`, `test_delete_char`, `test_delete_current_line_yanks_for_linewise_paste_before`, `test_delete_line`, `test_delete_word`, `test_dirty_isolated_per_buffer`, `test_paste`, `test_redo_stack_clears_after_new_edit`
- `test_undo_delete_current_line` and `-2`, `test_undo_delete_range_and_word`, `test_undo_does_not_create_new_undo_entries`, `test_undo_history_is_per_buffer`, `test_undo_indent_and_unindent`, `test_undo_paste_and_paste_before`, `test_undo_redo`, `test_undo_visual_char_line_and_block_delete-2` and `-3`
- `test_visual_line_selection_uses_buffer_lines_after_scrolling`, `undo_tree_preserves_and_traverses_sibling_branches`, `untouched_generated_indent_is_removed_on_escape_and_carried_across_enter-2`
- `test_delete_char_with_emoji`, `test_delete_emoji`, `test_delete_word_after_zwj_grapheme`, `test_visual_delete_removes_entire_zwj_grapheme`

**The two of the 47 that were left out** don't belong to improvement 9. I had counted them by mistake:

- `generated_indent_cleans_up_when_insert_mode_moves_to_another_line`: after `o` on an indented line, Down should remove the untouched indentation. The recording and Neovim agree on that, and only the keys in Rust red leave it. So the recording is right and stays. Phase 4 makes the port do what it says.
- `open_line_commands_continue_comment_leaders-2`: `o` continues a comment. That comes with the comments in phase 4.

38 more recordings are marked as "Helix mode, never", which you approved.

### Differences from Rust red

`PLAN.md` lists all of them under "Differences from Rust red". What's new in 3c and 3d: editing actions fill the registers, dot after joining a selection works, a full disk doesn't cut off a file, `--resume` keeps edits up to the last key, and `gv` doesn't select a line break too many.

**Bugs of Rust red that end the editor or lose work** are at the top of `BUGS.md`. Phase 3 found three: `o`, an arrow key and Escape crash it, `vjJ.` ends it, and `--resume` can drop a folder's notes. A fourth loses typed lines when suggestions are open: `2ob`, Escape adds one line instead of two.

### Speed next to Rust red

In turns on the same Mac, Rust red measured before and after the port. Rust red also loads plugins and highlighting, which the port doesn't have yet.

| | Rust red | Port |
|---|---|---|
| Typing, the slowest 5% | 1.8 to 2.4 ms | 2.1 ms |
| Typing in a file of 60 MB, typical and slowest 5% | 20 and 45 ms | no single key above 40 ms |
| Start | 93 to 116 ms | 35 ms |
| Search, the slowest 5% | 5.7 to 7.8 ms | 1.2 ms |
| Processor time for 200 scroll keys | 500 to 850 ms | 270 ms |
| Output for 200 scroll keys | 2,135 to 2,156 KB | 1,379 KB |

**One thing was slow and is fixed:** in very big files, the snapshot every five seconds stopped the editor for up to 437 ms.

### Known view and cursor differences

`tools/compare-keys --edit` still counts all of these. None of them changes the text, a register or the undo tree. They get fixed at the start of phase 4.

KNOWN

### Reviews

OpenAI refused six of Ada's reviews of saving and sessions as a security risk. Another Claude model or this session did those instead, and found nothing that loses work. Everything they found is fixed, except that a network disk can report "full" after a save, as in Rust red.

### The forecast

Phases 4 to 11 without phase 5: about 27 to 55 hours of Codex and 20 to 40 hours of Claude, now spread over up to three sessions. `PLAN.md`, "Forecast", has the numbers behind it.

### Ideas worth a look

From `IDEAS.md`, none of them built:

- **Random keys in red's own tests.** You want this one later, in red. It would have found two of the crashes above.
- **Workspace search without an index in red.** It saves a crate and a background thread, but searches in big folders take longer.
- **One test program instead of 16 in red.** The tests build faster.

## The other sessions

- **Port syntax** works in `~/code/red-port.syntax` on phases 5 and 6, and keeps its state in `STATUS-syntax.md`. The program service (`ca215f8`), downloads (`863c3e0`), language servers with Copilot, and installing language servers (`ce7941e`) are merged. Next it takes what's left of both phases in `red/editor`, one area at a time.
- **Port plugins** works in `~/code/red-port.plugins` on phase 7, and keeps its state in `STATUS-plugins.md`. Its text panels wait for the signatures of `PromptBuffer`, which phase 4 merges first.
- **This session owns `main`:** it reviews, checks and merges what the others finish, and pushes. It never changes their worktrees or branches.
- **Jobs:** the jail allows 20 at once. This session keeps to 6. Its pins and packages only change with the user's OK.
- **The Mac is full.** One full test suite at a time, and no higher time limits.
- **Changes here that could break their work,** in a shared file, get a line below:
  - `red/syntax` is unchanged since its merge.

## Open

1. **The public repo** `fcoury/red-blood-libs` has one commit, `91547cc`. [Its first run on Linux x86-64](https://github.com/fcoury/red-blood-libs/actions/runs/51500171102) passed. It covers the libraries as of `76b7862`. Later changes to them, and all of `red`, haven't run on x86-64. Every later push needs the user's OK. `tools/linux/workflow.yml` has the newer `actions/checkout@v7` for then.
2. **13 finished job folders** in `.jobs` can't be cleaned, because workers left extra files in them. They take space but do no harm.
3. **Two tests can hit the 30-second limit** on a very busy Mac: `resident memory stays bounded over 20000 edits and questions` and `rust indents after edits agree with Rust`. The full checks use `--timeout 120`.

## Killing the editor while someone types

`tools/crash-red --runs 200 --from SEED --at-once N` starts the port, types random keys, kills it or makes it trap, and resumes. Rust red's replay program says what the text has to be.

**The 3 of 200 runs that seemed to lose their last edits** (seeds 5038, 5040 and 5149, with 24 editors at once) hadn't lost anything: those keys had not reached red before the kill, because it hadn't started on them yet. The old check expected every key typed more than 0.25 seconds before the kill, and a Mac with 24 editors is slower than that.

- **How the tool measures it now:** the killed editor is a copy of the port that writes a mark before and after each key. The text that comes back has to hold every key with an "after" mark, and may hold none without a "before" mark. The tool also counts the bytes that still wait in the terminal.
- **What I can't show:** the journals of the three original runs weren't kept. A repeat of them passed.
- **Seeds 20091 and 41041** were reported as not ending in time. The tool had waited only 30 ms, and waits up to ten seconds now.

## How to check everything

- `blood check`, `blood lint red pkg/grammars vimlet pkg/tty`, and `blood test P --timeout 120` for `red`, `vimlet`, `pkg/grammars`, `pkg/langpack` and `pkg/tty`
- `tools/play-recordings` has to end with 283 passed, 0 failed, 56 left for later. `red/fixtures/later.tsv` says why for each of the 56.
- `tools/play-recordings --3c` plays what 3c has to pass: 727 of 751 pass, and the 24 others are explained above.
- Don't run `play-recordings`, `blood build` and `blood test` for the same package at the same time. One of them stops with "superseded".
- `tools/compare-keys --runs 2000 --from 20000`: 1,992 passed on 2026-12-23. The other eight stop at `0`, `^` or `$` in a partly scrolled line, a known difference.
- `tools/compare-keys --edit --runs 600 --from 70000` types random keys that also change the text. The last line counts what differs: only `vtop`, `cx`, `skipcol` and the like may appear there. `--shrink SEED` finds the shortest keys of a difference.
- `tools/compare-sessions --runs 200` compares the session files that both reds leave behind.
- `tools/recorder/record-as-keys --check` plays the 45 recordings of improvement 9 with keys in Rust red. `tools/time-letters` times typing in big files, and `tools/compare-packs RUST_RED PORT` compares `red plugin`.
- `tools/crash-red` kills the editor, see above. `tools/check-recovery` runs the other three tests under "Crashes" in `PLAN.md`, except for the detached session of phase 9.
- `tools/check-linux` for Linux arm64. It skips the tests of packages that still contain `todo.port`, such as `red/editor`, and lists them as not finished.

## Learned, not written down elsewhere

- **Signatures change under parallel jobs.** After every merge run `blood check` on `main`: two jobs that pass on their own can disagree, as with `PendingFiletype`.
- **Workers get the last commit.** Merge and commit what a job needs before you start it.
- **A job that OpenAI stops as a security risk** isn't sent again in other words. The main session does that work itself, as with the review of `red/system`.
- **A package that provides C-backed services in tests** needs `ffi: Ffi {}`, and every `Dep` on it `allow_ffi: true`.
- **Tests of dialogs and file types** need a fixed clock and `HOME`, because Rust red had both while recording.
- Run red's own tests only through the recorder, which gives them an empty home folder. The user's config is never committed.
