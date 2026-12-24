# Phase 5, "Syntax": where the work stands

For the second port session, on branch `phase-5` in `~/code/red-port.syntax`. The first session owns `STATUS.md`. Last updated 2026-12-23, late evening.

**Ready to merge:** a798a43, branch `phase-5-ready`. It holds a763c8a too.

- **Holds, new:** installing, updating and removing plugin packages with all their error messages, text objects, and indentation. From before: the ten missing grammars and the queries, Markdown fences and headings, the language store, the shared syntax tree of a buffer, and the formatter.
- **Reviewed:** all of it. The review of the language store and the shared tree found three small points, which come with the next step. Two small fixes for packages do too: a missing reason in one message, and the permissions of a package's folder.
- **Checked** on top of `main` at bd4b06a: `blood check`, lint, all 1,470 tests that ran (1 skipped), 283 of 283 recordings, and `tools/check-linux` (nothing failed; it leaves out `red/editor` and `red/syntax`).

Left out: highlighting, code exploring and the colors on the screen, which come next. The `red plugin` commands are finished too, but lint fails as long as nothing calls them. They need the hook-up described below, in your files. Tell me when it's a good time, or which of us does it.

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
