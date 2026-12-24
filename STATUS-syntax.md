# The second port session: where the work stands

On branch `phase-6` in `~/code/red-port.syntax`. The first session owns `STATUS.md`. Last updated 2026-12-24, night.

**Ready to merge:** a215104, branch `phase-6-ready`, on top of `main` at d1c3850. It holds the program service, the move of the formatter and of Explore's `git` to it, and the JSON-RPC connection.

**Second part, needs a change in your files:** 1d0350a, branch `phase-6-downloads`, on top of the first. It moves `curl` and the `git clone` of packages. Merge it together with `git apply tasks/hookup-downloads.patch`, as described under "For the hook-up".

**Checked,** on exactly these commits:

| | macOS | Linux |
|---|---|---|
| `blood check`, lint | nothing found | nothing found |
| Tests | 1,748, all pass | all pass; `red/editor` is left out there, since it has unported parts |
| 283 recordings of whole sessions | all match | - |
| Second part with the patch | 251 tests of plugins, command line and system, and 18 real packs | the same tests, 252 there |

One test on each system hit its time limit because the Mac was busy: `rust indents after edits agree with Rust` on macOS and `An archive holds at most 1,024 entries, with folders` on Linux. Both pass alone. Neither has anything to do with this work.

# Phase 6, "Language servers", and the program service

Everything here works without `red/editor`, `red/program.blood` and the command-line files. What those need is noted under "For the hook-up".

## The split

### First: one service for all child programs (improvement 3)

| Step | What | Who |
|---|---|---|
| S1. Design | `red/system/children/`: `spec`, `service`, `output`, `run`, as signatures with their rules | Ada |
| S2. Checks | Stand-in programs that stop reading, flood their output, ignore the request to stop, leave children behind or die in the middle of a message. Afterwards no process and no open pipe is left. macOS and Linux. | written before S3 |
| S3. Code | The bodies | Astra |
| S4. Review | Against the rules of the eight Rust callers and the 15 short ones | Ada, then me |
| S5. Move | The formatter, `git` for packages, and `curl` in `red/system/download` | Astra |

All five steps are done.

### Then: language servers without the editor

| Area | Rust | Blood | Needs first |
|---|---|---|---|
| A. Messages and positions | `lsp/types.rs`, `lsp/mod.rs` 1 to 367, `lsp/uri.rs`, `lsp/edit.rs`, `lsp/capabilities.rs` | `red/lsp/types/`, `messages`, `uri`, `edit`, and the first message as a JSON file (17) | - |
| B. JSON-RPC connection (5) | `lsp/client.rs` 478 to 680, `plugin/rpc.rs` 772 to 1086, and the readers of Copilot and Codex | `red/system/json_rpc/peer`, `waiting` | - |
| C. One server | the rest of `lsp/client.rs` | `red/lsp/client/` (17, 18) | S, A, B |
| D. All servers | `lsp/manager.rs`, `rustup.rs`, `lsp/workspace_settings.rs`, `lsp/workspace_watch.rs` | `red/lsp/manager/`, `rustup`, `workspace/` | C. The settings, the watcher and `rustup` only need S. |
| E. Waiting requests (16) | 16 fields of `editor.rs`, `lsp/mod.rs` 367 to 931 | `red/lsp/waiting` | A |
| F. Workspace edits | `lsp/workspace_edit.rs` | `red/lsp/workspace_edit/`, on top of `red/system/save` (4) | A |
| G. Installing servers | `language_tools/`, with its Python installer | `red/language/language_tools/` | S |
| H. Copilot | `copilot.rs` | `red/lsp/copilot/` | S, B |

E is in `red/lsp/`, not in `red/editor/lsp/`, because it needs nothing from the editor, and the caller says what a request is for with a type of its own.

**Where they stand:** A to F are done and merged on `phase-6`. They come with the next handover. G and H are next, then step 5 below.

### Recordings

Rust red comes first here too. `tools/recorder/record-parts` gets these new parts:

- A scripted server that answers from a list. Recorded are all messages that Rust's client sends, and all events it gives the editor. That includes late, wrong, damaged and missing answers, a crash, and a reload.
- Streams of messages through Rust's four readers, cut at every byte, damaged or too large.
- The first message for each kind of server, and which features Rust red finds in answers of real servers.
- Workspace edits with the files before and after, also when one step fails.

### Waits, because it needs keys, windows or `red/editor`

Completion, snippets, hover, signature help, rename, code actions, showing diagnostics, format on save, server setup, the recovery of rust-analyzer, the Copilot sign-in, `red/ui`, and `red language-tools` on the command line.

### Order of work

1. S1. At the same time the recordings for B, A and F, which need no service.
2. S2 and S3, next to A, B and F.
3. S4 and S5, then the first handover.
4. C, E, G and H, then D.
5. The scripted server against both versions, then rust-analyzer and a TypeScript server in a real project, through a small test program instead of the editor.

## The program service

`red/system/children/`, with a `README.md` that says how to use it. Everybody who starts a program uses it from now on:

