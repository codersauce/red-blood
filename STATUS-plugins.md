# The third port session: phase 7, "Plugins"

On branch `phase-7` in `~/code/red-port.plugins`. The first session owns `STATUS.md`, `main` and all merges. Last updated 2026-12-24.

**Ready to merge:** PR #2, once its run passes. It brings panels, trees, workspaces and dialogs of plugins, their requests for files, searches and Git, `red plugin test` and `try`, packages that load at startup, plugins that are programs of their own, keys that wait for them, and two fixes for detached sessions.

- **It fixes five of the seven tests that fail on `main`:** the four in `red/plugin` that need the plugin editor, and the one about ages. The two in `red/system/children` that only fail on Linux stay, Port syntax has their fix.
- **On this Mac,** on top of `main` at e8b910ff: check, lint, the release build, `tools/check-editor`, `tools/check-sessions` and all 115 tests of `red/editor/plugins` pass. Seven of the nine tests that replay recordings ran into their time limit at a load of 50 to 90. No recorded screen differed, and the PR's run repeats them.

**Merged into `main`:** dc778f0. The program loads plugins, and they change text, draw over it, keep their data and get time to finish.

**Now:** the screens of the package manager, on the branch `phase-7-packages` until `phase-7` is merged. 15 of their 47 recordings pass so far. Many of the others reload the languages at the end, which comes with the second session's `phase-6-reload`. Until then such a change says that the reload failed.

**Next:** the package manager's reload of languages once `phase-6-reload` is on `main`, then what plugins ask of language servers.

## Files I'm changing

Before each area I read the same list at the top of `STATUS.md` and `STATUS-syntax.md`.

