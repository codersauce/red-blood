"""Texts without a name, for tools/crash-files --nameless.

Several reds one after another in the same folder, with files and with texts without a name. They end with `:q`, `:wq`,
`:qa!`, SIGKILL, SIGTERM or a closed terminal, and the next one is plain `red`, `red FILE` or `red --resume`. After the last
one, two rules hold for each line that was typed, unless the run gave it up on purpose: with `:bd!`, or with `:qa!` for a file
that has a name.
  - In half of the runs, the user first only looks: `red`, and then `red --resume` a few times. They save files that have a
    name, and leave the other texts with `:q`. Each line has to turn up.
  - Then they save every text that `red` and `red --resume` show. Each line has to be in a file.
"""
import re
import time

FILES = ["one.txt", "two.txt"]
ENDS = [":q", ":q", ":wq", ":qa!", "SIGKILL", "SIGKILL", "SIGHUP", "SIGTERM"]


class Reds:
    """One window after another. With `first`, another one at the same time: both write into the same story."""

    def __init__(self, crash_files, binary, home, rng, windows, first=None):
        self.files, self.binary, self.home, self.rng, self.windows = crash_files, binary, home, rng, windows
        self.user = crash_files.User(home, rng, False)
        self.folder = home / "folder"
        self.story, self.kept, self.name, self.running = [], 0, "", False
        self.first, self.slowest = first or self, 0  # The longest wait for a save.
        self.together = first.together if first else []
        self.together.append(self)
        if first:
            self.story, self.user.typed, self.name = first.story, first.user.typed, str(len(self.together))
            self.user.unfinished = first.user.unfinished
            self.user.lines = 1000 * (len(self.together) - 1)
            return
        for name in FILES:
            (self.folder / name).write_text(f"file {name}\n")

    def tell(self, line):
        line = f"{self.name:2}{line}" if self.name else line
        self.story.append(line)
        with open(self.home / "steps", "a") as file:
            file.write(line + "\n")

    def start(self, *arguments):
        """Whether red starts. `--resume` says so if there's nothing to resume, or only what another red still has open."""
        nothing = b"session snapshots found|already open in another Red window" if self.somebody_runs() else b"session snapshots found"
        self.tell(f"red {' '.join(arguments)}")
        window = self.user.start(self.binary, len(self.windows), *arguments)
        self.windows.append(window)
        if window.wait_for(b"NORMAL|" + nothing) and b"NORMAL" in window.seen:
            window.read(0.4)
            self.running = True
            return True
        assert re.search(nothing, window.seen), f"no text shows: {self.files.plain(window.seen)[-600:]}"
        window.end(None)
        self.tell("  has nothing to resume")
        return False

    def somebody_runs(self):
        return any(red.running for red in self.together)

    def quits(self, line):
        """Whether red quits. A slow one that will quit doesn't answer any more, so only an answer means that it stays."""
        self.user.window.type(f"{self.files.TO_THE_TEXT}{line}\r")
        began, asked = time.time(), False
        while self.user.window.read(0.05):
            if asked and self.user.has_told():
                return False
            if not asked and time.time() > began + 1.5:
                self.user.ask_for_texts()
                asked = True
            assert time.time() < began + 30, f"after {line} red neither quits nor answers: {self.files.plain(self.user.window.seen)[-600:]}"
        assert self.user.window.end(None) == 0, "red ends with an error"
        self.running = False
        return True

    def open_texts(self):
        return self.user.open_texts("now")

    def give_up(self, texts):
        """The lines that aren't saved are no longer wanted. They may still turn up somewhere."""
        gone = [word for word in self.missing() if any(word in text for text in texts)]
        self.user.typed[:] = [word for word in self.user.typed if word not in gone]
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
            line = f"w named-{self.name}{len(self.story)}.txt"
        else:
            self.user.settle()
            self.give_up([text.words for text in self.open_texts() if text.active and text.dirty])
            line = "bd!"
        self.tell(f"  :{line}")
        self.user.command(line)

    def finish(self):
        """Ends this red. If it doesn't want to quit because of unsaved files, the user gives those up."""
        end = self.rng.choice(ENDS)
        self.tell(f"  {end}")
        if end.startswith("SIG"):
            before = len(self.user.fresh)
            unfinished = self.user.end(end)
            if self.user.marked:
                self.tell(f"  typed on {self.user.fresh[before:]}, not finished {unfinished}")
            self.running = False
            return
        self.user.settle()
        if end != ":qa!":
            if self.quits(end):
                return
            self.tell("  red stays, so :qa!")
        self.give_up([text.words for text in self.open_texts() if text.path and text.dirty])
        beside = any(red.running for red in self.together if red is not self)
        if not self.quits(":qa!"):
            # Another red can own the folder's workspace. Then this one can't leave texts without a name there.
            assert beside, f"`:qa!` doesn't quit: {self.files.plain(self.user.window.seen)[-600:]}"
            self.tell(f"  red still stays, so it saves {self.save_open_texts()} texts and tries again")
            assert self.quits(":qa!"), f"`:qa!` doesn't quit: {self.files.plain(self.user.window.seen)[-600:]}"

    def all_texts(self):
        """Goes through all texts, because only the one in the window tells its words if it has no name."""
        for _ in self.open_texts():
            self.user.command("bn")
            self.user.settle()
            shown, = [text for text in self.open_texts() if text.active]
            yield shown

    def look(self, seen):
        """Adds every open text to `seen`. Saves files that have a name, and leaves the other texts with `:q`."""
        for shown in self.all_texts():
            seen.append(shown.words)
            if shown.path and shown.dirty:
                self.user.command(f"w! kept-{self.name}{self.kept}.txt")
                self.user.settle()
                self.kept += 1
        self.tell(f"  shows {[word for word in self.user.typed if any(word in text for text in seen)]} so far, :q")
        assert self.quits(":q"), f"`:q` doesn't quit: {self.files.plain(self.user.window.seen)[-600:]}"

    def save_open_texts(self):
        """Saves each unsaved text under a name of its own. Returns how many there were."""
        count = 0
        while any(text.dirty and text.words.strip() for text in self.open_texts()):
            assert count < 30, "red always has one more unsaved text"
            self.user.window.type(f"{self.files.TO_THE_TEXT}\x1b[19~")  # F8 goes to one of them.
            self.user.settle()
            file = self.folder / f"kept-{self.name}{self.kept}.txt"
            self.user.command(f"w! {file.name}")
            began = time.time()
            while not file.exists():
                assert time.time() < began + 10, f"red doesn't write {file.name}: {self.files.plain(self.user.window.seen)[-600:]}"
                self.user.alive(0.05)
            self.first.slowest = max(self.first.slowest, time.time() - began)
            self.user.settle()
            self.kept += 1
            count += 1
        return count

    def save_all(self):
        self.tell(f"  saves {self.save_open_texts()} texts")
        assert self.quits(":qa!"), "`:qa!` doesn't quit"

    def missing(self, seen=()):
        # A damaged workspace stays as a file that people can look into.
        files = [*self.folder.glob("*.txt"), *self.home.glob(".config/red*/workspace-sessions/*/damaged.json")]
        texts = [*seen, *(path.read_text() for path in files)]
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

    looks, tries = check_all(reds, count, rng.random() < 0.5)
    return {"windows": count, "lines kept": len(reds.user.typed), "times --resume to look": looks, "times --resume to save": tries,
            "saves slower than 0.3 s": reds.slowest > 0.3, "not finished": reds.user.unfinished}


def check_all(reds, count, looks_first):
    """The two rules at the top, after `count` windows. Returns how often `--resume` was necessary for each."""
    def story():
        return "\n".join(reds.story)

    looks, seen = 0, []
    if looks_first:
        assert reds.start(), "plain red doesn't start"
        reds.look(seen)
        while looks < count + 3 and reds.missing(seen) and reds.start("--resume"):
            reds.look(seen)
            looks += 1
        assert not reds.missing(seen), f"{reds.missing(seen)} never turn up, after {looks} times --resume:\n{story()}"

    assert reds.start(), "plain red doesn't start"
    reds.save_all()
    tries = 0
    while tries < count + 3 and reds.missing() and reds.start("--resume"):
        reds.save_all()
        tries += 1
    if reds.missing():
        assert reds.start(), "plain red doesn't start"
        reds.save_all()
    assert not reds.missing(), f"{reds.missing()} are in no file, after {tries} times --resume:\n{story()}"
    return looks, tries
