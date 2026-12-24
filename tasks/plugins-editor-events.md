model: astra
effort: high
kind: translation
write: red/editor/plugins/events.blood
write: red/editor/plugins/snapshots.blood
write: red/editor/plugins/events_tests.blood
check: ! grep -n "todo.port" red/editor/plugins/events.blood red/editor/plugins/snapshots.blood && blood check && blood lint red/editor && blood test red/editor/plugins --timeout 120

# Note what plugins have to hear, and what they can see

Write the bodies in `red/editor/plugins/{events,snapshots}.blood`: the 50 events that aren't about agents, and the snapshots of windows, text on the screen and buffers. The Rust is `rust/red/src/editor.rs`: 5464 to 5800, 7644 to 7830, 11844, 20635, 22599, 23859 to 23960 and `EditorSnapshot` at 30080, also `editor/save.rs:827`, `editor/file_watch.rs:475` and `editor/theme_browser.rs:130`. `rust/red/src/plugin/host.rs` has the fields. This task includes improvements **7** and **23**, and nothing else.

- **The order of events and snapshots is what a plugin sees.** Keep it exactly, also when nobody listens for one of them.
- **Improvement 23:** build an event only if someone listens, and leave out a snapshot only if another one replaces it before anybody can read it. When unsure, build it.
- Field names, aliases and `null` in the payloads come from the Rust. `red/plugin/runtime/snapshots.blood` has the types of the snapshots and turns them into Lua tables.
- `plugin_viewport` reads wrapped rows from the layout that drawing uses. Look at `red/editor/geometry/` and `red/editor/rendering/content.blood`, and don't lay out the text a second time.
- Columns: Rust counts graphemes, bytes and UTF-16 units in different fields. The recording `widths` has wide and combined characters.
- `notify_editor_event_changes` in `events/changes.blood` and `EditorEventSnapshot` exist. I connect them after the merge.

Recordings: `answers`, `modes`, `resized`, `saved`, `searching`, `edits_in_two_windows`.

**What every part has to know**

- The declarations and their comments decide. They were written by Ada and reviewed. The Rust line in each `todo.port` says where the body comes from, but the numbers in there can be off by up to 30 lines.
- `Runtime` stays outside of `Editor`. Functions without a `Runtime` parameter only note what plugins have to hear.
- **You can't run the recordings with plugins yet,** because nothing is connected. Read the ones named below in `red/fixtures/plugins/requests.jsonl` anyway: they show the answers and screens of Rust red. After the merge they decide. Test what works on its own, with expected values from there or from the Rust.
- Other jobs write the other files in `red/editor/plugins/` at the same time. If you call one of their functions, it still ends in `todo.port`. All files of `red.editor` share one namespace, so give new private helpers names that can't collide.
- Don't connect anything in files that this task doesn't let you write. If a signature has to change, change it and say so in your reply.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40, and comments only where the code can't say it. If a test is wrong, don't work around it, but say why in your reply. No `todo.port` may remain in the files you write, except where this task says so.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
