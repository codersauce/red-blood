# Session files from Rust red

`snapshots.jsonl` holds crash sessions that the unchanged Rust red wrote, one scenario per line: `name`, `files`, `keys`, `end`, and under `crash` and `workspace` the exact text of `latest.json` and `previous.json`. `tools/recorder/record-sessions` makes it, and `--check` compares a second run without times and random IDs.

`open_insertion` was killed while text was being typed. Whether a `previous` exists depends on how long the scenario took.

`split_views.jsonl` is from the same recorder. A window shows a plugin's scratch buffer, a lesson or the tour there, and red ends normally or is killed. `saved` is the session file that counts then: the folder's after a normal end, the crash session after `kill`. `back` is the crash session of the next start, which only quits, so it shows what came back. The port gives the window under the tour back and never saves the tour's text, so it differs from the `tour_` lines. `--port PROGRAM` plays the others in the finished port and compares them.