- `red/plugin/`, `pkg/lua`, and `red/assets/lua_catalog.blood`
- `tools/recorder/red_parts/plugins.rs` and `plugins/` (new), their lines in `red_parts/mod.rs`, the plugin host's lines in `red.patch`, and `red-panels.patch` (new) with its lines in `setup` and `save-patch`. Also `tools/recorder/record-parts` (`RED_QUICK=1` records with a faster build, and an interrupted run cleans up)
- `red/ui/markdown/` and `red/ui/text_link.blood` (new), agreed with the second session, which builds hover and completion on them. Also their recorder, `tools/recorder/red_parts/rendered.rs`
- `pkg/unicode` (new: `words.blood`, its tables and recordings), `tools/recorder/crates` and `record-crates`
- In `red/text/buffer/names.blood` only `lowercase_name`, which is public now
- `red/cli/plugins.blood`, `red/system/executable.blood` (new), and a few lines in `red/cli.blood` and `red/utilities.blood`: the commands for writing plugins (agreed with the second session).
- `tools/recorder/`: new are `editor_plugins.rs`, `record-editor-plugins` and `plugins/`. A few lines each in `red.rs`, `replay.rs`, `record-red`, `setup` and `red.patch`
- **In `red/editor`** new files in `plugins/`, and `state/plugins.blood`. **A few lines each that connect them,** after the signatures are there: `state/{editor,later}.blood`, `construct.blood`, `events/{changes,finish,runtime,process,batches}.blood`, `documents/{changes,buffers}.blood`, `actions/{dispatch,search}.blood`, `prompt/commands.blood`, `save/write.blood`, `file_watch/conflicts.blood`, `edit_history.blood`, `service_background.blood`, `rendering/{content,gutter,overlays,window_bar,frame}.blood`, `mouse/gestures.blood`, `run_loop.blood`, `recordings/{read,play}.blood`, and `red/program.blood`
- **Also in `red/editor`, a few lines each:** `diagnostics/draw.blood`, `notifications/persistent.blood`, `keyboard_shortcuts.blood`, `prompt/{command_line,completion}.blood`, `actions/{execute,pickers,files}.blood`, `input/{key_actions,enter_mode}.blood`, `file_vim/apply.blood`, `geometry/window_layout.blood`, `state/{documents,services}.blood`, `rendering/motion.blood`, `recordings/{state,compare,editor,suite,cli,choose,disk}.blood`, `search/substitute_tests.blood`
- `tools/test-parts` (new)
- **Loading plugins in the program,** agreed with the first session: `run_loop.blood`, `events/batches.blood`, `state/{picker_driver,children}.blood`, their tests, and a check in `tools/check-editor`
- For the theme browser: `theme_browser.blood` and its tests, `events/appearance.blood`, `state/pickers.blood`, the few lines that tell plugins about it
- **Connecting panels and workspaces:** `panes/`, `geometry/window_layout.blood`, `windows.blood`, `state/{screen,later,services}.blood`, `actions/{windows,dispatch,app,pickers}.blood`, `events/{runtime,process,finish}.blood`, `mouse/gestures.blood`, `rendering/{frame,cursor,motion}.blood`, `themes.blood`, `session/{restore,snapshot,workspace_session}.blood`, `keyboard_shortcuts.blood`, `run_loop.blood`, `recordings/play.blood`. In many other files only the services at the head of a function change, because another layout can wrap a panel's text again. Also `red/onboarding/preferences/storage.blood`
- **For the dialogs of plugins:** `plugins/dialogs.blood` (new), `state/pickers.blood`, and `red/ui/file_picker/replayed.blood` (new, only for replays)
- `red/syntax/live.blood`: a new call `share_languages`, so that panels color code with the languages that are loaded
- `prompt/ex_commands.blood` for `:panel-layout-reset`, `state/sessions.blood` and `session/` for the panels in a saved session
- **For files, searches and Git:** `state/{children,services,documents}.blood`, `run_loop.blood`, `interactive_turns.blood` (one line less), `documents/open.blood`, `save/write.blood`, `directory/{git_status,listing,watchers}.blood`, `workspace_search.blood` and its tests, `search/pattern.blood`. Outside of the editor `red/search/{pattern,refusals}.blood`, `red/text/buffer/{buffer,directory}.blood`, `red/system/workspace_paths/{cache,discover}.blood`, one service in `red/program.blood`, `tools/recorder/record-crates`
- **For programs of plugins, packages and detached sessions:** new are `plugins/{program_requests,waiting}.blood`, `plugin_recordings/asker.blood`, `red/startup_packages.blood` and `red/plugin/runtime/companions.blood`. A few lines each in `red/startup.blood`, `rendering/statusline/{bar,segment}.blood`, `edit/system_clipboard.blood`, `documents/buffers.blood`, `detached/{core,turn}.blood`, `turn.blood`, `interactive_turns.blood`, `run_loop.blood`, `state/{input,paint_trace}.blood`, `input/{key_actions,macro_play}.blood`, `repeat/replay.blood`, `file_vim/apply.blood`, `prompt/commands.blood`, `events/process.blood`, `red/program_sessions.blood`, `tools/check-sessions`, `tools/check-editor` and `tools/recorder/red.rs`
- **For the package manager, on `phase-7-packages`:** new are `red/editor/{plugin_manager,package_actions,pack_tools}/`. A few lines each in `actions/dispatch.blood`, `prompt/ex_commands.blood` (`:plugins`, `:LspSetup`, `:LspStatus`, `:LspInstall`, `:LspUpdate`), `state/editor.blood`, `plugins/{work,commands,background,notices}.blood`, `plugin_recordings/player.blood` and `recordings/suite.blood`. Also `tools/recorder/record-packages` and `red/fixtures/plugins/packages.jsonl`
- Not yet: calls to language servers

The fourth session, `phase-10` in `/Users/fcoury/code/red-port.agents`, writes `red/agent` and `red/providers`. I read its list in `STATUS-agents.md` too. Agents' calls and events are its area.

## For the other sessions

