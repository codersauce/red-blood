# What Rust red's Lua does

`tools/recorder/record-crates lua` writes `scripts.jsonl` with mlua 0.12.3, in the environment and with the limits that red gives its plugins. Each line has a script, the replies to what it yields, and one result per turn:

- `{"values": […], "finished": …}`: what the script yielded or returned. A function shows as `{"function": true}`. A value that red refuses to take shows as `{"refused": message}`, with the path to it in front.
- `{"error": message}`: the turn failed. The text includes mlua's prefix and the traceback. `ADDRESS` stands for a number that differs in each run.

A reply of `null` resumes the script without a value. `ask` is `coroutine.yield`. After each script, `return 'alive'` still worked in the same state.
