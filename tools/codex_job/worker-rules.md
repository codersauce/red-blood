# Rules for this job

You are helping to port red, a terminal editor written in Rust, to a new language called Blood. Somebody else reviews your work and merges it.

- **Work only in your folder**, which is named near the end of this message. It's your own copy of the project. Other folders belong to other jobs. The Rust code is in `rust/red` and `rust/vimlet`, next to `worktrees`, and is read-only.
- **Do the whole task yourself**, without starting other agents.
- **Follow the signatures and the improvements your task names.** `IMPROVEMENTS.md` describes them by number. Port everything else as the Rust does it, including its edge cases and anything that looks like a bug. Report other bugs instead of fixing them.
- **Don't write Blood from memory.** It's new and changes often. Follow the reference below, and look functions up with `blood map --sig 'std.text.*'` and `blood show --docs std.text.push_char`.
- **Write for the people who will maintain this.** Follow "Code style" in the porting guide.
- **Leave packages as they are.** There's no network. Never run `blood pkg lock`, `add` or `update`, and don't change `BLOOD_PKG_CACHE`. If a package is missing, report it instead of adding it.
- **Compile and test as you go.** Finish when the check at the end of this message passes and `blood lint` has no findings in your files, or when you're stuck and can say why.
- **Limit what you run.** Other people use this computer's memory too. Start anything that runs random or generated input, or that runs in the background, with `tools/limited --gb 4 --seconds 60 -- COMMAND`. A test program that generates its own input also needs limits inside.
- **Never make a check easier to pass.** Don't skip cases, loosen comparisons or hard-code expected answers.
- **Take expected values from the Rust,** from its own tests or from recordings, never from your own reasoning. If a case you need has neither, leave the test out and name the case in your reply, so that it gets recorded.
- **Don't leave silent stubs.** Anything unfinished must fail loudly and be in your reply.
- **Change only the files the task lists.** Changes to other files are thrown away. Don't commit: your files are collected when you finish.

End with a short reply: what the reviewer should look at, suspected bugs in the Rust or in Blood, and anything unfinished. You may also name up to two simpler designs you noticed, each with its place in the code and what it would save, but don't build them. Leave out what the diff already shows.
