"""Trials of tools/check-older: one session that goes from one version of red to the other and back.

Whatever a version accepts, it has to protect. So each trial also types something there, kills that red, and looks for it.
"""
import hashlib
import signal
import time

from older_home import ESCAPE, Home, end, quits, screen, until

LINE = "a line of text\n"
TEXTS = {"big": LINE * 80_000, "small": LINE * 40}  # From 1 MB on, a snapshot can leave out a text.
SNAPSHOT, RESUME, OUTSIDE = "red takes a snapshot", "a crash and --resume", "another program changes the file"
FROM_OUTSIDE = "from outside\n"
SAVE, UNDO = ":w!\r", "u"
WIDE = "é漢字"


def typed(word):
    return f"gg0i{word} {ESCAPE}"


def typed_behind_wide(word):
    """Behind WIDE, a position is a different number in bytes, characters and columns, and the journal stores positions."""
    return f"gg0{len(WIDE)}la{word} {ESCAPE}"


# What happens before the crash, and what is in front of the text then.
STATES = {
    "nothing": ([], ""),
    "a snapshot": ([SNAPSHOT], ""),
    "an edit": ([SNAPSHOT, typed("A")], "A "),
    "an edit in a snapshot": ([SNAPSHOT, typed("A"), SNAPSHOT], "A "),
    "another edit": ([SNAPSHOT, typed("A"), SNAPSHOT, typed("B")], "B A "),
    "two edits in snapshots": ([SNAPSHOT, typed("A"), SNAPSHOT, typed("B"), SNAPSHOT], "B A "),
    "an undo": ([SNAPSHOT, typed("A"), SNAPSHOT, UNDO, SNAPSHOT], ""),
    "an undo and another edit": ([SNAPSHOT, typed(WIDE), typed_behind_wide("A"), UNDO, typed_behind_wide("B")], f"{WIDE} B "),
    "a save": ([SNAPSHOT, typed("A"), SNAPSHOT, SAVE, SNAPSHOT], "A "),
    "a save and an edit": ([SNAPSHOT, typed("A"), SAVE, typed("B"), SNAPSHOT], "B A "),
    "a crash before": ([SNAPSHOT, typed("A"), SNAPSHOT, RESUME, typed("B"), SNAPSHOT], "B A "),
    "a change outside": ([SNAPSHOT, OUTSIDE, typed("A"), SNAPSHOT], f"A {FROM_OUTSIDE}"),
}
FORWARD = ["a snapshot", "an edit", "an undo and another edit", "two edits in snapshots", "a save and an edit"]
REFUSED = "stops with a message, and no file changes"


def trials(new, back_to, refusing):
    for size in TEXTS:
        for state in STATES:
            for older in back_to + refusing:
                yield f"back to {older.name}: {size} file, {state}", back, (new, older, older in refusing, size, state)
        for state in FORWARD:
            for older in back_to:
                yield f"from {older.name}: {size} file, {state}", forward, (older, new, size, state, False)
    for state in FORWARD:
        yield f"{new.name} alone: big file, {state}", forward, (new, new, "big", state, False)
        yield f"{new.name} alone: big file, {state}, latest.json is damaged", forward, (new, new, "big", state, True)
    for older in back_to + refusing:
        yield f"back to {older.name}: after :q", after_quitting, (new, older, older in refusing, False)
        yield f"back to {older.name}: after :q and a crash of its own", after_quitting, (new, older, older in refusing, True)


def work_and_crash(home, program, size, state):
    """Returns the text that has to come back."""
    text = TEXTS[size]
    home.file.write_text(text)
    steps, front = STATES[state]
    window = home.start(program.path, str(home.file))
    for step in steps:
        if step == SNAPSHOT:
            take_snapshot(home, window)
        elif step == OUTSIDE:
            home.file.write_text(FROM_OUTSIDE + text)
            window.read(2)
        elif step == RESUME:
            end(window, signal.SIGKILL)
            window = home.start(program.path, "--resume")
        else:
            window.type(step)
            window.read(0.6)
    window.read(0.3)
    end(window, signal.SIGKILL)
    return front + text


