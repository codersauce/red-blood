model: astra
effort: high
kind: translate
on: syntax-diagnostics-base
write: red/ui/diagnostic_info.blood
write: red/ui/diagnostic_info_tests.blood
write: red/ui/dialogs.blood
write: red/ui/ui.blood
check: blood check && blood lint red/ui && blood test red/ui -k iagnostic

# Port the popup with a line's diagnostics

Write `red/ui/diagnostic_info.blood`, from `rust/red/src/ui/diagnostic_info.rs`. In red, `D` opens it at the cursor.

What the editor needs from it:

```blood
pub struct DiagnosticInfo { … }
pub fn DiagnosticInfo.for_view(anchored: AnchoredView, move diagnostics: Vec<red.lsp.Diagnostic>) -> DiagnosticInfo
/// The color of a severity. No severity counts as an error.
pub fn diagnostic_color(theme: red.theme.Theme, severity: Option<red.lsp.DiagnosticSeverity>) -> Option<…the theme's color type…>
```

- `Dialog` in `dialogs.blood` gets the variant `DiagnosticInfo(DiagnosticInfo)`.
- The trait `Component` in `ui.blood` gets two methods with a default, from `src/ui/mod.rs:233`, so that no other dialog has to change:
  - `fn anchors_to_cursor(c: Self) -> bool`, false by default
  - `fn update_overlay_layout(move c: Self, layout: OverlayLayout, mut kept: bool) -> Self from {}`, which sets `kept` to what the Rust returns, false by default
- **Improvement 12:** a dialog doesn't hold the theme. `draw` gets it. So a line keeps what each part is (title, text, or a message with its severity), and `draw` picks the style. Read `info.blood` and `messages.blood` first, they show how the ported dialogs look.
- **Improvement 13:** dialogs share their parts. If scrolling a list of lines or wrapping text already exists in `red/ui` or `red/text`, use it. For `textwrap` there's `pkg/wrap`.
- `diagnostic_infos.jsonl` in `red/ui/fixtures` holds 90 sessions with Rust red: random diagnostics, keys, clicks, sizes and places. My test in `diagnostic_info_tests.blood` plays them. Don't change it or the fixtures. If one seems wrong, stop there and say why.
- Add the unit tests of the Rust file (from line 382) below my test, except those that the sessions already cover. Name them after what they show.
- Keep the Rust's names, order and rules. What looks like a bug gets ported as it is and named in your reply, with file, line and shortest input.
- Code should read as well as `red/ui/info.blood` and `vimlet/motion/objects.blood`. Files stay under 500 lines.
- The signature of `for_view` and the two methods is fixed, because other work starts from them. Everything else may change if it gets simpler. Say so in your reply.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
