"""Texts without a name, for tools/crash-files --nameless.

Several reds one after another in the same folder, with files and with texts without a name. They end with `:q`, `:wq`,
`:qa!`, SIGKILL, SIGTERM or a closed terminal, and the next one is plain `red`, `red FILE` or `red --resume`. After the last
one, two rules hold for each line that was typed, unless the run gave it up on purpose: with `:bd!`, or with `:qa!` for a file
that has a name.
  - In half of the runs, the user first only looks: `red`, and then `red --resume` a few times. They save files that have a
    name, and leave the other texts with `:q`. Each line has to turn up.
  - Then they save every text that `red` and `red --resume` show. Each line has to be in a file.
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

    def quits(self, line, seconds):
        self.user.window.type(f"{self.files.TO_THE_TEXT}{line}\r")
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
            if self.quits(end, 1.5):
                return
            self.tell("  red stays, so :qa!")
        self.give_up([text.words for text in self.open_texts() if text.path and text.dirty])
        assert self.quits(":qa!", 10), "`:qa!` doesn't quit"

    def look(self, seen):
        """Adds every open text to `seen`. Saves files that have a name, and leaves the other texts with `:q`."""
        for _ in self.open_texts():
            self.user.window.type(f"{self.files.TO_THE_TEXT}\x1b[18~")  # F7 goes to the next one.
            self.user.settle()
            shown, = [text for text in self.open_texts() if text.active]
            seen.append(shown.words)
            if shown.path and shown.dirty:
                self.user.command(f"w! kept-{self.kept}.txt")
                self.user.settle()
                self.kept += 1
        self.tell(f"  shows {[word for word in self.user.typed if any(word in text for text in seen)]} so far, :q")
        assert self.quits(":q", 10), f"`:q` doesn't quit: {self.files.plain(self.user.window.seen)[-600:]}"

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
        assert self.quits(":qa!", 10), "`:qa!` doesn't quit"
        return count

    def missing(self, seen=()):
        texts = [*seen, *(path.read_text() for path in self.folder.glob("*.txt"))]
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

    looks, seen = 0, []
    if rng.random() < 0.5:
        assert reds.start(), "plain red doesn't start"
        reds.look(seen)
        while looks < count + 3 and reds.missing(seen) and reds.start("--resume"):
            reds.look(seen)
            looks += 1
        assert not reds.missing(seen), f"{reds.missing(seen)} never turn up, after {looks} times --resume:\n" + "\n".join(reds.story)

    assert reds.start(), "plain red doesn't start"
    reds.save_all()
    tries = 0
    while tries < count + 3 and reds.missing() and reds.start("--resume"):
        reds.save_all()
        tries += 1
    if reds.missing():
        assert reds.start(), "plain red doesn't start"
        reds.save_all()
    assert not reds.missing(), f"{reds.missing()} are in no file, after {tries} times --resume:\n" + "\n".join(reds.story)
    return {"windows": count, "lines kept": len(reds.user.typed), "times --resume to look": looks, "times --resume to save": tries}
