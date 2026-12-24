model: astra
effort: high
kind: tests
write: red/plugin/bundled/
check: blood check && blood lint red/plugin && ! blood test red/plugin/bundled --timeout 120 2>&1 | grep refused\ red

# Translate the tests of red's bundled plugins

Red comes with 13 Lua plugins, which run unchanged in the port. They're in `red/assets/bundled/plugins`. The host that runs them is in `red/plugin/runtime/` and `red/plugin/lua/`. It's written and passes its own tests, but no bundled plugin has run on it yet. Write the tests that show that they work. Most should pass right away. If one fails, find out whether the test or the host is wrong. Never bend a test to the host: leave it failing, and describe the difference in your reply with the Rust line and the shortest input. Tests that need `red/plugin/registry/` stop at `todo.port`, since another job writes it now. No improvement is included here.

**Translate** the tests of single bundled plugins in `rust/red/src/plugin/runtime.rs` and `rust/red/src/plugin/git_refresh_tests.rs`: buffer picker, cool search, indent guides, inlay hints, fidget, project search, barbecue, git and git signs, session restore, neotree, the theme browser, and the symbols and references of language servers. One file for each plugin in `red/plugin/bundled/`, such as `neotree_tests.blood`, and shared helpers in `bundled/helpers_tests.blood`. Load the plugins from the bundled assets, not from a copy.

- Rust's tests of the instruction budget stay, such as neotree with a large listing. They show that the port counts instructions in the same way.
- Some Rust tests start `git`. Keep those that need a real repository in `bundled/git_live_tests.blood`, with the real service for programs. All others get scripted programs.

**Rules**

- Expected values come from the Rust tests or the recordings, never worked out by hand. Each test keeps its name as a sentence, its inputs and its expected values.
- `PluginRequest` is smaller here than in Rust: most requests are `.Call { owner, call, reply }` with a `HostCall` that has the fields of the Rust request. `red/plugin/host/request.blood` explains it.
- Leave out Husk, unless the same test makes sense for Lua. Leave out everything about the agent plugin (`bundled_agent_…`, `host_accepts_explicit_agent_context…`), which comes in a later phase. List in your reply what you left out and why.
- The clock, random numbers and programs come from services. Pass in test layers, so that no test waits or starts a program.
- Close every runtime at the end of a test, also when it fails.
- Test files read well and stay under 500 lines. Put shared helpers in the helper file named above, not into each file. If a signature makes a test impossible, don't change it, and say so in your reply.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
