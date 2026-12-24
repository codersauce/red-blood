# Session files from Rust red

`snapshots.jsonl` holds crash sessions that the unchanged Rust red wrote, one scenario per line: `name`, `files`, `keys`, `end`, and under `crash` and `workspace` the exact text of `latest.json` and `previous.json`. `tools/recorder/record-sessions` makes it, and `--check` compares a second run without times and random IDs.

`open_insertion` was killed while text was being typed. Whether a `previous` exists depends on how long the scenario took.