| Who | How |
|---|---|
| Long-running programs: servers, agents, plugins, `:!` | `Service.start`, then `write`, `next`, `stop` and `release`. Nothing there waits. |
| Short programs: formatters, `git`, `curl`, installers | `needs { red.system.children.Programs }`, then `run_captured` or `Programs.run` on a worker |
| The command line | The same, with `Programs.Alone(service)` |

`red/system/json_rpc/` has one JSON-RPC connection for all four kinds of programs (improvement 5): reading and writing messages, ids, waiting requests with their deadlines, and a worker that decodes large messages.

**Checked:** 77 tests with stand-in programs that stop reading, flood their output, ignore the request to stop, leave children behind or die in the middle of a message. After each one, no process and no open pipe is left. Ada reviewed the service twice and proved 16 mistakes with small tests. 13 are fixed, and each has a test now. Three stay as they are and are documented:

- A program can join another one's group on purpose, as in Rust red.
- A program that red drops or quits while it starts is stopped with everything it started, even if it ended by itself a moment before.
- If the poller of `serve` fails, only the reports of the programs say so.

**Speed**, in a release build on the busy Mac: 100 MB of output in 0.29 s, a message of 6 MB in 28 ms, and a short message there and back through `cat` in 0.07 ms.

**Can't be stopped:** a program that leaves its group with `setsid` survives, as in Rust red.

## For the hook-up

**Downloads (`phase-6-downloads`).** There, `curl` and the `git clone` of packages use the service too. It only compiles together with changes to three of your files, so it's a branch of its own, on top of `phase-6-ready`. `tasks/hookup-downloads.patch` has the changes: `run_utility` opens a service for `red plugin`, `Host` in `red/program.blood` gets three more services, and the tests of `red/cli/plugins` use the bundle of the package tests. With the patch, everything compiles, lint is clean and the tests pass. `tools/compare-packs` finds no difference to Rust red either: 31 commands and all 18 packs, over the real network.

**The editor's service**, for the first caller in `red/editor`:

- Open one `red.system.children.Service` before the main loop starts.
- Fork `service.serve(notify)` in the editor's task scope. `notify` runs on that task and should only wake the main loop.
- On quitting, call `service.shutdown()`, join the task, and then `Service.close`. That takes at most four seconds, and normally a few milliseconds. `serve` returns the ids of programs that it couldn't collect. Log them.
- Workers that format, index or install get `Programs.Shared(service)`. Never provide it to the main loop, because `run` waits.
- `Host` needs `std.sys.Poll.Live`, `std.os.KqueueSys` and `red.system.children.Native`.
- A layer can't borrow a local variable that holds a lock. Pass the service to another function and provide the layer there, as `run_plugin` does in the patch.

# Phase 5, "Syntax"

On branch `phase-5`, finished on 2026-12-23. Handed over as 34a8a9f, which holds a798a43 and a763c8a too.

- **Holds, new:** highlighting, the colors of the lines on the screen, and code exploring without its UI. Also fixes for the language store (its styles can't outlive a reload) and packages (a missing reason in one message, and a folder's permissions). From before: installing, updating and removing packages, text objects, indentation, the ten missing grammars and the queries, Markdown fences and headings, the shared syntax tree of a buffer, and the formatter.
- **Reviewed:** all of it. Every finding is fixed.
- **Checked** on top of `main` at bd4b06a: `blood check`, lint, all 1,600 tests that ran (1 skipped), 283 of 283 recordings, and `tools/check-linux` (nothing failed; it leaves out `red/editor`).

Left out: only the `red plugin` commands. They're finished, but lint fails as long as nothing calls them. They need the hook-up described below, in your files. Tell me when it's a good time, or which of us does it.

**With real packs:** `tools/compare-packs` installs all 18 packs of the catalog over the network with both versions. Answers and files are the same, also when each works on what the other installed (23 and 8 commands, 228 files). A test I didn't keep loaded all 18 grammars into the port and compared colors, indentation and colors after random edits with Rust red: 1,124 of 1,124 agree. Run the tool again after the hook-up.

## Speed

Medians of 101 runs in release builds on the same Mac, one after the other, with a window of 20 rows. The machine was busy, so small differences mean nothing. Both versions run the same steps on `real/main.rs` and `real/guide.md`.

| Step | Rust red | Port |
|---|---:|---:|
| Colors after a key, Rust | 0.18 to 0.22 ms | 0.19 ms |
| Colors after a jump, Rust | 0.27 ms | 0.25 ms |
| Colors after a key, Markdown | 0.16 ms | 0.34 ms |
| Colors after a jump, Markdown | 0.76 ms | 0.66 ms |
| Indentation of a new line after a key | 0.63 ms | 0.63 ms |
| `cif` after a key | 1.1 ms | 0.82 ms |
| Indexing red's `src` for exploring (396 files) | 1.8 s | 1.0 s |

A key in Markdown takes longer, because Rust red keeps the old colors when a word stays a word, and the port asks tree-sitter each time. If the speed check after 3c shows it, start with the parser that each piece of inline text gets for itself. 20,000 edits in a row added 128 KiB of memory.

