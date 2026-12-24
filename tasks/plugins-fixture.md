model: astra
effort: high
kind: translation
write: red/plugin/runtime/
write: red/plugin/lua/
write: red/plugin/author/worker_tests.blood
write: red/plugin/author/recordings_tests.blood
write: red/plugin/author/helpers_tests.blood
write: red/plugin/author/command_tests.blood
write: red/editor/plugins/fixture.blood
write: red/editor/plugins/fixture_tests.blood
write: red/editor/plugins/fixture_waiting_tests.blood
write: red/utilities.blood
check: ! grep -n "todo.port" red/editor/plugins/fixture.blood && blood check && blood lint red/editor red/plugin && blood test red/editor/plugins/fixture_tests.blood --timeout 120 && blood test red/plugin/runtime red/plugin/lua --timeout 120

# Run the tests of plugin authors in an editor without a screen

`red plugin test` and `red plugin try` run a plugin in an editor without a terminal, with services that the test controls: programs that only pretend to run, answers that the test holds back, and a clock that the test moves. All around it is ported (`red/plugin/author/`). Missing are the controlled services in the plugin runtime, and the editor that carries out a scenario. This task includes improvement **7**, and nothing else.

**1. The controlled services,** in a new file `red/plugin/runtime/fixture.blood`. The Rust is `rust/red/src/plugin/lua/fixture.rs`, its uses in `rust/red/src/plugin/lua/mod.rs` 530 to 575 and `lua/resources.rs` 99, and `rust/red/src/plugin/runtime.rs` 2259.

- Port `start_fixture`, `fixture_report`, `fixture_process_event`, `reply_id`, `advance`, `try_command`, the guard with its list of allowed calls, and what `execute` answers. An editor without a fixture must not notice any of it.
- `red/plugin/calls/` describes every host call once (improvement 20). Take names and kinds from there. The list of allowed calls stays its own table.
- The order of the due timers, of pending answers and of active programs decides what a test sees, and so does the text of each error.

**2. The editor,** in `red/editor/plugins/fixture.blood`. The Rust is `rust/red/src/editor/plugin_fixture.rs`, and `DetachedEditorCore` in `rust/red/src/editor.rs` 2189 to 2255. The declarations and their comments are there already.

- `red/editor/plugins/player.blood` plays recordings with a runtime beside the editor. Use its way to create, serve, draw and end it, and its helpers where they fit. `red/editor/plugins/lifecycle.blood` has `process_plugin_input`, `initialize_plugins`, `before_plugin_exit` and `deactivate_plugins`.
- Rust red sends `editor:ready` twice in a scenario: once when the detached editor starts without plugins, once after the draft got loaded. Nobody hears the first one.
- The clock of the runtime is the one of the fixture. Real time must not matter.
- Then the program uses `PluginFixture` instead of `RunFixture.Unavailable` in `red/utilities.blood`. If it needs a service that `Host` there doesn't have, provide it at that place.

**3. The tests,** in `red/editor/plugins/fixture_tests.blood`.

- `red/plugin/fixtures/author.jsonl` has eleven recordings whose names start with `run `, 70 commands of Rust red with their exit status and output. `red/plugin/author/recordings_tests.blood` plays the others with `check_author_cases`. Play these too, with `PluginFixture`. If the helpers in `red/plugin/author/*_tests.blood` can't be reached from `red.editor`, make them `pub`, or let the layer be a parameter there.
- Pickers, panels and workspaces of plugins aren't connected yet, so the editor reports those calls as not ported. Recordings that need them can't pass now: `run picker`, `run a fixture` and most of `run bundled`. Write one test per recording. Leave those that can't pass for this reason failing, name each one in your reply with the first difference, and put them into a second file `red/editor/plugins/fixture_waiting_tests.blood`, which this task's check doesn't run.
- The Rust's own tests of the fixture are in `rust/red/src/plugin/author/` and `rust/red/tests/`. Port what `red/plugin/author/workflows_tests.blood` doesn't have yet.
- Four tests in `red/plugin/author/` fail on purpose until this works. Don't change them. Say in your reply which of your tests replaces which.

**What you have to know**

- `Runtime` is linear, owns the Lua states, and stays outside of `Editor`. The editor notes what plugins have to hear, and the owner of the runtime delivers it.
- Other jobs write other files in `red/editor/plugins/` at the same time: panels and workspaces. All files of `red.editor` share one namespace, and so do those of `red.plugin`, so give new private helpers names that can't collide.
- Don't change files that this task doesn't let you write. If something there has to change, say so in your reply, with file and line.
- `blood check` misses some errors that only a build finds. The tests catch them only for code that they run. Also build the program once with `blood build red.main -o /tmp/red-fixture`, and try `red plugin new demo --template command` and `red plugin test demo` with it in a temporary folder with `HOME` set to it.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40, and comments only where the code can't say it. If a test is wrong, don't work around it, but say why in your reply. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
