model: ada
effort: high
kind: signatures
write: red/editor/plugins/
write: red/editor/state/plugins.blood
write: red/editor/state/screen.blood
write: red/editor/package.blood
check: blood check && blood lint red/editor

# Declare panels and workspaces of plugins in the editor

`red/plugin/panel/` and `red/plugin/workspace/` are finished: the models, layout, keys, mouse and drawing of side panels, trees, conversation panels and full-screen workspaces, all as methods of `PanelManager` and `WorkspaceManager`. The editor doesn't use them yet. Write the types and signatures that connect them, in new files in `red/editor/plugins/`, so that other workers can fill in the bodies file by file.

This task includes improvements **7**, **20** and **22** from `IMPROVEMENTS.md`, and nothing else in there. Pickers and dialogs of plugins, folders, Git, workspace search, JSON-RPC panels (`rpc_text_panel_*`), the conversation with an agent, "What's new", the lessons and native windows come later. Leave them out.

**The Rust,** all in `rust/red/src/editor.rs` unless named:

- **Requests:** the arms for `CreatePanel` to `ClosePanel` and `OpenWorkspace` to `CloseWorkspace` in the loop from 10083 (search for `panel_manager` and `workspace_manager`)
- **Sizes and places:** `focus_ring` 4490 to `move_focused_window_to_edge` 4676, `set_panel_size` 4722, `restore_panel_layout` 4787, `persist_panel_layout` 4808, `reset_panel_layout_preferences` 4829, the dividers 4869 to 5054, `balance_focused_window_or_panel` 5054, `clear_replaced_panel_zoom` 5147, `configure_pane_presentation` 5153 to `reserved_panel_heights` 5333
- **Keys:** `handle_event_unrecorded` 14394 from 14547, `handle_workspace_event` 14635, `handle_focus_event` 14742, `handle_panel_event` 14801 to `row_panel_prefers_key` 15029, `panel_event_key_action` 15142 to `action_runs_from_panel` 15355, the scroll batches 12122 to 12348, `handle_repeater` 15488, `rust/red/src/editor/command_mode.rs` 40 and 106, and `keyboard_shortcuts.rs` 50 to 240
- **Mouse:** `handle_panel_mouse_event` 15076, `follow_text_panel_link` 15151, `resolve_text_panel_file_path` 15194
- **Actions:** 21777, 21856, 21880 and 22571 to 22580
- **Drawing:** `rust/red/src/editor/rendering.rs` 1329, 1484 to 1510, 1567 to 1709 (separators and the cursor's cell), 4784 and 4882
- **Themes, state and sessions:** `install_theme` 25580, `reload_languages` 3486, `restore_session_layout` 27716, `durable_session_snapshot` 27952, `editor_state_snapshot` 28165, `restore_editor_state` 28188, `notify_pane_restore_intents` 9740, the animation in `service_background_unrecorded` 9959, and `readonly_preview.rs` 150 to 224

**The design, already decided**

- The plugin host stays outside of `Editor`. Events for plugins are noted with the functions in `red/editor/plugins/events.blood`, and requests are answered as in `red/editor/plugins/requests.blood`. Follow both, and `red/editor/plugins/drawing.blood`, for how a request is carried out and what it damages.
- `state/later.blood` asks `has_focused_panel` and `workspace_active`. They become plain questions to the managers. They're called in many places that borrow only a part of the editor, so **decide where both managers live.** `Plugins.panels` in `state/plugins.blood` exists already. `panes/resize.blood` and `geometry/window_layout.blood` only borrow `Screen`, and drawing borrows most parts at once. Name each caller that decides it, and choose the place that needs the fewest changed signatures.
- `red.config.disabled(.Plugins)` goes away once this is connected. Nothing may ask it any more. Without plugins both managers are simply empty, and the 1,400 older recordings must replay as before.
- One frame is drawn per turn, from `note_change` with a `Damage`. Say which damage each panel request, key and mouse event needs. The Rust sets flags or calls `render` directly.
- Drawing panels highlights code in them, so it needs `red.syntax.highlighter.Queries` and the clock (`PanelFrameServices`, `WorkspaceHighlighting`). Say how both get to the place that draws a frame without every caller of `present` getting a new need. In the main loop, `PluginSupport` in `plugins/lifecycle.blood` already has the first.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. Bodies of up to three lines can be ported right away.
- Files stay under 500 lines when they're finished, so split by task: requests for panels, requests for workspaces, places and sizes, panel keys, workspace keys, mouse and links, drawing, sessions.
- **Don't connect anything.** Three sessions work in this folder, and the first one is changing `rendering/`, `scroll/`, `display_layout/`, `geometry/` and `state/` for Markdown. I connect it: say in your reply exactly which place in which file has to call what, with the line.

**What to look at closely**

- **Order of input.** The Rust asks for a workspace, a search, a panel and the file in a fixed order, and differently for keys, the mouse, paste and focus events. `events/runtime.blood` and `mouse/gestures.blood` have the port's order. Check that both have the right places for it.
- **A key in a panel** can go to the panel, to the plugin, to a mapping of the editor, or start a command that isn't loaded yet (`pending_panel_plugin_commands`). Say which facts from the host each decision needs, and whether `PluginFacts` already has them.
- **Zoom, compact panes and focus:** what's zoomed, which pane or panel has the focus after one closes, and what a hidden panel gets back. Rust keeps this in several fields. List them and where they go.
- **Sizes are saved** in the preferences, per panel and side. When is that written, and what happens with a size that doesn't fit?
- `red/fixtures/plugins/surfaces.jsonl` has 59 recorded sessions of Rust red with panels and workspaces. `red/editor/plugins/player.blood` plays such recordings, and `tools/recorder/editor_plugins.rs` shows what they save. Say which sessions check which of your files, and what the player still lacks for them.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a split into jobs that can be done at the same time, with the files and recordings of each, what has to be connected afterwards, with file and line, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
