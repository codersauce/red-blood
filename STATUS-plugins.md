# The third port session: phase 7, "Plugins"

On branch `phase-7-programs` in `~/code/red-port.plugins`. The first session owns `STATUS.md`, `main` and all merges. Last updated 2026-12-25.

**Ready to merge:** `phase-7-programs`. The PR comes once the first session has pushed `main`, and then counts once its CI run is green. It has `main` at 410e94ae and `audit-core-4` at 3d9474af. On this Mac check, lint, the tests of the changed packages, `check-editor`, `check-sessions` and all 357 plugin sessions pass. It brings:

- **The review of how red handles requests from program plugins,** by a Claude agent that hadn't seen the code. Of its eight findings six are repaired: two crashes from huge numbers, typing that froze while large answers came in, programs that went on after a closed window, and missing limits. One is the same in Rust red on purpose (companions get red's whole environment, improvement 3), and stored values are Port catch-up's.
- **Red ends in order after `kill`, a hangup or a closed window,** with a second review by Ada and its repairs.
- **101 recorded cases of programs that go wrong:** 54 calls to the companion of a package, and 47 programs that a plugin starts itself. They showed four small mistakes in the errors of the port, now repaired. Three calls to companions differ on purpose, see "Decided overnight".

**Merged into `main`:**

- **PR #12** (9cac8209): what `red --resume` gives back to plugins (B28), and the four scenes for improvement 22.
- **PR #8** (9c435c9c): the screens of the package manager and of the language tools, what plugins ask of language servers, `:plugin-status`, and the mode and cursor that plugins hear of after `o` and `O`. All 47 + 24 + 8 new recorded sessions match Rust red, with one exception for the system's own words, see "Decided overnight".
- **PR #2** (5ead1e21), all of `phase-7`: panels, trees, workspaces and dialogs of plugins, files, searches and Git, `red plugin test` and `try`, packages that load at startup, plugins that are programs of their own, and keys that wait for them.

**With Port catch-up:** B27, B1, B24, B32, the plugin half of B23, and removing `Later.Plugins`. **With the fourth session:** agents' calls and events.

## Files I'm changing

Before each area I read the same list at the top of `STATUS.md` and `STATUS-syntax.md`. Everything from PR #8 is on `main`, so its files are free again.

- **`red/editor`:** `plugins/{program_limits,program_requests,notices,lifecycle}.blood`, `run_loop.blood` (`run_with_programs`), `interactive_turns.blood` (two lines), `session/snapshot.blood` (`finish_session_writes`)
- **Elsewhere:** `red/plugin/{companion,process,rpc,panel,workspace}`, `red/program.blood`, `red/program_signals.blood` (new), `red/program_sessions.blood`, `red/onboarding/preferences/storage.blood` (`plugin_storage_bytes`), `tools/check-editor`, `tools/recorder/red_parts/plugins`

The fourth session, `phase-10` in `/Users/fcoury/code/red-port.agents`, writes `red/agent` and `red/providers`. I read its list in `STATUS-agents.md` too. Agents' calls and events are its area.

## For the other sessions

- **All, about signals on Linux:** the kernel gives a signal to any thread that doesn't block it, and Blood's `Signals.open` only blocks it on the thread that opens the watcher. Another thread then ends red at once, with its programs still running. So `run_until_asked` in `red/program.blood` blocks the watched signals before any other thread starts (`hold_signals` in `red/program_signals.blood`), and `end_by_signal` unblocks them again. Whoever watches another signal has to add it there. macOS doesn't need it.
- **Second:** the port opens native grammars with `RTLD_NOW`, Rust red with `RTLD_LAZY` (seen in `native_install`). A grammar that lacks a function is refused at once here, and in Rust red only fails when the function is called.
- **Fourth:** `state/pickers.blood` and `plugins/{dialogs,requests}.blood` are yours for the composer.

## For the morning

- **A damaged package stops red 0.17.0 from starting,** also `red --resume`, and even if the package is disabled. `red plugin remove ID` helps. At the top of `BUGS.md`, confirmed with your installed version.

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

- **If a package changes while you decide about it, the port asks again or refuses.** Rust red approves or removes whatever is there by then, without a word (`BUGS.md`). Ada found it in the review. No recording shows the difference, because it takes a second editor. Commit 671062ce.

- **Plugins hear when the window scrolls sideways.** Rust red never tells them, because it only draws after the event (`BUGS.md`). It's what the event is for, and following Rust red would leave plugins with a wrong column. The recording that showed it plays with wrapped lines now, and a test of the port covers this case.

- **In step 7 of the recorded session `native_install`, the system's own words aren't compared.** red tries to load a grammar there that isn't a library, and macOS and Linux explain that differently. A replay has no real file there either. Everything around the explanation still has to match, in the error and in the message, and there has to be one. The recording is unchanged, and a test checks that no other step gets the exception. The coordinating session decided this on 2026-12-24, and you can overrule it. Commit 795cefed.

- **Red ends in order after `kill`, a hangup or a closed window.** Rust red ends at once and loses the last words, and in the port programs of plugins would have stayed. Red gets five seconds, then the signal ends it. After `nohup` a hangup stays ignored. Agreed with the first session. Commits 5b1a7fbd and the one after a8e9086b.
- **Limits for broken plugins:** 100 documents without a name, 8 MB of stored values, 64 messages per plugin, and 16 MB of progress reports of a companion. Without them such a plugin can use up the memory. Commit 5b1a7fbd.
- **Large messages of programs are decoded outside the main thread.** Before, typing could freeze for more than 15 seconds while a plugin sent large answers, now a letter takes up to 0.05. Commit 286ec4a5.
- **What a companion says without being asked isn't the next answer,** and one that closed its output starts again. Rust red hands over the wrong answer or fails the call. The three recorded cases are named in the test. Commit a8e9086b.

**Known and left as it was before** (from Ada's review of the endings): if red gets a `kill` while it's still repeating the journal after `--resume` and hangs for five seconds, the next `--resume` shows the older snapshot and puts the journal aside in `failed-journals`. And a `kill` in the middle of writing a file that must be overwritten in place can leave it cut off, if the write takes longer than five seconds.

**If red itself is stuck, its programs can stay:** when red can't end within the five seconds after a `kill` or a closed window, for example because a disk doesn't answer, the signal ends it before it has stopped the programs of its plugins. The text is saved before that.

**A harmless difference in one message:** if a program plugin sends more than 8 MB in one message, the port stops it like Rust red, but may add what the program then wrote to its error output, such as a Python traceback about the closed pipe.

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
| G. Programs | Rust's tests, 101 cases that go wrong | done | done | done |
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