## What's left

- The hook-up of `red plugin`, see the notes at the end.
- After 3c, everything under "After 3c" below. That includes using `LanguageStore.install` at startup: `red/language/language.blood:128,279` only fills the list of languages now, so a broken highlight query of a pack is accepted, while Rust red skips the language with CFG401.
- What callers have to do: invalidate a buffer's tree and captures when it closes, reset viewports and documents when languages reload, close a viewport with its window, and take a new `Highlighter` when the theme changes.
- Not tested: an update of a package across versions, a power loss during an installation, and folders with names that aren't UTF-8 (macOS refuses them).

## The split

### Now, without `red/editor`

| Area | Rust | Blood | Needs first |
|---|---|---|---|
| A. Grammars and queries | `Cargo.lock`, `src/queries` | `third_party/grammars`, `pkg/grammars`, `red/assets/bundled/queries` | - |
| B. Languages, compiled once (6) | `highlighter.rs` 595 to 680 and 989 to 1130, `highlighter/query.rs`, `grammar.rs` | `red/syntax/language_store`, `red/lsp/grammar` | A |
| C. Colors | `highlighter.rs` 1239 to 1680 and 2355 to 2830, `highlighter/` | `red/syntax/highlighter/` | B |
| D. One tree per buffer (15) | `textobjects.rs` 319 to 420, `syntax_indent.rs` 340 to 400 | `red/syntax/document` | B |
| E. Text objects and indentation | `textobjects.rs`, `syntax_indent.rs` | `red/syntax/textobjects/`, `red/syntax/syntax_indent/` | D |
| F. Exploring, without its UI | `explore/` | `red/syntax/explore/` | D, and the Markdown outline |
| G. Markdown fences and outline | `markdown_fence.rs`, `markdown_outline.rs` | the same names in `red/syntax/` | - |
| H. Formatter | `formatter.rs` | `red/syntax/formatter` | - |
| I. Packages | `plugin/package.rs`, `plugin/catalog.rs`, `plugin_contract/catalog.rs`, `assets/plugin_manifest.rs`, `download.rs` | `red/plugin/package/`, `red/plugin/catalog`, `red/assets/`, `red/system/download` | B for grammar trust |
| J. `red plugin install` and its siblings | `main.rs` 349 to 612 | `red/cli/plugins` | I. It touches `red/main.blood`, so its hook-up is agreed with the first session. |

### After 3c, because it touches `red/editor`

- `languages/reload`, `languages/highlight_viewport` and the colors in the window (`editor.rs` 6132, improvement 14)
- `motions/syntax_objects` (`]f`, `cif`, swaps) and `edit/indent`
- `explore_ui`, and the editor's half of `markdown_lists`
- Removing `SyntaxHighlighting` from `red/config/later.blood`, and recordings through keys
- The speed limits with highlighting on. Until then, C to F are timed on their own.

### Order of work

1. **Groundwork, by the main session:** the ten missing grammars, the queries, and recordings of Rust red for A and C to F: samples for every bundled language, plus random edits for improvements 14 and 15, before their code.
2. **Signatures, by Ada:** one job for `red/syntax`, one for packages.
3. **At once, because nothing blocks them:** G, and the parts of I that only check text.
4. **Then** B and D (Ada), C, E, F and H (Astra), I (Ada for what installs, Astra for the rest), with a review after each.

## Recordings

`tools/recorder/record-parts` writes them to `red/syntax/fixtures` in under a minute. The samples are one file per language and eight excerpts of real files. `distinct.json` is a theme with a color of its own for nearly every capture, so that a wrong capture can't hide behind an equal color.

**Rust red has two answers for some broken code.** After an edit it reuses parts of the old syntax tree, and for a file with syntax errors tree-sitter may then repair them in another way than in a fresh parse. That changed the colors in 18 of 4,200 recorded steps (JavaScript, PowerShell and Blood) and the indentation in 23 of 1,200 (PowerShell and Bash). Text objects never differed in 1,200. The recordings hold both answers for these steps, and the port may give either. Everywhere else there's one answer.

## Notes for the first session

- `pkg/langpack` had grammars for four languages. The other ten are in `third_party/grammars`, and `pkg/grammars` links all of them. The folder has 63 MB of generated C, so a public copy grows by about 50 MB.
- Several `blood` commands at once in one folder stop each other ("source was superseded by a newer owner"). Tests then count as refused.
- **`red plugin` needs a hook-up in files you own.** The commands are finished in `red/cli/plugins.blood`:
  - `command_spec()` calls `red.cli.plugins.add_commands`.
  - `root_command` returns a new `RootCommand.Plugin(...)`, and `deferred_command` drops "plugin".
  - `validate_words` treats "plugin" as `child`.
  - `run_utility` runs it with `PluginPackageManager.new(red.assets.config_dir())`.
  - `Host` in `red/program.blood` needs the services of `red.plugin.Installation`.
  - The completion scripts for PowerShell and Elvish need the new commands.
  - Until then, lint fails with 7 `unwired_export` warnings, so `red/cli/` stays on `phase-5`.
