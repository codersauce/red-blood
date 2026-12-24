model: astra
effort: high
kind: tests
write: red/plugin/process/manager_tests.blood
write: red/plugin/process/output_tests.blood
write: red/plugin/process/live_tests.blood
write: red/plugin/process/testing.blood
write: red/plugin/companion_tests.blood
write: red/plugin/timer_stats_tests.blood
write: red/plugin/modules_tests.blood
write: red/plugin/source_tests.blood
check: blood check && blood lint red/plugin

# Translate the tests for the programs, companions and sources of red's plugins

The signatures in `red/plugin/process/manager.blood`, `companion.blood`, `timer_stats.blood`, `modules.blood` and `source.blood` are declared, but most bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run.

**Translate** every test in `rust/red/src/plugin/process.rs` and `plugin/companion.rs`, and those in `plugin/lua/tests.rs` and `plugin/registry.rs` that concern only `plugin/lua/source.rs` or `plugin/source.rs`: module names, limits of a source, links, a module that's missing, and which files get watched. Keep each name as a sentence, its inputs and its expected values. List in your reply what you left out and why.

**Improvement 3** changes how this works: no threads per pipe and no polling. The programs run on `red.system.children`, whose `README.md` explains its mailboxes. What a plugin sees stays as in Rust: the same events in the same order for each stream, the same limits and the same texts.

- Most tests use a recorded `PluginPrograms` layer that starts nothing. It issues `PluginProgram.Recorded` numbers, notes every call, and hands out the events that the test gave it. With it, test what Rust's tests can't:
  - a launch that fails late gives `Error` and then `Exit`
  - `shutdown_plugin` drops queued events, so that a plugin that gets loaded again never sees those of the old one
  - two busy programs take turns when only 16 events fit
  - companion calls of one owner run in order, a request's time only starts with its launch, and calls of other owners go on after a failure
  - `$cancel` waits its turn, stops the program and answers `{"cancelled":true}`
- `live_tests.blood` runs the Rust tests that need real programs, with `/bin/sh` and the real service. Wait for events, never for a fixed time. Release every program when the test ends, also when it fails. See `red/system/children/run_tests.blood` for how to open the service in a test.

**Rules**

- Expected values come from the Rust tests, never worked out by hand. For the new cases above, the doc comments of the signatures decide.
- Put shared helpers in `red/plugin/process/testing.blood`. Test files should read well, too, and stay under 500 lines.
- If a signature makes a test impossible, don't change it. Say so in your reply.
- Use only this project, `rust/red`, `rust/vimlet` and Blood's own documentation. Don't look for other ports of red.
