model: astra
effort: high
kind: translate
on: phase-6-completion-popup
write: red/ui/completion/model.blood
write: red/ui/completion/events.blood
write: red/ui/completion/render.blood
write: red/ui/completion/completion_tests.blood
write: red/ui/dialogs.blood
write: red/ui/list_filter.blood
check: blood check && blood lint red/ui && blood test red/ui -k ompletion

# Port the popup with completions

Write `red/ui/completion/{model,render,events}.blood`, from the first 882 lines of `rust/red/src/ui/completion.rs`. In red it shows what a language server or the open buffers suggest while you type. Leave out everything behind `feature = "helix"`.

What the editor and the tests need from it:

```blood
pub struct CompletionPopup { … }
/// `anchor` is the cursor's cell. Without a surface the popup may be as large as it likes, as with `show` in Rust.
pub fn CompletionPopup.new(
    move items: Vec<red.lsp.CompletionResponseItem>,
    filter: str,
    anchor: (u64, u64),
    surface: Option<SurfaceView>
) -> CompletionPopup
/// From `update_completion`: other items and another filter for the open popup.
pub fn CompletionPopup.update_items(mut popup: CompletionPopup, move items: Vec<red.lsp.CompletionResponseItem>, filter: str)
pub fn CompletionPopup.selected_item(popup: CompletionPopup) -> Option<view red.lsp.CompletionResponseItem> from { popup }
pub fn CompletionPopup.is_empty(popup: CompletionPopup) -> bool
/// From `completion_popup_bounds`.
pub fn CompletionPopup.bounds(popup: CompletionPopup) -> Option<ScreenRect>
pub fn CompletionPopup.has_shortcut_context(popup: CompletionPopup) -> bool
```

- `Dialog` in `dialogs.blood` gets the variant `Completion(CompletionPopup)`. The editor finds the popup by that variant, so the trait `Component` gets no new methods.
- **Improvement 12:** a dialog doesn't hold the theme. `draw` gets it, and picks the styles there. Read `red/ui/diagnostic_info.blood` and `red/ui/picker/` first.
- **Improvement 13:** dialogs share their parts. Filtering, its history and the parallel path are in `red/ui/list_filter.blood`, which was written with completion in mind (see `FilterRank`). The selection is in `selection.blood`. Use both. Only if `list_filter.blood` lacks something, add it there with as few lines as possible.
- `skim.Matcher.new(true)` ignores case, like `SkimMatcherV2::default().ignore_case()`. `red.system.lowercase` is Rust's `str::to_lowercase`.
- `UiStyle`, `RowStyles`, `IconCatalog.completion`, `completion_reference_actions`, `truncate_display_width_with_marker` and `fit_display_width` are ported already, look for them.
- `completions.jsonl` in `red/ui/fixtures` holds 170 sessions with Rust red: random items, filters, keys, clicks, sizes and updates. My test in `completion_tests.blood` plays them, with help from `sessions_tests.blood`. Don't change my test, `sessions_tests.blood` or the fixtures. If one seems wrong, stop there and say why.
- Add the unit tests of the Rust file (from line 885) below my test, except those that the sessions already cover. Name them after what they show. "completion_reuses_recent_queries_without_retaining_oversized_results" and "completion_parallel_filter_preserves_sort_order_and_visible_highlights" matter most, because no session has that many items.
- Keep the Rust's names, order and rules. What looks like a bug gets ported as it is and named in your reply, with file, line and shortest input.
- Code should read as well as `red/ui/info.blood` and `vimlet/motion/objects.blood`. Files stay under 500 lines.
- The signatures above are fixed, because other work starts from them. Everything else may change if it gets simpler. Say so in your reply.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
