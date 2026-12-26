"""Texts without a name, for tools/crash-files --nameless.

Several reds one after another in the same folder, with files and with texts without a name. They end with `:q`, `:wq`,
`:qa!`, SIGKILL, SIGTERM or a closed terminal, and the next one is plain `red`, `red FILE` or `red --resume`. After the last
one, everything unsaved that turns up in `red` or `red --resume` gets saved with ordinary commands. Then each line that was
typed has to be in some file, unless the run gave it up on purpose: with `:bd!`, or with `:qa!` for a file that has a name.
"""
import signal

FILES = ["one.txt", "two.txt"]
ENDS = [":q", ":q", ":wq", ":qa!", "SIGKILL", "SIGKILL", "SIGHUP", "SIGTERM"]


class Reds:
    def __init__(self, crash_files, binary, home, rng, windows):
        self.files, self.binary, self.home, self.rng, self.windows = crash_files, binary, home, rng, windows
        self.user = crash_files.User(home, rng, False)
        self.folder = home / "folder"
        self.story, self.kept = [], 0
        for name in FILES:
            (self.folder / name).write_text(f"file {name}\n")

    def tell(self, line):
        self.story.append(line)
        with open(self.home / "steps", "a") as file:
            file.write(line + "\n")

    def start(self, *arguments):
        """Whether red starts. `--resume` says so if there's nothing to resume."""
        self.tell(f"red {' '.join(arguments)}")
        self.user.window = window = self.files.crash_red.Window(self.binary, self.home, *arguments)
        self.windows.append(window)
        if window.wait_for(rb"NORMAL|session snapshots found") and b"NORMAL" in window.seen:
            window.read(0.4)
            return True
        assert b"session snapshots found" in window.seen, f"no text shows: {self.files.plain(window.seen)[-600:]}"
        window.end(None)
        return False

    def ends_by_itself(self, seconds=1.5):
        for _ in range(int(seconds / 0.05)):
            if not self.user.window.read(0.05):
                assert self.user.window.end(None) == 0, "red ends with an error"
                return True
        return False

    def open_texts(self):
        return self.user.open_texts("now")

    def give_up(self, texts):
        """These lines are no longer wanted. They may still turn up somewhere."""
        gone = [word for word in self.user.typed if any(word in text for text in texts)]
        self.user.typed = [word for word in self.user.typed if word not in gone]
        self.tell(f"  gives up {gone}")

    def step(self):
        chosen = self.rng.random()
        if chosen < 0.6:
            self.user.type_line()
            self.tell(f"  types {self.user.typed[-1]}")
            return
        if chosen < 0.72:
            line = "enew"
        elif chosen < 0.84:
            line = f"e {self.rng.choice(FILES)}"
        elif chosen < 0.90:
            line = "w"
        elif chosen < 0.95:
            line = f"w named-{len(self.story)}.txt"
        else:
            self.user.settle()
            self.give_up([text.words for text in self.open_texts() if text.active and text.dirty])
            line = "bd!"
        self.tell(f"  :{line}")
        self.user.command(line)

    def finish(self):
        """Ends this red. If it doesn't want to quit because of unsaved files, the user gives those up."""
        end = self.rng.choice(ENDS)
        self.user.settle()
        self.tell(f"  {end}")
        if end.startswith("SIG"):
            assert self.user.window.end(getattr(signal, end)) is not None, f"{end} doesn't end red"
            return
        if end != ":qa!":
            self.user.command(end[1:])
            if self.ends_by_itself():
                return
            self.tell("  red stays, so :qa!")
        self.give_up([text.words for text in self.open_texts() if text.path and text.dirty])
        self.user.window.type(f"{self.files.TO_THE_TEXT}:qa!\r")
        assert self.ends_by_itself(10), "`:qa!` doesn't quit"

    def save_all(self):
        """Saves each unsaved text under a name of its own and quits. Returns how many there were."""
        count = 0
        while any(text.dirty and text.words.strip() for text in self.open_texts()):
            assert count < 30, "red always has one more unsaved text"
            self.user.window.type(f"{self.files.TO_THE_TEXT}\x1b[19~")  # F8 goes to one of them.
            self.user.settle()
            file = self.folder / f"kept-{self.kept}.txt"
            self.user.command(f"w! {file.name}")
            self.user.settle()
            assert file.exists(), f"red doesn't write {file.name}: {self.files.plain(self.user.window.seen)[-600:]}"
            self.kept += 1
            count += 1
        self.tell(f"  saves {count} texts")
        self.user.window.type(f"{self.files.TO_THE_TEXT}:qa!\r")
        assert self.ends_by_itself(10), "`:qa!` doesn't quit"
        return count

    def missing(self):
        texts = [path.read_text() for path in self.folder.glob("*.txt")]
        return [word for word in self.user.typed if not any(word in text for text in texts)]


def run(crash_files, binary, home, rng, windows):
    reds = Reds(crash_files, binary, home, rng, windows)
    count = rng.randint(2, 7)
    for _ in range(count):
        way = rng.choice([[], [], ["--resume"], ["--resume"], [rng.choice(FILES)]])
        if not reds.start(*way):
            assert reds.start(), "plain red doesn't start"
        for _ in range(rng.randint(1, 7)):
            reds.step()
        reds.finish()

    assert reds.start(), "plain red doesn't start"
    reds.save_all()
    tries = 0
    while tries < count + 3 and reds.missing() and reds.start("--resume"):
        reds.save_all()
        tries += 1
    if reds.missing():
        assert reds.start(), "plain red doesn't start"
        reds.save_all()
    assert not reds.missing(), f"{reds.missing()} never turn up again, after {tries} times --resume:\n" + "\n".join(reds.story)
    return {"windows": count, "lines kept": len(reds.user.typed), "times --resume at the end": tries}
