"""The part of tools/crash-red that kills the port while it starts: `tools/crash-red --start`.

red has to have a first snapshot and an open journal before a crash costs nothing. These checks go through every step from
the first picture until then. A copy of the port stops at a step, gets keys, and is killed there. Then the real ./red-blood
runs --resume. What it has to keep to:

- It shows the text after a whole number of the typed keys, never something else. How many may be missing isn't decided
  here, but the output says it.
- An older session with unsaved work stays byte for byte as it was, and comes back if the new one has nothing, or if the
  user has discarded what it had.
- The file on disk is never newer than what --resume shows.

The same steps are held up for a while instead, and then no key may be lost: red is killed as soon as its marks say that it
has finished the last one. The output says how long that took. tasks/first-key-order.md has the steps.
"""
import os
import re
import shutil
import signal
import statistics
import time
from concurrent.futures import ThreadPoolExecutor

TYPED = ["i", "h", "e", "y", " ", "\x1b[27u"]
OLDER = "older "
FRAME = 60  # The bytes that each record of the journal has around its content.
LONGEST = 1.0  # Seconds that red may take keys without a journal.
STARTED = "journal is open"  # The last step.
PATIENCE = 10  # Seconds that red gets to finish the typed keys. A red that never goes on has to fail.

FREEZE = "/// Compare the complete revision set before freezing any text."
HOLD = """
/// Only in a copy for tools/crash-red. Reports a step, and stops there as long as the file `hold` names it.
pub fn report_step(step: str) needs { std.sys.Fs, std.sys.Clock, std.os.Libc } {
    let line = "!$step\\n"
    let _ = try std.os.Libc.write(9, line)
    loop {
        let held: Option<str> = try std.sys.Fs.read_text("../hold")
        if held != .Some(step.clone()) { return }
        std.sys.Clock.sleep(std.time.millis(5))
    }
}

""" + FREEZE
STORE = "red/session/store.blood"
SNAPSHOT = "red/editor/session/snapshot.blood"
SESSIONS = "red/editor/state/sessions.blood"


def before(place, step):
    return place, f'red.session.report_step("{step}")\n    {place}'


CHANGES = [
    (STORE, "\n" + FREEZE, HOLD),
    (SNAPSHOT, *before("let reason: red.session.Capture = if first is .Replayed", "the first picture is drawn")),
    (SESSIONS, "    active.in_flight = .Some(move ticket)\n    editor.sessions = .Some(move active)\n",
     "    active.in_flight = .Some(move ticket)\n    editor.sessions = .Some(move active)\n"
     '    if number == 1 { red.session.report_step("the text is frozen") }\n'),
    (SESSIONS, "    let job = durable_session_snapshot(", "    let number = ticket.number\n    let job = durable_session_snapshot("),
    ("red/session_writer.blood", "write_session(mut state, move job, { _ => () })",
     'write_session(mut state, move job, { step => red.session.report_step("writer: $step") })'),
    (SNAPSHOT, *before("let unmarked = host.files.with", "the snapshot is confirmed")),
    (SESSIONS, "finish_replay(claim, marker, end, generation, { _ => () })",
     'finish_replay(claim, marker, end, generation, { step => red.session.report_step("marker: $step") })'),
    (SESSIONS, "JournalWriter.open(claim, checkpoint, { _ => () }, checked)",
     'JournalWriter.open(claim, checkpoint, { step => red.session.report_step("journal: $step") }, checked)'),
    (SNAPSHOT, *before("let cleanup = WriterRequest.Cleanup {", STARTED)),
]


