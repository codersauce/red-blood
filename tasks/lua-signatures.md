model: ada
effort: xhigh
kind: signatures
write: pkg/lua/
check: blood check && blood lint pkg/lua

# Design the package that runs red's Lua plugins

red runs its plugins with C Lua 5.5 through mlua. Declare our replacement, `pkg/lua`: the package file, all types and functions, the C layer's functions, and the test that compares us with the recordings. The bodies come in the next job, which will be yours too.

**What there is**

- `third_party/lua`: the C code, exactly as red builds it (with `LUA_USE_MACOSX` or `LUA_USE_LINUX`, and `-O2`). It stays unchanged. If the package file can't reach it there, say what you need.
- `probes/luaprobe`: a small test that worked. A script asks for something by yielding, and a Lua error comes back as a result. One round trip took 0.05 to 0.1 µs.
- `pkg/lua/fixtures`: 110 scripts, recorded with mlua under red's limits. The README explains the format.
- red's own host: `rust/red/src/plugin/lua/` (`mod.rs`, `value.rs`, `command.rs`, `source.rs`, `sdk.lua`). It gets ported much later, on top of this package.

**What the host needs**

- **A state** with a memory limit and an instruction limit per turn (64 MiB and 2,000,000, looked at every 500), the five libraries red opens, and the memory in use. Filetype rules use other limits, on another thread. A state never changes threads while it's in use.
- **Loading** a text chunk with a name and its own environment. Never compiled code.
- **Handles** to functions, tables and suspended coroutines, which the host keeps for as long as a plugin is loaded: `red.state`, commands, event handlers, tasks that wait for an answer. Choose how they're released. Using one that was released, or that belongs to another state, must be an error and never touch freed memory. Forgetting one may waste memory only until the state closes.
- **Turns:** start a function in a new coroutine, or resume one, with arguments. The result is finished, waiting, or failed. The values can contain functions at the top level and in fields that red reads one by one (`dialog_handlers`).
- **Values as plain data,** both ways, with the rules of `value.rs`: `red.json.null`, arrays that are marked as such, nesting up to 64 levels, 64 MiB in total, cycles, holes. Keep the path to a refused value apart from the reason, because red shows them in different ways. A plugin that draws sends a few thousand small values per turn, so think about what one transfer costs. I'd expect one call into C for a whole value instead of one per element.
- **Setting up tables:** read and write fields, set the environment, mark an array.
- **Functions the script calls directly:** `red.array`, `red.json.encode`, `red.json.decode` and `require`. They also run inside `table.sort` and `string.gsub`, where a script can't yield (the recordings have both). Passing a Blood function to C as a callback was refused in our test. C calling a Blood function by name, through `@export`, might work. Try it, and say what's best for each of the four. `require` finds its files through the host, and a module can load more modules.
- **Where a function was defined** (source and line).

**Rules for the C layer**

- A Lua error jumps over C frames. It must never jump over a Blood frame, or out of a call that Blood made without `lua_pcall` or `lua_resume` around it. That includes running out of memory while pushing a value.
- Keep it small. What Blood can do safely belongs in Blood.
- C can't be checked by Blood's compiler, so write at each function who owns what.

**What to write**

- Doc comments on everything public, and at the top of the main file how a host uses the package, in a few lines. One topic per file.
- Bodies call `todo.port("what goes here")`, with `todo` as a dependency (see `pkg/unicode/package.blood`). Small bodies can be real. For C, a header with the declarations is enough.
- `recordings_tests.blood`: runs all 110 scripts and compares every result, including the messages, and then the `return 'alive'`. It asserts how many ran, and shows the first five differences. Changing the recordings isn't allowed. If one of them seems wrong or not worth matching, say so.

**Reply with** the design decisions and what you rejected, what you tried out to be sure (`@export`, linking, error jumps), and how you'd test the C layer for memory errors in the next job (for example a C program built with `-fsanitize=address,undefined`).
