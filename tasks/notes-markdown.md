# Markdown integration handoff

**Changed after this was written.** Two decisions here are out of date. The signatures show the current ones:

- `cmark` stays as it is. A document keeps one text per revision, and each part parses it with its own options, only when an enabled feature needs it. There's no shared pass with profiles.
- Local pictures get read and decoded during the paint, as in the Rust, so a changed picture shows with the next paint. Only downloads go to the worker.

This is a declaration pass. The call sites below are for the integration job. Keep the phase guards until the bodies and recordings pass. Mermaid stays source.

## Independent jobs

Paths are relative to this directory. Questions are the first field of `fixtures/questions.jsonl`. Session files are in `red/fixtures`.

| Files | Verification after implementation |
|---|---|
| `document`, `../state/markdown` | Both session sets. Count copies, block passes and metadata checks during motion, split painting and edits. |
| `tables/{types,parse,project,view,scroll}` | Markdown tables, hidden search hits, mouse mapping, wrapped motion and mode anchoring. |
| `../display_layout`, `../scroll/rows`, `../state/layout` | Both sets, plus existing long-line, cache and scrolling tests. |
| `conceal/*` | Markdown HTML, alerts, extended marks, inline math, reveals and visible spans. |
| `blocks/*`, `frontmatter`, `math` | 564 formula questions, Markdown metadata and display formulas. |
| `links/*`, `outline`, `lists`, `fence` | Markdown navigation, split routes, outline picker, task undo and fenced yanks. |
| `images/{hints,probe,parse}` | 96 presentation, 15 probe, 2 query and 53 line questions. |
| `images/{decode,resample,grid}` | 12 decode, 2 pixels, 72 resize, 72 cells, 40 grid and 21 placeholder questions. |
| `images/{types,runtime,fetch}`, `../state/images` | Pictures, load errors, changed files and Off. Exercise a real child as well as scripted replies. |
| `images/{overlap,commit,kitty,iterm,sixel,view}` | 80 overlays, 146 picture sessions and the graphics field of both sets. |

## Ownership and options

Editor owns Markdown. Prepare each displayed buffer's language and one indexed source per stable ID and revision, up to 2 MiB. Replace on edit, forget on close or replacement, and resolve relative picture paths against the current base. Retain Rust's eight-document and four-layout limits for inactive entries. Pin the layouts needed by every presented split. Both paints borrow the buffer and projections, with no action or worker publication between them. Only the real paint commits placement changes.

Share source offsets, definitions and block discovery. Fork interpretation at syntax that changes block structure or delimiter resolution. Plain CommonMark indexes pictures. Tables enable tables only, leaving `~~x~~` literal. Links and outline also enable strike, with broken references and definitions retained for links. Conceal adds GFM alerts and optional math, with extended marks processed separately. Display formulas enable math alone. Leading metadata scans source lines. Fenced yanks use `red.syntax.markdown_fence`, tasks use the existing syntax tree. Keep both inline math interpretations so a split toggle never reparses the file.

The current `cmark.Parser.new` takes one profile. A shared block pass with profile-specific events needs support in cmark. Expose the existing outline title and slug logic over those events, since `red.syntax.markdown_outline.headings` starts its own parser. Expose `red.syntax.document.task_state_byte` through `red.syntax.Trees` as well.

Plain segments store a zero index in existing padding. Projected pages have their own generation and decoration storage. Compare the interned key and ordinary row key, including purpose, actual width, tabs, wrapping, clipping, file/base, features, all reveals, image epoch and height limit, block generation and ASCII borders. Drop projected pages on any edit. Charge their capacities to the same 1 MiB cache. Rebase visible decoration indices when transferring rows out of evictable pages. Check the generation before resolving indices. Never key a line on viewport position.

## Pictures and terminal output

At paint preparation check metadata once per resolved local path, across splits. Invalidate changed slots immediately. Off preserves placeholder geometry and bypasses all reads, stats and downloads. Submit without waiting. A scoped worker reads regular files or uses the shared child service for HTTP(S), checks length while streaming and decodes before replying. The HTTPS-only download wrapper cannot serve all Rust targets. Use the child service directly with the five-second deadline. Queue eight requests, run one decoder and retain one queued reply. Wake the reader after publishing. Cancel on replacement, last user gone, Off and shutdown. Reject stale request IDs. A decode already in progress can finish and be discarded. Publish on the next loop turn, bump the image epoch and repaint. A slow load can require a second paint.

Keep 8 MiB compressed, 8192 pixels per axis, 32 MiB decoder allocation, 4096 per graphics axis, 16 sampled grids and at most 64 rows (default 16). The decoder limit does not cap aggregate resident RGBA storage. Retire pixel IDs only after all strong users finish. Compare grayscale 16-bit PNG and JPEG against recorded pixels with the documented channel differences of 1 and 4. Feed Rust pixels to exact resampling checks. Use image 0.25.10 Lanczos3 on shrink and Catmull-Rom otherwise.

