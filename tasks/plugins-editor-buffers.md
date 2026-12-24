model: astra
effort: high
kind: translation
write: red/editor/plugins/previews.blood
write: red/editor/plugins/restore.blood
write: red/editor/plugins/settings.blood
write: red/editor/plugins/buffers_tests.blood
write: red/onboarding/preferences/types.blood
write: red/onboarding/preferences/storage.blood
write: red/onboarding/preferences/storage_tests.blood
check: ! grep -n "todo.port" red/editor/plugins/previews.blood red/editor/plugins/restore.blood red/editor/plugins/settings.blood && blood check && blood lint red/editor && blood test red/editor/plugins --timeout 120 && blood test red/onboarding --timeout 120

# Buffers, stored values and saved positions for plugins

Write the bodies in `red/editor/plugins/{previews,restore,settings}.blood`: scratch buffers with their own `:w` and `:q`, read-only splits, opening a place in a file, what plugins store, what they read from the config, and saving and restoring files, windows and positions. The Rust is `rust/red/src/editor/readonly_preview.rs`, and in `rust/red/src/editor.rs`: 1380 to 1470, 9642 to 9690, 10700 to 10960, 15720 to 15760, 24032, and 28100 to 28330. This task includes improvements **7** and **20**, and nothing else.

- **One planned difference:** `CloseScratchBuffer` only closes a buffer that's in `scratch_buffers`. Rust red closes any buffer with that number, also an unsaved file (`BUGS.md`, "a plugin that closes its own buffer can throw away your unsaved file"). Test this.
- What plugins store lives in `red/onboarding/preferences`, which already reads and writes it. Add the few public functions that are missing, in the new file `storage.blood`, and leave the format alone. A failed write must never empty the file.
- Keys get another name for some plugins (`scoped_plugin_storage_key`), and an old name is still read. Look at the order of both.
- `restore_editor_state` accepts versions 1 and 2, skips files with a reason, and restores as much as it can. Unsaved text that's open must not get lost.
- Workspaces of plugins don't exist in the editor yet. Where the Rust suspends or resumes one, call nothing and say in a comment that it joins with workspaces.

Recordings: `buffers`, `locations`, `previews`, `scratch_buffers`, `restored`, `stored`, `config`, `styles`.

**What every part has to know**

- The declarations and their comments decide. They were written by Ada and reviewed. The Rust line in each `todo.port` says where the body comes from, but the numbers in there can be off by up to 30 lines.
- `Runtime` stays outside of `Editor`. Functions without a `Runtime` parameter only note what plugins have to hear.
- **You can't run the recordings with plugins yet,** because nothing is connected. Read the ones named below in `red/fixtures/plugins/requests.jsonl` anyway: they show the answers and screens of Rust red. After the merge they decide. Test what works on its own, with expected values from there or from the Rust.
- Other jobs write the other files in `red/editor/plugins/` at the same time. If you call one of their functions, it still ends in `todo.port`. All files of `red.editor` share one namespace, so give new private helpers names that can't collide.
- Don't connect anything in files that this task doesn't let you write. If a signature has to change, change it and say so in your reply.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40, and comments only where the code can't say it. If a test is wrong, don't work around it, but say why in your reply. No `todo.port` may remain in the files you write, except where this task says so.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
