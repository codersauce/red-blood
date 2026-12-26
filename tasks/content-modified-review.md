model: ada
effort: high
kind: review

# Review questions that a language server breaks off

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

`tasks/content-modified-rust.diff` is the change in Rust red. `rust/red` here is older and doesn't have it. The port of that change is in these files:

- `red/lsp/client/questions.blood` (new), and its uses in `red/lsp/client/{state,requests,receive,documents}.blood`
- `red/lsp/messages.blood`: `is_question`, `content_modified`, `is_content_modified`
- `red/lsp/manager/requests.blood`: `broken_off_questions`, `give_up_question`
- `red/lsp/workspace/settings.blood`: `apply_cache_priming`
- `red/editor/language_servers/{events,requests}.blood`: `give_up_unwanted_questions`, `wants_answer`, `publish_response_error`
- `red/editor/lookups/{hover,signature_help}.blood`, `red/editor/completion/request.blood`
- tests: `red/lsp/client/questions_tests.blood`, `red/editor/language_servers/questions_tests.blood`

The port has no pending maps next to its request table. A request stays in the table of `red/lsp/waiting.blood` until it ends, also while it waits to be asked again.

Known and accepted: a change of the text before the server was ready also makes a question outdated here, and Rust red forgets it.

Questions:

- Where does the port behave differently from the Rust change, for hover, definitions, parameters, completion, and questions of agents and plugins?
- Can a question get lost, be answered twice, be asked twice at once, or never end? Think of cancelling, a restart of the server, a server that takes nothing for a while, a time limit in the middle, a late answer, and documents that are closed.
- Does the editor wake up in time for the next attempt, without spinning meanwhile?
- Does Ctrl-O after a definition that failed or was replaced still work?

Try your suspicions with small tests. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.
