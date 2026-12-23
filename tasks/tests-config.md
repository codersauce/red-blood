model: astra
effort: high
kind: tests
write: red/config/config_tests.blood
write: red/config/config_override_tests.blood
write: red/config/keymap_tests.blood
write: red/config/schema_tests.blood
write: red/config/recordings_tests.blood
write: red/config/command_tests.blood
write: red/config/action_tests.blood
write: red/config/notification_tests.blood
check: blood check && blood lint red/config

# Translate the tests for red's config layer

The signatures of `red.config` are declared, but most bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run.

**Translate** every test in `rust/red/src/config.rs`, `config_override.rs`, `action.rs`, `action/keys.rs`, `command.rs`, `editing_model.rs` and `notification.rs` that concerns a function declared in Blood. Keep its name as a sentence, its inputs and its expected values. Leave out what writes a config (phase 4), Helix, Husk and Revide, and list in your reply what you left out.

**Compare with the recordings** in `red/config/fixtures`. `tools/recorder/red_parts/config.rs` shows how each file was recorded, with the inputs and what each field means. The tests make the same calls in Blood:

- `default.json`: all settings of red's own config, each with its path.
- `files.jsonl` (44): whole config files, among them broken ones. `overrides.jsonl` (40): what `-c` can say.
- `settings.jsonl` (1,988): every setting with a value of each type, with a typing mistake, and as a flag.
- `actions.jsonl` (26): actions and key bindings as JSON, with serde's error texts.
- Every test checks how many lines it has compared, so that an empty file can't pass. A comparison that fails should say which line and field differ, and in what. One that fails for many lines should list the first ten, not stop at the first.

The recordings write settings as serde does. `Config.to_toml` or the types' own JSON give you that form. Settings that the port leaves out on purpose are Helix's and Husk's, and the recordings have neither. **Don't leave out or loosen anything else.** If serde's or TOML's wording can't match, still write the exact comparison, and tell me which lines you expect to fail.

**Rules**

- Expected values come from the Rust tests or the recordings, never worked out by hand.
- Use `red/theme/recordings_tests.blood` as a model. Files go into temporary folders or `std.sys.MemFs`. Never read the user's own config. Put shared helpers in one place. Test files should read well, too, and stay under 500 lines.
- If a signature makes a test impossible, don't change it. Say so in your reply.
