model: astra
effort: high
kind: tests
write: red/plugin/workspace/testing.blood
write: red/plugin/workspace/model_tests.blood
write: red/plugin/workspace/detail_tests.blood
write: red/plugin/workspace/layout_tests.blood
write: red/plugin/workspace/paired_tests.blood
write: red/plugin/workspace/render_tests.blood
write: red/plugin/workspace/walks_tests.blood
write: red/plugin/workspace/walks.blood
check: blood check && blood lint red/plugin

# Translate the tests for the full-screen workspaces of red's plugins

A plugin can open a workspace with rows on one side and a diff on the other, like the Git status. The signatures in `red/plugin/workspace/` are declared, but their bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run. Improvements: none.

**Translate** the tests in `rust/red/src/plugin/workspace.rs`, `workspace/diff.rs` and `workspace/paired.rs`. Leave out those that only measure time. Shared models go into `testing.blood`.

**Replay `red/plugin/fixtures/workspaces.jsonl`:** 48 random walks with 50 steps each. `tools/recorder/red_parts/plugins/workspaces.rs` shows how they were recorded, and `screens.rs` next to it how a screen is written down: only the rows that changed, with their styles. `now` has what else changed.

- Compare each answer, each row with its text and styles, and `now`, after every step. The models and configs in the recording are JSON. If the port has no function to read them, because it reads Lua data instead, write a small one for the test, in one place.
- Rust red's `update` uses the bundled languages with the theme. Give the port the same highlighter.
- Split the walks over at least six `test` blocks, so that they run at the same time. Each counts its steps. A failure names the walk, the step and the first difference, and prints the steps since the last `open` or `update`.
- `red/ui/render_buffer` and the replay in `red/ui/recordings_tests.blood` may already have what you need for screens.

**Rules**

- Expected values come from the Rust tests or the recording, never worked out by hand. Each test keeps its name as a sentence, its inputs and its expected values.
- Test files read well and stay under 500 lines. If a signature makes a test impossible, don't change it, and say so in your reply.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
