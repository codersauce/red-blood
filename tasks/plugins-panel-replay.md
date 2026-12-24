model: astra
effort: high
kind: tests
write: red/plugin/panel/recordings/
check: blood check && blood lint red/plugin && blood build red -o /tmp/plugins-panel-replay-red

# Replay red's recorded walks through its side panels

`red/plugin/fixtures/panels.jsonl` has 96 random walks through Rust red's side panels, and one more line about busy panels. The panels are ported in `red/plugin/panel/`. Write the test that plays the walks in the port and compares each step. `tools/recorder/red_parts/plugins/panels.rs` shows how they were recorded, `screens.rs` next to it how a screen is written down (only the rows that changed, with their styles), and `now` has everything else that changed. `red/plugin/workspace/walks_tests.blood` and `walk_steps_tests.blood` do the same for workspaces, so use them as a model, and use their helpers for screens instead of writing new ones.

- Compare after every step: the answer, each row with its text and styles, and `now`. Don't leave out a field. If one can't be compared, say why in your reply.
- Configs, blocks and actions are JSON in the recording. `red/plugin/calls/recorded.blood` or `red/session/` may read them already.
- The time comes from the test, not from the clock.
- Split the walks over eight `test` blocks, so that they run at the same time. Each checks how many steps it played. A failure names the walk, the step and the first difference, and prints the steps since the panels were last created or restored, short enough to read.
- All files are tests or helpers for tests, so their names end in `_tests.blood`.

Improvement 24 in `IMPROVEMENTS.md` is included, and no other one. Clicks, drags and links ask for what's drawn, so some of Rust's recorded answers will differ on purpose, such as clicks into a row of shortcuts or a picker's header. A click on a margin, a divider or the row of hints focuses the pane as in Rust, but it hits no button and no tab. **Don't leave these out and don't accept them in the test.** Let them fail.

**Your reply matters as much as the code.** Group all differences by cause. For each cause, give the walk, the step, the smallest version, both results, the Rust line and the Blood line, and say which of these it is:

1. a mistake in the port,
2. a mistake in the test,
3. on purpose, because of improvement 24.

Don't change the port. After the first difference a walk is usually off track, so for causes of the third kind find out how many walks go on correctly behind it.

Test files read well and stay under 500 lines. All files of this package share the namespace `red.plugin`, so give private helpers names that can't collide.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