- **First:** a833daf2 fixes two bugs of detached sessions. Panels of plugins stayed blank there, and calls for files got no answer. For that I changed `detached/{core,turn}.blood`, `turn.blood` and `red/program_sessions.blood`. `tools/check-sessions` has a new check for it, which also passes with Rust red.
- **First:** `tools/recorder/setup` has to run once after the merge, because the recorder changed.
- **Second:** `setup_language_server` in `pack_tools/setup.blood` is what your hint can call. `reload_package_languages` in `pack_tools/dialogs.blood` waits for your `reload_languages`.
- **Second:** `Later.WorkspaceIndex` in `red/config/later.blood` has no use any more.
- **Fourth:** ead55ffe is on `main`, so the recording `paths` counts again, and all 10 sessions of `files` are compared.

## For the morning

- **363 of Git's file monitors run on this Mac and use 1.9 GB of memory.** Your Git settings switch them on for every repository, and each one keeps running until its folder is deleted. Most belong to repositories and worktrees in `~/code`, a few to temporary folders of Claude sessions. I didn't stop any. `git fsmonitor--daemon stop` in a repository ends its monitor.

- **red 0.17.0 can crash:** dock the conversation with an agent at the bottom, focus its messages, hide it and show it again. Confirmed in the installed version with a small plugin, at the top of `BUGS.md`. Until it's fixed, keep that pane on the side.
- **red 0.17.0 can throw away an unsaved file:** open a commit message in the Git plugin, close it with `:bd!`, change another file, then run "Cancel Git message". At the top of `BUGS.md`. Rust red closes the unsaved file when a plugin asks for its number, that's confirmed. I haven't tried the whole way through the Git plugin.
- **A plugin that undoes its own edit while you type can delete the wrong text** in red 0.17.0. None of the bundled plugins does it by itself. At the top of `BUGS.md`.

## Decided overnight

On 2026-12-24 the user let me decide some things alone until morning. Each one is listed here with its reason and commit.

- **`red.buffers.close_scratch` only closes buffers that a plugin opened.** Rust red closes whatever has that number, also your unsaved file. No recording shows the difference. Commit d226ecd.
- **Timers of plugins wait until a long counted mapping ends.** Rust red runs them in between, about every 50 ms. In the port they'd need the plugin host inside of the editor, which improvement 7 rules out. Macros do run them in between. Nothing gets lost, only later. Commit 8cb3169.
- **A plugin can't undo an older edit while you're typing.** Rust red deletes the wrong text there, and `u` can't bring it back (`BUGS.md`). The port refuses. No recording shows the difference.
- **The editor gets a plugin's call as it was read.** Rust red copies most of its 149 calls into a second list of 135 requests. Improvement 20 wants each call described once, so `PluginRequest` now holds the call itself. Plugins notice nothing. Commit 6bc4ea3.
- **Showing a panel again won't crash the port.** Rust red draws the panel with an endless width there and ends. The port uses the real width. The recording leaves this case out, and the code comes with the panels.
- **I corrected my own recording of file operations.** It contained the path of this Mac's temporary folder. No answer of Rust red changed. Commit 5c4e045.
- **I corrected my recording of panels.** The rows that my test plugin sent lacked a field that Rust red requires, so it stopped the plugin, and 29 of 59 sessions showed nothing of the panel afterwards. Ada noticed. The other 30 sessions are unchanged, three now show such a refusal on purpose, and one is about `:panel-layout-reset`. The recorder now rejects a session whose plugin stops unexpectedly. No code used the old recording yet.
- **I corrected my recording of workspaces.** It labeled the metadata lines of a diff wrongly, so no recording showed `M` folding them. The keys and clicks are the same. No code used the old recording yet. Commit cb10785.
- **I corrected my recording of loading and unloading plugins.** Rust red lists the open dialogs of a broken plugin in a random order. The recorder sorts them now, which changed one line. The port lists them oldest first. Commit 73253ac.
- **I build the Markdown view (`red/ui/markdown`),** which the plan has in phase 6, because panels need it first. Agreed with the second session.

