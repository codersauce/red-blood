model: ada
effort: xhigh
kind: signatures
write: red/plugin/panel/
check: blood check && blood lint red/plugin

# Write the types and signatures of red's plugin panels in Blood

A plugin can dock two kinds of panels at the edges of the window. A row panel shows a list or a tree, such as the file tree. A text panel shows a conversation or a log, with an optional prompt below it and an embedded session picker. `rust/red/src/plugin/panel.rs` holds all of it: 8,229 lines before its tests. Declare it so that about seven workers can fill in the bodies, several at the same time.

What plugins send is already in `red/plugin/panel/config.blood`, `blocks.blood` and `snapshot.blood`, and trees are finished in `red/plugin/tree/`. You may add to those three files, but keep what other files use.

- **Files:** follow the row for `plugin/panel.rs` in `PLAN.md`, which splits it by line, and the row for improvement 24. Text panels go under `red/plugin/panel/text_panel/`, drawing under `red/plugin/panel/render/`. Change the split where another one reads better, and say so. No file may grow over 500 lines once its bodies are written, and no function over about 40, so split long ones now (`render_text_panel`, `handle_focused_scrollback_input`, `focus_panel_at_position`).
- **Every type** with its fields and doc comments, and every function that more than one file uses, with its final signature. Each body calls `todo.port("FILE:LINE NAME")`. Bodies of up to three lines can be ported right away.

Improvements 24 and 28 in `IMPROVEMENTS.md` are included. No others are.

- **24, one view:** the scroll position exists once, as `red.ui.FollowTailViewport`. A `view` holds what the conversation and the session picker each have for themselves (`TextPanelContext`, `:609`). Entering and leaving the picker swaps the whole view.
- **24, one geometry:** one function says for a panel of a given size what each row and column shows: title, picker header, text, preview, status, prompt, the row of shortcuts. Drawing, clicks, drags, links, the cursor's place and scrolling all ask it. Seven functions compute it today (`:1585, 1598, 4994, 5533, 5639, 5851, 6358`). List in your reply every place where two of them disagree in Rust, with the smallest example. Two such cases are known: `PLAN.md` says that a click then hits the right row in a panel that lists its shortcuts in the last row, and `BUGS.md` describes a panic when a panel at the top or bottom gets its focus back, because `terminal_width` is `usize::MAX` there. The port passes the real width.
- **28, layout by block:** each block of a conversation remembers its own layout, so a new piece of an answer only lays out the block it belongs to. Everything that spans blocks (row numbers, offsets, the namespace of links, prompt cards, what can be searched) gets put together from them. Say what makes a block's layout invalid.

Things to build on, all in the project:

- The prompt is `red.ui.PromptBuffer`, in `red/ui/prompt_buffer/`. Creating, clearing and submitting take a `red.text.buffer.BufferIds`, and edits need `red.editing.AreaEditServices`. Another session writes its bodies. If one of its signatures doesn't fit, say so and don't work around it.
- `red.ui.markdown` lays out the blocks (`red/ui/markdown/`), with links from `red/ui/text_link.blood`. Colors come from a borrowed `red.syntax.highlighter`, as in `red/plugin/workspace/highlight.blood`.
- `red.ui` for action bars, `UiAction`, `ScreenRect` and `RenderBuffer`, `red.theme`, `red.text`, and `std.sys.Clock` for the spinner.
- `red/plugin/workspace/` has the same shape and was declared the same way. Use it as a model for style.

`red/plugin/fixtures/panels.jsonl` has 96 random walks through the manager with every screen, recorded by `tools/recorder/red_parts/plugins/panels.rs`. The signatures have to allow a test that replays them, so check every call that the recorder makes. The editor will call the public functions of `PanelManager`, so keep their names.

Don't write tests. Reply with:

- the design decisions, each in a few sentences, and what you rejected
- the groups of files that workers can write at the same time, and in which order
- anything in the Rust that looks like a bug

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
