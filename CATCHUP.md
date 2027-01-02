# Catching up with red

What changed in Rust red from the pin, `a9af0d1f`, and what each change means for the port. The first 41 commits, up to `77c52609b`, are from 2026-12-24, with the port's `main` at 9a1c43e2. The next 11, up to `9ca8e4c1d` (#583 to #590, #593, #595, #596), are from 2026-12-25, with `main` at 7f274bb0. The next 21, up to `4c391cf55` (#574, #591, #592, #597 to #611, #613 to #615), were merged the same day, with `main` at d5decc15. I read their code, but haven't recorded anything from them yet. The next one, `119a2d73e` (#616), is N33. The next seven, up to `1fee481a7` (#612, #617 to #622), were merged that evening. #620 only changes Revide, red's drawing program, and one value that `src/editor/native.rs` hands to it. The port has neither, so there's no row.

**The next pin is red 881ac1915** (with #623, without #626) and vimlet 0.2.2, 4a021dc7. Port core passed it on in the evening of 2026-12-25. What changes the answers of shared recordings changes with it.

Some commits hold several changes, so there's one row per change. "Checked" names where I looked in the port. I read the code for this list before I ran anything. Since then N1 to N9 are done, with recordings from the newer red, see "Done". Where a row says "right", the recordings of the newer red still have to confirm it.

**Owners:** *first* is the first session (`main`), *syntax*, *plugins* and *agents* are the others. An owner is whoever lists the file under "Files I'm changing". *free* means nobody does.

## Can be done now

| | Commit | What changes for the user | Port | Owner |
|---|---|---|---|---|
| N1 | df7fd7f5f (#570) | vimlet 0.2.2. The cursor goes to the first letter after pasting lines. `<C-v>P` at the end of a line pastes below. `~` on a letter that changes its length, `2di(` with touching pairs, and `\r` inside a line work as in Neovim. A copied line without a line break pastes whole. The port has the last two already (31, 32). | `vimlet/engine/{put.blood,edits/}`, `vimlet/motion/objects.blood` | done, see "Done" |
| N2 | 3d23e0d85 (#572), second part | The highlight of a Visual block, and its text for plugins, cover the display columns that an edit changes. With tabs or wide letters they covered others. The port counts characters too. | `red/editor/rendering/highlights.blood:395`, `red/editor/selection.blood:189` | done, see "Done" |
| N3 | 47b768e65 | The register keeps a line break after the last line of a file. Pasting is right in the port already (31), but the register's text isn't. | `red/editing/register.blood` | done, see "Done" |
| N4 | 4d057bef7 | An agent's edit that restores exactly the saved text always asks. The wrong positions were never in the port, but this rule is missing. | `red/text/buffer/disk.blood:28` | done, see "Done" |
| N5 | 6f9f088c6 | `a.json.rpmnew` and XHTML without an extension get their file type. The port copied both mistakes. | `red/filetype/tables/{extensions_b,text}.blood` | done, see "Done" |
| N6 | 8ac6bdf6f, second part | Caps Lock and Num Lock have bits of their own, and the terminal's flags are read as a whole number. Nothing in red uses them yet. The port copied both mistakes. | `pkg/tty/flags.blood`, `pkg/tty/parse/replies.blood` | done, see "Done" |
| N7 | 5648a32df, second part | A color such as `#+1+2+3` is invalid. The port accepts it, as the pin does, and its message for a wrong digit differs from the new one. | `red/theme/color.blood:215` | done, see "Done" |
| N8 | 91fea2248, second part | Counting Git changes doesn't take Git's lock (`GIT_OPTIONAL_LOCKS=0`), so it can't get in the way of the user's own `git`. The next count is due two seconds after the last one ended. | `red/editor/directory/git_changes.blood` | done, see "Done" |
| N9 | ee5bda74f (#575), second part | In a table with a split flag, each displayed character knows its own part of the source. The port doesn't crash there, but gives the leftover half the source of the whole piece. | `red/editor/markdown/tables/parse.blood:286` | done, see "Done" |

### From the commits of 2026-12-25

Found by reading both sides, nothing is played yet. "Missing" means that I saw the gap in the port's code. "To check" means that I haven't found the answer there. The adviser split the rows on 2026-12-25. N14 waits for the pin if it changes shared recordings, which my copy of the newer red has to show.

| | Commit | What changes for the user | Port | Owner |
|---|---|---|---|---|
| N10 | dcd769fe7 (#593), and 3e11bc81d (#588), part on signals | Red ends in order after `kill`, a closed window or Ctrl-C from outside, also if the terminal takes no more output. The port has the thread and the five seconds (R25). **Missing:** if it ends late, the terminal stays in raw mode. SIGINT from outside isn't watched. A second signal doesn't end the wait. `tools/check-editor` accepts the first one in `ended_from_outside` ("unread"), so the check has to get stricter, too. | `red/program_signals.blood`, `tools/check-editor` | Port plugins |
| N11 | 9521de7c8 (#589) | One folder that can't be read no longer empties the file picker. Only the root decides whether the walk works. **Missing**, in both walkers. | `red/search/walk.blood`, `red/system/workspace_paths/discover.blood` | Port core, which asks Port agents about `walk.blood` |
| N12 | 9521de7c8 (#589) | A setting of the user's own for one plugin keeps red's defaults for it and for the others, so the pickers for symbols work. A value of the wrong kind is reported (CFG102). The first part is done, the second is W29. | `red/config/user_values.blood`, `red/assets/bundled/plugins/lsp_symbols.lua` | Port core |
| N13 | 9521de7c8 (#589) | Saving the layout of the status line keeps all comments. Right already, see "Done". | `red/editor/state/statusline_save.blood` | done, see "Done" |
| N14 | 9521de7c8 (#589) | The current line keeps its background while suggestions or a preview are open. **Missing.** Can change shared recordings that draw such a list. | `red/editor/rendering/{content,overlays}.blood` | done, see "Done" |
| N15 | 9521de7c8 (#589) | An emptied list of suggestions closes at the end of the word, so the next word gets a new one (`co; co`). **Missing:** in the shared recordings, `plugins/bundled` `indent_guides_guide_md` keeps the empty list open after `>` (step 50) and `plugins/surfaces` `walk_18` after `=` (step 9), and red 9ca8e4c1d closes it. | `red/editor/completion/` | done by Port syntax, see "Done" |
| N16 | 9521de7c8 (#589) | Wrong arguments for `:learn` and `:tutorial` show the usage. **Missing**, the port sets a text that's never drawn. | `red/editor/onboarding/learning.blood` | Port core |
| N17 | 9521de7c8 (#589) | After `red --resume`, a file that another program changed is marked as changed. If it has no edits, it's loaded again. To check, as `BUGS.md` doesn't say what the port does. | `red/editor/session/restore.blood` | Port core |
| N18 | 9521de7c8 (#589) | After a crash, a value that a plugin has deleted stays deleted. The snapshot says whether values were still unsaved (`plugin_extensions_unsaved`). **Missing** (`BUGS.md`). | `red/onboarding/preferences/storage.blood`, `red/editor/plugins/session_data.blood` | Port plugins |
| N19 | 9521de7c8 (#589) | Without a terminal, the message is "Red needs a terminal". The port shows the system's error. | `red/program.blood` | Port core |
| N20 | 3e11bc81d (#588) | A damaged plugin package doesn't stop red. It's reported (CFG304), `red plugin list` shows it as `damaged`, and it can be removed. **Missing** (`BUGS.md`). | `red/plugin/package/installed.blood`, `red/startup.blood`, `red/language/language.blood`, `red/cli/` | Port plugins |
| N21 | 3e11bc81d (#588) | An accent or a skin tone that's typed by itself doesn't move the cursor too far. **Missing**, done now, see "Done". | `red/editor/actions/edits.blood` | done, see "Done" |
| N22 | 3e11bc81d (#588) | A suggestion accepted while inserting in a block lands in every row. **It's more than blocks:** accepting a suggestion, closing the list and the help for a call no longer end the insertion, so Escape moves the cursor to the left after them. | `red/editor/file_vim.blood`, `red/editor/completion/apply.blood` | done, see "Done" |
| N23 | 3e11bc81d (#588) | If the current folder is gone, the file picker and `:w NAME` say so. A language server that fails after the file was written is only worth a note. To check. The port already reports `:w ~bob/x`. | `red/editor/save/`, `red/ui/file_picker/` | Port core |
| N24 | 3e11bc81d (#588) | Sockets are refused like pipes, `/dev/stdin` and `/dev/fd` still work inside the editor, and `:w!` writes into a pipe if a reader comes within a second. The port refuses named pipes (R26). The rest is to check. `refuse_pipe` also runs before `load_or_create` in `red/editor/plugins/restore.blood` and `red/editor/agent/tool_calls.blood`. | `red/text/buffer/disk.blood`, `red/system/save/` | done, see "Done" |
| N25 | 8af4e5f5b (#590) | What you type while red starts is kept. **Missing:** the port asks the terminal about pictures and drops every key that arrives with the answer. A key can also end up cut in two. | `red/editor/markdown/images/probe.blood`, `pkg/tty/` | Port core, started on 2026-12-25 |
| N26 | a84185303 (#597) | `o`, an arrow key and Escape no longer end red (`BUGS.md`). The port never crashed there. **Different:** the newer red removes the untouched indentation after Right without room to move, and leaving the line removes it in the same undo step. The port keeps it after `o`, Right, Escape (tried in the real program). | `red/editor/edit/indent.blood`, `red/editor/file_vim/apply.blood` | done, see "Done" |
| N27 | b6baa4b75 (#601) | After an accepted suggestion, arrow keys and Delete go on working, which the port has (`red-suggestions.patch`). What follows an arrow key isn't repeated by a count, which the port does right as well: the Rust tests without Ctrl keys pass in `red/editor/file_vim/insertion_tests.blood`. The rest comes with W32. | `red/editor/file_vim.blood` | right, tested |
| N28 | 014e2811c (#606) | Several lines pasted in Insert mode get the line ending of the file, also with several cursors, each that of its own line. To check. | `red/editor/edit/line_endings.blood`, `red/editor/multi_cursor/` | done apart from Ctrl-R (W32), see "Done" |
| N29 | 4f8333908 (#609) | Text put from a register gets the line ending of the file, unless the file has both kinds. **Missing:** `adopt_line_endings` only covers typed and repeated lines (W13). | `red/editor/edit/line_endings.blood`, `red/editor/file_vim/apply.blood` | done, see "Done" |
| N30 | bd3d08cbd (#605) | Two signals within 300 ms are one request, as `timeout` sends them. The port already ignores a second hangup and always takes a second to save. Two kills at once now count as one, in 9ab9e312. | `red/program_signals.blood` | done, `ended_from_outside` in `tools/check-editor` is queued on the second Mac |
| N31 | e38fde0e1 (#574) | `red plugin remove --purge` also removes the plugin's stored values from `preferences.json`. | `red/plugin/package/`, `red/onboarding/preferences/` | Port plugins: ready to merge, `plugin-purge` 4776f9f6. The same result as red 8afb7a307 in 14 of 14 cases of `tools/compare-purge` |
| N32 | a9907bfcd (#614) | A stuck plugin worker ends itself when red is gone. Mostly done in `worker-ends` (PR 30). | `red/plugin/author/worker.blood` | Port plugins: ready to merge, `plugin-purge` 4776f9f6. The same result as red 8afb7a307 in 14 of 14 cases of `tools/compare-purge` |
| N33 | 119a2d73e (#616) | The margin check looks for the cursor's own row of a long wrapped line, no longer for any row of the line. That repairs the rest of what W28 left (`BUGS.md`, "what you type at the end of a long paragraph isn't visible"). The port now does the same, instead of following the cursor a second time. | `red/editor/geometry/bounds.blood` | done, with red's test in `red/editor/scroll/wrapped_tests.blood`, which fails with the old rule |

### Done

- **N1** in 23121bff. It has to land together with the pin and W8.
- **N26 to N29, N33, W31 and W32 against red 119a2d73e** on 2026-12-25, in a trial: 455 new sessions with 11,917 steps, 300 of them random keys in Insert mode with Ctrl-W, Ctrl-U, Ctrl-R, Ctrl-C and arrows. 454 play the same in the port with `insert-keys`. The other one is a known bug of red (`BUGS.md`, a last line that's taller than the window), so I changed that session. `tools/recorder/record-changes insertion` on `next-recorder` records them again with the new pin.
- **N26, N28 and N29** in c234e78f, on this branch, reviewed by GPT-Ada. What it found is repaired in 9f6ee998 on `insert-keys`. The tests are the ones of red 4c391cf55, in `red/editor/edit/line_endings_tests.blood`, without the cases that need Ctrl-R (W32) or the clipboard. All 10 pass, and 8 of them fail if four places are broken on purpose. **Not compared with recordings yet:** that needs a build of the newest red. Whether shared recordings change is open, too, until the full comparison.
- **W12** on 2026-12-25, on this branch. The editor and the docked panels use one allocation, so a panel gives way instead of covering the text. `red/plugin/fixtures/next/panels.jsonl` has the 96 walks from the newer red, and all of them agree at every step. They come from ee5bda74f, just before W16 to W18, because those change the same screens. When W16 to W18 are done, the file gets recorded again.
- **W13, W14 and W8** on 2026-12-25, on this branch, with 233 new sessions of the newer red in `red/fixtures/next/changes.jsonl`. All of them play the same in the port. Three deliberate mistakes in W13 and W14 were noticed, and so was W8 while it was missing. In the shared recordings, 44 sessions get another answer now, together with N1. I let the newer red play the same 44:
  - 28 agree with the port to the end.
  - 9 in `servers.jsonl` agree until new diagnostics clear a message, which is W4.
  - 7 in `copilot.jsonl` can't be compared yet, because my recorder can't play them. The port's first difference from the old answers is a Windows line ending in each (W13).
- **N21** on 2026-12-25, on this branch. `red/fixtures/next/accents.jsonl` has 179 sessions of red 9ca8e4c1d, and all of them play the same in the port. Before, 68 failed. It has to land together with the pin: in the shared recordings, `real_main_rs` in `structure.jsonl` gets another answer, at the same step as in the newest red.
- **W28 and N22** on 2026-12-25, on this branch (573470fa). Rust red's own tests for both are ported (`suggestions keep a block insertion going`, `a suggestion in a block replaces an accented letter as a whole`, `a comment above a long line keeps the cursor in view`), and there's one for Escape. All four fail without the change. **Played against the newest red** (nine sessions that differed before): six are the same now.
  - `random_lookups_45` needs `syntax-after-pin`: there, a server's `Refresh` only draws, as in Rust, and no longer ends the insertion (W4).
  - `paste_2` and `a_menu_in_a_small_window` have the same state as Rust red after 6287ebdc, but another frame. Rust red's margin check scrolls the cursor's row out of the window, and it corrects that only after drawing (`BUGS.md`, "what you type at the end of a long paragraph isn't visible"). The port draws the corrected view at once. Red 119a2d73e repairs this (N33), so the difference should be gone with the new pin. Not played yet.
- **Still to do,** once big runs are allowed again: the full comparison with a trial merge of `catch-up`, `main`, `syntax-after-pin`, `pin-config` (2e29f802) and `symbols-after-pin`. Then put the sessions that changed into `red/fixtures/next/`.
- **One difference from the newer red stays, on purpose:** showing a list doesn't end the insertion either. The newer red still ends it there, by its code. `red-suggestions.patch` corrects that in the recorder's copy, and has to stay with the new pin.
- **By Port core** on 2026-12-25, on `next-core`, for its next PR:
  - **N11** (dfe527bf). Only the two walks for paths had the mistake, the search in files was right. One difference stays: the newer red logs the folder that it skips, the port doesn't.
  - **N12, first part** (26db3830): the pickers for symbols work with incomplete settings. The second part is W29.
  - **N16** (d52ec7c0), **N17** (5d0f188f), **N19** (c65fd247) and **N23** (29089126). Ada reviewed N17 and N23.
  - **N25** (4e73f930). My row was too harsh: the port kept complete keys. It lost a key, a letter or a paste that the wait cut in two. An answer after more than 60 ms landed in the text, a paste during the questions could run as commands, and `printf dd | red file` ran the piped text. `typed_at_start` in `tools/check-editor` checks all that.
- **By Port plugins** on 2026-12-25, reviewed, in 4445ebcd on `phase-7-catch-up`, for Port core's next PR:
  - **N10**: the terminal comes back even if red ends late. Two differences from Rust red are on purpose, with reasons in `BUGS.md` and `STATUS-plugins.md`: a second hangup doesn't shorten the wait, and red always gets one second to save.
  - **N18**. What's left: if a save takes longer than a second, a value deleted in the next five seconds can come back after a crash.
  - **N20**.
- **On `companion-stops`,** merged here:
  - **N14** (e177b46f), with 18 sessions of red 9ca8e4c1d. No shared recording changes.
  - **N24** (ea1612a8, f917d9fc, 6cb696ac, 868470fc). The last two go beyond the newer red or repair the port: text from the shell never counts as changed on disk, and a reader that stops halfway can't hang `:w! PIPE`.
  - **W6** (b6ffa1f2, 366d3bab): a plugin's companion ends with its plugin.
- **W10** on 2026-12-25, on this branch. `red/fixtures/next/unavailable.jsonl` has 22 sessions of red 9ca8e4c1d with 474 steps, also of mappings and macros that go on after the missing command. Reviewed by Ada, with one repair: a missing command behind another one opened the notice too late. It waits for the pin, because `status/a_command_fails` runs a stopped command. A changed window size keeps the message on the last row now, which is the part of W4 (17a2279de) that isn't in Port syntax's `keeps_message`. In the shared recordings, the sessions that get another answer were played again by red 9ca8e4c1d, each in a process of its own, and compared with the port:
  - All agree in `bars`, `noticed`, `requests` and `typed` with plugins, and in `actions`, `colors`, `completions`, `dialogs`, `editing`, `explores`, `found`, `lookups`, `markdown` (60 sessions), `markdown_motions`, `server_edits` and `structure`.
  - 9 in `servers` wait for W4, one each in `bundled` and `surfaces` for N15.
  - **Not compared yet,** because my recorder can't play them: 106 in `pictures`, all of which first differ at the notice, 7 in `copilot`, and 15 in `programs`, `rare`, `status`, `twins` and `waits`. They have to be compared when the pin moves.
- **W10, repaired** on 2026-12-26, on `macro-quit`. Since 9b566ea9 (W10), what follows a command in a mapping also waits if an earlier command of the same plugin could still stop it. A quit that had waited like that went wrong in three ways: a macro and `.` could end red, which Rust red answers with an error, and a key with `Quit = true` did nothing if text was unsaved. Now the rest knows whether a macro or `.` still plays it, and a key's late quit counts like any other. `red/fixtures/plugins/quits.jsonl` has 31 sessions of the pin with 1,238 steps, and 10 of them fail before the repair. Port plugins read it, and found that a macro could also quit after a suspend (`[Suspend, Quit]`, older than W10). That's repaired too. The main loop goes another way than the recordings, so `quits_by_key` and `quits_after_a_suspend` in `tools/check-editor` try it in a terminal. Two rare leftovers after a suspend in a macro, found by reading and not tried: with two plugin commands before the suspend, a Ctrl-C after it doesn't stop what follows the macro (`cancel_macro_keys` would have to clear `after_macro`). And while such a macro waits for a program, a typed key that drops it can leave the macro in what `.` repeats (`resume_after_suspend` would have to call `finish_semantic_change_event`).
    - **Still open, and older than W10: rare cases of a plugin's program that can't be started.** Port plugins tried `[Ask, InsertString "TTT"]` in both real editors on macOS, on 2026-12-26.
        - **The same in both:** a program that's missing in the package, not in PATH or not executable, or a `#!` line that names a missing program. The notice opens at once, and the rest of the mapping runs. If a program starts and ends at once, both drop the rest.
        - **Different:** a program for another processor (error 86), and a `#!` line with a relative path, a path over 255 bytes, a folder, or a file that isn't executable. Rust red knows at once and runs the rest. The port says "is starting", then stops the plugin and drops the rest. Nothing quits or gets lost.
        - My first note said this of every such program. That came from the player of the recordings, whose stand-in reports every program as started.
- **W7 and W15** by Port plugins, in 203bb763 on `phase-7-patterns`, handed to Port core. Its extra recording (`record-author --newer`) is gone with the pin, because `author.jsonl` has all of its answers.
- **By Port syntax:** W1 (PR 26), and on `syntax-after-pin` (b8b1c0c6), for the pin: W2, W3, W4 and N15. On 2026-12-25 I merged that branch at 163696a7 with this one for a trial and played the shared recordings. W4 and N15 agree with red 9ca8e4c1d in all sessions that my recorder can play.
- **W9** by Port plugins: the first part is 6b12a78b (PR 28), the second 179a881b on `symbols-after-pin`, which starts from `pin-config` and waits for the pin.
- **W5, W20, W21 and W22** by this session, on `main`.
- **N13** on 2026-12-25, on `markdown-motions`. The port was right already: only the four values change. The test now has the newer red's spellings, too.
- **N2 to N9** on 2026-12-24, on this branch. `red/fixtures/next/changes.jsonl` has 52 sessions for N2, N3 and N9. N3 can't be reached with keys in the port, because every way to copy a line goes through vimlet. N4 was a real gap: with `ab` saved and `ba` unsaved, an agent could undo the change without asking.

## Waits

Port syntax starts with W2, W1, W3 and W4, in this order. What changes a shared recording, such as the palette entry of W4, stays on a branch of its own until the pin.

| | Commit | What changes for the user | Port | Waits for |
|---|---|---|---|---|
| W1 | 8e2330177, second part | A server that stops reading is named: "… stopped reading messages". The port says that it "did not initialize", also for one that did. **Also to check:** the port refuses a single message above 16 MiB to a running server, and gives the server up. The newer red sends it. | `red/lsp/client/state.blood` | done by Port syntax, see "Done" |
| W2 | 89f750067, second part | `gd` without a server says "no language server is available for this file". | `red/editor/lookups/definition.blood` | done by Port syntax, see "Done" |
| W3 | 80d78e105 (#567) | Colors for tmux configuration files, by a small scanner of red's own. | new `red/syntax/highlighter/tmux.blood`, a few lines in the highlighter | done by Port syntax, see "Done" |
| W4 | 17a2279de (#580) | `:LspRestart`, with completion and a palette entry. A notice when a server writes the same problem after every edit. **Also in this commit:** new diagnostics leave the message on the last row alone (`execute_lsp_action`). The port still clears it, as the pin does. | `red/lsp/{manager,client}/`, new `red/editor/language_servers/restart.blood`, `red/commands/`, `prompt/ex_commands.blood` | done by Port syntax, see "Done" |
| W5 | 6576451bb | If a plugin's data can't be saved, a message names the plugin and says what to check. The port has no such message. | `red/editor/plugins/` | done, see "Done" |
| W6 | 03064d0e2 | A plugin's companion stops with its plugin. The port can do it (`shutdown_plugin`), but on `phase-7` nobody calls it, and a comment there says that it's as in Rust red. | `red/plugin/runtime/companions.blood` | done, see "Done" |
| W7 | 2805ba88b | A text pattern of a plugin that takes too long gets stopped. The port has the old limit, so it can still freeze. | `pkg/lua` | done, see "Done" |
| W8 | 663159a30 (#569) | The cursor stays on its letter when pasted lines get indented again. | `red/editor/file_vim/apply.blood` | done, see "Done" |
| W9 | 3d23e0d85 (#572), third part | "Document symbols" opens at once, so what you type goes into its filter and not into the text. Previews show unsaved text for entries that arrive later. | `red/assets/bundled/plugins/lsp_symbols.lua`, `red/ui/picker/` | done by Port plugins, see "Done" |
| W10 | 3d23e0d85 (#572), fourth part | A key whose plugin is missing or stopped opens a notice that takes the keys until Escape. | new `red/ui/unavailable.blood`, `red/ui/dialogs.blood`, `red/plugin/registry/commands.blood`, `red/editor/plugins/` | done, see "Done" |
| W11 | 0479d2da8 (#573), second part | A control character shows as a dot in a cell of its own. | `red/text/unicode_utils.blood`, `red/editor/file_vim.blood`, `rendering/segment.blood`, `display_layout/text.blood` | **Done** on `control-cells`, by Port catch-up. 11 sessions in `lib` agree with red 881ac1915. The tests of `display_layout` need more memory than this Mac may use, so they run on the second one. |
| W12 | 0479d2da8 (#573), third part | In a small terminal, panels always leave room for the text. | `red/plugin/panel/{docking,placement}.blood`, `red/editor/geometry/window_layout.blood` | done, see "Done" |
| W13 | 0479d2da8 (#573), fifth part | `o`, `O`, Enter, counts and dot keep Windows line endings. | `red/editor/edit/`, `file_vim/apply.blood` | done, see "Done" |
| W14 | 0479d2da8 (#573), sixth part | `"a` to `"z`, `"A`, `"0` to `"9`, `"-`, `"_`, `"+` and `"*` select a register, also for dot. Pasting nothing over a selection with `P` keeps the registers. | new `red/editor/file_vim/registers.blood`, `file_vim.blood`, `input/`, `state/input.blood` | done, see "Done" |
| W15 | ee5bda74f (#575), fourth part | The Git plugin finds its commit message by the buffer's ID, and a plugin can close only its own scratch buffer. The port already refuses every other buffer, but doesn't ask which plugin opened it. | `red/editor/plugins/previews.blood`, `red/assets/bundled/plugins/git/` | done, see "Done" |
| W16 | b8d11d27f (#578) | Copying in a panel is confirmed there, and dragging over text copies it. New setting `clipboard.copy_on_select`. | `red/plugin/panel/`, `red/config/schema/`, `red/assets/bundled/default_config.toml` | Port plugins: ready for the pin on `panel-copies` (5080b9b2) |
| W17 | c1c2a7954 (#579) | The question stays above its answer. Alt-u goes to the start of the answer, Alt-d to the latest output. | `red/plugin/panel/`, `red/config/action/`, `red/commands/command_palette/`, `default_config.toml` | Port plugins: ready for the pin on `panel-copies` (5080b9b2) |
| W18 | bf2af3f6a (#581) | A jump key that you chose wins over the pane's fixed keys. | with W17 | Port plugins, ready for the pin on `panel-copies` (5080b9b2) |
| W19 | 4821cc381, second part | A session whose history of inline edits has wrong jump targets still opens. | `red/agent/inline_history/` | Port agents. The check of the number is in 3d31afe4 on `phase-10-claude-trust` and doesn't wait for the pin. The correct jump targets wait for it, in 26834718 on `agents-after-pin`. They change at least one recorded change summary, which nobody has compared with the newer red yet |
| W20 | 5f3015d7f, second part | Setting the same value again counts as a change, so another window's value doesn't win. The lock is named `.preferences.lock`, the port's `.preferences.json.red-lock`. **That matters at the release,** when both share a folder. | `red/onboarding/preferences/` | done, see "Done" |
| W21 | 2a3dceae6 (#576), second part | A new client can attach right after the last one left. The port turns it away until it has noticed that the old one is gone. | `red/detach/server.blood:96` | done, see "Done" |
| W22 | 18949dd0c (#577), second part | After a crash, starting the session again says that `red --resume` opens the unsaved work. The port keeps the text but says nothing. | `red/startup.blood` | done, see "Done" |
| W23 | c8da97b04, second part | Folders from before red 0.17 have no lock. They get deleted after 30 days without a change. The port never deletes them. | `red/session/old_sessions.blood` | done, on `main` since PR 22. The user decided it |
| W24 | 8a688f711 (#584) | Pictures stay right across splits, scrolling and zoom, and when their file changes. Large ones are decoded in the background, with limited memory. | `red/editor/markdown/images/` | the pin. Then Port syntax |
| W25 | fde925bf4 (#586) | Ctrl-V, or the path of a picture, attaches it to a message for the agent. All 120 new conversations in `red/providers` have to pass with it: 112 differed first in a picture before, and that hid what comes after it. | `red/agent/`, `red/providers/`, `red/editor/agent/` | done by Port agents on `agent-conversation-pictures` (13d0f278). All 120 conversations pass, and the tests no longer name the eight |
| W26 | 9ca8e4c1d (#587) | Terminals inside of red, for the agent and for the user: `Space t`, a `[terminal]` section, `:qa` apart from `:q`. Also the command in an approval, shown as `$ command`, and whether the permission lasts (`command` and `lasting`): only `src/claude/terminal.rs` sets them. With it comes `with_emphasis` and the button "Allow" of the question. **For its recordings:** `claude_sessions` and `codex_sessions` keep the commands of a step in a list of their own, `commands`, so they lose their place among the other events. W26 has to put them back into `events` (`take_commands` in the recorder's `told.rs`) and record both files again, or a wrong order wouldn't show. The tests count these steps until then. | Port agents, nobody before the pin | the pin, agents |
| W27 | 49ded77d3 (#595) | Sixel pictures keep their proportions, have the size of their cells, and don't scroll the screen. The port writes the old form. | `red/editor/markdown/images/sixel.blood` | the pin: `pictures.jsonl` has the old bytes. Then Port syntax |
| W28 | 95317fb30 (#596) | The cursor stays visible next to comments, also if a comment leaves only one row. **It also changes files without comments:** a wrapped line scrolls until the cursor's own row is visible, no longer only until some row of the line is. In the shared recordings that's `words_2` and `words_3` in `markdown_motions`, `jumps_0_2`, `jumps_3_2` and `paste_2` in `markdown_moves`, and probably `a_menu_in_a_small_window` in `completions`. | `red/editor/selection.blood`, `red/editor/scroll/wrapped.blood` | done, see "Done". With the pin, `red-comments.patch` goes away and the walks with comments get recorded again |
| W29 | 9521de7c8 (#589), second part of N12 | A plugin's settings are merged over red's defaults, a value of the wrong kind is reported (CFG102), and `picker.icons` is a known setting. **Finished** on the branch `pin-config` (7ae9d01d). | `red/config/` | the pin: it changes three recorded answers, settings 1583, files 32 and leftovers 10 |
| W30 | 3e11bc81d (#588), rest of R27 | "Overwrite" compares the file again under the lock (`write_over`), so not even a few milliseconds stay open. The port checks right before it writes, but not under the lock. | `red/editor/file_watch/dialog.blood`, `red/editor/save/write.blood`, `red/text/buffer/disk.blood` | the pin, because of a new action. Written on `overwrite-lock` (f019ea95), with red's tests and a review |
| W31 | c5a0879da (#611) | A new split goes on where the old window was, as in Vim, and no longer at line 1. The other half of the commit, less margin in small windows, is in the port already (`bounds.blood`). | `split_active` in `red/editing/window/arrange.blood` | the pin: every shared session with a split of the same file changes. Done on this branch in 124f49e9, with red's tests in `red/editor/actions/split_place_tests.blood` |
| W32 | e377d27e2 (#591), with parts of #597, #601, #606 | Ctrl-W, Ctrl-U, Ctrl-R and Ctrl-C in Insert mode, as in Vim, also for dot, counts, blocks, several cursors and snippets. About 1,000 lines without tests. | new `red/editor/insert_keys/`, `red/editor/file_vim/`, `red/config/action/`, `default_config.toml` | the pin: three new actions and new keys. Written on `insert-keys` (97642c8a), with red's tests and a review |
| W33 | 627a57d87 (#592) | Pictures in the conversation with the agent. Plugins see the picture of a tool call (host API 0.25.0). About 1,200 lines without tests. | `red/agent/`, `red/editor/agent/`, `red/plugin/`, the bundled `agent` plugin | done by Port agents on `agent-conversation-pictures` (18b7ab6f, b156e87e), with the plugin API 0.25.0 and its recordings |
| W34 | 4c391cf55 (#599) | **Flare:** Alt-g opens a small layer in which you tell the editor in your own words what to do. It needs an effect for each command, an undo for a whole request and the terminals (W26). **About 9,700 lines without its test files.** **Switched off in a normal build** while `Flare` stands in `red/config/later.blood`: Alt-g, the `Guide` action, the palette and the message at the start are as in a red without it. The recordings and Flare's tests switch it on per editor (`Guide.available`). The terminals (W26) have about 11,300 more, and everything since the pin about 44,000. | new `red/guide/`, `red/editor/guide/`, `red/ui/guide/`, `red/commands/` | the pin. Then this session, after the beta (the user's decision of 2026-12-25) |
| W34b | 4c391cf55 (#599), found 2026-12-26 | A macro or `.` presses the key that agrees to Flare's steps, and one of the steps is a command of a plugin's program. Rust red plays the next key only when the program has answered: the steps run inside the key's action (`editor.rs:19929`), and after each key the macro looks for a command that began since then (`editor.rs:13002` to 13013, `.` at 12855 to 12860, `editor/rpc_commands.rs:127` to 142). In the port the next key didn't wait for the program. **Recorded with the pin** in `red/fixtures/plugins/guided.jsonl`: eight sessions with 646 steps, all pass. In a player whose macros don't wait for Flare, the seven with a macro fail. For a plugin's command no letter is enough as an answer, so in these sessions someone chooses it and the macro presses Enter. They also showed that a macro which agrees to quitting has to fail with Rust red's error, and not only show it. In the main loop the port still shows it and goes on. Not recorded: `.` with such a step, which only has tests of the port. | `red/editor/guide/replayed.blood`, `red/editor/plugins/waiting.blood` | repaired on `flare` |
| W34c | 4c391cf55 (#599), found 2026-12-26 by Ada | Two more of that kind. **Quitting:** inside a macro, a mapping plays another macro that agrees to Flare's steps, and then quits. Rust red refuses ("macro attempted to quit the editor", `editor.rs:13008`), the port quit. **`3.`:** if one round agrees to steps, the port looked up the last change again for the rounds that are left, and Rust red keeps the one it began with (`editor/file_vim/apply.rs:36` to 47). **Both repaired.** The first goes through the repair of `macro-quit`, where what's left of a mapping knows whether a macro still plays it. For the second, Flare's steps now count as a part of `.`, so they can't become the last change. **By keys alone nobody gets to either:** Flare's dialog has the keyboard, so no mapping and no `.` can start while it asks. It takes a mapping that waits for a slow program while the question comes up. **So Rust red was never seen there with Flare:** what it does is read from its code. `quits.jsonl` has the first one with a plugin's command in place of Flare. | `red/editor/plugins/waiting.blood`, `red/editor/file_vim/apply.blood` | repaired on `flare` |
| W34d | 4c391cf55 (#599), found 2026-12-26 by Port plugins | **One undo step more:** if a step that a macro agreed to goes to another file and changes text there, the port makes two undo steps where Rust red makes one. Read, not tried. | `red/editor/guide/replayed.blood` | open, a small difference |
| W34e | 4c391cf55 (#599) with 9ca8e4c1d (#587) | **Flare and terminals together:** both are in the port, and Flare can't be reached in a normal build yet. Where they meet, only the order is there: Flare gets a key before the terminal, and a turn serves the terminals before Flare, as in Rust red. The recordings come from red without the option `terminal`, so they show none of the rest. | `red/editor/guide/`, `red/editor/terminals/` | open, see "Flare and terminals together" below. It has to be done before Flare is switched on |
| W35 | b711d802e (#604) | In tmux, pictures are drawn through text cells, so they stay in their place. Without exact colors, tmux gets block characters. | `red/editor/markdown/images/` | the pin and W24. Then Port syntax |
| W36 | 79fee143b (#603) | A command of the agent in a shared terminal can't write to the clipboard. | with W26 | agents |
| W37 | f8220eea5 (#598) | `red self-check` also says whether terminals work. The licenses of the terminal library come along. | `red/utilities.blood`, with W26 | agents |
| W38 | 8afb7a307 (#612) | A language server that stops reading keeps less memory busy. 64 MiB may wait instead of 16, and messages in the writer's queue count too. A new full text replaces the one that waits, if nothing was sent after that except notes about other files. A server gets a session of its own, and what it started ends with it when red kills it. If the server ends by itself, its helpers go on. **From the code:** the port has a group of its own for each server and counts what waits, but it doesn't replace waiting texts. The rest isn't checked. | `red/lsp/client/{state,launch,requests,shutdown}.blood` | the pin, because the limit is in a message. Done by Port core on `stuck-server`, which goes into `next-pin` |
| W39 | e139aa0c2 (#618) | Flare asks the current Sonnet or Sol, or the model in `flare_model` under `[agent]`. If red can't use the first answer, it asks once more. | with W34 | the setting is on `stuck-server` (f603901b). The rest is a part of W34 |
| W40 | 61a8e0b51 (#617) | Red picks files and repositories only on this computer, or on the network share that the project is on: pictures, links, Git's status, file lists and the agents' tools (`src/local_paths.rs`, with a file walk of its own in `src/local_walk.rs`). | `red/system/`, `red/editor/markdown/`, `red/ui/file_picker` and others | done by Port core, in `next-pin` (de9aa1df) |
| W41 | 0021e85f3 (#621) | Escape cancels a count, whatever else it does. In Normal and Visual mode, Ctrl-[ and Ctrl-C count as Escape if they have no mapping. In Visual mode, Escape after a register also ends the selection. | `red/editor/file_vim/`, `red/editor/input/` | the pin and W32. Port core, on `escape-count`. The recordings that this changes get a commit of their own |
| W42 | 98d2961a6 (#619) | `:blood` paints a moving fluid over the page and switches to a new theme, Blood, until it's used again. A new action (`ToggleBloodMode`), an entry in the palette and `themes/blood.json`. About 900 lines without tests. While it moves, red waits 3 ms for a key instead of 10. | new, `red/commands/command_palette/`, `red/assets/bundled/`, drawing of a frame | Port plugins. If it isn't ported when the pin moves, the lists with the action, the entry and the theme are a known difference |
| W43 | 1fee481a7 (#622) | Claude Code works in the worktrees of a repository that the user trusts (`src/claude/trust.rs`). | `red/providers/claude/` | done by Port agents, in `next-pin` (de9aa1df) |
| W44 | #623, in the pin 881ac1915 | Suggestions after `.`, and red asks a server again after "content modified". | `red/editor/completion/`, `red/lsp/` | Port core, once it's merged. **The pin comes after it** |
| W45 | 4c391cf55 (#599) and 9ca8e4c1d (#587), parts without Flare and terminals | Questions with choices (install, trust, an agent's edit): they ignore letters and Enter that come too early, are held down or belong to words still being typed. They use the whole window instead of the pane, scroll by page and with the wheel, say how many lines are out of sight, and an agent's edit can only be allowed after its end was in sight. Overlooked until 2026-12-25. | `red/ui/confirmation/`, `red/ui/surface*`, `red/editor/agent/edit_decision.blood` | done, on `careful-questions` b0babffe, read by Port core. Missing on purpose: `needs_a_pause` with "Press Enter again to confirm", which only Flare's consent uses (W34), and `with_emphasis` and the button "Allow" (W26). |

## Already right in the port

| | Commit | What the newer red fixes | Checked |
|---|---|---|---|
| R1 | 8e2330177 | A server that stops reading froze the editor. | `red/lsp/client/state.blood`: messages wait in a limited queue, and nothing blocks. `live_tests.blood` has a server that never reads. Its message is W1. |
| R2 | a44e93699 | A save waiting for its formatter was lost when servers got reloaded. | Improvement 16, listed in `PLAN.md`. `:languages reload` itself is on `phase-6-reload`. |
| R3 | dc86bd3d9 | A crash while saving could empty the settings file. | Improvement 4, `storage.blood` writes a new file and renames it. |
| R4 | 5f3015d7f | Two windows overwrote each other's history and plugin data. | Improvement 4, the changes are merged under a lock. The rest is W20. |
| R5 | 89f750067 | Ctrl-O and Ctrl-I did nothing after `gd` without a server. | Fixed on `phase-6-hover`, not on `main` yet. |
| R6 | b0191bbaf | A server that describes a feature with an object was never used. | Improvement 17, `red/lsp/capabilities.blood:39`. |
| R7 | 3dc6244c1 | Pictures were downloaded although they were off. | Improvement 19. The port doesn't read files from disk then either. |
| R8 | 86f962578 | A click above a row of shortcuts hit the wrong row. | Improvement 24, and `red-panels.patch` in the recorder. |
| R9 | 91fea2248 | The screen waited for `git status`. | `git_changes.blood`, on the program service. The rest is N8. |
| R10 | 5648a32df | `#1éé1` as a color ended the editor. | `red/theme/color.blood`. The rest is N7. |
| R11 | 8ac6bdf6f | No keys on macOS if stdin isn't the terminal. | The port waits with `poll` (`BUGS.md`). The rest is N6. |
| R12 | a06cd98b0 | A form feed and five others ended a line. | Improvement 32, `Buffer.line_without_ending`. |
| R13 | 1415615da | A damaged file in the trash ended red on Linux. | `pkg/trash` skips it (`BUGS.md`). |
| R14 | c8da97b04 | Old session folders were never deleted. | `red/session/old_sessions.blood`. The rest is W23. |
| R15 | 7bb682f0b | An agent's edit could put lines in the wrong order. | `red/editing/line_hunks.blood` adds up the lengths. The headers of diffs need the new recordings as proof. |
| R16 | 397b1b807 | A mistake in a key group stopped red from starting. | The port reports it (`BUGS.md`), recorded in `groups.jsonl`. |
| R17 | 3d23e0d85 (#572) | The cursor could stand on the `\r` of a Windows line ending. | `length_for_line` and the others in `geometry/coordinates.blood` leave the whole ending out. |
| R18 | 3d23e0d85 (#572), fifth part | Actions on a block from the palette changed other columns than the keys. | Improvement 9, `file_vim/commands.blood` sends them through vimlet. |
| R19 | 0479d2da8 (#573) | After following a link, the cursor was drawn in the old column. | Improvement 7: the port paints once, after the cursor's column is known. |
| R20 | ee5bda74f (#575) | A damaged PNG ended the editor. | The port shows the picture's text (`BUGS.md`). |
| R21 | ee5bda74f (#575), third part | Showing a docked conversation again ended the editor. | The port uses the real width (`STATUS-plugins.md`). On `phase-7`. |
| R22 | 2a3dceae6 (#576), third part | Language servers could outlive red. | The program service ends them (`red/system/children/README.md`). |
| R23 | 18949dd0c (#577) | Starting a crashed session again deleted its unsaved text. | `red/startup.blood` gives each start a folder of its own. The rest is W22. |
| R24 | 4821cc381 | Jump targets of inline edits could be wrong. | The port has a diff of its own. On `phase-10`, whose owner should confirm it. |
| R25 | dcd769fe7 (#593) | After `kill`, red hung if the terminal took no more output. | `red/program_signals.blood`: a thread of its own ends red after five seconds. `ended_from_outside` in `tools/check-editor` checks it. The rest is N10. |
| R26 | 3e11bc81d (#588) | A named pipe froze the editor. | `red/text/buffer/disk.blood` refuses it, `red/system/utils.blood` compares files without opening them. The words differ: "is a named pipe, not a file". The rest is N24. |
| R27 | 3e11bc81d (#588) | "Overwrite" replaced a version that nobody saw. | `red/editor/file_watch/dialog.blood` asks again with the new difference. A few milliseconds stay open, see W30. The newer red also says "The file changed again. Nothing was written; this is the new difference." |
| R28 | 3e11bc81d (#588) | `:w ~bob/x` ended red. | `red/editor/save/write_tests.blood`. The rest is N23. |
| R29 | 9521de7c8 (#589) | A start without a terminal left an empty session. | `red/program.blood` opens the terminal first (`BUGS.md`). |
| R30 | 9521de7c8 (#589) | The message of a problem covered the label of a Markdown alert. | `drawn_line_end` in `red/editor/diagnostics/draw.blood`. |
| R31 | 9521de7c8 (#589) | After the wheel, the status line didn't show the newly active window. | The port draws it at once (`BUGS.md`). |
| R32 | 9521de7c8 (#589) | `red completions bash` crashed if nobody read its output. | The port ends quietly (`BUGS.md`). |
| R33 | 95317fb30 (#596) | Red looked for Copilot's program with every key. | `COPILOT_OFFER_PAUSE_NS` in `inline/completion/copilot.blood` waits a second. |
| R34 | fc366be34 (#613) | Red didn't start if the language server couldn't open the first file. | `Editor.attach_language_servers` in `red/editor/language_servers/documents.blood` reports it and goes on. Read, not tried. |

## Nothing to do

| Commit | Why |
|---|---|
| 7cf1dd691 | Windows only |
| 87fb458b3 | A test of Rust |
| f687c1c56 (#564) | Tests of Rust, with Lua instead of Husk |
| f088a58bd, 7987e073a | Merges |
| 77c52609b (#582), 2b8b2d85d (#583) | CI |
| 1c0e87252 (#585) | More kinds of Mermaid diagrams, also in the agent's conversation. The first release leaves Mermaid out (`PLAN.md`, "Scope and versions"), so the port shows the source. |
| 4821cc381, third part, and 0479d2da8 (#573), fourth part | Helix mode, which the port leaves out |
| 2a3dceae6 (#576), first part | Rust's threads can panic while red goes on. In Blood, a crash ends the program. `PLAN.md` lists that difference. |
| c2b5feb05 (#608), 3578af636 (#610) | Tests of Rust |
| 0b7d9509b (#602), cbe42ff7f (#600) | Windows. What you type while red starts is N25. |
| 8fefca0ba (#607) | Rust red's build for older Linux systems. What the port's own build needs there belongs to its release. |
| 851fa7505 (#615) | The README |

## Recordings that the newer red would answer differently

Expected from the code, not measured. The real list comes from recording with the newer red in my own `.rust`.

| Recordings | Why |
|---|---|
| `vimlet/fixtures/`: `keys`, `random`, `pastes`, and `parts/{motions,objects,operators}` | N1. The cursor after pasting lines changes the most. vimlet also has new cases checked against Neovim. |
| `red/fixtures/`: `editing`, `lib`, `insert`, `movement`, `structure` and others that paste lines or copy the last line | N1, N3, W8 |
| `red/fixtures/`: whatever types `"` in Normal or Visual mode, and lines with `\r\n` | W13, W14 |
| `red/fixtures/`: `simple_unicode`, `unicode`, `test_emoji_handling`, and `red/editor` layouts with control characters | W11 |
| `red/fixtures/{markdown,pictures}.jsonl` | N9, if one has a split flag. For pictures that are off, red's note changed. |
| `pkg/tty/fixtures/events.jsonl` | N6 |
| `red/filetype/fixtures/{filetypes,tables}.jsonl` | N5 |
| `red/editing/fixtures/hunks.jsonl` | R15. The port's six corrected ones should now agree with Rust red. |
| `red/config/fixtures/{default.json,settings,groups,actions}.jsonl` | R16, and the new setting and actions of W4, W16 and W17. From W16 to W18: `clipboard.copy_on_select`, and Alt-u and Alt-d |
| `red/commands/fixtures/{palette,completion}.jsonl` | W4, W17, two new entries each. One session message also carries `copy_on_select` |
| Plugin recordings: calls, panels, the Git and symbols plugins | W6, W9, W10, W12, W15 to W17. `red/plugin/fixtures/next/panels.jsonl` is recorded with red 119a2d73e (4b0c11e1 on `panel-copies`). **To look into:** `calls`, `lifecycle` and `rpc.jsonl` changed in the same run, and nobody has checked why |
| Syntax recordings | Only new ones, for tmux (W3) |
| `red/ui/fixtures/completions.jsonl` | W32. Only typed characters take a suggestion now, no longer Ctrl or Alt with a letter. Seen in line 3, step 2. |
| `red/fixtures/{completions,dialogs,prompt}.jsonl` | W32. 37, 10 and 2 rows, and 10 of the first 37 already differed for other reasons. Each one now first differs where the old red typed the letter of a Ctrl key in Insert mode (w, u, n or p). Compared on 2026-12-25 between `next-pin` 966b1563 and `insert-keys` bbead037. |
| `red/config/fixtures/default.json`, and the lists of keys in `red/commands` | W32, four new keys in Insert mode |
| The lists of actions, commands, palette entries and themes, in `red/config`, `red/commands` and `red/theme` | W42, `:blood` |
| Sessions with a count and then Escape, in all of `red/fixtures/` | W41, in a commit of their own |

**For Port syntax, `red/editor/markdown/fixtures/questions.jsonl`** (W24 and W35). Red asks through the library detty now, and the recorder on `next-recorder` with it:

- `probe` lists the answers for Kitty, iTerm2, Sixel, the size of a cell and typed keys.
- `presentation` has 24 environments with 18 answers each.
- `query` has what red asks in each environment.
- `tmux` is new: pictures through text cells, with exact and with rounded colors (#604).

**Smaller patches for the recorder:** `tools/recorder/next.patch` holds them. `vimlet-lines.patch` isn't needed any more. `red-lines.patch` is a lot shorter: the newer red ends a line only at a line feed too, but it still drops a lone `\r` at the end of a file, which the port keeps (improvement 32). `red-panels-next.patch` is `red-panels.patch` (improvement 24) for ee5bda74f. The newer red measures clicks above the row of shortcuts and the focus width itself, so those parts are shorter or gone. W17 moves two more places.

## Libraries that changed with the pin

By Port syntax, on 2026-12-26, from `Cargo.lock` at the old pin (a9af0d1f) and at 881ac1915. Only libraries whose work the port does itself. The random keys of `compare-keys --more` found the first row.

| Library | From | To | What changes | Port |
|---|---|---|---|---|
| unicode-width | 0.2.1 | 0.2.3 | Unicode 18. 1,226 characters have another width: the half-width marks in `ｶﾞ` and `ﾊﾟ`, new scripts and new emoji. Lam and alef join again with two selectors between them. | done on `half-width` |
| unicode-segmentation | 1.13.3 | 1.14.0 | Unicode 18. A joiner before a character such as Ⓜ, both letter and pictograph, no longer hides that it's a letter. Used for the changed words in a plugin's diff. For graphemes, Blood's answers are the same as in 1.14.0. | done on `half-width` |
| trash | 5.2.6 | 5.4.0 | Only on Linux. If the trash of another drive can't be written, the file goes to the one in the home folder. Restoring reads the info files more carefully (`=` in names, encoded slashes, broken files). On macOS only the text of an error changes. | Restoring is done on `trash-5.4`, with the crate's own test. The copy to the home folder isn't followed: `pkg/trash` refuses every move to another file system, because it can lose changes (`BUGS.md`). **A question for the user.** |
| vimlet | 0.2.1 | 0.2.2 | | done, N1 |
| arrayvec, base64, memchr, serde, smallvec, thiserror, sha2 | | | Rust's own needs. The port uses Blood's standard library. | nothing |
| mmdflux, now merman | | | Mermaid, which the first release leaves out. | nothing |
| ghostty-vt, portable-pty | | new | Terminals inside of red (W26). | Port terminals |

The libraries for searching, colors, Lua, Markdown, signatures, JSON and wrapping have the same versions as before.

## When the pin moves

- **The port against red 119a2d73e, all shared sessions that the recorder can play,** on 2026-12-25 (`trial-pin-2`, c294da05). What differs, by reason:

| Where | Reason |
|---|---|
| `editing`, `unicode`, `test_emoji_handling`, a few in `lib` | Improvement 9: an action does what its key does. |
| `dialogs`, two in `editing` and `lib` | The palette and the lists of keys. With the pin, red has 122 commands. The port had 112 and has 119 with `panel-copies`, `blood-mode` and four that change a window's size (3d1a9931 on `pin-trial`). The last three open Flare (W34) and terminals, so those sessions wait in `later.tsv`. |
| `lib` | Sessions with Helix, which the port leaves out, and one with Mermaid. |
| `found`, 9 | A block that a mapping changes with `TransformSelection` or `ReplaceSelection`. Red goes by the columns on the screen now (3d23e0d85, #572). **Done** on `block-columns`, 8 of the 9. The last one differs only in where the last selection began, after a dot that changes nothing. The tests in `red/editor/file_vim` haven't run with it. |
| `explores`, `noticed`, `requests`, `typed`: 8 or so | Buffer numbers are one higher, because Flare's question box takes one when red starts (W34). The port skips one number at the start, on `flare-traces`. With it, all 77 sessions in `requests` agree and 35 of 36 in `explores`. The last one, `a_review`, runs into its time limit on this Mac, to be played on the second one. |
| `copilot`, 3 | `guide_greeted` in `preferences.json`, from Flare (W34). It was a known difference until Flare. On `flare` the port writes it with every save, as `src/preferences.rs:134` does, also while Flare is switched off. That ends the difference, and all three pass. |
| `packages`, `install_fails` | Host API 0.25.0 (W33, on `agents-after-pin`). The other 31 in `packages`: the recorder mixed two clocks in red's new check for keys that come too early (W45), so red ignored every Enter. Repaired on `next-recorder` (aba6de95). |
| `surfaces`, `rare` | W16 to W18, on `panel-copies`. Red 119a2d73e shows the three screens in `surfaces` that Port plugins expects. `composer` in `rare` (`F1 +3`) isn't checked with the branch. |
| `pictures` | W24, W27, and the recorder at that time didn't wait for pictures. |
| `completions`, `servers`, `reloads`: one each | Waiting texts (W38). The port has the rule, red 119a2d73e doesn't yet. |
| `reloads`, `a_question_on_the_way` | Another message after a reload, from red a44e93699 (the rest of R2). **Done** on `reload-answers`. |
| `servers`, `closing_files` | No change in red. It forgets the signs of a file that's opened again, Neovim doesn't, and `record-servers` corrects that step. The comparison didn't. |
| `bundled`, `barbecue_javascript_js` | Splits keep their place in the newer red (W4), so the plugin's bar now takes a row from a window whose cursor is at the bottom. Red follows the cursor when it draws only that window, and the port didn't. **Done** on `bars-and-cursor`. |
| `bundled`, `indent_guides_dashboard_lua` | Also reached through the splits: red's known disagreement between `scrolloff` and a last line taller than the window (`BUGS.md`, and `PLAN.md` under the differences). Both show the same rows, but red keeps another first row after drawing. Keeps the port's answer. |
| `markdown`, `random_10` | The colors of a typed `=*=**`. Red shows the port's colors when it opens the same line as a file, but not after typing it, because tree-sitter starts from the old tree. The port colors as if from scratch (improvement 14). Keeps the port's answer. |

- **`apart` with the pin,** recorded on 2026-12-25, played by the port on `pin-rehearsal`. It has `pin-trial`, the finished branches and the new recordings, and gets deleted afterwards. `movement`, `structure`, `insert`, `colors`, `multi_cursor`, `modal_textarea`, `search_history`, `window_zoom` and `vimlet` pass completely. What's left:

| Where | How many | Reason | What happens |
|---|---|---|---|
| `lib`, `editing` | 6 | New sessions with Helix that the tests select. The draft had 32, but the tests don't play the others. | `later.tsv`, "never", if the user says yes |
| `editing`, `lib` | 5 | They show how many commands the palette has. Flare and two for terminals are missing. | `later.tsv`, "flare" |
| `lib` | 1 | A diagram (Mermaid) | `later.tsv`, step 8 |
| `lib`, `a_line_copied_at_the_end_of_a_file_is_pasted_whole` | 4 | Improvement 9: the action `YankCurrentLine` does what `yy` does. | `as-keys.tsv` |
| `editing`, `unicode`, `test_emoji_handling` | 42 | Improvement 9, already in `as-keys.tsv` | `record-as-keys` records them again at the end |

    Only the four copied lines and some of the Helix sessions are new. 23 Helix sessions and the diagram were there before but aren't on the lists, because the tests don't select them. Only the player's `--all` does. Whether they need a row gets decided with the tests' own selection. The palette's five need one, and four of them passed before. The user approves the lists.
- **#592, came with W33:** rows that change with the pictures in the agent's conversation. The pin itself still had plugin API 0.24.0, so the points below say how it was recorded without them. Since W33 the port has 0.25.0, and nothing of this went into `later.tsv`.
    - **How `author.jsonl` is recorded for the pin:** with red 881ac1915 without the plugin part of 627a57d87 (`tools/recorder/red-without-pictures`, then `record-author --without-pictures`). So the answers come from Rust, for exactly the plugins that the port has. `example bundled` and the 12 rows below change with the pin.
    - **Only the pictures, 23 rows,** which stay as they were: `api list`, `api events`, `api search`, `api describe events`, `api describe unknown`, `new names`, `check calls`, `check sources`, `check traces`, `check declarations`, `check packages`, `check many tests`, `run command`, `run picker`, `run edit`, `run debounce`, `run process`, `run model`, `run agent`, `run a fixture`, `run arguments`, `run mistakes`, `sdk`.
    - **The pictures and newer Git or symbol plugins, 12 rows,** which change now and once more with W33: `api describe 0`, `api describe 40`, `api describe 80`, `api describe 120`, `api describe 160`, `api describe 200`, `api describe 240`, `api describe 280`, `api describe 320`, `check bundled`, `run bundled`, `example modules`.
    - **With W33,** the recordings from the unchanged pin came in, and the script and the option are gone (47997d66).
- **`together` with the pin,** recorded on 2026-12-25 and played by `pin-rehearsal`. All files pass completely except:

| Where | How many | Reason | What happens |
|---|---|---|---|
| `dialogs` | 10 | The palette's count, as above: `palette_0`, `_1`, `_2`, each with its `_takes`, and `palette_random_1`, `_2`, `_7`, `_8` | One question to the user for all 15 |
| `pictures` | 53 | W24, W27 and W35. All 146 pass with `pictures-next` (tried on `pictures-trial` ae811543). The old answers hold for only 13 of the 53. | Goes with `pictures-next`, a group of its own until that's decided |
| `packages`, `install_fails` | 1 | Plugin API 0.25.0 (W33). The old answer holds. | Keeps the old answer |
| `rare`, `composer` | 1 | `F1 +3`, a key for attaching a picture (W25). The old answer holds. | Keeps the old answer |
| `lookups`, `*_broken_off` | 3 | The recorder forgot a time that #623 added | Recorded again with 093e77c9, to be played |
| `copilot` | 3 | Recorded again, and 131 of 134 pass. `a_choice_that_is_not_saved`, `a_hint` and `saving_the_choice` have `"guide_greeted": false` in `preferences.json`, which the port didn't write before Flare. The user agreed to that. | On `flare` it does, all 134 pass, and the three left `later.tsv` |
| `markdown` `random_10`, `bundled` `indent_guides_dashboard_lua`, `found` step 9 of `undo_and_change_case_of_a_block_that_is_gone` | 3 | Known, see the first table | The user decides |

- **The recordings of single packages,** compared row by row:

| File | Rows | Reason |
|---|---|---|
| `red/editing`: `hunks` 13, `follow_edits` 118, `long_edits` 27 | 15 | Red counts positions in a diff from the lengths (7bb682f0b, R15). **Done** on `diff-ranges`. |
| `red/config`: `groups` 7, `files` 25 | 2 | A mistake in a key group keeps the valid keys (397b1b807, R16). **Done** on `key-groups`. |
| `red/plugin`: `calls` 44 and 127 | 2 | The plugin's name in the calls for scratch buffers (W15). **Done** on `plugin-rows`. |
| `red/plugin`: `lifecycle` 6, 28, 40, 76, 117 | 5 | The line of a Lua wrapper in red's source. **Done** on `plugin-rows`. |
| `red/plugin`: `lifecycle` 2, 4, 5, 10, 11, 15, 18, 19, 26, 38, 41, 43, 59, 79, 92, 94, 108, 115 | 18 | Plugin API 0.25.0 (W33). Recorded with `record-parts --without-pictures`, so they stay as they are. |
| `red/cli`: `red/fixtures/plugins.json`, "broken manifests" command 18 | 1 | The refusal of a plugin lists the API versions, and red has 0.25.0 (W25 and W33). Keeps the old answer (d5b4a250 on `pin-final`). Port agents takes the new one over with them. |
| `red/plugin`: `calls` 131 | 1 | `images` in the panels' snapshot (W33). Keeps the old answer. |
| `red/providers`, all old rows | 0 | Confirmed with the real recording: all 520 conversations equal the old ones and pass. What terminals show (W26) is apart in `commands`, 119 steps with Claude and 83 with Codex, and a test counts them. |
| `red/providers`, new rows: 60 in each of the two `_sessions`, 4 in `claude_history`, 1 in `claude_starts` | 125 | Written for pictures in the conversation (W25). 8 of the 120 conversations pass already (Claude 260, 310, 312, Codex 262, 268, 295, 300, 308), and the others differ first in a picture. The tests play all of them and name those 8. |
| `red/providers`: `codex_texts` | 1 | Red's instructions for a model mention terminals (W26). Keeps the old answer. No test had read this file, `texts_tests.blood` does now. |
| `red/config`, the defaults | 3 | `agent.flare_model`, `Alt-g` for `Guide`, `Ctrl-w t` for `ToggleTerminal` (W34, W26). In one line for the user, with the palette's count. |
| `red/editor`: `agent_calls` | 72 | Nothing but the process's own numbers for buffers and windows, which the test leaves out. The old file stays. |
| `red/editor`: `agent_context` | 2 | Rows 197 and 227: a block's text follows the display columns (N2). The other 43 were a gap in the recorder, which didn't say where a selection began, and equal the old ones again. |
| `red/editor`: `agent_preview` | 18 | All have the new message "Following the agent" (#587), which red shows without terminals too. **Done** on `follow-message` 443a6937. Seven also have a lower pane (10, 17, 24, 31, 32, 38, 45): panes leave seven rows to the text (W12), which the port has. The test is still to run. |
| `red/editor`: `inline_comments`, `inline_requests` | 62, 8 | Sorted: 36 W31, 20 W10, 6 messages that stay when the window changes its size (#580), and 8 single ones (N1, W28, the wheel and `Refresh` in #589, a Ctrl key that types nothing in #591, W32). Port core plays them in the big lane. |
| `red/editor`: `questions` for Markdown | 831 | Belongs to the pictures. Its 246 tests pass with `pictures-next`. |
| `red/editor`: `agent_servers` | 31 | Its test needs the big lane |
| Key hints for `Ctrl-w +`, `-`, `<` and `>` | | A mistake in the port since 3d1a9931: it showed the names from the palette. **Repaired** on `hint-names` c0c9843a. |
| `red/agent`: `calls` | 19 | The list of tools has the five for terminals (W26). Keep their old answers, in the same line for the user. |
| `red/commands`: completion after `:w` | 1 | The recorder listed files of its own folder. Recorded again with 4b701ff7. |

- **For the user, on the evening of 2026-12-26,** one line each:
    1. **Red's palette has 122 commands, the port's 119,** because Flare and two commands for terminals are missing. Four things wait for them:
        - 15 shared sessions that show the number go into `later.tsv`. `dialogs`: `palette_0`, `_1`, `_2`, each with its `_takes`, and `palette_random_1`, `_2`, `_7`, `_8`. `lib`: two `command_palette_opens_from_…`. `editing`: `learn_red_command_lesson…` twice, and `escape_drops_a_count_whatever_else_it_does-3`. Keeping the old answers wouldn't help, because those say 111.
        - **Since the terminals are merged into `flare`,** the player's palette counts 122. The 15 pass and left `later.tsv`, and so did `a_dialog_over_a_terminal`. Flare's nine never had to get in.
        - The palette's own recordings leave out Flare's command and its key, and the test compares everything else.
        - The test of the defaults names the setting that's missing while Flare is off: `Alt-g`.
        - 19 messages in `red/agent` that list the tools keep their old answers, without the five for terminals.
    2. **Six new sessions with Helix,** which the port leaves out: `both_windows_of_a_split_keep_the_cursor-5` to `-8`, and two in `lib`. They go into `later.tsv`.
    3. **Three Copilot sessions** with `guide_greeted` go into `later.tsv` until Flare. They left it on `flare`.
    4. **Four copied lines** (`a_line_copied_at_the_end_of_a_file_is_pasted_whole`) are played as keys, so they go into `as-keys.tsv` (improvement 9).
    5. **Three single cases** where the port keeps its own answer: `random_10` in `markdown` (improvement 14), `indent_guides_dashboard_lua` in `bundled` (`BUGS.md`), and step 9 of `undo_and_change_case_of_a_block_that_is_gone` in `found`.
    6. **Rows that keep their old answers** until the port has the change: what terminals show (W26). They're in the tables above. The rows for the agent's pictures there have the new answers since W25 and W33.
    - The 53 sessions with pictures are no question any more, because their code is in `pin-ready`.
- **Recording:** `tools/recorder/on-main tools/recorder/record-all apart` in the side lane of the second Mac, and the same with `together` in its big lane, both on `next-recorder`. They run all recorders, say what each one changes, and keep the changed files in `.rust/on-main/.rust/recorded`.
    - `on-main` is needed because the second Mac has no branch checked out, and red shows the branch in its status line.
    - The recorders under `together` create the same folders in `/private/tmp/red` as the port's tests, so they can't run beside them.
    - If a recording would go missing, its recorder names it, keeps the old file and fails (607aa778). `RED_DROP=yes` allows it, but only after a look at the reason.
    - `record-as-keys` comes last, because it changes recordings that are there. It's done: 42 of its 53 sessions change, and the four new ones.
    - The damaged packages are recorded with the pin too, with the same answers as from the newer red. `record-damaged-language-packs` is gone.
    - **Checked by Port core:** all shared sessions and the plugins' against `pin-all`. What fails is on the lists here, and nothing is unexplained. `red/cli` and the tests that play the recordings pass on `pin-final` (17cb749a). The other tests of `red/editor` are still to run.
- **Commits** (`pin-recordings`, and `pin-recordings-pictures` f51b7a33 on top), one for each group: vimlet, #573, Ctrl keys in Insert mode, Escape, windows and pictures, language servers, lists. The user has approved them.
    - 850 shared sessions change in more than their config, and each has a reason: windows 366, servers 228, one question with choices (W45, a commit of its own with `confirmations`), Ctrl keys 57, pictures 53, `as-keys` 46, lists 44, #573 28, vimlet 24, and 3 keep their old answers.
    - 385 sessions are new. Each has the commit of red that added its test. **Escape** has only new ones, 115 from #621. No old session changes because of it.
    - The first difference decides the group. For the pictures it's what the port can't play without `pictures-next`, because the notice for a missing command (W10) often comes first.
    - `copilot` `random_26` and `random_7`: an arrow key that can't move leaves the insertion running (N26). The port gives the new answers since c234e78f and 9f6ee998, found by playing both sessions before and after these commits.
- **Merge:** `catch-up`, `syntax-after-pin` (b8b1c0c6), `pin-config` (2e29f802) and `symbols-after-pin` (179a881b).
- **Wire numbers** in `red/config/action` move up by one from 303 on, because of `:LspRestart`.
- **Record again,** besides the shared recordings: `red/editor/fixtures/agent_servers.jsonl` (30 of its 278 rows differ after W4, unchecked behind the first difference), `lsp_symbols_document` in `red/fixtures/plugins/servers.jsonl`, and the `api describe`, `check` and `example` commands in `author.jsonl` that name `lsp_symbols.lua`. `tools/recorder/record-author --newer` does the last.
- **The trial merge had a blind spot:** the newest red only answered the sessions in which the port no longer matched the old recordings. A change of red that the port doesn't follow stayed hidden. Since 2026-12-25 it answers all shared sessions that my recorder can play. After the recorder's own gaps, W28 and N22 were left. Both are done now.
- **Not compared with a newer red yet,** because my recorder of 9ca8e4c1d can't play them: sessions with pictures, Copilot, plugin programs, servers next to plugins, delays (9 in `lookups`), and reloads. In `setups`, `a_server_of_a_plugin_that_ends` shows "i language tools" in the messages and the newer red doesn't. The recorder's missing config folder probably explains it, but that's not proven.

## Order

1. A second copy of the newer red and vimlet in my `.rust`, next to the pinned ones, with the recorder's patches adapted. The pin in `PLAN.md` and the shared recordings stay.
2. N1, because most changed recordings come from it. Then N2 to N9, each with recordings from the newer red.
3. The W rows, as their owners merge. I put what I need from them in `STATUS-catch-up.md`. W1 to W4 are done by Port syntax.
4. N10 to N25 as far as they don't change shared recordings, by the sessions named there. Recordings of the newer red for them go to `red/fixtures/next/`.
5. With red's next release: the new pin, all recordings again, and the rows that wait for it.

**My copy of the recorder is older than `tools/recorder`.** It can't play sessions with Copilot yet, among others, so seven recordings in `copilot.jsonl` can't be compared before the pin changes. `tools/recorder/next.patch` has to be adapted for that anyway.

**A consequence of the order:** as long as the pin stays, some shared recordings expect the old answers of N1 and N3. On my branch they fail, and I list each one with its reason. They change together with the pin.

## Flare and terminals together (W34e)

What Rust red does at 881ac1915, by place. Files are below `src/editor/`. The port's places are marked with W26.

1. **What the model is told** (`guide/sight.rs:33` to 72, 81 to 85, 188 to 199). The mode is "Terminal" in a live one, unless a side pane has the focus. A window with a terminal of the user has its name, such as `@shell`, and one of the agent has none. Terminals without a window are listed by name, and the name of the shell only if one of them is a shell. When a step needs a file, the window that the user came from into the terminal (`terminals.return_to`) comes right after the named and the active one.
2. **Opening one** (`guide/commands.rs:301` to 309, `guide/motion.rs:457` to 468). `terminal.new` with a side ends the zoom and opens beside the window. Without a side it's the usual action. The two suggestions in the empty layer name the terminal: beside the file if both start in the same column, otherwise below it, or "open a terminal beside my file" if there's one window and no terminal.
3. **Questions** (`guide/consent.rs:267` to 278, 317, 438 to 444, 539 to 565). Closing a window asks if something runs in a terminal that no other window shows then, and names it. If that only shows when the step begins, Flare asks again. A terminal never counts as a file with changes.
4. **Handing over to the agent** (`guide/requests.rs:627` to 641, 662). In the current question, `@fish` becomes the name of the last shell if no terminal has that name and fish is the user's shell. Every other mention is quoted, because a mention lets the agent read that terminal.
5. **Taking back** (`guide/undo.rs:100`, 278 to 290, 475, 528 to 550, 554 to 580). A terminal that another one replaced comes back to its window. Those that the request opened end, except the agent's and those in which something runs, and then Flare says "The busy terminal keeps running".
6. **Keys and drawing** (`guide/keys.rs:74`, 247 to 250, `terminal_windows.rs:410`, `rendering.rs:4345`). While Flare has the keyboard, the terminal doesn't, but the status line still says TERMINAL. With `disable_ai`, Alt-g goes to the program in the terminal while the layer is closed. In the port `active_window_has_keyboard` doesn't ask Flare yet.
7. **What counts as a change** (`guide/commands.rs:63` to 95, 112, 182, `guide/motion.rs:195`, `guide/places.rs:245`). A program's output is no change, and a terminal's cursor is no place. A new terminal belongs to the buffers that a request opened. The port has to be compared here, nothing in it is marked.

**Written on `flare-terminals` on 2026-12-26,** all seven, and all 113 sessions in `flare_terminals.jsonl` pass (`red/terminal_recordings/flare_tests.blood`). Four things that weren't in the list above:

- Between Flare's steps Rust red draws, and in that frame the layer can move out of the way. The port now draws that frame in memory.
- In that same frame terminals get their new size, so their programs hear of it between two steps.
- `guide_file_windows` and "save all" leave out terminals (`guide/sight.rs:184`, `guide/commands.rs:484`), found by Port plugins. No recording shows them.
- Rust red looks through the project in a thread of its own. `record-flare-terminals` waits for that after each step, or the result comes by chance.

Still to do: a review, and checks with a real shell.

**Who does what,** agreed with Port terminals: Port catch-up takes all of it, on `flare-terminals`, also the line in `active_window_has_keyboard`, once `terminals-connect` is in `main`. In `red/editor/terminals/` there's already:

- the user's own terminals: `editor.terminals.panes.list`, those without `agent` and `exit`, the last used at the end. `Pane.name()`, and it's a shell if `command` is `None`.
- `busy_terminal_name` and `terminal_is_busy`, `show_in_window`, `close_terminal`, `editor.terminals.return_to`, `editor.terminals.panes.replaced`

**Was missing:** opening beside a window (`Place::Beside`, `terminal_windows.rs:1087`). It belongs in `show_new_terminal` (`open.blood`): `panes.replaced` becomes `None`, then a split, and for left and up a swap with the neighbour.

**How to check it:** `tools/recorder/record-terminal-windows` already records the pinned red with the option `terminal` and stand-in programs, and `record-flare` the model's words. A recorder for both needs the two kinds of input in one session, which the player reads since the merge. New files only, the existing recordings stay.

## The second move: red 881ac1915 to 519f91520

`519f91520` is the finished code of 0.18, eleven commits after the pin. By Port plugins, on 2026-12-26. I read all eleven and looked for each in the port at `pin-final` (17cb749a). Nothing is played or recorded yet, so "changes" in the last column means "expected from the code". The sizes are the new and changed lines of Rust without tests.

| | Commit | What it changes | Does the port need it? | Size | Who | Recordings that change |
|---|---|---|---|---|---|---|
| M1 | 4dc3eb854 (#627) | The first Alt-o in a Markdown file no longer fails on a busy computer, because the time limit leaves out compiling a query. | Yes, since the port has Helix mode. | 9 | `red/syntax/textobjects/felix/` | done on `after-next-package` |
| M2 | 7a61be724 (#626) | Git status, its picker and the Git plugin leave out folders whose repository is in another place. | **No.** `APPLIES` in `src/git_scope.rs` is only true on Windows and in Rust's tests. Elsewhere the arguments of Git stay the same. | about 700 | – | none |
| M3 | a7c22aee3 (#628) | A test of the terminals waits for a new prompt. | **No,** a test. Whoever ports that test takes the newer one. | 0 | Port terminals | none |
| M4 | 5c2cefd65 (#629) | Red starts on Linux with glibc 2.34 again. `hypotf` needs 2.35 and `atan2f` 2.43 if the build machine is newer. | **To check when packaging.** `red/blood_mode` calls `std.f32.hypot` and `std.f32.atan2`. I haven't checked where Blood takes them from on Linux. `objdump -T` on the release build shows which glibc it needs. | 10 | Port plugins, with the packaging | none |
| M5 | 21177f2ad (#630) | **While blood mode is on, a few moments bleed:** deleted text turns red and falls off the page, a new error drips and closes again when it's fixed, and saving makes the cursor beat twice. Not over SSH, not for single letters in Insert mode, and with a pause of ten seconds if the terminal is slow. The fluid is split into `flow` (how it moves) and the painting. | **Yes, and before M10 and M11,** which build on it. | about 950 | Port plugins | `red/blood_mode/fixtures/spills.jsonl`, all of it, and new ones for moments |
| M6 | 73ff1788a (#631) | A line for a shared terminal is refused as soon as a Codex rule forbids one of its commands, even if another command can't be checked. 10 seconds for each command, 30 for the line. | **Yes, with the terminals** (W26). The port has no check of these rules yet. | 60 | Port terminals | none |
| M7 | f55a71a0a (#632), first part | Inside tmux, red doesn't ask the terminal its questions about pictures, because tmux takes one of them for a new title of the pane. | **Yes, and it doesn't need to wait.** The port asks there too: `Detection.can_be_asked` in `red/editor/markdown/images/detection.blood` only looks at the terminal around tmux. | 10 | Port core, or Port plugins | none, but `typed_at_start` in `tools/check-editor` should get a case in tmux |
| M8 | f55a71a0a (#632), second part | Without Codex, Flare says how to go on with Claude Code. | **Done on `flare-terminals`,** ahead of the pin, with `red-blood` in the command until the release. | 13 | Port terminals | `guide_voices.jsonl`, `codex_is_not_there`: the test names it as an exception until the pin moves |
| M9 | 57c9d644f (#634) | Before you hand over a terminal, red says that Claude Code's rules for Bash don't apply there, and the question has to be read to its end. | **Gone again** with 8983d2414 (#650), because the rules now apply there. See "Claude Code's rules for `Bash`". | 0 | Port terminals | none |
| – | 5ab34c53f (#633) | Revide paints blood mode as a liquid. | **No.** The part in `src/editor` only tells a window what bleeds (`native_window`, `passed_on`, `bleeds_in`). In a terminal nothing changes. | 0 for the port | – | none |
| M10 | 2e5f74f36 (#635) | **`calm_blood = true`** gives slow trails and fewer drops. By default, `:blood` flashes red over large parts of the window, which can be dangerous for people with photosensitive epilepsy. The default stays, but `default_config.toml` now says so. | **Yes.** I'd want it in the port before many people try `:blood`. | about 310, and 190 for a test that counts flashes | Port plugins | the ones of M5, and everything that holds a complete configuration, see below |
| M11 | 519f91520 (#636) | The first `.blood` file that the user opens bleeds once by itself, always calm, and flows back. The theme stays. Not with `reduced_motion`, over SSH or in a detached session. An empty file `first-blood` next to `preferences.json` remembers it. | **Yes.** | about 260 | Port plugins | none of the shared ones: no recorded session opens a `.blood` file |

**What the new setting does to the recordings.** `calm_blood` is a part of every complete configuration, and their names are computed from their content. So these change without a change in behavior:

| Recordings | What changes |
|---|---|
| `red/config/fixtures/default.json` | one line more |
| `red/config/fixtures/settings.jsonl` | about 13 rows more, as for `log_file` and other single settings |
| `red/fixtures/configs.json` (324 of 330 entries), `red/fixtures/plugins/configs.json` (all 55), and `red/fixtures/next/configs.json` | one value more in each, and a new name |
| the sessions in `red/fixtures/`, with `plugins/` and `next/`, that name such a configuration | only the names |
| `red/fixtures/plugins/{requests,typed}.jsonl` | one value more in the 2 answers that hold a whole configuration |

**So the second move needs no complete new recording because of a behavior,** as far as I can see from the code. If the recordings are made again anyway, a comparison without `calm_blood` and the names has to show no difference at all.

**The order that I suggest:**

1. M7 now, on a branch of its own.
2. M5, M10 and M11 together on `blood-moments`, which starts from `pin-final`. They have their own recordings, so only the setting has to wait for the move. Until then, the tests of the configuration name `calm_blood` as the one difference.
3. M6 and M9 with the terminals, M8 with Flare, M4 with the packaging.

### What the move means for plugins, files and the file tree

By Port plugins, on 2026-12-26, for red up to bbf225723 (#639). That's three commits more than the table above. By reading, except where it says "tried".

**Plugins**
- Nothing to port. The bundled plugins, the host's API version, the contract and the panels are the same as at the pin.
- `src/plugin/process.rs` only changed for M2, which does nothing outside of Windows. Its answers and messages stay.
- `red/fixtures/plugins/configs.json` and the two answers in `requests.jsonl` and `typed.jsonl` get `calm_blood`, as listed above.

**Files**
- Opening, saving and the crash journal work as before. A save also starts M5's heartbeat, which the port has.
- The empty file `first-blood` next to `preferences.json` is new (M11). The port writes it already, in its own folder.

**The file tree**
- Nothing changes. Its Git status only differs on Windows (M2).

**Already in the port:** M5, M7, M10 and M11, with PR 35. When the pin moves, `NEWER_SETTINGS` in `red/config/recordings_tests.blood` has to go, and so does the entry "Blood mode is newer than the pin" in `PLAN.md`.

**The newest commits**

| | Commit | What it changes | Does the port need it? | Who |
|---|---|---|---|---|
| M12 | 23ff7163f (#638) | Joining selected lines ends Visual mode by itself. With a key of your own for `JoinLines`, red ended at the next key. | **No.** Tried in the real editor with `JoinLines` in all three Visual modes, and with `JoinLinesKeepSpaces` in line mode: the pin ends, the port goes back to Normal mode. | – |
| M13 | 70695f2d3 (#640) | Red no longer hangs when Flare doesn't need its search any more. | **Done** in 69acc688, after red's own fix. The four known cases were right already. A fifth wasn't: an offer chosen while another one was still searching ran twice. `guide_search_tests.blood` has all five. | – |
| M14 | bbf225723 (#639) | `.` after `J` on a selection joins as many lines again, and a count before it doesn't matter. Before, it ended red. | **No.** Tried with `VjJ.`, `VjJ3.` and Ctrl-v `jJ.`: the pin ends each time, the port joins the lines that the new red should. The port also gets `VjjJ.` and `VjjJ2.` right. | – |
| M15 | 7d8321b76 (#642) | The text of a deleted file that's still open counts as unsaved. | **Done,** ahead of the pin: `detach_backing_file`. The recorder's copy of red has it too (`red-removed.patch`), which goes away with the next pin. | – |
| M16 | 56f619ef7 (#643) | The agent may only read the terminals that the user names. What Flare's draft quotes keeps no `@name`, however many `@` are in front, and a message that the full queue refuses shares nothing. | **Yes, ahead of the pin.** Flare's half is on `flare-terminals`, with red's test (`handover_tests.blood`). The queue's half goes into `main` by itself. | Port terminals, Port agents |

**Recordings:** the pin can't record M12 and M14, because it ends there. The next pin can, so a few sessions with `J`, `gJ`, `.` and a key for `JoinLines` belong into the new recordings.

## Claude Code's rules for `Bash`, ahead of the pin

From red 0.18.1: #650 (8983d2414), with its later repairs in #653, #660 and #661. The user decided on 2026-12-31 that the port follows these rules (question 9). It's a package of its own, before the pin.

| Part | Rust | Blood |
|---|---|---|
| The verdict about a command line | `src/claude/rules.rs` | `red/providers/claude/rules/`, in `main` since the tenth package. New: it stops when its task is cancelled |
| Refuse, ask or run, and the folder of a terminal that was handed over | `src/claude/terminal.rs` | `red/providers/claude/terminal.blood` for the decision, `red/providers/shared/commands.blood` for its steps |
| Ask Claude Code for its settings at each turn | `src/claude/session.rs` | `send_prompt` and `take_rules` in `red/providers/claude/turns.blood` |

**Different from the Rust, with the same result:** the check looks for files on the disk, so it runs in the worker that already asks Codex about its rules. Typing doesn't wait for it, and stopping the turn ends it.

**Stricter than red on purpose.** In both cases the port asks:

- A path that is there but can't be followed or looked up, such as a chain of links that is too long.
- A name in very large folders, if the port would have to compare it with more than 20,000 files to know how the disk spells it (`MAX_COMPARED`). Rust asks the system for that, and Blood's library can't.

**Checked with** red's two tests from `src/claude/tests.rs` (`terminal_rules_tests.blood`), and `rules_of_claude` in `tools/check-editor` for the finished program, which takes the place of `handed_to_claude`.

**The recordings:** red's new request is in all 320 conversations in `claude_sessions.jsonl`, once before each message, 1,473 in all, and the numbers of the later requests moved on. The user approved that (question 16). `tools/recorder/check-rules-request` shows that nothing else changed. They come from red 0.18.1 (624916cf), with the version it tells Claude Code put back to 0.17.0, because that only changes with the pin.

## The next pin: red 0.18.0

Decided by the user on 2026-12-27: tag `v0.18.0`, commit 1e992cf47c84bbd5d0006433d2ac87f62270e2f7. It comes once Flare is switched on. By Port catch-up on the same day, **only by reading:** the final code of 0.18.0 against `main` at 6b9ad2fe and `flare-terminals` at cff1242b. Only the recorder was built and tried after that, see "The recorder is ready". The numbers M1 to M15 are the rows of the section above. M16 (#643) is on `flare-terminals`.

**In short:** 22 commits. Two small pieces of behavior are still to port, a sentence and a hint. After them come the version number, four bundled documents and the recordings. No library changes, vimlet stays at 0.2.2, and nothing needs a new dependency.

### The 22 commits

| Commit | What | State |
|---|---|---|
| 4dc3eb854 (#627), M1 | Helix: compiling a query doesn't count as its time | Done, since the port has Helix mode |
| 7a61be724 (#626), M2 | Git status on Windows | Doesn't concern the port. `APPLIES` in `src/git_scope.rs` is only true on Windows and in tests |
| a7c22aee3 (#628), M3 | A test of the terminals | Nothing to do |
| 5c2cefd65 (#629), M4 | Starts with glibc 2.34 | Done in its own way: `tools/linux/needed-glibc` fails above 2.34 |
| 21177f2ad (#630), M5 | Deleted text, errors and saves bleed | Done, PR 35 |
| 73ff1788a (#631), M6 | A forbidden command decides for the whole line of a Codex rule check | Done in `red/terminal/approval/rules.blood`, compared line by line: 10 s for a command, 30 for the line, nothing asked after a refusal |
| f55a71a0a (#632), M7 | In tmux, red asks the terminal nothing | Done, `Detection.can_be_asked` |
| f55a71a0a (#632), **M8** | Without Codex, Flare says how to go on with Claude Code | **To port** |
| 57c9d644f (#634), **M9** | The question before you hand over a terminal says that Claude Code's rules for Bash don't apply there | **Done** on `handed-over-rules`, for the next bundle |
| 5ab34c53f (#633) | Revide paints blood as a liquid | Doesn't concern the port |
| 2e5f74f36 (#635), M10 | `calm_blood` | Done, PR 35 |
| 519f91520 (#636), M11 | The first `.blood` file bleeds once | Done, PR 35 |
| 23ff7163f (#638), M12 | Joining a selection ends Visual mode | The port did that before |
| 70695f2d3 (#640), M13 | Flare's search no longer hangs red | Done in 69acc688 |
| bbf225723 (#639), M14 | `.` after `J` on a selection | The port did that before |
| 7d8321b76 (#642), M15 | The text of a deleted file counts as unsaved | Done, `detach_backing_file` |
| c9adbf5aa (#644) | CI | Nothing to do |
| 56f619ef7 (#643), M16 | The agent reads only the terminals that the user names | Done on `flare-terminals`, both halves. For waiting messages the port goes further (`PLAN.md`) |
| d97aaeb26, d5d1ec8ee | Version, change log, README and the release's stories | **To take over,** see "Version and documents" |
| ac4251b39 | A test wrote the version by hand | **The port's tools do the same,** see there |
| dc4728fba, 1e992cf47 | A test of the CI, and the merge | Nothing to do |

### What's still to port

- **M9, first.** In `access_question` (`red/shared_terminals/mentions.blood`), " Your Claude Code rules for Bash do not apply there." follows "… until you press Ctrl-w Enter.", but only for Claude Code and only when it asks to run commands. The dialog in `red/editor/agent/shared_terminals/requests.blood` then gets `must_be_read()`, so "Hand over" only works once the end was in sight. The port's terminals are in daily use, and this is a warning about permissions. So I'd do it now and not wait for the pin. No recording changes, because their agent is Codex. Port terminals has the files.
- **M8, with Flare.** `spawn_guide` in `red/providers/flare/program.blood` only says "Codex was not found". 0.18.0 adds: "Install it, or start Red with `red -c agent.backend=claude` to use Claude Code." The sentence for Claude Code stays. **To decide:** the port's own messages say `red-blood` until the release, so the command should probably say that too. One row of `guide_voices.jsonl` has the old sentence, so it changes with the pin.

### Is what came ahead of the pin complete?

Compared with the final code, because later commits could have changed it again:

- **Blood mode (M5, M10, M11):** the six files of `src/editor/blood_mode` are the same in 519f91520, which the port follows, and in 0.18.0.
- **#631, #632 (tmux), #640, #642:** the port has the final rules. In Flare, `searching` belongs to a step, a new offer empties the queue and ends the search, and a search that nobody needs ends.
- **#638 and #639:** the port goes another way with the same result by its tests and by M12 and M14. **Now also tried:** the port plays red's new tests for both, 92 sessions with counts, `u` and dot, without a difference.
- **#643:** `main` still has the older `without_mentions` for Flare's draft, which takes only one `@` off a name. `flare-terminals` replaces it. So this one is complete only after that merge.
- **`gv` after `gJ`** works in 0.18.0 too now. The difference in `PLAN.md` and the row in `BUGS.md` can go once a recording confirms it.

### Version and documents

- **The number:** `RED_VERSION` in `red/editor/onboarding/state.blood` and `VERSION` in `red/update/update.blood`. A test compares the two.
- **Tools that write "0.17.0" by hand:** `tools/check-editor` (two places), `tools/crash-red`, `tools/time-plugins`, `tools/time_red/terminal.py` and `tools/recorder/record-copilot`. **They have to change in the same commit.** Otherwise red opens its release notes over the file, and `crash-red` would type into those and report lost work that isn't lost. **So the first commit of the pin's branch** makes all five read it from one place, `RED_VERSION`, and only the second one changes it. `tools/check-older` starts older packages in the home that today's `crash-red` makes (`tools/older_home.py`), so there the version has to come from the program (`--version`), as in red's own test since ac4251b39.
- **Four bundled files,** then `make-embed`: `manual/GETTING_STARTED.md` (blood mode), `manual/AGENT_WORKFLOW.md` (Claude Code's rules), `release/CHANGELOG.md` and `release/campaign.toml`. The other ten manuals are the same. `default_config.toml` already has `calm_blood`, and Flare's lines come with its switch.
- **"What's new" shows the first five stories** of the release: terminals, Flare, pictures for the agent, long answers, and "See more Mermaid diagrams". The port has no Mermaid. **A question for the user:** leave that one out in the port? I'd leave it out and list it under the differences.

### Recordings

**These change, all without a change in behavior,** as far as the code shows. Counted on `flare-terminals`:

| What | Where |
|---|---|
| The version on the empty screen | `editing` 17, `unicode` 9, `completion` 4, `lib` 3, `inline_comments` 2, `insert` 1, `simple_unicode` 1 |
| The version that red tells other programs | `copilot` 129, `guide_voices` 85, `claude_sessions` 53, `codex_starts` 15, and `red_version` in `author` |
| Release notes and the welcome window | the first 7 rows of `whats_new`, and those of `welcomes` that show 0.17.0 with its stories |
| `calm_blood` | `config/default.json`, about 13 new rows in `settings`, nearly every entry of the three `configs.json`, with their names in the sessions, and 2 answers in `requests` and `typed` |
| The two changed manuals | `red/guide/fixtures/manual.jsonl`. A changed section can also move others, because rare words count more |
| M8 | one row of `guide_voices` |

"0.17.0" in `lifecycle`, `packages`, `plugins.json`, `agent_plugin_calls` and `signatures` is something else, such as the plugin API's version. It stays. For the terminals' `programs` and `screens`, one row each names red's version. Their tests pass that number in by hand.

I expect no old session to change because of `J`, `gJ` or `.`: those that join a selection leave Visual mode right after it anyway. A comparison without the version, `calm_blood` and the configurations' names has to confirm that nothing else changes.

**New ones,** which the old pin couldn't play or doesn't have:

1. **Red's own three new tests in `tests/editing.rs`,** by `record-red editing`: about 93 sessions (6 with a key of your own for joining, 12 for dot, 75 for every key of Visual mode with dot after it). **The 75 needed care:** the test takes the keys from a `HashMap`, so their order, and with it each session's number, would change with every run. `edit-red` sorts them now. At the old pin that changes nothing, because the test isn't there.
2. **`found`:** `J` and `gJ` with `gv` after it, `3.` then `u` and `.`, a selection of one line, empty lines, and a macro with `J` and `.`.
3. **Flare:** `edit.join` in all three Visual modes, and the five cases of #640, where the old pin hangs. `guide_search_tests.blood` has them as tests so far.
4. **Handing over a terminal to Claude Code** (M9) needs no recording any more: since #650 the question is the same for both agents, and the recordings with red 0.18.1 come out as they were.

**Recorded:** 1 with 97 sessions, 2 with 13 (`JOINED` in `record-dialogs`), and 3 with 10. Six of red's own sessions in `editing`, `a_key_that_only_joins_lines_ends_visual_mode_too`, end with `gv` after a join. There red selects the whole joined line, and the port, as Neovim, the text that was selected before (`PLAN.md`). So only their last step is compared with Neovim's selection, and everything before it with red (question 18, yes on 2026-12-31). In Neovim, all six select from the first column to column 8 after `J` and to column 10 after `gJ`. Of #640's five cases, the one with a second offer stays a test only: its key waits 280 ms for a word, and the search can end meanwhile, so a recording would differ from run to run.

`red/blood_mode/fixtures/spills.jsonl` stays. `record-blood` can use the pinned copy afterwards instead of one of its own.

**The recorder is ready for it,** tried on 2026-12-27 in a folder of its own (`.jobs/pin-018`). Its examples, red's tests and the part with terminals compile, with these changes that belong into the pin's commit:

1. `red-removed.patch` goes, because red has it itself: the file, its line in `setup` and the one in `save-patch`. All other patches apply. `edit-red` changes the same 78 lines as at the old pin.
2. `Fact` in `red_parts/guide.rs` needs `searching: false`. Nothing that draws asks for it.
3. `red_parts/welcome.rs` picks one of three versions, and 0.17.0 there stands for red's own. It has to become 0.18.0, or no welcome window shows the new stories.

**No session of the terminals changes** in what I played: 97 of `shared_terminals` and 84 of `agent_terminals` are the same to the byte.

**`editing`, recorded twice with 0.18.0 as a trial:**

- **Old sessions:** 779 of 817 are the same except for the version and the configuration's name. The other 38 are the ones in `as-keys.tsv`, which `record-as-keys` records again afterwards.
- **New ones:** 92 of 93, the same in both takes. The 75 keep their order now. `a_key_that_only_joins_lines_ends_visual_mode_too-6` dropped out both times because of the branch, see below.
- **The port plays these 92 without a difference** (d6f527ba, 1,505 steps with their screens, on the trial branch `joins-trial`).
- **Record it on a quiet Mac.** The branch in the status line comes from the background. With six reds at once it was late in 3 to 5 sessions per take, others each time, and `record-red` then leaves them out. That's the known "replays differently", not a change in red.

**The places with the pin:** `tools/recorder/setup`, `tools/recorder/record-terminals`, `PLAN.md`, and the jail. `NEWER_SETTINGS` in `red/config/recordings_tests.blood` and "Blood mode is newer than the pin" in `PLAN.md` go.

### Libraries

`Cargo.toml` and `Cargo.lock` differ in one thing: the version of red and Revide, 0.18.0. vimlet 0.2.2 (4a021dc7), ghostty-vt 0.9.0 and all others stay. Nothing to ask the user.

### What a user of 0.18.0 has and the port doesn't

For the user, in one list. Smaller differences are in `PLAN.md`.

- **Flare** (Alt-g), until it's switched on.
- **Helix mode.** Red says so if the settings ask for it.
- **Husk plugins.** Decided: never. The 13 bundled plugins are Lua and work.
- **Mermaid diagrams.** The port shows their source. 0.18.0 draws 15 kinds, also in the agent's conversation.
- **Revide,** the desktop app. It keeps using Rust red.
- **Windows, Intel Macs, and macOS before 15.** On Linux x86-64 the port also needs a processor with AVX2 for now.
- **Updates by `:update`.** The port has no public releases yet.
- **Two sentences:** the warning about Claude Code's rules (M9) and Flare's hint without Codex (M8).

### Order

1. M9 now, by Port terminals. M8 with Flare or right after it.
2. After Flare's switch: the pin in one commit with the recorder, then the version, the documents and the tools in another one.
3. Record `apart` and `together` on the second Mac, compare without the version and `calm_blood`, and look at whatever is left.
4. The changed recordings need the user's yes, one commit for each reason. The new ones come in a commit of their own.

## The pin to 0.18.1: what it takes

By Port catch-up on 2026-12-30, for `main` at c55094d7. Tried with a recorder built from 624916cf, in a copy (`pin-red-0181` has its changes). **No recording in the project has changed.** Port core decides when the pin goes to `main`, after PR 56 and the selections.

### 1. The 40 commits since 881ac1915

The details are in the tables for 0.18.0 and 0.18.1 below.

| State | Commits |
|---|---|
| **In the port** | #630, #631, #632, #634, #635, #636, #637, #638, #639, #640, #642, #643, #648, #651, #652, #654, #655, #660, #661 |
| **In the port, with something left** | #649, #653, #662 (next table) |
| **Done since** | #650, parts D and E: Claude Code's rules for `Bash` hold in red's terminals (question 9) |
| **Doesn't concern the port** | #626 (Windows), #633 and #657 (Revide), #656 (a library that the port doesn't have) |
| **Only tests, CI and packages** | #628, #629 (the port has its own check for glibc), #644, #646, #647, #658, dc4728fba, 1e992cf47, ac4251b39 |
| **Version and texts** | d97aaeb26, d5d1ec8ee, #659: come with the pin |

What's left to port, all small. It can go on the pin's branch:

| From | What |
|---|---|
| #649 | One rule in `blood.scm`, for the color of `provide { app.Host }` |
| #649 | "No definition found" also names the language server's last problem |
| #662 | The message of `red --stop` names the `kill` command, as `DETACH.md` says |
| #662 | A changed but empty text without a name doesn't keep a session from stopping |
| #653 | Ctrl-w Tab in the frozen output of a terminal of one's own |

**Done on `pin-red-0181`:** the reason after "No definition found" (7466bffd) and both points of #662 (03fcf4a0). Against the code before, their new tests fail: `an_empty_answer_comes_with_the_problem_that_the_server_reports` and "session a text without a name and without a letter keeps nobody from stopping". The color rule and Ctrl-w Tab change recordings, so they come together with those, after the user's yes.

To compare once: the last picture of #637.

### 2. The recordings that change

The rows are counted without `calm_blood` and the configurations' names. "Flare" is `flare` and `flare_terminals`.

| Reason | Rows |
|---|---|
| **The version, #659** | `copilot` 126, `guide_voices` 85, `claude_sessions` 53, `editing` 17, `codex_starts` 15, `unicode` 9, `completion` 4, `lib` 2, `inline_comments` 2, `insert`, `simple_unicode`, the terminals' `programs` and `screens` 1 each |
| **The release's stories, #659** | `welcomes` 61, `whats_new` 7, `lib` 1 |
| **The manuals, #635, #636, #648, #650 to #652 and #662** | `manual` 16, `sights` 25, `flare` 16, `flare_terminals` 72. In Flare only the parts of the manual that go to the model change |
| **`calm_blood`, #635** | `settings` 14 new rows, `default.json` one line |
| **The end of a detached session, #637** | `session_ipc` 15, a new field |
| **Resuming, #648** | `split_views` 22, a new field in `.back` |
| **The color in Blood files, #649** | `colors` 2, `color_edits` 1, `viewports` 1, all from `samples/blood.txt` |
| **Ctrl-w Tab in frozen output, #653 and #654** | `terminal_windows` 3: `prefix_shows_its_keys`, `random_14`, `random_69` |
| **Without Codex, #632** | `guide_voices` 1 |

**New recordings:** 14 sessions of #655 in `lib` (`a_resumed_editor…`), about 93 of #638 and #639 in `editing`, and those listed under 0.18.0 below: `gv` after `gJ`, a macro with `J` and dot, Flare's joins and the five cases of #640.

**Everything else stays as it is.** What I found there:

- **`record-red --check` played all 3,633 old sessions with 0.18.1.** Apart from the version, the manuals and `calm_blood`, two in `lib` differ, both known: the number of commands in a palette with Helix (`later.tsv`), and `copy_on_select`, which that old recording doesn't name. `pictures`, `terminal_windows` and `flare_terminals` can't be played that way. Their own recorders ran instead.
- **The ten with an undo while typing** give the same in 0.18.1, both times. So `undo_while_typing.jsonl` stays as PR 56 brings it, and so does question 6.
- **Only `calm_blood` is no reason to record again.** It would rename the configuration in more than 3,000 rows without a new answer. So a recorder now leaves such a row as it is and says how many there were, and `record-red --check` plays it with red's default for the setting and says that too. With that, 3,095 of the 3,633 old sessions play the same in 0.18.1. The others are the ones with the version or the manuals, and `pictures`, `terminal_windows` and `flare_terminals`.
- **Many files have an older configuration than red's own:** without Ctrl-w, Ctrl-u, Ctrl-r and Ctrl-c in Insert mode, and Alt-d, Alt-g, Alt-u and Ctrl-w t in Normal mode. Everything else is the same. Their recorders name it now, as `older_config` in `tools/compare-keys`. Before, they took the one that most recordings have, and with that, 12 sessions in `completions` and 21 in `dialogs` got other answers without a change in red.
- **Tried with both changes:** 33 files of `record-dialogs`, `record-servers`, `record-editor-plugins`, `record-markdown`, `record-changes` and `record-flare` came out the same to the byte. In `copilot`, `flare`, `flare_terminals` and `terminal_windows` only the rows of the table changed. `rare` has one session (`composer`) with a configuration from before the last pin, and `dialogs` sometimes gets a session that the recorder left out before (`shortcuts_random_10`). Neither is needed.

**For whoever records:**

- **Not from Rex.** red takes Rex for a multiplexer, and there it numbers its pictures at random, so `pictures` is never the same twice. Over ssh, on the second Mac, that shouldn't happen (not tried).
- `record-as-keys --write` comes right after `record-red unicode lib editing`, in the same copy. Tried for `unicode`: 53 of 53.
- `editing` needs a quiet Mac: the git branch in the status line comes late in 2 to 5 sessions, others each time.

### 3. Claude Code's rules (D and E)

**In the port since the package before the pin** (question 9, "Claude Code's rules for `Bash`" above). So the recorder needs no patch for them any more, and the port takes red's own `AGENT_WORKFLOW.md`. The 320 conversations in `claude_sessions.jsonl` already have red's new request. With the pin, only the version changes in 53 of them.

**New:** 320 other conversations in `claude_answered_sessions.jsonl`, in which Claude Code may also answer that request. That moves the random steps, so 314 of the 320 take another course. They replace nothing, and the recorder writes both files. The port plays all of them the same.

**Mermaid and Helix between the two pins,** as work of their own, since both are in the port now:

- **Mermaid:** nothing changed in red.
- **Helix:** one change, #627 (4dc3eb854). Compiling a query for a language no longer counts against the time that a structural command may take, so the first one in a large language doesn't fail on a busy computer. The port had the same gap in `red/syntax/textobjects/felix/layers.blood`, and it's closed there. It was smaller than in red, because the port keeps one compiled query for the coloring and for Helix mode, and the coloring usually needs it first.

### 4. What goes with the pin

**More than the two exceptions.** Each of these is only there because the pin was older:

1. `red/editor/recordings/newer_rows.blood`, its test, its call in `suite.blood` and `red/fixtures/next/prefix_keys.jsonl`. In `tools/compare-terminals`: `with_newer_list`, `row_of`, `LIST_OF_KEYS` and `prefix_keys_screen.json`.
2. `NEWER_SETTINGS` in `red/config/recordings_tests.blood`.
3. Flare's "Codex was not found" in `red/providers/flare/recordings_tests.blood`.
4. The condition for Tab in `add_control_keys` (`red/editor/terminals/keys.blood`).
5. `red-removed.patch` in the recorder.
6. The entries "newer than the pin" in `PLAN.md`.

**The bundled files,** then `make-embed`:

| File | Against the port |
|---|---|
| `GETTING_STARTED.md` | True. It also names Revide, as before |
| `DETACH.md` | True once the message names `kill` |
| `SESSION_RECOVERY.md` | True |
| `AGENT_WORKFLOW.md` | True, with the rules |
| `CHANGELOG.md` | Red's own, taken as it is |
| `campaign.toml` | Three of six stories are true: crash (without the sentence on Revide), shared terminals, detached sessions. The folder listing is true after #649. The rules and Revide stay out |

`blood.scm` is a seventh. `default_config.toml` already has `calm_blood`.

### 5. What the user has to decide

1. **May the recordings of section 2 change,** each group in a commit of its own with its reason?
2. **The port's own headline and summary for "What's new",** because red's name Claude Code's rules and Revide. My proposal: "Your unsaved text comes back", and "After a crash, Red tells you about unsaved text. Agents see a terminal only when you share it, and detached sessions end in order."

**Decided on 2026-12-31:** yes to both (questions 10 and 11). The summary ends with "detached sessions end cleanly". Question 9 (D and E) is in the port before the pin.

### 6. The order

1. The tools read the version from one place (done, 6901ce42). Changes nothing else.
2. The five small pieces.
3. The pin, the recorder, the version and the texts.
4. The recordings, one commit for each reason, then the new ones. If the port differs in a new one: first Neovim, then Rust red, and the list goes to the user.
5. The big runs on the second Mac, after PR 56 and the selections.

## Red 0.18.1

**Released on 2026-12-30: tag `v0.18.1`, 624916cf1105fa60df03de9b2a464e29b9ca3895.** It's the next pin (the user's yes of 2026-12-28), as soon as Port core says so. Compared with what was read before, nothing changed:

- **Code:** that of 69f0af6e4 (#662). The one commit after it (#659) only changes the version, the changelog, the README and `release/campaign.toml`.
- **Claude Code's rules:** `src/claude` is the same as at ac77eb881, from which `newer-bash-rules` was recorded. So A to C are done.
- **vimlet** stays at 0.2.2.
- **Texts:** the same as in 62d0e1565, read once more, see below.

By Port catch-up on 2026-12-27 and 28: the commits after 0.18.0 up to 69f0af6e4, read in the code. "Tried" means the finished port 77acd65e and Rust red 0.18.0, each in a home of its own. No library changes, and vimlet stays.

| Commit | What | In the port |
|---|---|---|
| bbf764858 (#646), c9de53dd1 (#647) | CI and packages | Nothing to do |
| bf8d02c20 (#648) | After a crash, red says that `--resume` has text, and an empty or discarded session no longer hides it | **The same mistake,** tried. In `main` with the tenth package, see `tasks/unsaved-after-crash.md` |
| 9adf71fff (#649), 1st part | A folder listing stays stuck after `d` or `y` | **Repaired earlier.** Tried: 0.18.0 stays stuck, and no key got out. The port refuses the operator, and Escape always ends it. What's left: after `d`, then Enter, `-` or a click, the operator still waits and takes the next key. In red #649, too, only the refusal ends it |
| #649, 2nd part | `provide { app.Host }` gets its color in Blood files | To take over, one rule in `blood.scm`. Colors in the recordings may change |
| #649, 3rd part | "No definition found" also says what the language server complained about | **To port.** Small: the port already watches those lines in `red/lsp/client/stderr_watch.blood`, but only after the first edit |
| 6979b1759 (#637) | A detached session that ends takes its window along in order | Tried: after `:q`, the port's window ends with status 0. **To compare:** the last picture |
| 64f6b643b (#652) | `red --stop` waits until the session is really gone, and tells its windows | **The same mistake,** tried: right after `--stop`, `--detach` with the same name fails with "already running", and the window that was open ends with "Broken pipe". No text is lost by that |
| b8c1e59f8 (#651) | A message shares only the terminals that it names itself, and only once it's sent | On `mentions-as-red`, read against red |
| 8983d2414 (#650) | Claude Code's rules for `Bash` also hold in red's terminals | **To port,** see below |
| d9c5bcd40 (#653) | Ctrl-w Enter in every terminal of one's own | On `mentions-as-red` |
| #653 | A program's end is only reported after its last output | **Done** on `pin-red-0181`. In the port one thread reads and also notices the end, so it took a worker without any time for half a second right between the two. That can only happen on Linux: macOS keeps the program until its output is read, and in 150 runs with a worker that stands still, nothing came after the end. **Still to see once on Linux,** in the round of the pin. The window now asks the system, as red does, and looks again every 10 ms |
| #653 | Two gaps in the rules from #650 | Ported together with #650 |
| e03a7092 (#654) | The user's own Ctrl-w Enter and Ctrl-w Tab stay theirs in a terminal that isn't shared, and so does a prefix that means something else in Normal mode | In the ninth package (0eef93c0) |
| 2432fabb9 (#655) | A resumed editor no longer drops scratchpads that it never had open | **Never in the port.** Only #648 brought that mistake into red, and no release had it. `unsaved-after-crash` has the repaired form |
| 00ed41099 (#657), fefc084fe (#656) | Revide on Linux | Nothing to do |
| b4459e206 (#658) | Tests start their stand-in programs through a shell | Nothing to do |
| 80fc24c2a (#660) | One limit for all the work on a line with nested commands | Done on `newer-bash-rules`, see "What #660 and #661 change" |
| ac77eb881 (#661), 1st part | Claude Code's rules take `GIT` for `git`, and options before a subcommand and files inside a word lead to a question | Done on `newer-bash-rules`, see there |
| #661, 2nd part | `RM -f x` and `SUDO x` count as commands that can do harm, for Claude Code and for Codex | **The same mistake,** tried: in a terminal that the user handed over, the port asks before `rm -rf x`, but runs `RM -rf x` without a question. On a Mac both are the same program. It's in every package with terminals, and in red 0.18.0. Small: `destructive_word` in `red/terminal/approval/checks.blood`, with red's `fold_case`. In `main` with the tenth package |
| 69f0af6e4 (#662) | `red --stop` fails if unsaved text can't be saved, and the session goes on | **Repaired earlier,** in `main` with the tenth package (`stop-keeps-text`). What's left is in "What #662 does differently" |

**None of these repairs lost text or an ending red that the port has too,** except #648, which is in work.

### How big #650 is

- **Code:** `src/claude/rules.rs` has 770 lines and `rules_tests.rs` 613, both at d9c5bcd40. About 130 lines of `terminal.rs` change with it, and a few in `session.rs`. The rules read the line with the Bash grammar, which the port has for its colors.
- **The sentence** "Your Claude Code rules for Bash do not apply there." and the need to scroll to it go away again. So does the difference in `PLAN.md`.
- **Recordings:** at the start of each turn, red asks Claude Code for its settings. All 320 sessions in `claude_sessions.jsonl` send a message, so expect a change in all of them, and in one of the 27 in `claude_starts.jsonl`. The stand-in for Claude Code has to answer that question. `shared_terminals.jsonl` doesn't have the sentence.
- **It decides what an agent may run.** So red's tests come first, and somebody else reviews it.

### #650 in parts

| Part | Rust | Check | Before the pin? |
|---|---|---|---|
| A. Compare a pattern with a command, and read the rules and hooks from Claude Code's answer | `matches` to `overlap`, `from_settings` | 3,000 pairs of a pattern and a text, and the settings of C | **Yes, done** |
| B. Find every command in a line, also behind `sudo`, in `$(…)` or `sh -c` | `Line` | 4,943 lines with their commands, words, folders and variables | **Yes, done** |
| C. The verdict, with files, folders and links | `check` | 7,380 verdicts under 82 settings, and all 13 tests of `rules_tests.rs` | **Yes, done** |
| D. Refuse, ask each time or run in a terminal, and look at the folder of a terminal that was handed over | `terminal.rs` | red's tests there, new sessions | No, it needs E |
| E. Ask Claude Code for its settings at each turn | `session.rs` | `claude_sessions.jsonl` and `claude_starts.jsonl` | No, all 320 sessions change |

A to C are on `claude-bash-rules` (e26d4132), written by Port catch-up, in `red/providers/claude/rules/`. **Nothing in red calls them yet.** Port core compared them with `rules.rs` function by function, and a separate Claude compared about 126,500 results with red's own code. Their five findings are handled in e26d4132. Run again after that, 117,267 of these results had no wrong one.

**No model outside of Claude has read this part.** OpenAI's filter refused the job for Ada as a possible security risk on 2026-12-28, and it isn't sent again. **The user should know that before D and E connect it to anything,** because it decides what an agent may run.

**In two places the port is stricter than red, on purpose,** and asks:

- A path that is there but can't be followed or looked up, such as a chain of links that is too long. The test for a name that isn't valid UTF-8 needs Linux and hasn't run yet. It goes with the next Linux run that takes place anyway.
- A line that reads itself again and again. In red's `main` that takes exponential time (`BUGS.md` on `claude-bash-rules`).

 `tools/recorder/record-claude-rules` makes the recording from b4459e206 and has a pin of its own. The 13 lines that are built to take long need 0.4 s together, as in Rust.

**For D and E, from Port core's review:** `check` asks the disk for up to 1,000 words in up to nine folders, and lists folders. In a folder with 100,000 files or on a network drive that can take noticeably long. So it must not run in the editor's main loop, but where the agent's request is handled, and the user can cancel meanwhile (improvement 3). It needs a test that keys still work during a slow check.

### What #660 and #661 change

Compared by Port catch-up on 2026-12-28 with red's own `rules.rs` from both commits in a small program, not in the editor.

- **The recording:** with the same inputs, 41 of 4,943 lines are now "unclear", and 20 of 7,380 verdicts change, all from "clear" to "can't tell". All 3,000 patterns stay the same. So `recorded.jsonl` changes in existing rows, which needs the user's yes and a commit of its own. The new lines in red's tests also change the inputs that are made from them.
- **The limit:** all the work on a line, 1 MB, with 8 bytes per node and 64 per read. What runs inside a command gets half of it, so red still sees a forbidden command after a nested one. `MAX_COMMANDS` goes. In the port this replaces `MAX_READ_AGAIN` (256 KB), and with it the second of its two differences above. Red now needs less than 0.01 s for 40 nested `eval`.
- **Capital letters:** only in a command's name (`name_length`, `same`), not in what follows it, nor in `X=1`. `Rscript` stays its own program, because the shell's `r` only counts as a small letter. `ſ` and similar letters are folded, and a name outside ASCII is always a doubt.
- **Options before a subcommand:** `git -C folder push x` is "can't tell" (`may_match_without_options`).
- **Files inside a word:** `dd if=one`, `grep -fone x`, `--file=one`, `curl -d @one` and `HEAD:one` are "can't tell" (`values`).
- **Still "clear" in red:** `grep -r x`, `git grep x`, `tar cf - sub`, `perl -e`, `python3 -c` and `awk` with a command inside, `PROMPT_COMMAND='git push x'` and `GIT_PAGER='git push x' git log`. Red's manual now says that a rule can't see which files a program opens that the line doesn't name. The port follows red. These verdicts belong into `recorded.jsonl`, too.

**Done, and in `main` with the twelfth package** (dc03138a, on top of `destructive-capitals`). The recording is from ac77eb881, in a commit of its own (0d59621a) with every changed row. It also has how much work red needs for each of 6,017 lines, and the port needs exactly the same. Three more rounds with other random inputs had no difference either. When 0.18.1 is out, compare its `rules.rs` with ac77eb881 once more. If it's the same file, nothing is left to do for A to C.

### Texts of 0.18.1

- **Six bundled files change** from the pin to 0.18.1, two more than with 0.18.0: `manual/DETACH.md` (#652) and `manual/SESSION_RECOVERY.md` (#648). Copy all six from the release and run `make-embed`.
- **`DETACH.md` has one more paragraph** since #662, about a session that can't be stopped. It's true for the port once the message names `kill`, see below.
- **"What's new" has six stories, and other ones than 0.18.0.** There's no Mermaid story any more, so that question to the user is gone. Each one against the port:

| Story | In the port |
|---|---|
| Claude Code's rules (#650, #653, #660, #661) | True since D and E are in the port |
| Unsaved text after a crash (#648, #655) | True, except for the sentence about `revide --resume` |
| Revide on Linux (#657) | Leave it out, there's no Revide |
| The folder listing (#649) | The first half is true. The second, the language server's problem after "No definition found", **has to be ported first** |
| When the agent sees a terminal (#651, #653, #654) | True. The key Ctrl-w Tab in frozen output comes with the pin, but the story doesn't mention that |
| Detached sessions (#637, #652, #662) | True |

- **The headline and the summary, too:** "Your rules apply, and your unsaved text comes back" and "Claude Code now follows your Bash rules in Red's terminals too" are only true with D and E, and the summary also names Revide. If the port shows them, it needs its own.
- What's left out goes into `PLAN.md` (Port core, 2026-12-28).

### What #662 does differently

Merged on 2026-12-28 as 69f0af6e4 and in 0.18.1. Read against `main` at e703b840, nothing tried. Both refuse in the same case: there's unsaved text, and it can't be written for `--resume`. After a yes, neither lets anything change the text any more.

- **The message, to change with the pin.** Red's says: "the session was not stopped, because its unsaved text can't be kept for `red --resume`: REASON. Fix that and try again, or attach and save the text somewhere else. To end the session without the text, run `kill PID`". The port's names the texts, but no `kill`. The new `DETACH.md` says that the message names the command, so that sentence would be wrong for the port. I'd take red's message and keep the names of the texts in it. The command itself works in the port: the owner of a detached session ends at once then (`PLAN.md`, "Ending from outside"; only a red with a window of its own saves first). Its language servers and plugins' programs aren't stopped in order by that, so try that once when the message changes.
- **When a snapshot is written:** red always tries one before it answers. The port doesn't need to if its journal has everything, so it also stops on a full disk if no text is lost by that. This stays, and is a line for `PLAN.md`.
- **An empty text without a name** that was changed doesn't count for red. `unsaved_texts` in `red/editor/session/before_stop.blood` counts it, so the port can refuse although nothing would be lost. Small, to port with the pin.
- **How long the client waits:** red's up to 15 seconds for the answer, the port's 10.
- **`HeadlessClient.stop`** passes red's reason on. The port's says "unexpected stop response" with the whole answer in it. `red --stop` doesn't use it.

With the pin, the entry "`red --stop` refuses if unsaved text would be lost" in `PLAN.md` goes, except for the second point.

**A to C are in `main`** with the tenth package. Nothing calls them yet. Their changes from #660 and #661 are on `newer-bash-rules`.

With D and E, the sentence "Your Claude Code rules for Bash do not apply there." goes, and so does the difference in `PLAN.md`.

### The recorder with b4459e206

**It builds,** with and without `terminal`, with at most 6.5 GB, in a folder of its own (`.jobs/pin-018/.rust/at-654`). On top of the three changes for 0.18.0, `tools/recorder/copy-terminals` needs other counts for `session.rs`: `now=7, elapsed=3` instead of 8 and 4, because #653 reads the clock once and passes it on. At e03a7092 it recorded all 145 sessions of the terminals twice, the same both times. Nothing has been recorded at b4459e206 yet.

### Also for the pin's branch

Sent by Port agents on 2026-12-28:

- **`empty_home` in `tools/crash-red`** writes `last_seen_version` 0.17.0 into `preferences.json`. With a newer red the release notes then cover the screen. All nine scenes of `compare-terminals` differed because of that. It belongs to the tools that read the version from one place.
- **Two exceptions go,** and both fail by themselves with the new pin: `red/editor/recordings/newer_rows.blood` with its test, its call in `suite.blood` and `red/fixtures/next/prefix_keys.jsonl`, and in `tools/compare-terminals` `with_newer_list`, `row_of` and `LIST_OF_KEYS` with `red/fixtures/next/prefix_keys_screen.json`. They're on `list-of-prefix-keys-2` (ceca6f5f). The recording `prefix_shows_its_keys` has to be made again then.
- **Ctrl-w Tab in frozen output:** the condition for Tab in `add_control_keys` goes, see "For the next pin" in `PLAN.md`.

### What a user of 0.18.1 has and the port doesn't

As of 69f0af6e4, compared with `main` at e703b840. The list for 0.18.0 above still holds, except for Flare and the two sentences, which `main` has. New since then:

- **Claude Code's rules for Bash in red's terminals** (#650). `claude-bash-rules` has the check itself, but nothing calls it. Until D and E are there, the port asks before every new command, as 0.18.0 does, and says that the rules don't apply.
- **The reason after "No definition found"** (#649).
- **The color of `provide { app.Host }`** in Blood files (#649).
- **Ctrl-w Tab in the frozen output** of a terminal of one's own (#653). It comes with the pin.

### After 0.18.1, ahead of the next pin

- **#673 (51d669179) is Port agents' work,** on `later-edits`, for the twenty-first package. Don't port it again with the next pin. Its five repairs: reverting a step with several Backspaces, or one that deletes and types at the same place; an agent's inline change while text is being typed is a step of its own; `.` after the answer to `:s///c`; Enter edits only what it changes, so a snippet keeps its places; and Ctrl-U and Ctrl-W after a key to another file, where the port has a repair of its own that red's tests are played against. #678 (marks after undo) isn't part of it.

### 0.18.0 or 0.18.1 as the next pin?

**Decided by the user on 2026-12-28: 0.18.1, if it's out by the time the ninth package is done. Otherwise 0.18.0, without waiting.** The reasons:

- The recordings would only change once. With 0.18.0 first, all 320 sessions with Claude Code change again a little later.
- 0.18.0 has mistakes that the port should never copy: the stuck listing, and text that's hidden after a crash. With 0.18.1 they aren't differences any more.
- What's prepared for 0.18.0 stays useful: 0.18.1 changes no library. The recorder needs one more trial.
- Against it: the rest of #650 has to be ported first, or be listed as missing.
