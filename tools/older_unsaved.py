"""Trials of tools/check-older: unsaved text after a crash of the new version, when an older one comes in between.

The new version leaves a note in editor.lock, and writes down which saved texts without a name it had open. An older one knows
neither. It may show a text once too often, but nothing may get lost. The rules are in tasks/unsaved-after-crash.md.
"""
import json
import signal

from older_home import ESCAPE, Home, end, quits, screen

SNAPSHOT_SECONDS = 6.5


def trials(new, back_to, refusing):
    # What a refusing version does with a session is a matter for older_snapshots.py.
    for older in back_to:
        yield f"back to {older.name}: a crash, and then it discards other text", discarded_there, (new, older)
        yield f"back to {older.name}: a crash, and then it leaves another text without a name", another_note, (new, older)


def typing(home, program, words, *args):
    """A window with this text in front, which is also in a snapshot."""
    window = home.start(program.path, *args)
    window.type(f"gg0i{words}{ESCAPE}")  # A resumed session also has its cursor back.
    window.read(SNAPSHOT_SECONDS)
    return window


def crash_with_text(home, program):
    home.file.write_text("a file\n")
    end(typing(home, program, "CRASHED ", str(home.file)), signal.SIGKILL)


def discarded_there(new, older):
    """The older one resumes the crashed session, protects what is typed there, and discards text of its own later."""
    with Home() as home:
        crash_with_text(home, new)
        window = typing(home, older, "MORE ", "--resume")
        # Home.text would save the text under another name, and then nobody misses it.
        texts = [buffer["contents"] for buffer in json.loads(home.latest().read_text())["buffers"]]
        assert texts == ["MORE CRASHED a file\n"], f"{older.name} doesn't go on with the crashed session: {texts}"
        end(window, signal.SIGKILL)
        other = home.path / "other"
        other.write_text("another file\n")
        quits(typing(home, older, "GIVEN UP ", str(other)))
        window = home.start(new.path, "--resume")
        text = home.text(window)
        assert text == "MORE CRASHED a file\n", f"{new.name} shows {text!r} and not the crashed text: {screen(window)}"
        quits(window)


def another_note(new, older):
    """The new one had opened the saved texts before its crash. What the older one adds later, it has never seen."""
    with Home() as home:
        quits(typing(home, new, "apricot"), ":q\r")
        crash_with_text(home, new)
        window = home.start(older.path)
        window.type(f":enew\ribanana{ESCAPE}")
        window.read(1)
        quits(window, ":q\r")
        window = home.start(new.path, "--resume")
        text = home.text(window)
        assert text == "CRASHED a file\n", f"{new.name} shows {text!r}: {screen(window)}"
        quits(window, ":wq\r")
        saved, = home.config.glob("workspace-sessions/*/latest.json")
        notes = [buffer["contents"] for buffer in json.loads(saved.read_text())["buffers"] if not buffer.get("path")]
        for word in ("apricot", "banana"):
            assert any(word in note for note in notes), f"{word!r} is lost: {notes}"
