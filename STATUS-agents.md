# The fourth port session: phase 10, "Agents"

**In work: `dot-after-mouse`** (ede6689c), for the twenty-third package, on `package-23` 9bbe2f81. It takes over red's own repair of `.` after the mouse was used in Insert mode: 3eeb81bcf, 08e9546f2 and ced5f7181, which aren't released yet. The user said yes to it (Port core, 2027-01-02). It waits for the answer about the recordings.
- **Files I'm changing:** `red/editor/file_vim.blood`, `red/editor/file_vim/{apply,bindings,commands,insertion}.blood`, `red/editor/repeat/record.blood`, `red/editor/input/{enter_mode,modes}.blood`, `red/editor/mouse/{gestures,operators,selection}.blood`, `red/editor/events/process.blood`, `red/editor/insert_keys/mouse_tests.blood`, `red/editor/felix/typing_with_mouse_tests.blood`, `tools/recorder/{setup,save-patch,red-dot-after-mouse.patch}`, `BUGS.md`, `PLAN.md`.
- **Tests:** all of red's new ones are in the port and fail without the repair. Helix mode gives the same 16 results as before, and its 75 tests pass. So do the tests of `insert_keys`, `file_vim`, `repeat` and the undo and typing tests around them.
- **Compared with red** built from 624916cf with these three commits: 974 new scenes (818 with the mouse and 156 joins) match at every step, with the screen. Of the 548 of these that red's session had played before, 51 end differently from Neovim, in both reds alike.
- **Recordings:** 102 change in red itself, 81 of them in what one sees and 21 only in the list of actions. Nothing in `red/fixtures` has changed. Port core asks the user once. The new ones are prepared on `dot-recordings`.
- **Found by the comparison, and passed on by Port core:** red's repair makes `gv` select too much after `u`, `U` or `~` on a mouse selection. Red has repaired it (#685). The port never had it, and has a test for it.
- **Trial branches, never to be merged:** `dot-after-mouse-{trial,old,first,commands,compare}`, `agents-record-dot`, `agents-record-dot3` and `agents-record-dot4`.
- **For the next pin:** the end of the last selection when `p` replaces it, and the nine scenes with `gv`.

**Waiting: `later-edits`,** measured on 2027-01-02: Enter changes 84 messages to language servers in the recordings, all with the same text. Three rows differ in something else, and red at 51d669179 has to play them first: `undo_in_a_snippet` in `completions`, `random_12` and `random_24` in `servers`.

**In work: `later-edits`,** for a later package, on `with-helix` c2614db1. It brings over red's pull request 673 (51d669179) before the pin moves, as agreed with Port core on 2026-12-31. Nothing here is ready to merge yet.
- **Files I'm changing:** `red/text/undo/revert*.blood`, `red/text/buffer/{history,revert_tests}.blood`, `red/editor/edit_history.blood`, `red/editor/inline/{apply_result,undo_while_typing_tests}.blood`, `red/editor/repeat/record.blood`, `red/editor/actions/edits.blood` (Enter), `red/editor/edit/compound_edits_tests.blood`, `BUGS.md`.
- **Written:** the revert (ede955d4), the inline change as a step of its own (073ed56d), `.` after `:s///c` (ef32d027), and Enter (4b42e488).
- **Tests,** side lane, 2026-12-31, on 4b42e488 and 288d8a67: red's cases for all of them pass, and on the old code the four new ones fail. Ctrl-U in another file passes on both, because the port has a repair of its own. The tests around them pass too, with all 21 in `undo_in_insert_tests` and all 11 in `edit_history_tests`.
- **One test fails and waits for a yes:** `red/text/fixtures/histories.jsonl` has the old answers of the revert, in 605 of 1,200 steps. First red at 51d669179 records it again into a new file, then Port core asks the user, once for all rows.
- **Another example** in "a step that can't be reverted leaves the letters and the open step alone" (bed07dba, Port core said yes): `cw` can be reverted now. The old example is a test of its own with the new result (c574c3bc). What Rust red does there comes from the recorder.
- **Enter should change what language servers hear** in recorded rows, because it sends only the line break now, not the whole line. Not measured yet: the player's build goes over 14 GB, so it needs the big lane. It's prepared on `agents-enter-rows` (`tools/enter-rows`).
- **Trial branches, never to be merged:** `agents-enter-rows`, `later-edits-example`, `later-edits-old-code`, `agents-record-673`.
- **The recorder:** the scenes are on the trial branch `agents-record-673` (fc67bb5f, only here, never to be merged). It runs on the second Mac after the twentieth's complete round, only with 140 GB free, in `.rust/at-673`, and gets deleted once the recordings are here and compared.

**Merged: `undo-in-open-step` and the list for ten recordings,** with the fifteenth package (fbf1b8b0, pull request 56). The user said yes to the ten.