class Starts:
    """`crash` is the module tools/crash-red."""

    def __init__(self, crash):
        self.crash, self.work = crash, crash.WORK / "start"
        self.red, self.stopping = crash.ROOT / "red-blood", crash.WORK / "red-stopping"
        after = [crash.START]
        typed = ""
        for key in TYPED[1:-1]:
            typed += key
            after.append(typed + crash.START)
        self.texts = [crash.START, *after, after[-1]]  # Before the first key and after each one.
        self.waits = []  # How long red took for the keys after each step that was held up, and which step.

    def build(self):
        self.crash.build_changed(self.stopping, "red/editor/events/process.blood", self.crash.HANDLE, self.crash.WATCH, more=CHANGES)

    def home(self, name, older):
        """An empty home, and perhaps an older session that was killed with unsaved work."""
        home = self.work / name
        config, file = self.crash.empty_home(home, completion=False)
        if older:
            window = self.opened(home, str(file))
            window.type(f"i{OLDER}\x1b[27u")
            end = time.time() + 10
            while not (journals := list((config / "sessions").glob("*/journal"))):  # A big file's first snapshot takes a while.
                assert time.time() < end and window.read(0.02), "the older session never got its journal"
            journal, = journals
            length = 0
            while length < FRAME * len(OLDER) or journal.stat().st_size != length:  # It has a record for each key.
                assert time.time() < end, "the older session never got its text"
                length = journal.stat().st_size
                window.read(0.2)
            window.end()
        return home, config, file

    def opened(self, home, *args):
        window = self.crash.Window(self.red, home, *args)
        assert window.wait_for(rb"NORMAL"), f"red shows no text: {window.seen[-300:]!r}"
        window.read(0.1)
        return window

    def held(self, home, step, *args):
        """The copy, stopped at this step. The marks from before then don't count."""
        (home / "marks").unlink(missing_ok=True)
        if step:
            (home / "hold").write_text(step)
        window = self.crash.Window(self.stopping, home, *args)
        wanted = step or STARTED
        end = time.time() + 20
        while wanted not in steps_of(home):
            assert time.time() < end and window.read(0.005), f"red never came to {wanted!r}, only to {steps_of(home)}"
        return window

    def steps(self, *args, older=False):
        home, _, file = self.home("steps-resume" if args else "steps", older)
        self.held(home, None, *(args or [str(file)])).end()
        return list(dict.fromkeys(steps_of(home)))

    def stopped_at(self, home, step):
        """No later step of the same thread was reached. The other one may have gone on."""
        reached = steps_of(home)
        later = [name for name in self.order[self.order.index(step) + 1:] if on_writer(name) == on_writer(step)]
        assert step in reached and not set(later) & set(reached), f"red didn't stop at {step!r}, but came to {reached[-1]!r}"

    def finishes(self, window, home, step, count):
        """Waits until the journal is open and red has finished this many keys since the step. Returns the seconds."""
        since = time.time()
        while STARTED not in (steps := steps_of(home)) or keys_after(home, step, ">") < count:
            assert time.time() < since + PATIENCE and window.read(0.002), \
                f"red finished only {keys_after(home, step, '>')} of {count} keys in {time.time() - since:.1f} s, and came to {steps[-1]!r}"
        return time.time() - since

    def killed(self, step, older, saves):
        """Stops an ordinary start at a step, types, and kills it there."""
        home, config, file = self.home(f"killed-{slug(step)}-{older}-{saves}", older)
        kept = contents(config / "sessions")
        window = self.held(home, step, str(file))
        for key in TYPED + ([":w\r"] if saves else []):
            window.type(key)
            window.read(0.02)
        window.read(0.2)
        window.end()
        keys = keys_after(home, step)
        self.stopped_at(home, step)
        new = {name: data for name, data in contents(config / "sessions").items() if name not in kept}
        now = contents(config / "sessions")
        assert all(now.get(name) == data for name, data in kept.items()), "the older session was changed"
        on_disk = "journal" if any(name.endswith("/journal") for name in new) else \
            "snapshot" if any(name.endswith("/latest.json") for name in new) else "nothing"
        text = file.read_text()
        assert text in self.texts, f"the file has {text!r}"

        shown, _ = self.resumed(home)
        allowed = self.texts[:keys + 1]
        if older:
            # Unsaved work comes before a session without any.
            assert shown == OLDER + self.crash.START or shown in allowed[2:], f"--resume shows {shown!r}, and not the older session"
        elif on_disk == "nothing":
            assert shown is None, f"--resume shows {shown!r} without a snapshot"
        else:
            assert shown in allowed, f"--resume shows {shown!r} after {keys} keys"
        if text != self.crash.START and not older:
            assert shown == text, f"the file has {text!r}, and --resume shows {shown!r}"
        shutil.rmtree(home)
        return on_disk, keys, shown

    def resumed(self, home):
        """The text that --resume shows, or None if there's nothing to resume, and all that red wrote."""
        for left in ("hold", "resumed"):
            (home / left).unlink(missing_ok=True)
        window = self.crash.Window(self.red, home, "--resume")
        if not window.wait_for(rb"NORMAL|no (recoverable )?session snapshots found"):
            raise AssertionError(f"--resume shows nothing: {window.seen[-300:]!r}")
        if b"session snapshots found" in window.seen:
            assert window.end(None), "--resume found nothing, but ended without an error"
            return None, window.seen
        window.read(0.2)
        seen = window.seen
        text = self.crash.written(window, home / "resumed")
        window.type(":q!\r")
        assert window.end(None) == 0, "quitting ended with an error"
        return text, seen

    def resume_killed(self, step):
        """Kills --resume at a step. The next one has the same text, or says that it only has the snapshot."""
        home, config, _ = self.home(f"resume-{slug(step)}", True)
        window = self.held(home, step, "--resume")
        window.type("ihey \x1b[27u")
        window.read(0.2)
        window.end()
        assert step in steps_of(home) and (step == STARTED or STARTED not in steps_of(home)), "red went on without waiting"
        keys = keys_after(home, step)
        shown, seen = self.resumed(home)
        aside = list((config / "failed-journals").glob("*/journal"))
        if aside:
            assert b"Recovered snapshot generation" in seen, "nothing says that later edits are missing"
            assert shown == self.crash.START, f"the snapshot shows {shown!r}"
        else:
            assert shown == OLDER + self.crash.START, f"--resume shows {shown!r}"
        shutil.rmtree(home)
        return "the journal, kept aside" if aside else "everything", keys, shown

    def delayed(self, step, ending, seconds=0.3):
        """Holds a step up for a while with keys typed meanwhile, and then lets red go on. No key may be missing."""
        home, config, file = self.home(f"delayed-{slug(step)}-{ending}", True)
        kept = contents(config / "sessions")
        window = self.held(home, step, str(file))
        since = time.time()
        window.type("".join(TYPED[:-1]))
        window.type(TYPED[-1])
        window.read(0.05)
        command = {"save": ":w\r", "quit": ":w\r:q\r", "discard": ":q!\r", "crash": ""}[ending]
        window.type(command)
        window.read(seconds - (time.time() - since))
        if seconds > LONGEST:
            before_late = keys_after(home, step)
            window.type("x")
            window.read(0.2)
            assert keys_after(home, step) == before_late, "red still takes keys after more than a second without a journal"
        assert file.read_text() == self.crash.START, "red saved the file before its journal was open"
        (home / "hold").unlink()
        typed = self.texts[-1] if seconds <= LONGEST else self.texts[-1].replace("hey ", "hey", 1)  # "x" deletes the blank.
        if ending in ("quit", "discard"):
            status = window.end(None)
            assert status == 0, f"red ended with {status}: {window.seen[-300:]!r}"
            assert file.read_text() == (typed if ending == "quit" else self.crash.START), "the file has the wrong text"
            # After a save, nothing in the new session is unsaved. And nobody looks for what they have thrown away with :q!, so
            # the text that a crash has left comes first.
            shown = OLDER + self.crash.START
        else:
            self.waits.append((self.finishes(window, home, step, len(TYPED) + len(command) + (seconds > LONGEST)), step))
            if ending == "save":
                window.wait_for(rb"written")
                window.read(0.5)
            window.end()
            assert file.read_text() == (typed if ending == "save" else self.crash.START), "the file has the wrong text"
            shown = OLDER + self.crash.START if ending == "save" else typed
        now = contents(config / "sessions")
        assert all(now.get(name) == data for name, data in kept.items()), "the older session was changed"
        found, _ = self.resumed(home)
        assert found == shown, f"--resume shows {found!r} instead of {shown!r}"
        if ending == "discard":
            self.keeps_discarded(home, config / "sessions", {name: data for name, data in now.items() if name not in kept}, typed)
        shutil.rmtree(home)
        return "everything", 0, found

    def keeps_discarded(self, home, sessions, own, typed):
        """What :q! throws away stays in its session, as in Rust red. Without the other sessions, --resume shows it."""
        now = contents(sessions)
        assert all(now.get(name) == data for name, data in own.items()), "the session with the discarded text was changed"
        folder, = {name.split("/")[0] for name in own}
        for other in sessions.iterdir():
            if other.is_dir() and other.name != folder:
                shutil.rmtree(other)
        found, _ = self.resumed(home)
        assert found == typed, f"after :q! the session has {found!r} instead of {typed!r}"

    def interrupted(self, step, ending):
        """Holds a step up with keys typed meanwhile, and then a signal or Ctrl-Z comes. What red took has to be there."""
        home, config, file = self.home(f"interrupted-{slug(step)}-{ending}", True)
        kept = contents(config / "sessions")
        window = self.held(home, step, str(file))
        window.type("".join(TYPED[:-1]))
        window.type(TYPED[-1])
        window.read(0.05)
        if ending == "suspend":
            window.type("\x1b[122;5u")
        else:
            os.kill(window.pid, getattr(signal, ending))
        window.read(0.2)
        (home / "hold").unlink()
        if ending == "suspend":
            end = time.time() + 10
            while not os.waitpid(window.pid, os.WUNTRACED | os.WNOHANG)[0]:
                assert time.time() < end, "Ctrl-Z didn't stop red"
                window.read(0.02)
            window.end()
        else:
            assert window.end(None) is not None, "red didn't end"
        keys = keys_after(home, step)
        assert ending != "suspend" or keys >= len(TYPED), f"red stopped after {keys} keys"
        now = contents(config / "sessions")
        assert all(now.get(name) == data for name, data in kept.items()), "the older session was changed"
        assert file.read_text() == self.crash.START, "red saved the file"
        found, _ = self.resumed(home)
        typed = self.texts[min(keys, len(TYPED))]
        assert found == (OLDER + self.crash.START if typed == self.crash.START else typed), f"--resume shows {found!r} after {keys} keys"
        shutil.rmtree(home)
        return "everything", 0, found

    def refused(self):
        """The first snapshot can't be written, as on a full disk. red goes on, and a later one has all the keys."""
        home, config, file = self.home("refused", True)
        kept = contents(config / "sessions")
        window = self.held(home, "the first picture is drawn", str(file))
        new, = [lock.parent for lock in (config / "sessions").glob("*/editor.lock") if f"{lock.parent.name}/editor.lock" not in kept]
        new.chmod(0o500)
        window.type("".join(TYPED[:-1]))
        window.type(TYPED[-1])
        (home / "hold").unlink()
        assert window.wait_for(rb"[Cc]rash.recovery"), "nothing says that crash recovery is off"
        assert not (new / "latest.json").exists(), "the snapshot was written all the same"
        new.chmod(0o700)
        end = time.time() + 15
        while not (new / "journal").exists():
            assert time.time() < end and window.read(0.05), "red never tried again"
        self.finishes(window, home, "the first picture is drawn", len(TYPED))
        window.end()
        now = contents(config / "sessions")
        assert all(now.get(name) == data for name, data in kept.items()), "the older session was changed"
        found, _ = self.resumed(home)
        assert found == self.texts[-1], f"--resume shows {found!r}"
        shutil.rmtree(home)
        return "a later snapshot", len(TYPED), found


