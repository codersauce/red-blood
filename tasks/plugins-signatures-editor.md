model: ada
effort: high
kind: signatures
write: red/editor/plugins/
write: red/editor/state/plugins.blood
write: red/editor/package.blood
check: blood check && blood lint red/editor

# Declare how plugins reach the editor: events, commands, snapshots, and the first requests

`red/plugin` has the finished plugin host: it loads plugins, runs their handlers and queues their calls. `red/editor` doesn't know it yet. Write the types and signatures that connect both, in new files, so that other workers can fill in the bodies file by file. This job covers starting plugins, events, snapshots, commands, timers, and the requests that change text, the cursor, windows, messages, settings and what's drawn over the text. Panels, trees, workspaces, pickers, folders, Git, language servers, JSON-RPC plugins and agents come later.

The Rust is `rust/red/src/editor.rs`: `EditorEventSnapshot` and `notify_editor_event_changes` 7644, `flush_deferred_plugin_event` 7809, `create_plugin_runtime` 9418, `initialize_plugins` 9425, `plugin_viewport` to `refresh_plugin_snapshots` 5500 to 5740, `service_background_unrecorded` 9807 with the loop over requests 10083 to 11810, `execute_plugin_command` 25340, `apply_plugin_document_transaction` 25409, `undo_plugin_document_transaction` 25483, `editor_state_snapshot` 28126 and `restore_editor_state` 28169, also `rust/red/src/editor/readonly_preview.rs`, `plugin_status.rs` and `surfaces.rs`. `rust/red/src/plugin/host.rs` has the payloads. This task includes improvements **7**, **20**, **22** and **23** from `IMPROVEMENTS.md`, and nothing else in there.

**The design, already decided**

- **The plugin host stays outside of `Editor`,** as in Rust, where every function gets it as a parameter. `Runtime` is linear and its functions need `PluginHost`. Neither may reach `Editor.execute`, `Editor.process_editor_event` or `ActionServices`.
- **The editor notes what plugins have to hear, in order, in a new part of its state.** An entry is an event with its typed payload, a snapshot that has to be stored at this point, or a command to run. Whoever owns the runtime takes the entries right after each input and after each request that it carries out, before the frame is painted, and delivers them. That's the same for a plugin: in Rust its handlers run during the action, but they only see the stored snapshots, and what they ask for waits until the background round.
- **Check that claim.** Look for places where the Rust handles input differently depending on what a handler did a moment earlier in the same action. Name each one with file and line, and say how the declarations deal with it. If one breaks the design, say so at the top of your reply.
- **Nothing gets noted while no runtime is attached.** That's a question to the new state, not to `red.config.disabled(.Plugins)`: the 1,427 older recordings play without plugins and mustn't change.
- **Input needs a few facts from the host:** which commands exist, their scope, names, arguments and completions, which ones a stopped plugin had and what to say then, and later which status line segments exist. The owner copies them into the editor's state when they changed. Declare how it notices a change without comparing everything each time.
- **Improvement 23:** plain structs, built at the same moments as in Rust. If nobody can read a snapshot before the next one replaces it, it doesn't need to be built. Events are built only if someone listens for them. Say how you know both.
- **Improvement 22:** operations on documents take a typed request and return a typed result. JSON-RPC plugins will use the same ones.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- The state goes into `red/editor/state/plugins.blood`: what's noted for plugins, the copied facts, decorations, gutter signs, overlays, window bars, scratch buffers and their commands, and previews. `red/plugin/{decoration,gutter,overlay,window_bar}.blood` have the finished managers.
- **Don't connect anything.** Three sessions work in this folder. I connect it: say in your reply exactly which place in the existing files has to call what.
- Requests that belong to later areas get one arm each, or one arm per area, that reports the call by its name and goes on.

**What to look at closely**

- `red/fixtures/plugins/requests.jsonl` and `bundled.jsonl` are 87 recorded sessions of Rust red with plugins, 4,136 steps. `tools/recorder/editor_plugins.rs` plays them there: "plugins" starts the host, "background" is one background round, and `{"wait": 100}` lets the plugins' clock go on and then runs a background round. `storage` in the state is what plugins stored. Declare a player for them in `red/editor/plugins/`, next to `red/editor/recordings/`, whose files another session changes right now. Reading, comparing and drawing should be shared, so say what they'd have to offer.
- **Order within one background round** (`editor.rs:9807` to 11830): what runs before and after the requests, at most 64 requests per round, and one paint at the end. A request can run an action, which notes new events, and they have to be delivered before the request is answered.
- **Which paint a request asks for.** The Rust has three flags. Here it's `note_change` with a `Damage`.
- **An edit by a plugin** keeps or moves the cursor and the views, joins the undo tree with the plugin's name, and fails if the revision changed. `red/editor/documents/changes.blood` has the scope that every edit runs in.
- IDs of windows and buffers that plugins see are numbers. `RequestId` answers belong to the plugin that asked, and a stopped plugin gets none.
- **How it ends:** `before_exit`, then all deactivations, also after a failure, and `Runtime.close` always. Declare who does it, for the interactive program, for a run without a terminal (`red plugin test`) and for the player.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a split into jobs that can be done at the same time, with the files and recordings of each, what has to be connected afterwards, with file and line, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
