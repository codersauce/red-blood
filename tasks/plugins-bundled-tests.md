model: astra
effort: high
kind: tests
write: red/plugin/bundled/
check: blood check && blood lint red/plugin

# Translate the tests of red's bundled plugins

Red comes with 13 Lua plugins, which run unchanged in the port. They're in `red/assets/bundled/plugins`. The host that runs them is declared in `red/plugin/runtime/` and `red/plugin/lua/`, but its bodies still call `todo.port`. Write the tests that show that the plugins work on it. They compile now and fail when they run. No improvement is included here.

**Translate** the tests of single bundled plugins in `rust/red/src/plugin/runtime.rs` and `rust/red/src/plugin/git_refresh_tests.rs`: buffer picker, cool search, indent guides, inlay hints, fidget, project search, barbecue, git and git signs, session restore, neotree, the theme browser, and the symbols and references of language servers. One file for each plugin in `red/plugin/bundled/`, such as `neotree_tests.blood`, and shared helpers in `bundled/testing.blood`. Load the plugins from the bundled assets, not from a copy.

- Rust's tests of the instruction budget stay, such as neotree with a large listing. They show that the port counts instructions in the same way.
- Some Rust tests start `git`. Keep those that need a real repository in `bundled/git_live_tests.blood`, with the real service for programs. All others get scripted programs.

**Rules**

- Expected values come from the Rust tests or the recordings, never worked out by hand. Each test keeps its name as a sentence, its inputs and its expected values.
- `PluginRequest` is smaller here than in Rust: most requests are `.Call { owner, call, reply }` with a `HostCall` that has the fields of the Rust request. `red/plugin/host/request.blood` explains it.
- Leave out Husk, unless the same test makes sense for Lua. Leave out everything about the agent plugin (`bundled_agent_…`, `host_accepts_explicit_agent_context…`), which comes in a later phase. List in your reply what you left out and why.
- The clock, random numbers and programs come from services. Pass in test layers, so that no test waits or starts a program.
- Close every runtime at the end of a test, also when it fails.
- Test files read well and stay under 500 lines. Put shared helpers in the `testing.blood` named above, not into each file. If a signature makes a test impossible, don't change it, and say so in your reply.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