def take_snapshot(home, window, seconds=12):
    """Moving the cursor is enough for a new one, which comes within a few seconds."""
    until(lambda: list((home.config / "sessions").glob("*/latest.json")), "no first snapshot", window)
    window.type("jk")
    before = home.latest().stat().st_mtime_ns
    until(lambda: home.latest().stat().st_mtime_ns != before, "no snapshot", window, seconds)
    window.read(0.3)


def back(new, older, may_refuse, size, state):
    """The older version opens the session, or it stops and leaves everything as it is. If it may do that is up to the caller."""
    with Home() as home:
        text = work_and_crash(home, new, size, state)
        files = digests(home)
        window = home.open(older.path, "--resume")
        note = ""
        if window.wait_for(rb"NORMAL", 8):
            window.read(0.9)
            same_text(home, window, text, f"{older.name} shows another text")
            text = "Z " + text
            window.seen = b""
            window.type(typed("Z"))
            window.read(7)  # Long enough for a snapshot, if it can take one.
            said = screen(window)
            end(window, signal.SIGKILL)
            window = home.start(older.path, "--resume")
            same_text(home, window, text, f"{older.name} lost what was typed there, after it had shown {said}")
            end(window, signal.SIGKILL)
        else:
            stops(home, window, older, may_refuse, files)
            # It clears old sessions away when it starts. This one has to stay. It's the same file, because without unsaved
            # text --resume opens whatever was used last.
            window = home.start(older.path, str(home.file))
            window.type(typed("Y"))
            window.read(7)
            window.type(UNDO)
            quits(window)
            unchanged(home, files, "after a normal start")
            note = REFUSED
        window = home.start(new.path, "--resume")
        same_text(home, window, text, f"{new.name} shows another text afterwards")
        quits(window)
        return note


def forward(first, second, size, state, damaged):
    """`second` opens what `first` left behind, and can undo it."""
    with Home() as home:
        text = work_and_crash(home, first, size, state)
        if damaged:
            home.latest().write_text("{")
        window = home.start(second.path, "--resume")
        same_text(home, window, text, f"{second.name} shows another text")
        assert "journal was" not in screen(window, 100_000), f"the journal was set aside: {screen(window)}"
        window.type("300u")
        window.read(0.6)
        same_text(home, window, TEXTS[size], "undoing leads to another text")
        quits(window)


def after_quitting(new, older, may_refuse, crashes):
    """Without unsaved work of its own, the older version finds the session of the new one."""
    with Home() as home:
        home.file.write_text(TEXTS["big"])
        window = home.start(new.path, str(home.file))
        take_snapshot(home, window)
        quits(window)
        files, text = digests(home), TEXTS["big"]
        if crashes:
            other, text = home.path / "other", "C " + LINE
            other.write_text(LINE)
            window = home.start(older.path, str(other))
            window.type(typed("C"))
            window.read(1)
            end(window, signal.SIGKILL)
        window = home.open(older.path, "--resume")
        if not window.wait_for(rb"NORMAL", 8):
            assert not crashes, f"{older.name} doesn't come back to its own work: {screen(window)}"
            stops(home, window, older, may_refuse, files)
            return REFUSED
        window.read(0.9)
        same_text(home, window, text, f"{older.name} shows another text")
        window.type("300u")
        window.read(0.3)
        quits(window)
        return ""


def stops(home, window, older, may_refuse, files):
    assert may_refuse, f"{older.name} doesn't start: {screen(window)}"
    status = end(window)
    assert status and b"Error" in window.seen, f"{older.name} ends with status {status}, and says {screen(window)}"
    unchanged(home, files, f"when {older.name} stopped")


def same_text(home, window, wanted, what):
    found = home.text(window)
    assert found == wanted, f"{what}: {found[:40]!r} with {len(found)} characters, not {wanted[:40]!r} with {len(wanted)}"


def digests(home):
    """All files of all sessions."""
    files = [path for path in (home.config / "sessions").glob("*/*") if path.is_file()]
    return {path: hashlib.sha256(path.read_bytes()).hexdigest() for path in files}


def unchanged(home, before, when):
    after = digests(home)
    changed = [path.name for path in before if after.get(path) != before[path]]
    assert not changed, f"{changed} changed {when}"
