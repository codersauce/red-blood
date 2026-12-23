model: astra
kind: improve
write: pkg/lua/
check: blood test pkg/lua && blood test --release pkg/lua && pkg/lua/check-memory

# Remove the setting that only two wrong recordings needed

`red.json.encode` reports a refused value as an external error in red (`rust/red/src/plugin/lua/mod.rs`), without `runtime error: ` in front. Two recordings in `pkg/lua/fixtures/scripts.jsonl` had that prefix by mistake of the recorder. They're corrected now, so nothing needs the choice between the two kinds of error any more.

- Remove the parameter of `State.install_data` that chooses `.Runtime`, its type, `ENCODE_RUNTIME` and `RUNTIME_ERROR` with everything in Blood and C that only exists for them. Look at `callbacks.blood`, `callbacks.c`, `bridge.h`, `internal.h`, `bridge.blood`, `bench.blood` and the tests.
- `Refusal.runtime` stays, because red's check for arrays with holes does raise a runtime error. The recordings show it.
- Update the README if it mentions the setting.

Improvements: none.
