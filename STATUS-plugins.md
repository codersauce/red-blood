# The third port session: phase 7, "Plugins"

On branch `phase-7` in `~/code/red-port.plugins`. The first session owns `STATUS.md`, `main`, all merges and pushes. Last updated 2026-12-24, in the night.

**Ready to merge:** nothing yet.

## Files I'm changing

Before each area I read the same list at the top of `STATUS.md` and `STATUS-syntax.md`.

- `red/plugin/`, except `package/` and `catalog.blood`, which are finished
- `tools/recorder/red_parts/plugins.rs` and `plugins/` (new), their lines in `red_parts/mod.rs`, and the plugin host's lines in `red.patch`. Also `tools/recorder/record-parts` (`RED_QUICK=1` records with a faster build, and an interrupted run cleans up)
- `red/ui/markdown/` and `red/ui/text_link.blood` (new), agreed with the second session, which builds hover and completion on them. Also their recorder, `tools/recorder/red_parts/rendered.rs`
- `pkg/unicode` (new: `words.blood`, its tables and recordings), `tools/recorder/crates` and `record-crates`
- In `red/text/buffer/names.blood` only `lowercase_name`, which is public now
- Nothing in `red/editor`

## For the morning

- **red 0.17.0 can crash:** dock the conversation with an agent at the bottom, focus its messages, hide it and show it again. Confirmed in the installed version with a small plugin, at the top of `BUGS.md`. Until it's fixed, keep that pane on the side.

## Decided overnight

On 2026-12-24 the user let me decide some things alone until morning. Each one is listed here with its reason and commit.

- **The editor gets a plugin's call as it was read.** Rust red copies most of its 149 calls into a second list of 135 requests. Improvement 20 wants each call described once, so `PluginRequest` now holds the call itself. Plugins notice nothing. Commit 6bc4ea3.
- **Showing a panel again won't crash the port.** Rust red draws the panel with an endless width there and ends. The port uses the real width. The recording leaves this case out, and the code comes with the panels.
- **I corrected my own recording of file operations.** It contained the path of this Mac's temporary folder. No answer of Rust red changed. Commit 5c4e045.
- **I corrected my recording of workspaces.** It labeled the metadata lines of a diff wrongly, so no recording showed `M` folding them. The keys and clicks are the same. No code used the old recording yet. Commit cb10785.
- **I corrected my recording of loading and unloading plugins.** Rust red lists the open dialogs of a broken plugin in a random order. The recorder sorts them now, which changed one line. The port lists them oldest first. Commit 73253ac.
- **I build the Markdown view (`red/ui/markdown`),** which the plan has in phase 6, because panels need it first. Agreed with the second session.

- **`red.color.is_light("#€€")` won't end the port.** Rust red cuts such a text in the middle of a character and ends. The port answers as for any text that isn't a color.
- **Clicks in a conversation will hit what's drawn.** Improvement 24 asks for that. Rust red counts differently when a row of shortcuts, the session picker or a preview is on the screen. A click on a margin, a divider or the row of hints still focuses the pane, as in red. Where a recording shows the old place, I'll fix the recorder's copy of red, as the patch for the scroll margins does, and list it here.
- **Code keeps its colors when a picker closes.** Rust red forgets them for the conversation behind the picker, because it swaps the text but not the colors. Improvement 24 asks for one view that's swapped as a whole, which fixes it.

## Questions for you

- None yet.

## Where it stands

| Area | Recorded | Signatures | Tests | Code |
|---|---|---|---|---|
| A. Host calls | 17,630 calls | done | done | done, all calls pass |
| B. The Lua host | with D | done | done | done, 67 of 68 tests pass and the last needs D |
| C. Sources, metadata | Rust's tests | done | done | done |
| D. Registry | 120 walks | done | done | all walks pass, 7 of 43 tests in question |
| E. Small models, tree | walks | done | done | done |
| F. File operations | 866 operations | done | done | done |
| G. Programs | Rust's tests | done | done | done |
| I. Panels | 96 walks | done | 125 from Rust done, the walks running | done, all 125 tests pass |
| Markdown view and links in text | 4,064 links, 2,009 renderings | done | done | done, all renderings pass |
| J. Workspaces | 48 walks | done | done | done, all walks pass |
| H. JSON-RPC plugins | 2,235 requests | done | done | running |
| K. Tools for authors | 2,017 commands | done | running | - |

- `RED_ONLY=plugins tools/recorder/record-parts` records all seven fixtures again. A run with the release build and two with the quick one gave the same files.
- Full checks on b00ddc1: 2,210 of 2,369 tests in `red` pass, and the other 159 stop at `todo.port` in `red/plugin`. All other packages pass. `tools/play-recordings` couldn't build, because test helpers were in files that a normal build includes. Fixed since. The same checks run again on 0edf1ad, this time with Linux.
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
