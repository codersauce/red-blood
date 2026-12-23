model: astra
effort: xhigh
kind: translate
write: red/config/schema/
write: red/config/load.blood
write: red/config/merge.blood
write: red/config/diagnostics.blood
write: red/config/locate.blood
write: red/config/user_values.blood
write: red/config/config_override.blood
write: red/config/decode.blood
write: red/config/toml_errors.blood
check: blood check && blood lint red/config && blood test red/config

# Port how red loads its config

Replace every `todo.port` that's left in `red/config` with the code of the Rust lines it names, in `rust/red/src/config.rs` and `config_override.rs`. The signatures and tests are finished. The actions, key bindings and commands are ported and tested. This task has no improvements.

- **Four recordings** hold what Rust red makes of a config, letter by letter: `default.json` (567 settings), `files.jsonl` (44 whole files, among them broken ones), `overrides.jsonl` (40) and `settings.jsonl` (1,988: every setting with a value of each type, with a typing mistake, and as a flag). A broken setting never takes the rest of the config down, and the user learns the line and the reason.
- **Error texts are serde's and toml's.** Find the smallest general way to get them: one decoder that knows what was expected and what it found, not a list of recorded cases. Blood's `toml` words syntax errors differently from the crate. If a recorded text can't be had in a general way, leave that test failing and list the lines in your reply. **Don't work around it** and don't touch the recordings. I'll decide then.
- **Read the Rust closely** where settings are merged, quarantined and recovered field by field: `config.rs:1538-2340`. The order of diagnostics counts.
- `finalize_language_configuration` belongs to `red.language`, which isn't ported. `check` for servers and the like only as far as the signatures here go.
- Loading red's own config of 888 lines with an average user config takes less than 20 ms in a release build. Say what you measured.
- Don't change a test, a fixture or `package.blood`. If one seems wrong, stop there and say why.
- Keep the Rust's names, order and rules. What looks like a bug gets ported as it is and named in your reply, with file, line and shortest input.
- If a signature turns out clumsy or wrong, use it if you can, and say in your reply what you'd change. A private helper may be added or dropped.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.
