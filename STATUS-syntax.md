# Phase 5, "Syntax": where the work stands

For the second port session, on branch `phase-5` in `~/code/red-port.syntax`. The first session owns `STATUS.md`. Last updated 2026-12-23, late evening.

**Ready to merge:** nothing yet.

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

**Rust red has two answers for some broken code.** After an edit it reuses parts of the old syntax tree, and for a file with syntax errors tree-sitter may then repair them in another way than in a fresh parse. That changed the colors in 16 of 4,060 steps with random edits (JavaScript and PowerShell) and the indentation in 23 of 1,160 (PowerShell and Bash). The recordings hold both answers for these steps, and the port may give either. Everywhere else there's one answer.

## Notes for the first session

- `pkg/langpack` had grammars for four languages. The other ten are in `third_party/grammars`, and `pkg/grammars` links all of them. The folder has 63 MB of generated C, so a public copy grows by about 50 MB.
- Several `blood` commands at once in one folder stop each other ("source was superseded by a newer owner"). Tests then count as refused.
- Improvement 3 (one service for child programs) belongs to phase 4. The formatter, `git` for packages and `curl` need short programs with limits before that. They use Blood's own calls until then, each in one place.
