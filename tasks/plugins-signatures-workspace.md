model: ada
effort: high
kind: signatures
write: red/plugin/workspace/
check: blood check && blood lint red/plugin

# Write the types and signatures of red's plugin workspaces in Blood

A workspace is a full-screen view that a plugin fills with rows and a diff, such as red's Git status. The types that plugins send are in `red/plugin/workspace/model.blood`. Declare the rest of `rust/red/src/plugin/workspace.rs`, `workspace/diff.rs` and `workspace/paired.rs`, so that three workers can fill in the bodies at the same time.

- One file for each part, by the line where it starts in the Rust: `layout` 241, `rows` 376, `detail` 771, `actions` 1164, `action_list` 1492, `manager` 1674, `highlight` 2102, `render_rows` 2199, `render_detail` 2320, `render_paired` 2583, `render_code` 2850, and `diff` and `paired`. Merge small ones if that reads better. None may grow over 500 lines.
- Every type with its fields and doc comments, and every function that more than one file uses, with its final signature. Each body calls `todo.port("FILE:LINE NAME")`. Bodies of up to three lines can be ported right away.
- **Improvement 6:** the diff doesn't create a highlighter of its own. It borrows the editor's store of languages. See `red/syntax/highlighter` and how `red/editor/rendering` uses it.
- **Improvement 13** doesn't touch this part. No others are included.
- `handle_action` gets actions as text (`"filter_text:a"`, `"page_down"`), because plugins see these names. Keep that at the edge. Inside, prefer an enum where it makes the long `match` with its many guards easier to read, and say in your reply what you chose.
- Drawing and clicks must ask the same layout for places. Where Rust computes one twice, declare one function.
- `red/plugin/fixtures/workspaces.jsonl` has random walks through the manager with every screen, recorded by `tools/recorder/red_parts/plugins/workspaces.rs`. The signatures have to allow a test that replays them.
- Reuse `red.ui` (`ActionBar`, `ActionMenu`, `UiAction`, `IconCatalog`, `ScreenRect`, `RenderBuffer`), `red.theme` and `red.text`.

Don't write tests. Reply with the design decisions, each in a few sentences, what you rejected, and anything in the Rust that looks like a bug or that drawing and clicks see differently.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
