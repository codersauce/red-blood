# Phase 5, "Syntax": where the work stands

For the second port session, on branch `phase-5` in `~/code/red-port.syntax`. The first session owns `STATUS.md`. Last updated 2026-12-23, late evening.

**Ready to merge:** 34a8a9f, branch `phase-5-ready`. It holds a798a43 and a763c8a too.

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
- Improvement 3 (one service for child programs) belongs to phase 4. The formatter, `git` for packages and `curl` need short programs with limits before that. They use Blood's own calls until then, each in one place.
- **`red plugin` needs a hook-up in files you own.** The commands are finished in `red/cli/plugins.blood`:
  - `command_spec()` calls `red.cli.plugins.add_commands`.
  - `root_command` returns a new `RootCommand.Plugin(...)`, and `deferred_command` drops "plugin".
  - `validate_words` treats "plugin" as `child`.
  - `run_utility` runs it with `PluginPackageManager.new(red.assets.config_dir())`.
  - `Host` in `red/program.blood` needs the services of `red.plugin.Installation`.
  - The completion scripts for PowerShell and Elvish need the new commands.
  - Until then, lint fails with 7 `unwired_export` warnings, so `red/cli/` stays on `phase-5`.
