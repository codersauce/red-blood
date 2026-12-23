model: ada
effort: xhigh
kind: translate
write: pkg/lua/
check: blood check && blood lint pkg/lua && blood test pkg/lua && pkg/lua/check-memory

# Run Lua scripts within red's limits

Write the bodies of `pkg/lua`, in Blood and C, for everything except `require`. The design is yours, reviewed and merged. All 110 scripts in `recordings_tests.blood` must pass, and so must the memory check you add.

**Changes to the design**

- **The Lua sources are in `pkg/lua/vendor`** now, unchanged. Workers can't edit that folder. Add them to `package.blood`.
- **`require` becomes a pause, not a call from C to the host.** A function that C finds by name can't reach the host's module list, because Blood has no global variables. Remove `install_require`, `Module`, `ModuleError`, `source_reply`, `red_lua_source` and the resolver. The next job adds it again: `require` yields, the turn says which module is missing, and the host resumes it with the text. I tried this in C, nested three deep. It worked, with mlua's tracebacks. Plugins call `require` only at the top of a file while it loads. Leave a place for it in `Turn`, but don't write it yet.
- `EncodeErrors` stays for now, only because the recorder worded two errors differently from red. Keep it in one place, so that it's easy to remove.

**The memory check**

`pkg/lua/check-memory` builds a C program with your C layer, the Lua sources and `-fsanitize=address,undefined`, and runs it. It has to finish within 30 seconds, and to fail if anything is wrong. It covers at least:

- every operation, with valid and with damaged input: too short, too long, wrong tags, lengths that overflow
- every allocation failing once, one after the other, during opening, loading, running, converting a value both ways, and creating an error message. Afterwards the state still works, or closes cleanly.
- handles that were released, belong to another state, or are of the wrong kind
- errors in finalizers, in `__index`, `__pairs`, `__close` and `__tostring`, and while the state closes
- values with many shared tables, cycles, and 64 levels
- closing a state with paused scripts

**Speed**

mlua on this kind of computer (`show_speed` in `tools/recorder/crates/src/lua.rs`):

| | mlua |
|---|---|
| A turn that asks with a small record and gets a number | 0.55 µs |
| 2,000 lines (records with two texts and a number) from Lua | 1.33 ms |
| The same lines to Lua | 0.95 ms |
| The same lines to JSON, inside Lua | 1.41 ms |

Ours may take 1.5 times as long. Add a `bench.blood` with the same four, like the one in `pkg/skim`, and report the numbers. Mark array tables and text keys cheaply, and reuse the buffers between calls.

**Also**

- Split the C into files that each do one thing (for example handles, values, running). A reader should find the place where Lua may jump out of a function, and see at each one what gets freed.
- `README.md`, with an example of a host that starts a function, answers its question and reads the result, the limits, and the licence of Lua. `pkg/skim/README.md` shows the form.
- If a recording can't be matched, stop there and say why. Don't change the recordings.
