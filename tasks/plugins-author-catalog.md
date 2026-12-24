model: astra
effort: high
kind: translation
write: red/assets/lua_catalog.blood
write: red/assets/lua_catalog/
write: red/plugin/author/author.blood
write: red/plugin/author/catalog.blood
write: red/plugin/author/cli.blood
write: red/plugin/author/output.blood
write: red/plugin/author/skills.blood
write: red/plugin/author/templates.blood
check: ! grep -rn "todo.port" red/assets/lua_catalog.blood red/plugin/author/author.blood red/plugin/author/catalog.blood red/plugin/author/cli.blood red/plugin/author/skills.blood red/plugin/author/templates.blood && blood check && blood lint red && blood test red/plugin/author --timeout 120 -k "Plugin api describes" -k "Plugin example prints" -k "Plugin sdk prints" -k "Plugin skill shows" -k "Skill setup" && blood build red -o .blood/red-check

# The tools for people who write plugins

Write every body that still calls `todo.port` in `red/assets/lua_catalog.blood` and in `author`, `catalog`, `cli`, `skills` and `templates` of `red/plugin/author/`. The Rust is `rust/red/src/assets/lua_catalog.rs` and `rust/red/src/plugin/author/{mod,cli,skills,templates}.rs`. The declarations and their doc comments say what has to hold.

The tests in `red/plugin/author/` run the commands and compare the output byte by byte with `red/plugin/fixtures/author.jsonl`: `red plugin api`, `example`, `sdk`, `skill`, `new` and `check`. The check names the ones that only need your files. Another job writes `worker.blood`, `fixture.blood` and `red/plugin/lua/check.blood` at the same time, which `new`, `check`, `test` and `try` need, so their tests keep stopping there.

**Improvement 20** in `IMPROVEMENTS.md` is included, and no other one: the 149 host calls are described once, in `red/plugin/calls/table.blood`. The catalog reads what it says about a call from there and from the annotated Lua file, as the doc comments describe, and doesn't get a list of its own.

**Look closely at:**

- **The order and the spelling of everything printed,** for people and as JSON. Rust prints objects with sorted keys, and numbers and escapes in serde's way.
- **Which file gets written, and when.** `skill setup` and `remove` never touch a file that the user has edited, `new` never writes into a folder that exists, and nothing half written is left behind after a failure.
- **Permissions and symbolic links,** which the recordings contain.
- **The search in the catalog,** with its ranking and the wording when nothing or too much is found.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. All files of this package share the namespace `red.plugin`, and other jobs write in it at the same time, so give new private helpers names that can't collide. Don't change a signature that other files use, unless it's necessary, and say so if you do. If a test is wrong, don't work around it, but say why in your reply. No `todo.port` may remain in the files you write, except where this task says so.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
