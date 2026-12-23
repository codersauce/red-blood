model: astra
kind: improve
write: vimlet/engine/put.blood
write: vimlet/engine/edits/resolve.blood
check: blood check && blood lint vimlet && blood test pkg/vimlet_host vimlet/registers_tests.blood

# Pasted lines always end with a line break

A host can fill a register with whole lines (`Shape.Line`) whose text has no line break at the end. Pasting it joins two lines or loses the last character. Fix that. This task is improvement 31 in `IMPROVEMENTS.md`.

- **The check** is `pkg/vimlet_host/paste_tests.blood`, which compares 186 pastes with Neovim, each with and without the line break in the register. It fails today.
- **One place decides.** Pasting adds the missing line break to the text it pastes, so that both `put.blood` and `edits/resolve.blood` can rely on it. Then remove the code and comments there that deal with a missing one, but only where it can't be missing any more. A register of characters can still be pasted over whole lines.
- **The register keeps what the host put in.** `Register.from_text` and the recorded registers don't change.
- **Don't copy** the text of a register that already ends with a line break.
- An empty register behaves as before.
- Two other bugs that the test names in its recorder stay as they are: the cursor after pasting indented lines, and `<C-v>P` at the end of a line.

In your reply, say which special cases went away and which had to stay.