Replay through a memory grid and captured terminal writes. Seal before overlays, commit visibility afterwards. Kitty uploads in 4096-byte chunks before cursor and placement, reuses resident pixels, deletes stale placements last and deletes old placements first on force. iTerm2 and Sixel move the cursor before the payload. Wrap each protocol sequence separately for tmux. Cleanup conditionally sends Kitty delete-all before terminal restoration. Compare raw bytes for ordering, escapes, forced redraw and shutdown. `tools/recorder/graphics.rs:21` normalizes only trailing Kitty deletes, uses decoded pixels for iTerm2 and checksums the actual Sixel bytes. The session field alone cannot prove identical PNG packing or an order Rust randomizes.

## Wiring

Rust lines refer to `src/editor.rs` unless another file is named. Blood lines refer to `red/editor/` and omit the `.blood` suffix. These are insertion points in this checkout.

| Rust | Blood insertion point | Call |
|---|---|---|
| 16271–16293, 20808–20840 | `prompt/ex_commands:64–66` → `actions/dispatch:114` | Map `:markdown-tables`, `:markdown-conceal`, `:markdown-extended-marks`, `:markdown-frontmatter`, `:markdown-math` to their corresponding `ToggleMarkdown*` arms and `toggle_markdown_*` functions. Leave Mermaid disabled. |
| 16280–16284, 17049–17082, 21529, 22001 | `prompt/ex_commands:64–66`, `input/key_actions:194`, `input/keymap_hints:6,24` → `actions/dispatch:114` | `:MarkdownOutline` and unclaimed Space o → `open_markdown_outline`. Binding and hint already exist. `:yank-code-block` → `yank_code_block`. |
| 19164–19165, `default_config.toml:466` | `actions/dispatch:27` | gT / ToggleMarkdownTask → `execute_toggle_markdown_task` before commands. |
| 20560–20578, `default_config.toml:466,576` | `actions/dispatch:115` | gx / FollowLink → `follow_markdown_link(.Default)`. Ctrl-w x / FollowLinkInSplit → `.Split`. ClearLinkDestination → `clear_link_destination`. Record source history only for an unrouted successful default jump. |
| 4344, 24066, 29567 | `panes/layout:6`, `windows:115`, `documents/buffers:116` | Reconcile link destinations after layout or buffer changes. On close call `forget_markdown_document`. |
| 18314, 18395–18396 | `input/enter_mode:23,74` | Save `markdown_cursor_screen_row` before changing selection. Refresh projections and call `restore_markdown_cursor_row` before settlement. |
| 18537–18567, 20691, 20717 | `actions/motions:155–162`, `actions/scrolling:33–34` | Up/down walk image declaration wraps first, then `markdown_line_before_block` / `markdown_line_after_block`. Wheel → `scroll_markdown_viewport`. |
| 1492–1520, 4387–4406, 5503–5575 | `geometry/window_layout:11,138,188`, `windows:76`, `rendering/frame:57,183,398,417` | Prepare documents, refresh images once per paint, then `markdown_row_key`, `prepare_markdown_window`, `markdown_rows` and `layout_markdown_rows`. Compare generation before either viewport cache hit. Extend highlight coverage through collapsed source. |
| 6590–6656, 6784–6791, 7046–7050, 7847, 28481–28487 | `actions/dispatch:217`, `events/finish:177,244`, `mouse/gestures:329`, `state/later:27,33`, `geometry/bounds:24`, `scroll/screen_lines:26–63`, `scroll/rows:178,199,275`, `display_layout/edges:92`, `selection:79` | Lend Markdown to motion. Use `cached_markdown_row` and `markdown_line_kind` through the existing walker. Draw checks blocks first, Scroll images first. Ascending hidden lines use `markdown_block_anchor`. Half-page excludes images alone. Raw images and revealed blocks use `ensure_markdown_cursor_visible`. Keep both scrolloff caps, distant-jump centering, long-line early stops and full-width scrolling without breakindent. |
| 7303, `editor/rendering.rs:3222` | `mouse/selection:198`, `display_layout/segment:95,118` | Resolve the displayed payload before changing selection or revealing source. Use its column mapping for cursor, mouse and highlights. The Ctrl/Super-click handler at `mouse/gestures:213` corresponds to panel links at 15059, outside file-buffer navigation. |
| 9457, 9484, 9824 | `state/children:110`, `run_loop:69–77`, `service_background:43` | Scope ImageHost with Programs.Shared and reader wake. Probe before reading events. Warm `startup_markdown_injections` through the language store. Poll images and invalidate layout on publication. Shut down before joining and closing. |
| `editor/rendering.rs:1418,1539,1667,1690` | `rendering/frame:98,157–175` | Begin both stages. Use a fresh reference stage. Restore the live stage and commit visibility before comparing cells. Preserve untouched visible placements on partial paints. |
| `editor/rendering.rs:2111–2171,3047` | `rendering/content:23,100–121` | Paint block, image, projected table or source, then HTML and alerts on source. Seal fingerprints before overlays. |
| `editor/rendering.rs:4034,4054`, 17944 | `rendering/frame:338,349`, `terminal_state:36–38` | Queue `write_markdown_graphics(false)` on an empty diff or pass the full-redraw flag after changed cells. Both precede the cursor. Flush `markdown_image_shutdown_sequence` before leaving. |
