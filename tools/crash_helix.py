"""The part of tools/crash-red that edits in Helix mode: `tools/crash-red --helix`.

The keys are those of `tools/compare-keys --helix`, without its mouse and its resizes. Here they also run shell commands, work
with many selections at once, go back and forth in the history, and change between two files. What has to come back is the
port's own text without a crash, as with --big, because Rust red's player runs no shell commands. Whether that text is
right is a question for compare-keys.

A shell command changes the text some time after its last key. So this copy of the port only marks a key as done when no such
command is running any more and the journal has what it did. The next key waits for that, because red drops the result if
something else happens first. The crash doesn't wait, so some kills come while a command runs.
"""
import time

PLACE = "red/editor/service_background.blood"
FINISH = """priv fn service_session(mut editor: Editor, services: Services) needs { SessionStorage, red.syntax.highlighter.Queries } {
    finish_journal_action(mut editor, services)
"""
SHELL_ENDS = [
    ("red/editor/state/children.blood", "        if service_felix_shell(mut editor, host, services) { changed = true }\n",
     "        let waited = editor.felix.shell_job.is_some()\n"
     "        if service_felix_shell(mut editor, host, services) { changed = true }\n"
     "        if waited && editor.felix.shell_job.is_none() { editor.felix.crash_mark_waits = true }\n"),
    ("red/editor/state/felix.blood", "    priv shell_job: Option<FelixShellState>\n",
     "    priv shell_job: Option<FelixShellState>\n    priv crash_mark_waits: bool = false\n"),
    (PLACE, FINISH, FINISH + """    if editor.felix.crash_mark_waits {
        editor.felix.crash_mark_waits = false
        let _ = try std.os.Libc.write(9, ">")
    }
"""),
]
# Leaves the last action out of the journal until the next one comes. Every check of the text has to notice that.
LATE = ("red/editor/session/journal.blood", "    while journal.waiting.front() is .Some(frame) {",
        "    while journal.waiting.len() > 1 && journal.waiting.front() is .Some(frame) {")
BETWEEN = "\n=== the second file ===\n"
FIRST = "alpha beta\ngamma (delta) epsilon\n\nzeta \"eta\" theta\n    iota kappa\n"
SECOND = "one two\n[three] four\nfive\n"
START = FIRST + BETWEEN + SECOND
COMMANDS = ["tr a-z A-Z", "sort", "cat", "sed s/a/bb/", "printf new", "printf '1\\n2\\n'", "false", "echo no >&2", "sleep 0.1; cat"]
WAITS = ("Enter", "q")  # After these a shell command can be running, also one in a macro.


def watch(watch):
    """The change of crash-red, but a key that starts a shell command isn't done yet, and F11 writes both files."""
    for old, new in ((f'    if key {{ let _ = try std.os.Libc.write(9, ">") }}', '    if key && editor.felix.shell_job.is_none() { let _ = try std.os.Libc.write(9, ">") }'),
                     ("editor.buffers()[0].contents()", '"${editor.buffers()[0].contents()}\\n=== the second file ===\\n${editor.buffers()[1].contents()}"')):
        assert watch.count(old) == 1, "crash-red writes its marks in another way now"
        watch = watch.replace(old, new)
    return watch


def random_keys(compare, rng):
    def shell():
        command = [*rng.choice(COMMANDS), "Enter"]
        return [*rng.choice([["|"], ["|"], ["A-|"], ["!"], ["!"], ["A-!"], ["$"], [":", *"pipe "], [":", *"insert-output "]]), *command]

    def many():
        some = rng.choice([["%", "s", *rng.choice(["a", "e", "t", "\\w+", "[aeiou]"]), "Enter"], ["%", "A-s"], ["C"], ["2", "C"], ["C", "C"]])
        return [*some, *compare.helix_edit(rng), *rng.choice([[], [","], ["A-,"]])]

    def history():
        way, count = rng.choice(["earlier", "later"]), rng.choice(["", " 1", " 2", " 5"])
        return rng.choice([["u"], ["u", "u"], ["U"], ["A-u"], ["A-U"], ["3", "u"], [":", *way, *count, "Enter"]])

    def kept(make):
        """Leaves out what this red can't type, and Ctrl-w q, which can end it."""
        while True:
            keys = make(rng)
            closes = any(before == "C-w" and key == "q" for before, key in zip(keys, keys[1:]))
            if not closes and not any(key[0].isdigit() and "x" in key for key in keys):
                return keys

    pieces = [(8, lambda: kept(compare.helix_edit)), (4, lambda: kept(compare.helix_step)), (1, lambda: kept(compare.helix_macro)),
              (1, lambda: compare.helix_space(rng)), (1, lambda: compare.helix_typed_command(rng)), (1, lambda: compare.helix_structure(rng)),
              (3, many), (3, shell), (3, history), (2, lambda: [":", "b", "n", "Enter"]), (1, lambda: ["write"])]
    weights, makes = zip(*pieces)
    return [key for _ in range(rng.randint(3, 25)) for key in rng.choices(makes, weights)[0]()]


def sent(key):
    """Alt as a Kitty terminal sends it. What's left is for crash-red."""
    return f"\x1b[{ord(key[2])};3u" if key.startswith("A-") else " " if key == "Space" else None


def two_files(home, config, file):
    """Before the first table, so that it isn't part of one. Returns both files."""
    config = config / "config.toml"
    config.write_text('editing_model = "helix"\n' + config.read_text())
    file.write_text(FIRST)
    second = home / "second"
    second.write_text(SECOND)
    return [file, second]


def settle(window, home, count):
    """Waits until red has marked so many keys as done, or gives up after a while."""
    end = time.time() + 15
    while (home / "marks").read_bytes().count(b">") < count:
        if time.time() > end or not window.read(0.005):
            return False
    return True


def both_texts(written, window, files, home, name, before=""):
    """The text of both files. In Helix mode, `:w other` makes that the current file. So `files` gets the new names."""
    texts = []
    for n, file in enumerate(files):
        window.type(f":e {file}\r")
        window.read(0.3)
        window.seen = b""
        files[n] = home / f"{name}{n}"
        texts.append(written(window, files[n], before))
    return BETWEEN.join(texts)
