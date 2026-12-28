"""A window whose text gets discarded after a crash, for tools/crash-files --discarded.

One red ends by a signal, mostly with unsaved lines. After that, one to three windows in the same folder type into another
file and discard that with `:qa!`. The rules of tasks/unsaved-after-crash.md, as far as chance can test them:
  - If the crash left lines that are in no file, the next plain red says so. Another one says it again.
  - The first `red --resume` shows all of these lines, although what was discarded is newer.
  - After that, the two rules of tools/crash_nameless.py hold.
"""
import re

from crash_nameless import FILES, Reds, check_all

HINT = b"bringsbackunsavedtext"  # Red leaves out blanks that are on the screen already.
CRASHES = ["SIGKILL", "SIGKILL", "SIGTERM", "SIGHUP"]


def says_unsaved(reds):
    """Whether plain red tells of unsaved text. It looks in the background, so it gets a while."""
    assert reds.start(), "plain red doesn't start"
    reds.user.alive(1.5)
    said = HINT in re.sub(rb"\x1b\[[0-9;?<>=]*[A-Za-z]|\s", b"", reds.user.window.seen)
    assert reds.quits(":q"), "`:q` doesn't quit"
    return said


def discard(reds):
    assert reds.start(FILES[1]), f"red doesn't start with {FILES[1]}"
    before = list(reds.user.typed)
    for _ in range(reds.rng.randint(1, 4)):
        reds.user.type_line()
    reds.tell(f"  types {reds.user.typed[len(before):]} and discards that")
    reds.user.alive(reds.rng.choice([0, 0.5, 3]))  # Sometimes long enough for a snapshot.
    assert reds.quits(":qa!"), "`:qa!` doesn't quit"
    reds.user.typed[:] = before


def run(crash_files, binary, home, rng, windows):
    reds = Reds(crash_files, binary, home, rng, windows)
    story = lambda: "\n".join(reds.story)
    assert reds.start(FILES[0]), f"red doesn't start with {FILES[0]}"
    for _ in range(rng.randint(1, 7)):
        reds.step()
    sign = rng.choice(CRASHES)
    reds.tell(f"  {sign}")
    reds.user.end(sign)
    reds.running = False
    lost = reds.missing()

    count = rng.randint(1, 3)
    for _ in range(count):
        discard(reds)
    if lost:
        for _ in range(2):
            assert says_unsaved(reds), f"red doesn't say that {lost} can come back:\n{story()}"
        assert reds.start("--resume"), f"--resume finds nothing, and {lost} are away:\n{story()}"
        shown = [text.words for text in reds.all_texts()]
        away = [word for word in lost if not any(word in text for text in shown)]
        assert not away, f"the first --resume doesn't show {away}:\n{story()}"
        reds.save_all()
    looks, tries = check_all(reds, count + 1, rng.random() < 0.5)
    return {"windows discarded": count, "crashes with lost lines": bool(lost), "lines kept": len(reds.user.typed),
            "times --resume to look": looks, "times --resume to save": tries, "not finished": reds.user.unfinished}
