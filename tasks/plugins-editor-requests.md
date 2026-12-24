model: ada
effort: high
kind: translation
write: red/editor/plugins/requests.blood
write: red/editor/plugins/documents.blood
write: red/editor/plugins/documents_tests.blood
check: ! grep -n "todo.port" red/editor/plugins/requests.blood red/editor/plugins/documents.blood && blood check && blood lint red/editor && blood test red/editor/plugins --timeout 120

# Plugins read and change text

Write the bodies in `red/editor/plugins/{requests,documents}.blood`: the calls that read text, selection, columns and history, move the cursor, and change or undo text. The Rust is `rust/red/src/editor.rs`: 10094 to 10700, 11690 to 11800, and 24230 to 25540. This task includes improvements **7**, **20** and **22**, and nothing else.

- **An edit never loses or misplaces text.** It checks the revision, the ranges, the text that was there before and overlaps first, and changes nothing if one of them is wrong. `red/editor/documents/changes.blood` has the scope that every edit runs in, and `red/plugin/document.blood` has the types.
- **The order of errors and their exact words** come from the Rust. `wrong_edits` has many of them.
- An edit joins the undo tree with the plugin's name, and `u` takes it back as one step. An edit while someone types in Insert mode must not break their own undo step.
- An edit from Lua switches to the document first, also if the edit fails afterwards. One from a JSON-RPC plugin doesn't. Its adapter comes later, but the shared functions already have to do both.
- Cursors, views and marks follow the edit in every window with that document, as after a user's edit.
- `plugin_call_area` is finished. If a call is in the wrong area, move it and say so.

Recordings: `texts`, `widths`, `the_cursor`, `edits`, `edits_while_typing`, `edits_in_two_windows`, `undone`, `wrong_edits`, `searching`.

**What every part has to know**

- The declarations and their comments decide. They were written by Ada and reviewed. The Rust line in each `todo.port` says where the body comes from, but the numbers in there can be off by up to 30 lines.
- `Runtime` stays outside of `Editor`. Functions without a `Runtime` parameter only note what plugins have to hear.
- **You can't run the recordings with plugins yet,** because nothing is connected. Read the ones named below in `red/fixtures/plugins/requests.jsonl` anyway: they show the answers and screens of Rust red. After the merge they decide. Test what works on its own, with expected values from there or from the Rust.
- Other jobs write the other files in `red/editor/plugins/` at the same time. If you call one of their functions, it still ends in `todo.port`. All files of `red.editor` share one namespace, so give new private helpers names that can't collide.
- Don't connect anything in files that this task doesn't let you write. If a signature has to change, change it and say so in your reply.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40, and comments only where the code can't say it. If a test is wrong, don't work around it, but say why in your reply. No `todo.port` may remain in the files you write, except where this task says so.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
