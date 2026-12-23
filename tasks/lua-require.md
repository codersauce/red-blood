model: ada
effort: xhigh
kind: translate
write: pkg/lua/
check: blood check && blood lint pkg/lua && blood test pkg/lua && pkg/lua/check-memory

# Load Lua modules with `require`

A plugin loads its other files with `require("name")` while it gets loaded. Add that to `pkg/lua`, together with its tests. `rust/red/src/plugin/lua/source.rs`, `install_require`, says how red does it, and `pkg/lua/fixtures/modules.jsonl` has 30 scripts with what comes out. Finding and reading the files stays with red.

**How it works**

A Blood function that C finds by name can't reach the host's list of modules. So `require` pauses the script. The turn says which module is missing (`module` in `Turn.Waiting`), the host resumes with its text and chunk name, or with an error message, and `require` goes on: it loads the text, runs it in the same environment, and keeps the result. The module may call `require` itself, so this nests, up to 32 deep. I tried it in C with `lua_yieldk`, `lua_callk` and three modules inside each other, and it worked, with tracebacks like mlua's.

- C keeps the results and the names that are being loaded, in Lua's registry or in an upvalue, one set for each environment that gets a `require`. `red` is there from the start. A failed module isn't kept, and may be tried again.
- red closes `require` when the plugin is loaded. After that only modules that are there already can be had. Find a clear name for that.
- An ordinary pause and one for a module must not get mixed up: resuming the wrong way is an error, and the state still works afterwards.
- A paused `require` that gets released or whose state gets closed frees everything, also in the middle of nested ones.
- Lua can't pause inside a function that `table.sort` or `string.gsub` calls, nor in `State.call`. There `require` of a module that isn't loaded fails with a message that says so: `require "name" can't load a module here`. It's a difference from Rust red that the user knows about.
- The instruction limit counts everything between two `begin_turn`, so all modules together. The memory limit stays as it is.

**Checks**

- `modules_tests.blood` compares all 30 scripts, with the same helpers as `recordings_tests.blood`, and then runs `return 'alive'` in each state. The last two are about `red.json.encode`, which reports its errors without `runtime error: ` there (`EncodeErrors`).
- The messages and tracebacks have to be the same to the letter. If one can't be, stop there and say why. Don't change the recordings.
- Tests of your own for: resuming the wrong way, releasing and closing in the middle of nested modules, a module that pauses for another reason (`ask`), 32 and 33 nested modules, two environments in one state with a module of the same name, and `require` inside `table.sort`.
- `check-memory` covers it too: every allocation failing once during a nested `require`, and closing in the middle. It still finishes within 30 seconds.
- `bench.blood` stays as fast as it is.

Add a short section to `README.md` with an example of a host that answers with a module. Take what isn't needed any more out of the C layer and the comments.