def steps_of(home):
    marks = home / "marks"
    return re.findall(r"!(.*)\n", marks.read_text(errors="replace")) if marks.exists() else []


def keys_after(home, step, mark="<"):
    """How many keys red started on after it had come to this step, or finished, with the mark ">"."""
    return (home / "marks").read_text(errors="replace").split(f"!{step}\n", 1)[1].count(mark)


def contents(folder):
    return {str(path.relative_to(folder)): path.read_bytes() for path in folder.glob("*/*") if path.is_file()} if folder.exists() else {}


def on_writer(step):
    return step.startswith("writer: ")


def slug(step):
    return re.sub(r"\W+", "-", step).strip("-")


def check(crash, at_once, keep):
    """True if every check passed."""
    starts = Starts(crash)
    starts.build()
    shutil.rmtree(starts.work, ignore_errors=True)
    steps, resuming = starts.steps(), starts.steps("--resume", older=True)
    starts.order = steps
    tests = {}
    for step in steps:
        for older in (False, True):
            for saves in (False, True):
                name = f"killed at {step!r}" + (", with an older session" * older) + (", with :w" * saves)
                tests[name] = lambda step=step, older=older, saves=saves: starts.killed(step, older, saves)
        if step != STARTED:
            for ending in ("save", "quit", "discard", "crash"):
                tests[f"held up at {step!r}, then {ending}"] = lambda step=step, ending=ending: starts.delayed(step, ending)
            for ending in ("SIGTERM", "SIGHUP", "suspend"):
                tests[f"held up at {step!r}, then {ending}"] = lambda step=step, ending=ending: starts.interrupted(step, ending)
    for step in resuming:
        tests[f"--resume killed at {step!r}"] = lambda step=step: starts.resume_killed(step)
    for step in ("the text is frozen", next(step for step in steps if step.startswith("writer: "))):
        tests[f"held up at {step!r} for more than a second"] = lambda step=step: starts.delayed(step, "crash", LONGEST + 0.4)
    tests["the first snapshot is refused"] = starts.refused

    def attempt(name):
        try:
            return name, tests[name](), None
        except Exception as error:  # Every kind of failure belongs in the report.
            return name, None, f"{type(error).__name__}: {error}"

    failed, reached, taken = 0, set(), 0
    with ThreadPoolExecutor(at_once) as pool:
        for name, result, error in pool.map(attempt, tests):
            if error:
                failed += 1
                print(f"failed: {name}: {error[:600]}", flush=True)
                continue
            on_disk, keys, shown = result
            print(f"ok: {name}. On disk: {on_disk}. Keys taken there: {keys}. --resume: {repr(shown)[:60]}", flush=True)
            if name.startswith("killed"):
                reached.add(on_disk)
                taken = max(taken, keys)
    missing = {"nothing", "snapshot", "journal"} - reached
    if missing:
        failed += 1
        print(f"failed: no kill came at a moment with {', '.join(sorted(missing))} on disk")
    if not keep and not failed:
        shutil.rmtree(starts.work, ignore_errors=True)
    print(f"{len(tests)} checks at {len(steps)} steps of a start and {len(resuming)} of --resume, {failed} failed. "
          f"This port took at most {taken} of {len(TYPED)} keys before its journal was open.")
    if starts.waits:
        slowest, step = max(starts.waits)
        print(f"After a held up step, it had finished all the keys within {statistics.median(wait for wait, _ in starts.waits) * 1000:.0f} ms "
              f"in the middle, and {slowest * 1000:.0f} ms at most, after {step!r}.")
    return not failed