- **`red.color.is_light("#€€")` won't end the port.** Rust red cuts such a text in the middle of a character and ends. The port answers as for any text that isn't a color.
- **Clicks in a conversation will hit what's drawn.** Improvement 24 asks for that. Rust red counts differently when a row of shortcuts, the session picker or a preview is on the screen. A click on a margin, a divider or the row of hints still focuses the pane, as in red. The recordings showed the old places, so `tools/recorder/red-panels.patch` corrects the recorder's copy of red, as the patch for the scroll margins does. No key, size or setting in the walks changed, and 28 of 97 lines of the recording did (the commit message says 27). In line 18 two clicks, steps 56 and 58, also landed in other places, because the recorder picks its targets from what a click finds on the screen. The patch follows Rust red's own drawing code. The port failed some of these lines before, so the adviser looked at it: it can stay. Commit b23b282.
- **Code keeps its colors when a picker closes.** Rust red forgets them for the conversation behind the picker, because it swaps the text but not the colors. Improvement 24 asks for one view that's swapped as a whole, which fixes it.

- **I corrected five translated tests of the registry.** Rust's versions use Husk plugins. We had turned them into Lua and still expected what red does with Husk. The recordings show what it does with Lua plugins in the same cases. Commit e299cfe.
- **On a Linux disk, 35 of the 866 recorded file operations are left out of the comparison,** along with the sizes of folders. They use names that differ only by case, such as `a.txt` and `A.TXT`, and on the Mac that made the recordings those are the same file. A test keeps count of them, and on a Mac everything is still compared. Commit 77172a6 had 26 of them, the Linux run showed the other nine.

- **`red plugin check` and failing plugins show Lua's own traceback.** I first added the line that Rust red has at its top as fixed text. That was wrong for some errors, because Lua names it after what failed. A plugin's entry now runs under an error handler, as in Rust red. 125 more recorded commands show it, in two added lines. No recorded line changed. Commits f3f8470 and 9c1cca6.

- **The history of edits in the recording `edits` has the fixed date now.** The user agreed. Only three texts changed, from "356d ago" to "just now". Commit 0382e4a.
- **The spinner in the recording `conversation` has the recorder's clock now.** The user agreed. Rust red read the real clock there, so after 200 ms the recording still showed the first picture. One row in one step changed, step 23. All other sessions are the same to the byte. Commit b1ab4ed4.
- **I corrected my recording of a program's storage.** It couldn't show that a plugin removed something. One step changed, in the session `storage`. Commit dfb0c74e.

## Questions for you

- **A leftover in the jail:** a stopped job left the folder `worktrees/red-port.plugins-registry-rpc` there, and `codex-job clean` doesn't see it any more. It only takes space. I renamed the task instead of going around the script.

## Where it stands

| Area | Recorded | Signatures | Tests | Code |
|---|---|---|---|---|
| A. Host calls | 17,630 calls | done | done | done, all calls pass |
| B. The Lua host | with D | done | done | done |
| C. Sources, metadata | Rust's tests | done | done | done |
| D. Registry | 120 walks | done | done | done |
| E. Small models, tree | walks | done | done | done |
| F. File operations | 866 operations | done | done | done |
| G. Programs | Rust's tests | done | done | done |
| I. Panels | 96 walks | done | done | done, all walks pass |
| Markdown view and links in text | 4,064 links, 2,009 renderings | done | done | done, all renderings pass |
| J. Workspaces | 48 walks | done | done | done, all walks pass |
| H. JSON-RPC plugins | 2,235 requests | done | done | done |
| K. Tools for authors | 2,142 commands | done | done | done, all commands pass |
| Bundled plugins | Rust's tests | - | done | all 96 tests pass, 20 of them with a real Git |