**Ready to merge: 8a985bc6** (`selection-after-reload`), for the nineteenth package, on top of a6d65e5b. Sent to Port core on 2026-12-31. Port core has it in `nineteenth-bundle`, with a repair of its own on top (79dac629), which I read and tried without finding a mistake. All its test files have run; `edit_history_tests` passes in three parts. As a whole with `--dev`, it went over 24 GB: from 8 tests in one folder right below the package, Blood builds the whole folder, also on 9152f89e. The round's run with `--release` shows whether anything is new. Port core changes question 12's test itself, after the user's yes. **Nothing of mine is open for it.** `main` has b878aac4 (Helix and Mermaid) now: no merge and no branch from it until Port core writes. The complete round on a6d65e5b (bundled as 366bc52c) had found six failures from this branch.
- **An agent's and a server's edit leave the cursor and a running selection as in Rust red 881ac1915 again** (4004991d), because their recordings say so. The version for both is on `front-follows-text` (2f21114d) and waits for the pin with red's pull request 677. A reload, a formatter and trimming still take cursor, selection and window along.
- **A look at a terminal while typing** (bc91389a, 8a985bc6): the insertion, its undo step and several cursors wait, as `random_8` wants it. If somebody else edits the file meanwhile, the insertion starts anew on the way back, so no older text gets deleted. A revert counts, too: without that, Ctrl-U took an old letter along. `in_front` in `Documents` knows the file that the user sees while an agent's call selects another one.
- **Row 239, step 12 of `agent_servers.jsonl`** has another cursor (b7716b2f). It's the only changed field, and all 278 rows match. The user said yes to it (question 13, passed on by Port core on 2026-12-31).
- **Files that aren't in front** open where they did before the package, tried with all six and also on daa93c92.
- **My own tests that changed:** the cursor and a running selection are only expected to move after a reload or a formatter (`outside_cases_tests`, `front_places_tests`), and `outside_edits_tests` uses the agent's real way to select a file. New: `waiting_insertion_tests`.
- **Still as before:** a plugin's edit in the file behind the terminal doesn't end the insertion. Only read in the port's code. It belongs to question 7.
- **Compared with red's pull request 677 on 2026-12-31:** marks and selections stay in their lines (21e91ee5), `I` over several rows and several cursors go on after an edit from outside, and an emptied file is shown after 0.75 seconds. Red's cases and its random test are in the port, unchanged.
- **Outside of Insert mode (df991ee4), after a reload or a formatter:** cursor, running selection and window stay with their text. A window at the start of the file goes on showing it while the cursor is visible, so no recording changes.
- **Tests:** ten recording files without a difference, `lib` with the known 27 (26 Helix, 1 Mermaid). My random test passes for 21,000 runs. On 81de263c, it finds 13 failures in about 2,000.
- **Differences from 677 that stay:** in `BUGS.md`, and in my message to Port core on 2026-12-31.
- **An older mistake, also in Rust red 881ac1915:** after `VjI`, a change to another file in Insert mode puts typed text into a row of that file. A click into another window is enough, and `u` takes it back in both reds. No recording contains it. **First item of the later small branch,** which starts from `main` after the nineteenth package: `follow_insertion` drops the rows when another file is in front. Tests with NextBuffer, NextWindow and a click, for `VjI` and `I`/`A` on a block, the way back, and that the first file's first row doesn't get the other file's letters.
- **Escape after a change of file in Insert mode** and a Backspace over a line end leaves the cursor one column further right than Neovim, in both reds: vimlet's insertion doesn't go on there, so red's older path is used. Port core agreed that it stays. **For the later branch:** a BUGS.md entry with both cases (`ji`, Backspace, Escape on `one`, `two`: column 2 without leaving the file, column 3 after NextWindow and back) and Neovim's column (one to the left: 4 with `above`, `other`).
- **Split and joined lines** (red's pull request 677 gets a repair for them), tried on 79dac629 with 560 cases, nothing repaired: marks, the last selection and typed text are right. In Normal and Visual mode, a reload and a formatter leave the cursor and the selection's start in the first half's line. In Insert mode, a cursor right at the break stays at the end of the first half. The trial is in `.jobs/undo-trials/split`. The repair waits for red's finished version. **For the later branch:** a BUGS.md entry with the numbers (15 of 112 in Insert mode, 50 in Normal, 70 in Visual) and the example, and the test as the check for the repair.
- **After the merge:** tell Port catch-up about `follow_insertion` in `red/editor/events/process.blood` and about the wait for emptied files.

**`with-helix` (6409fdd7), read and tried on `helix-outside`, 2026-12-31:** Port core joined the nineteenth package with Helix mode and Mermaid. No mistake found in how my code was joined. Eight new tests in `red/editor/felix/outside_selections_tests.blood`: several selections, Select mode, typing at several places, a revert, a second window, a file that isn't in front, a snippet with two cursors, and that an edit of the user's own never counts as one from outside.
- **Merged into `with-helix`** by Port core.

**Ready to merge: 793b0dfd** (`rows-in-own-file`), the small branch after the nineteenth package, four commits on top of with-helix ab4cec24. Port core is merging it into `with-helix`:
- **9800684a:** after `VjI`, another file no longer gets the text for the other rows on Escape, also not after going back. Tests: `rows_in_own_file_tests`. Port terminals builds on this one for the click in Helix mode.
- **5bf62ee8:** two entries in `BUGS.md` (the cursor after Backspace and Escape in a file that you left in Insert mode, and split or joined lines), and `split_lines_tests` with 560 cases. It holds the numbers of cases that are still wrong (15, 50 and 70), and fails if they change.
- **cc8b0ddc:** if somebody replaces a snippet's own line in Helix mode, the next letters go in front of the place (`XYa1`), as in Vim mode, no longer into it (`aXY1`).
- **793b0dfd:** one more test, for a change of file without typing anything there.
- **Tests:** its own and the ones around it, on this Mac, `blood check` and lint.
- **Recordings on 793b0dfd:** all 3,421 in 38 files match. Of the plugins' 454, only `indent_guides_dashboard_lua` differs, which `recordings_tests.blood` expects (`CATCHUP.md`). Not played: `terminal_windows`, `flare_terminals` and `red/fixtures/next`. `VjI` with a change of file isn't in any recording.

**A cheap way to play recordings,** for everybody. The tests need up to 16 GB, the player only 0.1 GB once it's built:
1. Put the stand-in for `open` first in `PATH` (`tools/stand_ins`).
2. Build the player: `blood build --dev red.recording_player.play -o FILE`. That takes 7.9 GB in a worktree that has compiled most of red before, and over 10 GB in a new one. `red/play_recordings.blood` is only the launcher.
3. Play one file with `FILE --file NAME --all`, the plugins with `FILE --plugins --all`, and some of them with `--name PART`. All 38 files take about three minutes.

It doesn't play `terminal_windows` and `flare_terminals` (they need `red/terminal_recordings`), nor `red/fixtures/next` (the tests in `red/editor/recordings/changes_tests.blood` do, one test per call to stay below 10 GB).

**`claude-rules-hold` (63af9c88), read against red 0.18.1 and tried, 2026-12-31:** no mistake found in the port. The answers went to Port core and Port catch-up. Nothing changed on that branch.

**Before that, up to 5da9dbaa:**
- **Speed, asked for by Port core:** a whole new text is compared once (311c4d1b), the window uses that comparison (c962e552), and all comparisons of an edit share 250 ms (d3bb174f). While typing, 2 MB with every line changed take 256 ms instead of 1,047, and an added line in 60 MB takes 11 instead of 442. Three runs each on this Mac. The final numbers come from the second Mac.
- **`kept_line`:** in a long file whose every line changes, the cursor went to the end of the text (line 80 to 199 in 90 KB), also before the speed steps. Now it keeps its line (7d604468). Port core found two mistakes in that, both repaired in d5affe76: deleted lines, and a block that gets shorter.
- **`kept_places`:** after an edit from outside, the last selection, marks and the jump list stay with their lines, in every mode, also after undo, redo and a revert. Expected lines from Neovim. In both reds, they went to the start or the end of the text (`BUGS.md`).
- **Port core's reading of it:** a second window could jump because the marks used up its time (measured: 51,725 lines with 6 MB), and two edits in one scope mixed up their comparisons, which could end red. That happens on a save behind the command line. Both repaired, each comparison is made once and shared.
- **Decided by Port core:** without a line break at the end of the file, a range whose lines are all gone changes the last line. For the later small branch: a second window when the time runs out (`BUGS.md`), and undo and redo of such an edit, which compare twice.
- **Tests:** d5affe76 in the side lane, 247 tests and 263 recordings, no failure. ce2c9da9: no difference in eleven recording files; in `lib` 27 fail, and whether these are the same as on `main` is being compared.
- **One test of `main` fails on this branch, waiting for an answer:** "a step of an agent, seen from two windows" expects that new lines right above a selected line belong to the range (lines 2 to 4). The branch and Neovim have line 4, the selected one. Nothing changed until the answer is here.
- **Not run yet:** all recordings with `--all` and `--plugins`. They're part of the complete round. The recordings of `multi_cursor` pass on 21e91ee5 (15.8 GB).

**Earlier, about `edits-while-typing`:**
- **The shape:** one function, `edit_while_typing` in `red/editor/edit/outside.blood`, for an agent, a changed file, a forced reload, formatters, language servers and a revert. It does nothing if the text stays the same. It only works for the document that the user types in. Outside of Insert mode, each caller does what it does in `main`, but first ends a step that's still open behind the command line.
- **First round (Ada, eight findings):** repaired in f76c9c58.
- **Second round on f76c9c58:** seven findings by a fresh Claude and one by Port core, each with a failing test first. OpenAI stopped Ada's second round, and nobody starts it again.

| Finding | Result |
|---|---|
| Another file without leaving Insert mode | Repaired: the insertion starts anew there. Both reds have it (`BUGS.md`) |
| 1. A line break that arrives at the cursor | Repaired: it goes behind the cursor |
| 2. A revert with several edits at one place | Repaired: the order of Rust red again. With two Backspaces, both reds are wrong (`BUGS.md`) |
| 3. Text beside a snippet's selected place | Repaired: it isn't part of the place. A change inside a place still is |
| 4. An open list after an agent's edit | Repaired: the list is stale |
| 5. `I` over several rows in Visual mode | Repaired: only the row with the cursor gets letters. Both reds have it (`BUGS.md`) |
| 6. A revert that only takes out `\r` | Repaired |
| 7. A save that waits for a formatter | No mistake found, nothing changed. A test replays the journal, with undo and redo |

- **Found on the way:** a formatter that adds an empty line above the changed line of the cursor, with an old empty line below, sent the next letters into the new empty line. Repaired.
- **Not mistakes, tried in the fifteenth package and 881ac1915:** a filter that ends while somebody types (no key reaches the text while it runs), `.` after `dd`, `i`, Escape (the same without an edit from outside), and an inline result in the user's step (four ways, never happens).
- **New in `BUGS.md`, both reds:** Enter inside a snippet, then Tab and a letter, replaces the whole line.
- **The second random test** has no model, only rules: nobody's text gets lost, undo and redo give the same texts, and `--resume` would bring back what's on the screen. It notices findings 1 and 3 if their repairs are taken out.
- **After Port core's reading of 71bf632e:** text that replaces some right in front of the cursor, from the start of the line on, sent the typing behind its line break. Repaired, with a failing test first.
- **With the selections:** each edit notes the selection once, in `with_document_edit`. `outside_edits_selection_tests.blood` has both together. Whoever replaces a whole line still takes both ends of a selection in it to the start of that line and behind it, also in Normal mode; `u` brings the right ends back.
- **Found with it, both reds, tried on 2026-12-31:** after a reload or a formatter program has changed any line, `gv` and `:'<,'>` cover the whole file. Repaired on `selection-after-reload`.
- **Tests on fb90a8bb,** side lane, 2026-12-30: 234 of 234 of its own, around it and of the selections, and 263 of 263 recordings in the same four files.
- **Tests on 71bf632e,** side lane, 2026-12-30: 193 of 193 of its own and around it, and 263 of 263 recordings in `completions`, `reloads`, `formatters` and `server_edits`.
- **Third round, on 99652ae4,** by a fresh Claude and Port core, each finding with a failing test first:
  - F1: a line added beside the user's line that starts or ends like it drew the cursor into it. Now only whole lines count as unchanged.
  - F2: if the text right in front of the cursor becomes one with a line break, typing goes on in front of the break.
  - F3: a list of actions that opens another file and types there left the old undo step open. F4: a revert outside of typing went into the step of the letters. F5: after such a revert, a line with only spaces could lose them. F7: text added right behind a snippet took the last Tab along. All repaired.
  - F6, Ctrl-U with several cursors, and an inline result asked for with a key in Insert mode: only in `BUGS.md`, both reds do it.
  - Left open: if one edit changes the user's line and adds or removes one beside it that looks almost the same, the cursor can land at a wrong column. No comparison can be sure there.
- **Port core's reading of d057aa1b:** two findings, both with a failing test first and repaired in 99652ae4. After a change before and inside the typed letters, Ctrl-U left some of them. And letters with a line break behind them, arriving at the cursor, took the cursor to the next line. `edits-while-typing` tests and random tests pass on this Mac; the recordings and the tests around it wait until the second Mac is free again.
- **Later, on a small branch of their own, once Port core writes:** a revert of several Backspaces, and Enter inside a snippet.
- **Tests on d057aa1b,** side lane, 2026-12-30: 186 of 186 of its own and around it, and 263 of 263 recordings in `completions`, `reloads`, `formatters` and `server_edits`. `blood check` is fine for the whole branch, and lint has nothing in the changed files.
- **What it does:** if somebody else edits the text while the user types, that's an undo step of its own, and typing goes on in the right place. In Insert mode, the cursor stays with its text after a changed file and after an external formatter. Outside of Insert mode, all is as in Rust red.
- **Still open:** the time of the whole reload with 60 MB for `SPEED.md`, `reload_crash.py`, `agent_typing.py`, `others_typing.py` and `servers_typing.py` with a finished program, and moving undo, redo and the revert to the same helper after the fifteenth package is merged.
- **Replacing 60 MB on the second Mac:** with one more line 30 ms by lines, 9 to 24 ms at once. If every line changed, 284 ms by lines, 9 ms at once. Only in Insert mode.
- **Waits for the user, question 7 in `QUESTIONS.md`:** a plugin's edit, because two recordings from Rust red expect today's behavior.
- **Who edits the text while the user types,** tried in the fourteenth package and in Rust red 881ac1915, which do the same:

| Who | What happens in both | On `edits-while-typing` |
|---|---|---|
| A file that changes on disk | The cursor keeps its line number, so the next letters can go into another line | Repaired |
| External formatter on save | The same | Repaired |
| The agent writes a file | One `u` takes back both, the step counts as the user's, and each later letter is a step of its own | Repaired |
| Forced reload, `ReloadFile(true)` | The letters typed just before are gone, `u` and redo don't bring them back | Repaired |
| Language server, also as a formatter | Only Ctrl-U is wrong: it also deletes old text | Repaired |
| Completion with a line added above | The same | Repaired. The completed word still goes with the letters |
| A plugin's edit in Lua | As with the agent, and the cursor stays at its old place | Waits for the user |
| Result of an inline request | Refused as soon as the user types in the text | Nothing to do |
| Shell filter | Keys don't reach the text while it runs | Nothing to do |
| Keys of one's own in Insert mode: swap, comment, shift, task, substitute | One step for both, all of it by the user. Only read in the code | Nothing to do |

- **Files I'm changing:** `red/session/journal/damaged_*`, `red/editor/session/replay_journal.blood`, `red/editor/edit/{outside,transactions}.blood`, `red/editor/insert_keys/stop.blood`, `red/editor/input/enter_mode.blood`, `red/editing/window/follow_edits.blood`, `red/editor/documents/open.blood`, `red/editor/save/write.blood`, `red/editor/edit_history.blood`, `red/editor/plugins/documents.blood`, `red/editor/agent/write.blood`, `red/editor/actions/files.blood`, `red/editor/file_watch/conflicts.blood`, `red/editor/save/before_format.blood`, `red/editor/language_servers/edits.blood`, `red/editor/completion/apply.blood`, and their tests.

- **Parked: `undo-read-guard` ce8480a2,** a draft: a damaged undo history costs only undo, not the text. It waits for the user's yes, because two tests ported from Rust red expect the older snapshot. Missing: a test that the journal's later actions go on from the empty history, and the same guard while writing.

**Merged: `names-damaged-sessions` 740d4190,** on `main` 17859026, for the next package, with the repairs from both of Ada's reviews. Port core reads the last difference.
- **What it does:** every `red --resume` names the sessions with unsaved text that can never be opened, also if it opens another one first (`BUGS.md`, "can name a session that it can't read only once"). And a disk error on the way back to an older snapshot ends `--resume` with that error, instead of opening an older text. It only does so if going back could have worked.
- **Shown on the second Mac:** `red/session` 278 tests, the start's 27, `check-unsaved` 17 of 17, on cb9cd719. The commit after it only adds a line to `BUGS.md`. The new check fails with the program from before the repair. Each new condition has a test that fails without it, except the one for a folder that gets replaced between the two looks.
- **Time to the first picture beside 300 older sessions,** measured on 06811684: all good 386 → 422 ms. All without a journal 335 → 636 ms, because each suspicious session is read a second time under its lock, about 1 ms each.
- **Not run:** `crash-red` and `crash-files`. They come with the package's round.
- **Known limits:** in `BUGS.md`.
- **Files I'm changing:** `red/session/{generation,old_sessions,resume,write_directory,unopenable_tests}.blood`, `red/session/journal/set_aside.blood`, `red/system/file_io.blood`, `red/startup_resume.blood` and its tests, `tools/check-unsaved`.

**Handed over: `list-of-prefix-keys-2` ceca6f5f,** one commit on `next-bundle` 0eef93c0. Port core has reviewed it, and Port syntax puts it into the ninth package's new final commit.
- **What it does:** two checks expect the new line "Enter  Take or return control" in the list of keys after Ctrl-w, as Rust red's `main` draws it (e03a7092): step 4 of the recording `prefix_shows_its_keys`, and one step of the scene `windows` in `tools/compare-terminals`. The user said yes on 2026-12-28 (`QUESTIONS.md`).
- **Shown:** all nine scenes are the same, and on that step's whole screen, the port draws what e03a7092 draws. The tool fails with a red that already has the line, and without the line in the port. A test shows the same for the recording's rows. Check and lint of the whole branch are fine.
- **Not run by me:** the 145 recordings with terminals on this commit. Port core asked me to withdraw that run, because Port plugins runs all recordings on the new final commit. I hear from them if one fails.
- **For the next pin:** both exceptions have to go. The homes of the checks have to say 0.18 as the last version seen, or red's release notes cover the screen.
- `list-of-prefix-keys` is the same on an older base, and isn't needed any more.
- **Next time I touch `tools/compare-terminals`:** say at the top that it only runs on the Macs. The rows contain the prompt `sh-3.2$`, so on Linux it would ask to take the exception away for the wrong reason.

**Merged into `next-bundle` (e34ec8bc): `mentions-as-red` 5c4a9a71.** It follows red #651 (b8c1e59f8) and the key from #653 and #654 (d9c5bcd4, e03a7092): a message shares only the terminals it mentions, once the agent has it, and Ctrl-w Enter works in every terminal of the user's own. Port catch-up has read it, up to the last small change.
- **For the next pin:** Ctrl-w Tab in frozen output (`PLAN.md`).

**Merged with PR 49:** `leftovers`, `refused-mentions` and `message-mentions`. The user said yes to the repair in Rust red, and it's in there as #651.

| Decided on the way | Why | Commit |
|---|---|---|
| "Retry" doesn't share a terminal again that the user has taken back since | Ctrl-w Enter is the user's last word about that terminal | 0f482abe |
| A prompt that a plugin sends by itself shares nothing | The user hasn't named a terminal in it | 0f482abe |
| Ctrl-w Enter counts for waiting messages too (Port core's wish) | It came later than the message | 5359fbd7 |

**Leftovers that say "not ported yet" in `main`, 2026-12-27.** Repairs are on `leftovers`, on top of `agent-handoff` dc9bcf99.

| What | Who gets there | What they see | Rust red | Now |
|---|---|---|---|---|
| `AgentTerminalAccess`: "Decline", "Let it read" and "Hand over" for one of the user's own terminals | Everybody with an agent, also in the installed red | The message, and the question comes back after every answer. The agent hears nothing | The agent gets the answer | Repaired |
| Actions of agent and completion that a plugin queues | red's own agent plugin | "Plugin call … is not ported yet" | They run | Repaired by Port terminals, dc9bcf99 |
| `DumpTimers`: `:dt` and "Dump timers" in the palette | Everybody | The message | Two lines in the log, always "0" timers, because nothing there counts them | Repaired, same lines |
| `ToggleMarkdownMermaid`, `:markdown-mermaid` | Everybody, also through the palette | The message | Mermaid diagrams on and off | Really not ported. In `PLAN.md` |
| `Guide`, `GuideAnswer` | Only with a key binding of one's own, or one copied from Rust red's settings (Alt-g). The port's settings leave it out | The message | Flare | Waits for Flare. In `PLAN.md` |
| `ClearDiagnostics`, `BufferText`, `ShowProgress`, `DoPing` | Only with a key binding of one's own | The message | The first three are used by nothing, `DoPing` is an empty search | Stays loud. In `PLAN.md` |
| "Menu selection is not ported yet" (`events/runtime.blood`) | Nobody: only a test opens that menu | - | Has no such menu | Left alone |
| `:!` in `unported_command` | Nobody: shell commands are taken out before | - | - | Left alone |

- **Plugin calls:** each one has a handler. `plugin_call_area` counts only `CompanionCall` as later, and the main loop takes that one before the editor sees it.
- **`PLAN.md` was out of date:** it still listed what an inline request remembers about an agent's rename. That is ported, under other names (`check_outcome_capacity`, `record_outcome_edit`, `sync_change_summaries`).
- **Read only, not run:** about 230 arms such as `_ => ()`. I found nothing swallowed there, but reading is weaker than a test.
- **My tests missed the first row** because they called the function behind the window. `tools/check-editor` now answers through the window: `asked_for_a_terminal` for the user's terminals, `agent_questions` for commands and for unsaved text.

**The live try of the agents' terminals, 2026-12-27: done with 6 of the 6 messages,** 3 for Codex and 3 for Claude Code. Program: the package of 85e7c094, whose code is the one in `main` 239211e3. Before that, 4 checks of `tools/check-editor` passed with it: `agent`, `agent_terminals`, `ends_terminals`, `texts_beside_terminals`.

| # | Real Codex, medium effort | Result |
|---|---|---|
| 1 | Runs `count.sh` in red's terminal | Lines one by one, each in its own color. The title shows the end, and Codex says status 3 |
| 2 | Leaves `wait.sh` running | Runs on after the reply. Taking control, typing and giving it back work. `:qa!` with it still running: status 0, no program left |
| 3 | Reads the user's own `@shell` | Right answer, and nothing ran there. The title says that the agent can read it |

- **No question came up.** Native Codex was allowed in this one folder on 2026-12-26 with the user's yes, and red's test settings still had that. No other folder was tried.
- **Other than the stand-in:** Codex names a terminal after each job, so the second command opened a second window. The stand-in uses one name, and it can't take typed keys, so that was new too.
- **Unexplained:** Codex wrote "collab spawn failed: no thread with id" to its error output, about 3 seconds after its reply to message 2. No effect seen. See `BUGS.md`.
- **Unchanged:** both projects, and size and time of Codex's settings file.
- **Claude Code, without a message:** in the first folder it didn't ask about trust, because that lies in a checkout it trusts. So this part uses a new Git repository outside of any checkout, and fresh settings for red. There "Trust this folder?" comes up right after Alt-n. Nobody answered it: that red was ended from outside.
- **Two mistakes of my driver, none of red's:** a reply that `tmux` didn't expect showed up as text on the screen, and an Escape was typed as text. Both are repaired.
- **Not tried with Codex:** handing over the shell, because red asks first.

**Real Claude Code, messages 4 to 6, 2026-12-27.** The user joined the shared window, and every answer was theirs.

| # | Message | Result |
|---|---|---|
| - | None yet, right after Alt-n | "Trust this folder?" The user answered it, and the session started |
| 4 | Runs `count.sh`, then leaves `wait.sh` running | red asked once for each script, the user allowed both, and each ran in a window of its own. Claude Code says status 3. A new conversation ended `wait.sh`, and nothing was left of it |
| 5 | `count.sh` in the new conversation, meant for "Decline" | Nobody answered. After ten minutes the call timed out. Claude Code checked that nothing had run, asked again, and gave up after the second timeout. `count.sh` never ran |
| 6 | "ready", typed by the user into the agent's window | Claude Code asked for `sh count.sh` again and the user picked "Decline". It said: "Red reported that the command was declined, so `sh count.sh` didn't run, and I won't retry it." The activity shows 1 action, 1 stopped, and the reply took 4 seconds. The saved conversation in red's folder says the same, and the count terminal had only the earlier run |

- **A clear no works as with the stand-in:** the real Claude Code takes it at once and doesn't ask again. After a question that nobody answered, it asked a second time.
- **`wait.sh` ended when its conversation did,** and its window still said "stopped, 9m 58s" at the end.
- **Closed with `:qa!`:** status 0, no program of that red left (looked up by id), the three files of the project unchanged, no error in red's log. My script refused to type, because it took the word "approve" in an old reply for a question. None was open, so the closing keys went to the shared window directly.
- **Not tried with a real agent:** "Hand over" and "Let it read" for one of the user's own terminals as answers to red's question. The program of the try still had the bug that `leftovers` repairs.
- **The ten minutes are red's own,** in Rust red too (`USER_DECISION_TOOL_TIMEOUT`, read in its code).
- **Other than the stand-in:** Claude Code looked at the scripts with its own tools first, without a question. It names a terminal after its job, as Codex does.
- **A mistake of my script, not red's:** it waited for a still screen, which `wait.sh` with its line per second never gave it. That cost ten minutes, and the user had left the window by then.

**Searches for lost text, 2026-12-26:** Seed 9150 is closed: no finished line is missing in 226 runs of 38f9a085. `--together` with it, with the other terminals really read: 100 runs (seeds 4000 to 4099), 0 failed, 371 reds started beside another one, 16 damaged workspaces.
`two-reds` 90ccc4d9 is with Port speed for the small bundle. Its counter-check without the repairs: 12 of 40 failed.
**Waits for Port core and the user's yes:** `crash-files --marked` on `finished-keys` ed383ed4. Port core has read it. Building its copy takes 26 GB. Tried as 0ca242dd: 0 of 140 failed with 130 unfinished lines. A red that writes its journal too rarely failed in 16 of 54 runs, the one from before the repairs in 9 of 40. The live try is prepared in `.blood/live-agents`, its driver answers no question, and it waits for `terminals-connect` in `main`.

On branch `agents-try`, in the worktree `.jobs/t` of `~/code/red-port.agents`, with `main` 4f1e8cae (PR 38) and `terminals` 009cc521 merged in. The first session owns `STATUS.md`, `main` and all merges. Last updated 2026-12-26.

**In `main`:** `agent-runs`, with the agents' side of the terminals (PR 42, 888d003b). All 1,521 tests passed in the CI, and `turns_tests` alone took 18.4 GB.

**Ready to merge into `terminals-connect`:** branch `agents-try`. It adds the check `agent_terminals` to `tools/check-editor`: a stand-in for Codex runs commands in the finished red's terminals, and none of them outlives red, whether it quits, gets a `kill`, loses its window or gets killed with `kill -9`. Passed 4 of 4 times on the second Mac with the program of 7a399715. With an older program without terminals it fails, as it should. The plan for the try with the real programs is in `tasks/agents-terminals-try.md`. It waits for the user's yes. See "Terminals (W26)". What the runs say on 12-26. Everything in the last column has passed at least once since 991c37ff:

**Looking for lost text (2026-12-26),** because the user works with the port every day:

- **Agents:** `tools/crash-agents`, on this branch. A stand-in for Codex calls red's tools at random while a user types, and red ends by quitting, `kill` or `kill -9`. About 1,400 runs, and no text lost to an agent. The failures were mistakes of the tool, except the next one.
- **A folder's listing locked the keyboard** after `d`, `c`, `y`, `>` or `<`, in Rust red too. Repaired on `listing-keys` 2125b2d6, with five tests and `tools/check-escape` (800 runs, none stuck). In `main` with PR 44 (288d2aac).
- **After the first message the focus jumps to the agent's pane,** also if the user already types in the file. As in Rust red, in `BUGS.md`. Port core wants it repaired later.
- **Files, splits, pickers and the tree:** `tools/crash-files`, on `daily-keys` ec553df3 (based on `listing-keys`, adds only this file). About 900 runs with up to three crashes each, no text lost, and 1,080 exact comparisons before and after `--resume` were right. One surprise, also in Rust red: if another program changed a file with unsaved lines, undoing the last of them loads the disk version, and only `u`, `g-`, Ctrl-r brings the lines back.

| Tests | As real tests | As a program (`tools/run-bodies`) |
|---|---|---|
| `red/agent_terminals`, `red/shared_terminals`, `red/terminal`, `red/agent` | pass | not needed |
| the agents' terminals in the editor, 31 | **31 of 31** at ee08187c, on the second Mac in 6 runs with `--release`, at most 17.2 GB | 31 of 31 |
| taking a shared terminal back, and a question after its call, 2, in `shared_terminals/turns_tests.blood`, new | **2 of 2** at 8a2ee89b, together with `service_tests` 22.4 GB | pass. Both fail with the code before the fix, for the right reason |
| sessions, previews and quitting around the merges, 67 | **67 of 67** at 1d402df7, 19.6 GB | not run |
| macros, main loop and suggestions, 45 | **45 of 45** at 1d402df7, 18.7 GB | not run |
| a command that red runs for Claude, 1, in `agent_terminals/claude_tests.blood`, new | **1 of 1** at 8a2ee89b, 18.3 GB. Both `calls_tests` passed again there too, 18.7 GB | passes |
| `red/editor/terminals`, 62, by Port terminals | **62 of 62** at 1d402df7, in one run with 3 other tests, 22.6 GB | 62 of 62, with one test repaired by Port terminals (0096080b) |
| the other agent tests in the editor, 23 files | **all pass** at 1d402df7, in three runs of 65, 44 and 36 tests with some others among them: 20.5, 17.4 and 22.4 GB | all pass |
| `red/editor/detached/input_tests`, 8, about closing red, which this branch touches through `terminals` | **8 of 8** at 9a001a52 on Linux (arm64 container, by Port syntax), at most 18.4 GB without `--release`, on `main` 14.2. Keep the file in a run of its own: the CI has 20 GB. On a Mac it stops at 32 GB, also with `--release` | not run |

**Memory:** a real test run of these files needs 31 GB or more without `--release`, and about half with it (found by Port syntax). Add a test file from another folder, or run at most 7 tests of `red/editor/agent`: otherwise Blood compiles the neighbors too.


- **W19 is finished** and in `pin-final`. The jump targets of the inline history match the new recordings: all 64 tests of `red/agent` pass on 12-26, with the three changed rows of `change_summaries`.
- **W25 and W33 (`agent-conversation-pictures`):** finished: written, with their recordings, read by Port core, tested, and tried with the real agent programs. In PR 35. See "Pictures" and "The live test" below. `agent-pictures` (8bdb2082) is W25 without the last fixes, only for reading.
- The trust of worktrees (red #622) is in `next-pin` (de9aa1df). For `main`, 815be8c5 is in Port core's `merge-32`. PR 32 has part 20, Claude Code's own question about trust, W19's check, and "agents" no longer missing. Parts 1 to 19 are on `main` (PR 30).

## Before I record again

Run `tools/recorder/setup` once, after merging `main` (9284ad1e or later). It replaces `.rust/red`. Checked on 12-26: nothing of mine is only there. The copy in `.jobs/g` has only what `red.patch` and the copy scripts put in, and the one in the main folder is the same as 1bde618f.

If `setup` ends with `FileExistsError`, `mbx` has cleared the folder that `.rust/red/target` links to. 8f488164 on `small-fixes-2` repairs that (Port plugins).

## My files on the second Mac

Seen on 2026-12-26 at 09:45. Nothing is deleted: the user decides. I have no folder of my own directly in `~/port`, only these in the shared checkout `~/port/big/.jobs`, and I need none of them any more:

| File or folder | Size | What it was for |
|---|---|---|
| `red-splits` | 42 MB | red built from `saved-splits` |
| `w33-red` | 42 MB | red built for W33's checks |
| `red-claude-trust` | 41 MB | red built for the question about trust |
| `agent-parts`, `plugin-parts`, `test-parts-rest`, `m3groups` scripts (`x.sh`, `pr.py`, `part.txt`) | under 1 MB | output and scripts of test runs. My queued run writes the last three again |

My test runs also fill Blood's store, `~/port/big/.blood/store-main` (71 GB), which all sessions share. Nobody can tell there whose data is whose.

## Terminals (W26)

Agreed with Port terminals: they write `red/terminal/`, `red/emulator/`, `pkg/ghostty` and `red/editor/terminals/` (parts E, F, I and J). I write the agent's side: the rest of H, then G.

| Part | State |
|---|---|
| `command` and `lasting` in an approval, `$ command`, the button "Allow" | done (b62eaf26). Its 13 tests in `red/ui/confirmation` pass. So do the 12 of `edit_decision_tests` (8cc20c69) |
| The commands that agents run themselves, with their output, as events for Follow | done (8645d794), equal to the recordings in 202 steps |
| Recorder and recordings | done (05521a2b, 11a3baa5). W26 explains every difference: 19 error texts that list the tools, one new row of definitions, one instruction text, two new files, and 202 steps whose commands are among the events now |
| The five tools, how they read, their titles and definitions | done (8d65e167) |
| Who decides about a command: the user's rules and Codex's settings, or the user, once for each command of Claude | done (8d65e167), reviewed |
| Codex runs commands in its sandbox: output, keys, size, end | done (8d65e167), reviewed |
| What red reads in the output for the agent: questions, addresses, long results, the line below a finished command | done (3241b71b) |
| G: which terminal a command gets, how it ends, what the agent hears | done in `red/agent_terminals`. All 208 recorded walks pass, and 2,048 more that aren't in the repository. Reviewed by Port syntax, who found one gap: a program whose screen couldn't open ran on (baff69ef) |
| G: the five calls in the editor, control, titles, keys, mouse, splits, glow | done (57d24c49), in `red/editor/agent/agent_terminals/`, `red/editor/terminals/control.blood` and `title.blood`. All 23 tests pass as real tests at ee08187c. The first real run found a bug, now fixed. Port terminals reviewed it and found five differences, all fixed |
| G: the user's own terminals, shared with an agent (`shared_terminals.rs`) | by Port syntax, in `red/shared_terminals` and `red/editor/agent/shared_terminals`, merged in. All its editor tests pass as real tests at 8a2ee89b |

- **Switched off:** agents get the five tools only after `AgentProvider.offer_terminals()`. The tests call it, the editor doesn't yet. That's one line in `agent_provider_of` (`red/editor/agent/service.blood`). Port terminals has that line on `terminals-connect` (4f053fac), which goes into `main` after `agent-runs`. This branch stays switched off.
- **Memory of the editor's tests, 12-26, this Mac, `BLOOD_JOBS=2`, with the terminals merged in:** `context_tests` (3 tests) passes with a peak of 30.0 GB. `preview_tests` and `agent_terminals/calls_tests` need more than 32 GB, the second one also with `--dev`. Port syntax measured that most of it comes at once, probably when machine code is generated, also for one test alone.
- **Checks on 12-26:** `blood check` of the whole workspace, lint without findings for the branch's files in `red/`, and 199 tests of `red/agent`, `red/providers` and `red/terminal/approval`. The four mistakes that the review said no test would notice each fail one now: I tried them.
- **`red/editor/agent` on the second Mac, on 8d65e167:** 57 of 57 in the first half. The other 44, with `edit_decision_tests`, stopped at the memory limit while compiling. On the merge with PR 36 (8cc20c69), the other 89 run there in four parts, with at most 38 GB.
- **`edit_decision_tests` on this Mac, 12-26, on 8cc20c69:** 12 of 12 in 271 s, peak 49.4 GB. In one run it's too big for the second Mac.
- **The memory of `edit_decision_tests`, measured by Port plugins on 12-26:** this branch isn't the cause. `main` 5dffc412 and 8cc20c69 both peak at 46.1 GiB for the whole file, and at 27.8 and 27.9 GiB for one test alone (this Mac, 4 jobs, fresh caches). Most of it comes when Blood writes the machine code. Each half of the file needs 27.9 GiB, and why the whole file needs more isn't known.
  - **In the CI** the file passed in PR 36's run (51915747401) under the 20 GB limit. On this branch its part gets 9 sets of stand-ins instead of 7, so it needs somewhat more there. If the CI stops that part, raise `BUNDLES` for the editor's jobs. The file stays as it is.
  - **On the second Mac** it fits in two runs:
    - `-k "an expired" -k "a stopped turn" -k "a held agent" -k "reopening a file" -k "agent edits to"`
    - `-k "waits for a typing pause" -k "reports the write" -k "agent's own tools" -k "a decline holds" -k "a command is shown" -k "only a lasting"`
- **Never done yet:** a try with the real Codex and Claude. The approved live test is used up, so I'd ask the user first.

## Pictures (W25 and W33)

| Part | State |
|---|---|
| Numbers and files behind `[Image #1]`, also for restored messages | done |
| Codex gets the files, restored conversations name them, pictures that agents read or made, transcripts without image data | done |
| Claude gets the image data, scaled down where needed | done (d0b02d28) |
| The text field and the first prompt | done |
| Reading a picture from the clipboard (macOS and Linux) | done in `pkg/clipboard` |
| The draft in the text panel, on top of `panel-copies` | done |
| Ctrl-V in the editor, pasted paths, waiting input, small pictures above the draft | its 12 tests pass on this Mac, the whole editor next |
| Pictures in the conversation (W33) | its 11 tests pass on this Mac, and those of `red/ui` and the bundled agent. The whole editor next |
| What floats above a picture stays readable: plugin overlays, the workspace, both lesson cards | written, with W33 |

- **`red/images`** has decoding, scaling and `prepare_uploads`, because the providers need them too. `pictures-next` is merged.
- **Memory:** compiling the tests of one file of `red/editor` takes 35 GB and more on this Mac, and my two files more than 42. So here they need `tools/limited --gb 60`, one at a time.
- **Test runs on this Mac, 12-26, on c423ec10:** no failures in `red/providers` (91), `red/agent` (66), `red/images` (7), `red/ui` (431), `red/system` (207, one more is only for Linux) and `pkg/clipboard` (9). Lint has four pieces of advice, none for my files. `red/plugin`: 733 of 734. "a plugin hears what went wrong with its helper program" failed in the whole package on a very busy Mac and passes alone. It waits five seconds for a real program, so the load is the likely reason, but not a proven one.
- **On 13d0f278:** `blood check red` is clean. `pkg/clipboard` (11), `red/images` (9) and `red/providers` (91) pass, and lint has one piece of advice, which I had missed: `clipboard_pictures_tests.blood:32` really sleeps. Port core fixes it with PR 35.
- **On the second Mac, 12-26, on 16bf1270 (code of 13d0f278):** `red/editor/markdown` 244 of 244 (peak 34.8 GB), the four files next to changed code 38 of 38, quitting during a paste 1 of 1, pasted paths 2 of 2. The release build passes `check-editor` and `check-sessions`, also as a client of Rust red. With Rust red as the client one check fails, `client_ended_from_outside`, but that Rust red is 0.17.0 and fails it with itself too: its signal handling came later (#588, #593, #605).
- **`red/editor/agent` on this Mac, 12-26, on `next-pr` a0a5dd7b:** 99 of 99 (peak 46.1 GB).
- **`check-sessions` with the pin's Rust red (881ac191), second Mac, 12-26, port of 16bf1270:** all 17 checks pass in both pairings. Rust red with itself fails "quit ends the session", because of its known bug with `Broken pipe` after `:qa!` (`BUGS.md`). In 15 more runs of each pair, it ended with status 1 every time when Rust red owned the session, and never when the port did. For mixed pairs the check doesn't look at the status.
- **Still to run:** the complete set, in the CI of PR 35.
- **Markdown (12-25):** 239 of 244 tests of `red/editor/markdown` passed on the second Mac. The other five are in `questions_tests.blood` and fail only with the old recording: with the one from f51b7a33, which is in `pin-final`, all 12 tests of that file pass.
- **For the merge:** W33 raises the plugin API to 0.25.0 and takes the bundled agent of red 0.18. Its recordings (`w33-recordings`, 47997d66) are merged into the branch, because both only work together. After a merge, write `red/assets/files.c` anew with `pkg/embed/make-embed`.
- **Recorded conversations with pictures:** 60 with Codex, 60 with Claude, the transcripts, 400 texts with names of pictures, and 28 pastes. They found a bug: a picture that Claude reads wasn't shown if Claude had refused to stop before (2ff838af).

### For the reader

`agent-conversation-pictures` contains W25 and W33 and is enough for one PR. To read them apart, on `preview-row` 6b3df54a:

- **W25:** `git diff 6b3df54a...agent-pictures`, 113 files and about 3,500 new lines without recordings, 1,450 of them tests
- **W33:** `git diff agent-pictures...agent-conversation-pictures`, 57 files and about 1,040 new lines without recordings, 480 of them tests

| Commit | What it does |
|---|---|
| **W25** | |
| 7114316c | A message names its pictures, `[Image #1]`. Numbers and files, Codex's parts, resumed conversations, pictures that agents read |
| b651142e | The first prompt: names stay whole while editing, and rows are kept free for the pictures |
| 49a4ac44 | `pkg/clipboard` reads pictures, on macOS and Linux |
| 3e561254 | The same for the draft in the panel, and a saved session keeps the files |
| f1b6634d | Pasted pictures become files that only the user can read. Old ones go after 30 days |
| 4eb9e784, 6dbfad34 | Moves only: a new name, and decoding and scaling go to `red/images`, because the providers need them |
| d0b02d28 | Claude gets the image data, scaled down until the message fits |
| 43462d50 | The editor: Ctrl-V with its worker, pasted paths, and the small pictures. **The one to read most carefully,** with `draft_paste.blood` |
| 507ce561 | Fix: changed files are noticed without an open Markdown file |
| 2ff838af | Fix: a picture that Claude reads is shown after a refused stop. All recorded conversations with pictures count |
| b87ccc6e | Fix: quitting doesn't wait for a program that is slow to deliver its picture. Found by Port core |
| 13d0f278 | Fixes from the second review: pasted paths of pictures over 8 MB, wide screenshots on Linux, a transcript with one line, data after the end of a 16-bit PNG |
| **W33** | |
| 18b7ab6f | Pictures below the text that names them, in the panel and on the screen. **Also one to read carefully,** with `conversation_pictures.blood` |
| b156e87e | Plugin API 0.25.0 with the picture of a step |
| d14a452c | Fix: a damaged picture is tried once, and each frame looks only at visible files |
| 75f68c24 | PLAN: what is in `red/images` |
| bf4787fd, 8c5278c9 | Recordings with the whole red |
| 47997d66 | The recorders' switch for a red without pictures is gone (Port catch-up) |

The rest are merges and changes of this file. Review agents without my reasons have read all of it up to f7c6fda6: the first one 43462d50 and 18b7ab6f, the second one the rest. Port core has read all code outside tests, also of b87ccc6e and 13d0f278.

**For the PR:** Port core opens it, together with other branches, after the pin is in `main`. `CATCHUP.md` still says in lines 126, 134, 270 and 322 that pictures come later. That file is Port catch-up's.

**What it has:**

- **Part 17, the two windows of inline requests:** the popup at the cursor and the browser for old conversations.
- **Part 18, asking the agent about a few lines:** prompts, answers as notes or edits, wider proposals, going on with a question, undo and review, the history, and what an agent did for a request. Compared with Rust red in 91 walks with more than 5,600 steps. Four tests go through the real side of Codex with a scripted program.
- **In the language servers for agents (Port syntax's part):** a rename by an agent is in the history of its request too.

**On `main` since PR 30:** the history of inline requests in a saved session (part 19).

- `red.session` uses the type and the checks of `red.agent`, and its own copies are gone. Both refused the same 13,384 of 19,290 histories, most of them damaged on purpose.
- A session without a history loads. A damaged history still takes its whole generation with it, as in Rust red, and red falls back to the one before.
- What a request changes in the text is in the journal. A test replays it after a crash.
- After a jump out of the history browser, the jump list leads to where the browser was opened. A notice about a finished request counts as a message when red decides whether the badge fits.

- On this Mac, with the finished program: all 34 checks of `check-editor` pass, and `check-sessions` too. That was before the last merge.

**How long a keystroke takes beside inline requests** (2 MB file, 41,000 lines, one deleted character, median of 21, optimized, on a busy Mac):

| Requests in the file | Time |
|---|---|
| None | 0.05 ms |
| 20, their code unchanged | 0.36 ms |
| 1, its code changed since | 0.33 ms |
| 20, all of their code changed since | 4.9 ms (longest 5.9 ms) |

The limit is 16 ms. In the last case red searches the whole text for each request after every edit, as Rust red does. Rust red isn't measured. If it ever matters, one search per pause in typing would do.

**Next:** PR 32. Both programs have finished their task in the live test, so red no longer says "Not ported yet: agents" at the start.

**On this Mac:** the recordings run into their own time limit when all sessions work at once (load 40 to 75), and pass when each group runs alone. `check-editor` needs `tools/limited --gb 26`. `blood test --dev` made no difference for a small file of `red/editor` (63 seconds, and 62 optimized). For `red/system` it takes 3 to 5 seconds.

**Tests:** the complete runs happen in the CI. On this Mac I only run `check`, `lint` and the tests of the files I change, one heavy command at a time. Since 2026-12-26 paid runs only happen when strictly needed: everything has to pass on the second Mac and in the local Linux container first, and only Port core opens and pushes pull requests. `gitleaks` checks the new commits before every push, and no push is forced.

## Files I'm changing

Before each area I read the same list in `STATUS.md`, `STATUS-syntax.md` and `STATUS-plugins.md`.

- `red/agent/` and `red/providers/`
- **For W26:** `red/ui/confirmation/`, `red/editor/agent/{edit_decision,tool_calls,events}.blood`, `tools/recorder/red_parts/{providers,agents}/`. In Port terminals' files, agreed: `red/terminal/approval/rules.blood` with its tests, and one `pub` in `red/terminal/windows/words.blood`
- **For G:** `red/agent_terminals/` (new), `red/editor/agent/agent_terminals/` (new), `red/editor/terminals/{control,title}.blood` (new), and in Port terminals' files the marked places for agents: `red/terminal/windows/panes.blood`, `red/terminal/plain_screens.blood`, and `keys`, `mouse`, `draw`, `place`, `open`, `toggle`, `service` and `watch_*` in `red/editor/terminals/`. In Port syntax's: `SharedTerminals.shared_access`
- **For W25:** `red/ui/{draft_images,agent_composer}.blood`, `red/ui/prompt_buffer/buffer.blood` and `red/editing/textarea/area.blood` (two functions each), `pkg/clipboard`, `red/plugin/panel/` (the draft, on top of `panel-copies`), later `red/images` (new)
- **For W25 in the editor:** `red/editor/agent/{draft_paste,draft_pictures,clipboard_pictures,pasted_path}.blood` (new), `red/editor/markdown/images/` (a picture can be in a window, a panel or a dialog; agreed with Port syntax), and a few lines each in `red/editor/{service_background,interactive_turns,keyboard_shortcuts}.blood`, `events/{process,runtime}.blood`, `plugins/{background,panel_keys,surface_drawing}.blood`, `rendering/frame.blood`, `detached/turn.blood`, `edit/system_clipboard.blood` and `state/{children,editor,services}.blood`
- **For W33:** `red/images/cells.blood` (new), `red/ui/markdown/{pictures,renderer,lines,types}.blood`, `red/ui/render_buffer/cells.blood`, `red/plugin/panel/{pictures,text_panel/,render/}`, `red/editor/agent/conversation_pictures.blood` (new), `red/editor/plugins/{requests,panel_requests}.blood`, the bundled agent's `activity.lua` and `transcript.lua` with `red/assets/files.c`, the plugin API's version (0.25.0), and one line each in `red/plugin/overlay.blood`, `red/plugin/workspace/render_frame.blood` and `red/ui/onboarding/`
- `red/search/`: `ignore`, `walk`, `global_ignore` (new) and `ignore_lines` (new). `red/text/{unicode_utils,indent}.blood`: Rust's `trim` and `lines` for everybody
- `red/system/{workspace_access,utils}.blood` and `red/system/workspace_paths/agent_files.blood` (new)
- `red/editing/printed_diff.blood` (new), `red/session/disk.blood`, `red/config/schema/features.blood`: moved a diff and a type to where everybody can use them
- `red/system/{sorted_json,exit_status,json_problem}.blood` (new) and `red/system/private_storage.blood`: a lock that a value can keep. `red/system/json_rpc/{peer,programs}.blood`: programs that also print something else than messages
- `red/cli/agent_check.blood` (new) and one color in `red/cli/style.blood`
- `tools/recorder/red_parts/{agents,providers}.rs`, `agents/` and `providers/` (new), and their lines in `red_parts/mod.rs` and `setup`

- **For saved conversations:** a few lines in `red/startup.blood`, `red/editor/session/{restore,revisions,snapshot}.blood`, `red/editor/state/sessions.blood`, `red/editor/plugins/lifecycle.blood` and `red/editor/prompt/saves.blood`
- `red/editor/agent/` (new) and its recordings `red/editor/fixtures/agent_*.jsonl`
- `tools/recorder/editor_agents.rs`, `editor_agents/` and `copy-agents` (new), and their lines in `setup`, `record-parts` and `red_parts/mod.rs`
- `.github/`, `tools/linux/`, `tools/check-linux`: finished for now, and on `main`
- **For the history in saved sessions (agreed with Port core):** `red/session/{snapshot,generation}.blood` without `select` and `decode`, `red/editor/session/{restore,revisions,snapshot}.blood`, `red/editor/state/sessions.blood`, `red/session_writer.blood` (one function), `red/config/later.blood`, `red/editor/{jumps,events/finish,actions/dispatch,rendering/commandline}.blood`

- **For the preview:** a few lines each in `red/editor/rendering/{frame,content,colors,motion}.blood`, `rendering/statusline/bar.blood` (Port syntax's folder), `mouse/gestures.blood`, `plugins/panel_keys.blood` and `edit_history.blood`
- `red/ui/agent_composer.blood` with its tests and `red/ui/fixtures/composers.jsonl` (new), one variant in `red/ui/dialogs.blood`, and `tools/recorder/red_parts/dialogs.rs`
- **A few lines each, for the main loop:** `red/editor/run_loop.blood`, `interactive_turns.blood`, `detached/{core,turn}.blood`, `plugins/{background,requests}.blood`, `actions/dispatch.blood`, `events/runtime.blood`, `documents/buffers.blood`, `language_servers/host.blood`, `state/{children,picker_driver}.blood`, some tests next to them, `red/program_sessions.blood`, `tools/check-editor` and `tools/crash-red`
- Agreed with their owners: `red/editor/plugins/{dialogs,requests}.blood` for the agent prompt, one field in `red/editor/state/editor.blood`, and `agent_work_is_open` in `red/editor/onboarding/learning.blood`

- `red/search/exclusions.blood` with its tests, moved from `red/lsp/copilot/`, and the lines that use it in `red/lsp/copilot/bridge.blood`
- **Comments between the lines:** `red/editor/inline/` (new) and its recordings `red/editor/fixtures/inline_comment*.jsonl`. A few lines each in `red/editor/{state,display_layout,scroll,geometry,markdown,rendering,panes}`, `events/finish`, `input/key_actions`, `edit/anchors`, `edit_history`, `documents/{changes,buffers}`, `multi_cursor/actions`, `motions/move_to`, `mouse/gestures` and `actions/dispatch`. `tools/recorder/red-comments.patch` (new) and its line in `setup`
- **For inline requests:** `red/providers/shared/agent_files.blood`, `red/program_sessions.blood`, `red/ui/markdown/`, `red/system/utils.blood` (one function). A few lines each in `red/editor/{actions/{files,messages},buffer/actions,documents/{open,buffers},language_servers/documents,save/format,state/children}.blood`. `tools/recorder/editor_agents/requests.rs` (new) and a few lines in `edit-red` and `red_parts/mod.rs`

## Where to continue

The big runs happen on the second Mac now: `port/run BRANCH COMMAND` over there, after `tools/push BRANCH`. On this Mac only `check`, `lint` and the tests of single files.

1. PR 32: one new test failed on Linux, because it counted files that the CI runner left open. Repaired in c4ab8b66, and `main` with PR 31 is merged in. The checks of that state run on the second Mac (branch `agents-check`, without a PR). Linux itself is only in the CI: the jail is a Mac too, and Docker is off here. **Don't push to PR 32 any more:** Port core merges 815be8c5 through `merge-32`, together with `plugin-purge` and `speed-next`, so that it costs one run. `pictures` in `check-sessions` failed because the check took `COLORTERM` from whoever started it. PR 31 has the repair (00b1aad4).
2. Claude's real question was shown and cancelled. Never answer it with yes. For another try, take a new repository outside of the port's folders, send one key at a time, and look before Enter.
3. `red/config/later.blood` is gone, because "Agents" was the last entry.
4. Keys beside many notes are measured (2 MB file, 41,000 lines, with drawing, median of 60, optimized, on a very busy Mac): about 4 µs more per note, because red computes the lines of all notes several times for a key, as Rust red does. A file can have 256 notes.

   | Notes | `j` | `x` |
   |---|---|---|
   | 0 | 0.03 ms | 0.1 ms |
   | 16 | 0.1 ms | 0.2 ms |
   | 64 | 0.3 ms | 0.5 ms |
   | 256 | 1.1 ms | 2.0 ms |
   | 256, all near the cursor and long | 2.5 ms | 3.4 ms |

   **Decided:** nothing gets remembered between keys. It would save at most 3 ms that nobody notices, and add code that can go stale.
5. From `CATCHUP.md`:
   - **W19:** done, with the recordings of red 881ac1915.
   - **red#622,** the trust of worktrees: done in 0ee92c79.
   - **W25 and W33** are written (see "Pictures"). **W11** is done by Port catch-up. Port plugins takes W16, W17 and W18.

## The live test with the real programs

Approved by the user on 2026-12-25, with limits: no changes to logins or settings, low effort, a throwaway project. Run with the finished program of 7150ccc7, in a real terminal of 150 by 40.

**Codex (0.180.0-alpha.8, default model, low effort, `native_codex = false`): finished its task.** Eight messages in the pane and two inline requests.

| What | Result |
|---|---|
| Choose model and effort | Works, for this conversation only |
| A question | Right answer, nothing changed |
| An edit to a saved file | Only the one line changed, and saved |
| An edit beside unsaved text | red asks first. "Apply, keep unsaved": the change is in the buffer, the file on disk stays the same |
| Stopping an answer | "Stopped at your request" within a moment, the text so far stays |
| An inline request that doesn't fit its lines | "Needs a broader edit", nothing changed |
| An inline request that fits | Applied to the buffer, with its note |
| `kill -9`, then `red --resume` | Unsaved text, both changes, the note and the conversation are back. No program was left behind |
| Going on with the conversation | Codex still knew its first story |
| `:wqa` | Clean exit, both programs ended |

Native Codex, which is the default, was tried on 12-26 (below).

**Claude Code (2.1.358, default model, low effort): finished its task too.** Six messages, in the main checkout, because the user has trusted that folder. The files were in a throwaway folder below `.blood/`, which is gone again.

| What | Result |
|---|---|
| Choose model and effort | Works, for this conversation only |
| A question | Right answer after 3 seconds, nothing changed |
| An edit to a file that Git ignores | red's tools refuse it, as in Rust red. Claude said so and asked before it used its own tool |
| An edit with Claude's own tool | Done on disk, and red showed the new text at once. No question from red: the user's own settings of Claude Code decide that, as in Rust red |
| An edit beside unsaved text | red asks first. "Apply, keep unsaved": the change is in the buffer, the file on disk stays the same |
| Stopping an answer | "Stopped at your request" within a moment, the text so far stays |
| `kill -9`, then `red --resume` | Unsaved text, the change and the conversation are back. No program was left behind |
| Going on with the conversation | Claude still knew its story and the line it had changed |
| `:wqa` | Clean exit, all programs ended |

Inline requests go to Codex with this setting too, so they weren't tried again.

**Claude's own question about trust (part 20, tried with the program of 863f5528).** It was missing in the port until the live test. Tried in a new repository in a temporary folder, for a conversation that goes on and for a new one:

- "Trust this folder?" appears on red's terminal, with "No, exit" selected. After Escape red is back, and nothing was sent.
- **The message is another one than expected.** Claude Code 2.1.358 ends with status 0 after Escape. So red looks at the record again and says "Claude Code has not trusted this workspace. No prompt was sent." The text "Claude Code setup cancelled. No prompt was sent." only comes if Claude ends with an error. Rust red decides by the same status.
- Nobody has answered yes with the real program. `claude_setup` in `tools/check-editor` does that with a stand-in.
- With an empty record, red asks in a folder outside of any repository too, so its check doesn't say yes too easily. With the user's record it didn't ask there, in two new folders. Something above them must be trusted.

**A dead end in worktrees, in Rust red as well.** In a folder below this worktree, Claude Code ran `/exit` without a question, because it goes by the main checkout. red looks from the folder up to the first `.git`, finds no entry in the worktree, and refuses. So nobody gets past that inside red. Claude has an entry for the main checkout only. **Decided on 2026-12-25:** Rust red gets the fix in codersauce/red#622 (`src/claude/trust.rs`), and the port takes it over with the pin, with its tests for foreign projects. A worktree then has the trust of its main checkout, but only if the repository's own `worktrees/NAME/gitdir` leads back to exactly this folder. Until then the port keeps the old rule.

### Pictures, worktrees and native Codex (2026-12-26)

Approved by the user through the adviser's session, with the limits of 12-25. Run with the release build of `next-pr` a0a5dd7b, which has W25 and W33, in a real terminal of 150 by 40. **Six messages in total:** two to Codex with red's tools, one to native Codex, three to Claude Code. Default models, all with low effort. The two test pictures have nothing personal in them.

| Program | Step | Result |
|---|---|---|
| Codex, `native_codex = false` | Pasted path of `shot.png`, with a question about it (message 1) | `[Image #1]`, a small picture above the draft, the picture in the conversation. Right answer: five green bars, the third is the tallest, a red circle at the top right |
| Codex | A reply that shows the picture with Markdown (message 2) | The picture is below the reply |
| Codex | Two pictures in a draft, delete the last or first name, undo, clear. Nothing sent | The deleted picture is gone, the other keeps its number |
| Codex | `kill -9`, then `red --resume` | Conversation, pictures and the draft with its picture are back. No program was left behind |
| Claude Code | Start in this worktree | No question about trust, because the main checkout has it (red #622) |
| Claude Code | Pasted path of `wide.png`, which red scales down (message 3) | Right: orange square, purple circle, orange square, orange square |
| Claude Code | Reads `shot.png` itself (message 4) | The picture is below that step, right description |
| Claude Code | `kill -9`, `red --resume`, a question about the first picture from memory (message 5) | Right. The user's picture is back. The picture of Claude's own step isn't (below). No program was left behind |
| Claude Code | The same conversation from the list of sessions | Both pictures are there |
| Native Codex, in a new, empty project | red's question about trust, then one read-only command (message 6) | "Cancel" is selected first. After "Trust workspace" Codex ran `ls -la` with its own tool, red showed the command with its exit status, right answer |
| All | `:qa!` | Status 0, no program left, the projects unchanged |

**Noticed, and the same in Rust red by its code (not tried there):**

- After `red --resume` the picture and the activity line of an agent's own step are missing, although the conversation is connected again. red first shows its own copy, which has only the texts, and then keeps it. Opening the conversation from the list shows them. See `BUGS.md`.
- A conversation opened from the list gets Claude's default effort (high), not the one chosen for it before. After `red --resume` it keeps the choice.
- The small picture above the draft is only one row high, though three are reserved: a wide picture gets 1.9 rows by red's formula, rounded down.

**What Codex added to the user's `~/.codex/config.toml`:** one entry with two lines, `[projects."FOLDER"]` and `trust_level = "trusted"`, plus an empty line. No other line changed. FOLDER is the empty test project, whose name ends in `codex-native-test`. The exact text is in `.blood/live-agents/codex-entry.txt`, which Git ignores. It's still there, for the user to take out. Codex also keeps the test's conversations in its history, like any other.

**What only the user can try, by hand:**

1. **Ctrl-V with the real clipboard.** It would have replaced what is on the user's clipboard. Copy a picture, then Ctrl-V in the message.
2. **Yes to Claude's own question about trust.** It leaves an entry for one folder in Claude Code's record.

## The split

**Works without the editor.** In this order:

| Part | Rust | What it covers |
|---|---|---|
| 1. Shared types | `agent_backend/{ids,types,events}`, new `commands` | What the editor asks an agent and what it hears back |
| 2. The running turn | `agent_backend/{ledger,backend}`, new `turn` | Which turn runs, which answers are late, what a lost program ends |
| 3. Conversations | `agent_conversation` | Transcript, limits, what a resumed conversation gets as context |
| 4. Tools | `agent_tools` with `dispatch`, `presentation`, `tool_error` | The tools an agent may call, their schemas and error texts |
| 5. Inline requests | `inline_assist`, `inline_context`, `inline_history` with its two files | Results, reading the project, the saved history |
| 6. Codex | `codex/`, new `shared/{tools,approvals}` | The worker, its messages, sessions, models and commit messages |
| 7. Claude Code | `claude/` | One program per conversation, its approvals and history |
| 8. The check | `agent_check`, `agent_provider` | `red --agent-check` |

Parts 6 and 7 run on the program service, against scripted stand-ins with a home folder of their own.

**Needs phase 7,** which is on `main` now:

| Part | Needs |
|---|---|
| `red/editor/agent/pane`, `red/ui/agent_composer`, `rendering/agent` | Panels of plugins in the editor |
| `red/editor/agent/{plugins,callbacks,events}`, the 25 calls and 22 events of the plugin host | The plugin runtime in the editor's loop, and its queue of calls |
| `red/editor/agent/{changes,edit_decision,trust}` and the dialogs of `red/editor/inline` | Dialogs that plugins open |
| `red/editor/agent/lsp*` | Port syntax, since 2026-12-25 |
| `red/editor/agent/continuity`, the inline history in a saved session | `red/session`, once it takes its types from `red/agent` |

## What I need from others

- **`red --agent-check` is connected (4e2e5ad1, by the first session).** Its four tests in Rust start the finished program, so they are in `tools/check-editor` (`agent_check`).
- **`red/plugin/host/agent.blood` has the queries for models and sessions.** They belong to `red/agent`, and `red/plugin` can use them from there.

## Decided on the way

| What | Why | Commit |
|---|---|---|
| Undo, redo and a plugin's revert in Insert mode end the open step first. Rust red doesn't | Following it hits the wrong letters, and a crash then loses text | 26ab0eaa, 7ce0516d |
| The card of an agent's change has no `u` while there are newer letters. Rust red shows it | `u` would take back the letters, not the agent's change | 26ab0eaa |
| `--resume` copies a newest snapshot that it can't read, and ends if it can't | Rust red's next save deletes it without a word | ecebf56e, 667a0aed |
| In a macro, undo in Insert mode takes back as much as `u` in Normal mode | The whole macro is one step, that's red's own rule | none |
| Two editor tests of the terminals look at something else than before, with the same expectations. "control changes hands only when the user says so" checks the hint right after the key, as `control_changes_hands_only_when_the_user_says_so` does in `agent_terminals_tests.rs:1003`. "closing the terminal answers a call that waits for it" reads the error from the object that the agent gets (`shared_terminals.rs:72-78`, no Rust test). | The first looked after the refresh, which deletes the hint in Rust red too (see `BUGS.md`). The second expected plain text, but the provider wraps errors. | 7052126d |
| red wakes ten times a second as long as an agent's command runs in a shared terminal, also after the user took it back | The command may ask something, and its end decides when the user's own commands copy again. Rust red wakes a hundred times a second all the time (`editor.rs:9706`). | 9a001a52 |
| `tools/run-bodies` runs the bodies of tests as a program | Some test files need more memory than a Mac here may use. It only helps to find mistakes and replaces no test run. | this one |
| The ledger is a plain value that gets told what the backend did. In Rust it owns the backend. | Improvement 27. It can be tested without a program, and the editor never waits for one. | 00619a26 |
| No error for a backend without inline assist or commit messages | Both providers offer them, so nothing could raise it. | 00619a26 |
| No log lines for events that come too late | Nobody could act on them. | 00619a26 |
| A model stays the JSON object that the provider sent | Plugins get that object. The typed fields are read from it. | 00619a26 |
| The place of an inline comment has no buffer number | Rust doesn't save it either. The editor's part keeps it (improvement 26). | 00619a26 |
| Diffs in the saved history have no time limit | With one, the same edit gave different texts on a busy Mac. An edit has at most 128 KiB. | 00619a26 |
| Changed lines of an edit with a lone carriage return are counted right | Rust red can crash there (`BUGS.md`). | 00619a26 |
| `.gitignore` and Git's global ignore file only count in a repository, also for project search and the file picker | They counted everywhere in the merged code. Its tests ran inside this repository, so none noticed. | ead55ffe |
| Ignore files are read as in the crate `ignore`: `.jj` counts as a repository, a submodule's `info/exclude` doesn't, and Git's second settings file is read too. A path with a space still counts (`PLAN.md`) | Found by the review of the tools. It holds for project search and the file picker too. | 4cd2fdc8 |
| The review of the tools was done by another Claude model | Codex's own filter stopped Ada's review of the code that keeps agents out of secret files. I didn't reword the task to get around it. | - |
| One worker reads project files and Claude's transcripts, for both agents | Improvement 25. Reading can take long, and the editor never waits for it. | 59744d22 |
| Every call of a tool gets a ticket that no other call ever gets | A late "yes" to an old dialog can't approve a new call, not even after the program started again. | 6921b519, cf6da67d |
| Claude's requests are numbered "red-1", "red-2" instead of getting random ids | Nobody else sees them, and a recording can be compared. | 59744d22 |
| Calls that are open when a turn ends are cancelled in their order | Rust red's order changes from run to run. | 59744d22 |
| The check whether a tool call may still run is part of `AgentProvider` | In Rust red it's in the editor, where every caller has to remember it. | 26b0473f |
| The agent's programs stay outside the editor, next to the plugin host. The editor only keeps the conversation, waiting prompts and questions. | Improvement 27: the provider has the one record of a running turn, so the editor can't disagree with it. | dd9e378e |
| Without random numbers for a question's ID, red refuses the call | The question couldn't be told from an older one. | 55606726 |
| An agent's tool that isn't ported yet answers with an error, instead of ending red | An agent may ask for it at any time. The other unported parts only run when the user asks for them. | bd10898f |
| Keys, dialogs and plugins leave an errand for the agent, which runs right after the plugins' turn. Plugins' later requests wait behind it. | The programs stay outside the editor, so a key can't reach them. The order is the same as in Rust red. | this PR |
| The editor keeps a copy of whether an agent works, only for the status line | Drawing can't ask the provider, which stays outside the editor. | c39f8ac2 |
| The editor's memory came before `edit_decision` and `trust` | Both ask it for the workspace. | dd9e378e |
| The text field of the agent prompt gets a fixed clock and fixed numbers | It has an undo history, but nobody saves it or sees its times. | dd9e378e |
| A kept lock is boxed, so it can't be copied and released twice | Found by the linter. | 67ccfa07 |
| Tests of errors and paths ask the system they run on | Rust red passes on the system's own words, so Linux gives others than the Mac of the recordings. Read in Rust red's source, not run there. | 67ccfa07 |
| Comments follow edits through the marks of the buffer, and settle before red looks at the bounds | One way to follow edits for everything. Rust red moves them on their own. | c3f3f859, 7b0c4a50 |
| A count of changes to comments is part of the key of a layout | Rust red throws all layouts away instead. The same rows, without drawing the others again. | 7c977b3a |
| Actions that Rust red draws later check the bounds before the view follows the cursor | The order decides where a small window ends up. | aa554ee1 |
| The cursor's row stays in view under a comment on a long last line | Rust red scrolls it away and back (`BUGS.md`). The recorder patches it. No recording from before changed. | 9e98a953 |
| Saved notes get a new record only if something changed | Rust red counts every look at them as a change, and then saves the conversation again. | this PR |
| A comment that follows an edit is found by its place first, then by its ID | A damaged conversation can have two notes with one ID. | this PR |
| A folder in the place of a saved conversation stays | Blood's `remove` also takes an empty folder, and Rust's doesn't. Found by the recording. | this PR |
| The agents' part of a session is frozen when the conversation, a comment or a stored value has changed | Rust red writes everything each time. | this PR |
| Two workers run the agents' plugin calls, next to the ones for plugins | Improvement 3. Rust red starts a task for each call. Checking a plugin runs its code, and the editor never waits for it. | 8d330f7a |
| The preview is prepared with the other windows, and painted from that | Improvement 7. Rust red computes the layout and asks for the colors while it draws. The colors are only asked for again when the text or the place changes. | a2d90de3 |
| Without a title bar, the preview's last row keeps a line number of the file underneath | As in Rust red (`BUGS.md`). The recording shows it. | a2d90de3 |
| A request has one record, its turn in the history. The editor only keeps which buffer it belongs to. | Improvement 26. Rust red keeps the state in up to four places. | 88377bdf |
| Conversations have IDs in the order of their start, and notes are numbered | Nobody else sees them. Parked requests get a fixed order that way. | 88377bdf |
| The click area of a notice is computed when someone clicks | Rust red remembers it from the last drawing. | 88377bdf |
| Going on in the agent pane waits behind the requests of plugins, as an errand | The same order as for all other errands. | 88377bdf |
| The worker for agents' files also reads the code around an inline request | Improvement 25. The editor never waits for the disk. | 88377bdf |
| A tool call that ended still gets an answer | Codex makes one call after the other, so it would wait forever. | 88377bdf |
| Code in popups and in the history gets its colors from the editor's own parser | One parser instead of one per window. | 88377bdf |
| A session has the history with the type of `red.agent`, frozen only when it or its setting has changed | One set of checks. Rust red writes it each time. | this PR |
| If the history breaks a rule, the snapshot keeps the last good one, or an empty one if there's none. The log says so once | The check runs on the writer's thread when the history has changed: 0.16 ms for 20 conversations, 57 ms for 28 MB, close to the limit. The writer checks what it has written, so it would refuse the whole snapshot. Nothing is known that breaks a rule. Found by the review; keeping the last good one is Port speed's idea. | this PR |
| A place that follows an edit remembers its request | Port core's review: with a changed list, an index could have moved the wrong one. | this PR |
| Claude Code's question runs between two turns of the main loop, not in the middle of a request | Only the loop can give the terminal away, as for Ctrl-Z. Nothing else happens between the two. | 85378962 |
| If several conversations wait, one yes counts for all in that folder | red looks again before each. In Rust red the requests come one after the other, so it's the same. | 85378962 |
| The history of a saved session may have other jump targets than red computes, only not another number of them | W19, from red 4821cc381. Ahead of the pin, because otherwise the corrected version would refuse sessions of the beta. No recording changes. | 3d31afe4 |
| Decoding and scaling pictures is a package of its own, `red/images` | The providers scale pictures for Claude, and `red.providers` can't use `red.editor`. | 6dbfad34 |
| One worker reads pictures from the clipboard, and a new paste replaces one that it hasn't started | Rust starts a thread per paste, which nobody ends. If another program never delivers its picture, red still gives up after ten seconds, and later pastes fail the same way until the clipboard answers. | 43462d50 |
| Leaving red can wait for a clipboard read that is blocked | Threads end before their queues do. Rust leaves the thread behind. On macOS only a program that promised a picture and hangs can cause it. | 43462d50 |
| An answer to a paste that red gave up on is ignored | Its picture could otherwise land in place of a later one. In Rust each paste has a channel of its own. | 43462d50 |
| `CellPixels`, `image_cell_grid` and `MAX_IMAGE_ROWS` are in `red.images`, and `percent_decode` in `red.system.utils` | The text of a conversation needs both to leave room for its pictures, and `red.ui` can't use `red.editor` | 18b7ab6f |
| A panel finds the files behind its pictures before it lays out its text, once per changed block | Rust asks for the home folder while it lays out. Here the layout stays a calculation without any services. | 18b7ab6f |
| One gate for the commands of both providers. A command is held in the runner, and only its question can get out before a yes | Improvement 25. In Rust each provider has its own. | 8d65e167 |
| After a yes, the command goes to the editor under a new ticket | A second answer to the same question can't reach it. | 8d65e167 |
| A worker of its own checks the user's rules, one command after the other, and a stopped turn ends that at once | It can take 30 seconds. Rust uses a task per check, so there two can run side by side. | 8d65e167, 7b130f5c |
| `Lost` waits until the editor has taken what Codex's programs printed | In Rust the output is already in the screens' channels. | 7b130f5c |
| Output for all screens is in one queue. With 64 entries waiting, red stops reading from Codex | In Rust each screen has a channel of its own, and a full one holds up the same loop. | 8d65e167 |
| Rust's test for a plugin's text above a picture uses an overlay | `BufferText` is left out of the port (PLAN.md) | 18b7ab6f |
| What a provider's program printed reaches its screen in the agents' turn, before the provider's events | Rust red connects both with channels. A lost provider waits for these news, so they come first. | cbb473b4 |
| The answer to an agent that asks for a terminal of the user's is an errand for the agent. Taking one back happens at the key, and only the agent's answer waits for the next turn | The answer needs the provider, which a key can't reach. Taking back was an errand at first too, and then the agent's command could still start. | cbb473b4, 9a001a52 |
| While a command of an agent runs, the editor takes a turn every 100 ms | Rust red's main loop does so anyway. Here nothing else would wake it for an answer that's due, or for a question. | fe1f8a64 |

## Rules for the editor's part

- Only the main loop can give the terminal away. What needs it goes into `editor.agents.setups`, and `set_up_agents` runs it.
- Call `advance` after `run` and `answer_tool`, before the next tool call starts, and before the loop sleeps. `deadline` says how long it may sleep.
- Ask `is_tool_live` before a call starts, after the user approved it, and right before an edit.
- When red ends: `finish`, then `advance` until `is_finished`, at most two seconds, then `shutdown`.

## Differences from Rust red that stay

All small, and found by the review of the tools:

- Project search, the file picker and an agent's `list_files` and `search_files` still read ignore files with `walk`. It only matters for rules that Git doesn't know either, such as braces.
- An ignore file over 4 MiB is left out. Rust red reads it.
- A JSON object in a tool's answer has its fields in the order they're written. Rust red sorts them.
- The texts of three errors: a number like `-0` or `1e2` where a whole one belongs, a path with a NUL, and a folder that can't be read.
- An entry whose kind the file system doesn't tell, and that's gone when red asks, ends the listing of its folder for an inline request. Rust red only leaves out the entry.

In the comments: a comment above a long last line doesn't push the cursor out of view (`BUGS.md`).

In a restored session:

- A transcript that can't be saved is reported a moment later, in a notice of its own, because `main` saves preferences in the background now. Rust red adds it to the one about changed files.
- At quit, notes are brought up to date also when sessions are switched off or the last snapshot fails. Rust red then saves them at their old place.

In the main loop:

- In a session without a terminal, a macro plays within its key, so agents and plugins wait until it ends. Rust red lets both go on between its steps. That's how the detached editor plays macros since phase 9.

In the two agent programs:

- A program that only closes its input is reported after 250 ms, with "Broken pipe (os error 32)".
- JSON errors inside a broken text or number use simpler words. A `.claude.json` that's damaged says "Claude workspace trust isn't valid JSON" instead of the JSON library's words. Both refuse to start.
- When Claude calls a tool, its arguments have to be the ones it announced. `1.50` and `1.5` count as different here, and as the same in Rust red. Claude writes both in the same way, and the port only errs on the safe side.
- **An agent's terminal whose screen can't be created:** the last program of that terminal gets its stop a moment earlier than in Rust red. It only happens if the terminal library fails.

## Questions

- **Does the user want to answer Claude's question with yes once, by hand?** The adviser asks. Until then only a stand-in has shown that the conversation goes on after a yes (`claude_setup` in `tools/check-editor`).

## Who wrote what

The first four areas overlap: I worked on them side by side.

| Area | Rust lines | Start and end | Written by | Mistakes found later, and by what |
|---|---|---|---|---|
| 1 and 2. Shared types, the running turn | 3,500 with tests | 12-24, 11:38 to 12:04 | me | An event after a close wasn't covered: found by changing the code on purpose, then by a new recording. Rules were applied when an event came instead of when it's read, and an old loss could end a newer turn: Ada's review |
| 3. Conversations | 633 | 12-24, 11:49 to 12:04 | me | A folder that's gone counted as the same folder, trims that only know ASCII, and two forms of the same saved conversation: Ada's review |
| 4. Tools | 1,850 | 12-24, 11:40 to 12:18 | me | The user's environment could switch off the protection for Git commands, six differences in ignore rules (some older), an empty map for a choice, too many open folders in a deep project: the review by another Claude model |
| 5. Inline requests and history | 2,240 | 12-24, 11:40 to 12:18 | me | The order of two checks: the recording. A lost carriage return, a time limit for diffs, a revision that grew without a change: Ada's review |
| 6. Codex | 8,650 | 12-24, 12:40 to 13:40 | me | Five mistakes: edits that stayed open after Codex ended, an old answer that could reach a new call, and three about limits and messages: the review by another Claude model |
| 7. Claude Code | 2,300 | 12-24, 13:40 to 14:16 | me | After 30 quiet seconds, stopping a turn or changing the model ended the conversation at once: the review by another Claude model. My tests had started every clock at 0 |
| 8. The front and the check | 310 | 12-24, 14:11 to 14:30 | me | Three small ones: a call without a turn counted although its conversation had one, a version followed by a special space, and the order of two events: the review by another Claude model |
| 9. The editor's memory, questions, context and the agent prompt | 3,200 | 12-24, 16:20 to 18:35 | me | None yet. The questions and what's kept from agents are part of the review of area 10 |
| 10. Tool calls, the pane, commands and events | 4,900 | 12-24, 18:35 to 20:15 | me | The cursor stayed outside the text after an agent's write, and the selection wasn't updated: the recording. Three found by the review of another Claude model: I had red stop the turn of an archived or forgotten conversation, so the pane kept saying "stopping" and waiting prompts got stuck. Tools that aren't ported would have ended red. A plugin's scratch buffer counted as a file. The recordings hadn't covered the first, and do now |
| 11. The main loop | 300 | 12-24, 19:30 to 21:56 | me | A first test that never ended, because its stand-in ignored that red quits: only the test was wrong. Seven found by the review of another Claude model: agents went on while red saved and quit, they stood still during a long macro, a plugin's question could hide the last words of a lost agent, three cases where a waiting call or question didn't wake red, requests behind one for the agent waited 10 ms each, Codex's notes never reached the log, and one turn could handle too many requests. The first two and the last words matter most. Three new tests cover the order, the macro, the last words and the log |
| 12. Comments between the lines | 1,500 and their part of the drawing | 12-24, 21:56 to 24:00 | me | Four found by the recorded walks: old layouts after a new comment, scrolling in Markdown, comments that hadn't followed an edit yet, and the order of bounds and view. Three found by the review of another Claude model: a crash in a folder window of 3 cells or less, a jump in Markdown without `wrap`, and a label of special spaces. The new walks for those found the bug in Rust red |
| 13. Notes of agents, and ignore files | 750 | 12-25, 00:00 to 01:35 | me | The recording found that two notes with one ID moved to wrong lines. My recorder had two faults: all its calls were refused, and it made up summaries without their history. The review found that notes could stay old at quit, and that the hidden one of two twins could open |
| 14. Going on with a conversation | 700 with the session's part | 12-25, 01:05 to 02:10 | me | One found by the recording: an empty folder in the place of a record got deleted. Three found by the review: no pause after a slow save, a damaged conversation in a session, and a folder that's gone behind a link |
| 15. What agents do with plugins | 272 | 12-25, 02:10 to 05:00 | me | The edit history didn't get the changed lines of an agent's write (part 10): found while answering Port syntax. Blood refused to compile a move that `blood check` had passed: the tests of the agent service found it. My recorder's first plugin was refused by Rust red, so 111 checks showed nothing. Copying a big plugin for a check took seconds, because Blood's `write_text` waits for the disk after each file: a test that ran into its time limit |
| 16. The preview of an agent's edit | 330 | 12-25, 04:00 to 07:20 | me | The recording found two: one row too many was cleared, and the status line had the user's position instead of the preview's |
| 17. The two windows of inline requests | 1,420 without tests | 12-25, 06:55 to 07:44 | me | None yet |
| 18. Inline requests in the editor | 5,400 with some tests | 12-25, 07:00 to 10:30 | me | The first run of the 90 walks showed 36 differences: the selection after a request, a missing line in a popup, the popup's place under a dialog, and the length of a last line. The check of the whole project found a worker without the user's environment. The review of another Claude model found one: undoing from the popup could bring back notes of an older turn |
| 19. The history of inline requests in a saved session | 60, with the 230 of the copied checks gone | 12-25, 11:40 to 12:55 | me | No bug. A damaged history could have kept unsaved text out of a snapshot, and four tests were too weak: the review by another Claude model |
| 20. Claude Code's own question about trust | 110 | 12-25, afternoon | me | None in the port. That it never asked: the live test. The new check took red's lookup of the models for a conversation: the second Mac |
| 21. Pictures in drafts (W25) | about 700 without tests | 12-25, evening | me | A changed file was only noticed while a Markdown file was open: a new test. Pasted paths kept some white space: the review by another Claude model. The tests themselves had no home folder and sent nothing to the terminal, so they had never proved anything before |
| 22. Pictures in the conversation (W33) | about 450 without tests | 12-25, evening | me | Three found by the review: a damaged picture made the text jump and was read over and over, a picker in front made red load the pictures again, and every frame looked at every file. The version in `host_api.json` and the new field in `types.lua` were missing: the existing tests |
| 23. The agent's side of the terminals (W26), without the editor | about 900 without tests | 12-26, 03:50 to 04:30 | me | A stopped call still moved one step on when the rules answered at that moment, without reaching the editor: a new test. Three found by the review of another Claude model, none of them a way around the decision: Codex's rows never showed how a command ended, a hanging check of the rules held up an agent's reads, and the last output got lost if Codex died. Four important mistakes would have passed my tests. The first review, by Codex, didn't happen: its safety filter stopped it |
| 24. The agent's own terminals (W26): the package and the editor's half | about 2,300 without tests (`agent_terminals.rs`, `terminal_control.rs`, parts of `agent_watch.rs` and `terminal_windows.rs`) | 12-26, 05:00 to 07:15 | me | A program whose screen can't open ran on: Port syntax's review, and me. I wrote the title a second time, although it was in `red/agent` already: my own status file. Nothing woke the editor for a silent command, so an answer could be late: reading the main loop again. Port terminals' review found five: output and errors that could wait until something else woke red, the way back after an answer that ended at the wrong moments, a changed title that wasn't painted, and a needless wake-up. Port plugins found three more on 12-26, in the half for the user's own terminals, fixed in 9a001a52 and read again by them and by Port syntax, without findings: the agent's command could still start after the user took the terminal back, red could sleep through a question, and a closed terminal could have stood for another one |
