"""Trials of tools/check-older: several sessions of one version in a folder, and then the other version takes over there.

One version leaves a text without a name, a crashed file and a window with unsaved text. Every text has to turn up in the
other one with `red` and `red --resume`, and a window that's still open has to go on working. From Port syntax.
"""
import signal
from pathlib import Path

from older_home import ESCAPE, Home, end, quits, screen

ENDINGS = ["the window is closed", "the window is killed", "the window stays open", "the window saves later"]


def trials(new, back_to, refusing):
    for older in back_to:
        for first, second in ((older, new), (new, older)):
            for ending in ENDINGS:
                yield f"windows of {first.name}, then {second.name}: {ending}", take_over, (first, second, ending)


def take_over(first, second, ending):
    with Home(with_reader=True) as home:
        for name in "abc":
            (home.folder / f"{name}.txt").write_text(f"file {name}\n")
        quits(typing(home, first, "apricot"), ":q\r")
        end(typing(home, first, "CRASHED ", "b.txt"), signal.SIGKILL)
        quits(home.start(first.path), ":q\r")  # Now the text without a name is newer than the crash.
        window = typing(home, first, "OPEN ", "c.txt")
        if ending == ENDINGS[0]:
            end(window, signal.SIGHUP)
        elif ending == ENDINGS[1]:
            end(window, signal.SIGKILL)

        found = [look(home, second)] + [look(home, second, "--resume") for _ in range(5)]
        text = "OPEN file c\n"
        if not window.ended:
            text = "OPEN MORE file c\n"
            window.type(f"{ESCAPE}aMORE {ESCAPE}")
            window.read(1.6)
            if ending == ENDINGS[3]:
                quits(window, ":wq\r")
            else:
                end(window, signal.SIGKILL)
            found += [look(home, second, "--resume") for _ in range(3)]
        found.append(look(home, second))

        wanted = {"a.txt": "file a\n", "b.txt": "CRASHED file b\n", "c.txt": text}
        on_disk = {name: (home.folder / name).read_text() for name in wanted}
        assert on_disk == wanted, f"the files are {on_disk}, and red showed one after another {found}"
        assert "apricot" in str(found[-1]), f"the text without a name is gone, and red showed one after another {found}"


def typing(home, program, words, *args):
    window = home.start(program.path, *args)
    window.type(f"i{words}{ESCAPE}")
    window.read(1.6)
    return window


def look(home, program, *args):
    """What red shows. Files with unsaved text get saved, as by somebody who finds their work again."""
    window = home.open(program.path, *args)
    assert window.wait_for(rb"NORMAL|session snapshots found|Session is in use"), f"{program.name} doesn't start: {screen(window)}"
    if b"NORMAL" not in window.seen:
        end(window)
        return "in use" if b"in use" in window.seen else "nothing to resume"
    window.read(0.9)
    user, found = home.user(window), []
    for _ in user.open_texts("now"):
        user.command("bn")
        user.settle()
        text, = [text for text in user.open_texts("now") if text.active]
        found.append((Path(text.path).name, text.dirty, text.words))
        if text.path and text.dirty:
            user.command("w")
            user.settle()
    quits(window, ":q\r")
    return found