- `RED_ONLY=plugins tools/recorder/record-parts` records all seven fixtures again. A run with the release build and two with the quick one gave the same files.
- Full checks on a05ddaf, on top of `main` at fa739a3, on macOS and Linux: check, lint and build pass, and 2,870 of 2,876 tests in `red` (one more only runs on Linux). In `red/plugin` 668 of 672 pass. The other four run `red plugin test` or `try` and need the editor without a screen. In `red/editor` two tests count the recordings and don't know the new ones of dialogs and the prompt yet. The same recordings stop `tools/play-recordings` at 41 of 348, on `main` as well, because their code is being written. All other packages pass.
- **What the editor has to do for panels:** measure the time of `panel:paint` around drawing, as `editor.rs` does with the others. The panels have no access to its trace.
- **Not recorded:** a plugin whose state can't be exported after it changed its own tables, and copied files' times and attributes. Folders with names that aren't UTF-8 can't be deleted with their contents, and modules behind links with such names are refused.

## The split

Everything in the first table works without `red/editor`. "Needs" names areas of this table.

| Area | Rust | Blood | Improvements | Needs |
|---|---|---|---|---|
| A. Host calls | `runtime.rs` 1105 to 2560 and 3405 to 3560, `host.rs` | `red/plugin/calls/`, `red/plugin/host/` | 20 | the models of E, as types |
| B. The Lua host | `lua/mod.rs`, `command.rs`, `resources.rs`, `value.rs`, `agent.rs`, `runtime.rs` 586 to 1105, 2850 to 3300 and 3664 to 4500 | `red/plugin/lua/`, `red/plugin/runtime/`, `red/plugin/registry/record` | 20, 21, 23 | A |
| C. Source files and modules | `source.rs`, `lua/source.rs`, `metadata.rs`, `lua_bundle.rs` | the same names | - | - |
| D. Registry for Lua plugins | `registry.rs` without JSON-RPC | `red/plugin/registry/` | 21 | B, C |
| E. Small models | `decoration`, `gutter`, `overlay`, `window_bar`, `document`, `document_symbols`, `timer_stats`, `tree` | the same names | - | - |
| F. File operations | `filesystem.rs` | `red/plugin/filesystem/` | - | - |
| G. Programs of plugins | `process.rs`, `companion.rs` | `red/plugin/process/`, `companion` | 3 | - |
| H. JSON-RPC plugins | `rpc.rs`, and their parts of `registry.rs` | `red/plugin/rpc/`, `red/plugin/registry/rpc_*` | 3, 5, 21, 22 | D |
| I. Panels | `panel.rs` | `red/plugin/panel/` | 24, 28 | E |
| J. Workspaces | `workspace.rs`, `workspace/` | `red/plugin/workspace/` | 6, 13 | - |
| K. Tools for authors | `lua_catalog.rs`, `lua/check.rs`, `author/` without the test runner | `red/assets/lua_catalog`, `red/plugin/lua/check`, `red/plugin/author/` | 20 | A, B |

**For the start of the editor:** `Runtime.set_logger` has to get a shared handle of red's log before the first plugin loads. Without it, what plugins write to the log is dropped.

**Later, because it needs `red/editor`:** carrying out requests (`red/editor/plugin_requests/`), drawing in the window, keys and mouse, the snapshots for improvement 23, `package_actions`, `plugin_status`, `rpc_commands`, `surfaces`, `red plugin test`, and the hook-up at startup.

**Phase 10:** what the 25 calls and 22 events of agents do. Their calls are read here already, because `calls/table` lists all 149.

### Order of work

1. Recordings of A: every call with missing, empty, wrong and extra arguments, through real Lua code. Then the signatures for A, B and D together (Ada), because improvements 20 and 21 decide who owns what.
2. Next to that, what depends on nothing: C, E, F, G and J, each with its recordings and signatures first.
3. The code of A, then B and D. The 12 bundled plugins get loaded and driven here, against Rust red's requests.
4. I, the biggest area with 8,200 lines, in about eight jobs. Then H and K.
