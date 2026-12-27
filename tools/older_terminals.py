"""Trials of tools/check-older: sessions that had an open terminal.

A session leaves its terminals out. So --resume has to bring back every text, start no program again, and leave none
running. A detached session keeps them, also if its owner and its client are of different versions. From Port syntax.
"""
import itertools
import re
import signal
from pathlib import Path

from older_home import ESCAPE, Home, check_sessions, end, quits, running, screen, until

CONTROL_W = "\x17"
LAYOUTS = ["no terminal", "a terminal below", "a hidden terminal", "a terminal beside the text"]
ENDINGS = {"kill": signal.SIGKILL, "a closed window": signal.SIGHUP, "SIGTERM": signal.SIGTERM, ":qa!": None}
UNSAVED = {"a.txt": "AAA file a", "b.txt": "BBB file b", "": "apricot"}
numbers = itertools.count(1)


def trials(new, back_to, refusing):
    for older in back_to:
        for first, second in ((older, new), (new, older)):
            for layout in LAYOUTS:
                for ending in ENDINGS:
                    for plain_first in (False, True) if ENDINGS[ending] else (True,):
                        name = f"{first.name}, then {second.name}: {layout}, {ending}{', red before --resume' if plain_first else ''}"
                        yield name, there_and_back, (first, second, layout, ending, plain_first)
        for owner, clients in ((new, (older, new)), (new, (new, older)), (older, (new, older))):
            yield (f"detached session of {owner.name}, opened by {clients[0].name} and then by {clients[1].name}",
                   detached, (owner, clients))


def there_and_back(first, second, layout, ending, plain_first):
    with Home(with_reader=True) as home:
        for name in "ab":
            (home.folder / f"{name}.txt").write_text(f"file {name}\n")
        program = f"sleep 68{next(numbers):03}.{home.path.name.encode().hex()[-8:].translate(str.maketrans('abcdef', '123456'))}"
        window = home.start(first.path, "a.txt")
        write_texts(window, saves=ending == ":qa!")
        if layout != "no terminal":
            open_terminal(window, layout, program)
        window.read(1.8)
        if ending == ":qa!":
            quits(window, ":qa!\r" if layout != "a terminal below" else f"{CONTROL_W}:qa!\r")
        else:
            end(window, ENDINGS[ending])
        until(lambda: not running(program), f"{program} still runs after {first.name} ended")
        disk = [(home.folder / f"{name}.txt").read_text() for name in "ab"]
        assert ending == ":qa!" or disk == ["file a\n", "file b\n"], f"the files on the disk changed: {disk}"

        if plain_first:
            window = home.start(second.path)
            if ending == ":qa!":
                has_texts(home, window, UNSAVED, f"{second.name}, started without a file")
            quits(window)
        if ending != ":qa!":
            window = home.start(second.path, "--resume")
            has_texts(home, window, UNSAVED, f"{second.name} --resume")
            assert not running(program), f"{second.name} --resume starts {program} again"
            home.user(window).command("b a.txt")
            window.type(f"gg0iMORE {ESCAPE}")
            window.read(1.8)
            end(window, signal.SIGKILL)
            window = home.start(first.path, "--resume")
            has_texts(home, window, UNSAVED | {"a.txt": "MORE AAA file a"}, f"{first.name} --resume")
            quits(window)
        aside = [path.name for path in home.config.rglob("*") if "damaged" in path.name or "failed" in path.name]
        assert not aside, f"red put these aside: {aside}"


def write_texts(window, saves):
    """Two files, and a text without a name in the window."""
    for keys in (f"iAAA {ESCAPE}", ":w\r" if saves else "", ":e b.txt\r", f"iBBB {ESCAPE}", ":w\r" if saves else "", ":enew\r",
                 f"iapricot{ESCAPE}"):
        window.type(keys)
        window.read(0.4)


def open_terminal(window, layout, program):
    if layout == "a terminal beside the text":
        window.type(f"{CONTROL_W}v")
        window.read(0.2)
    window.type(f":terminal {program}\r")
    until(lambda: running(program), "the terminal's program doesn't start", window)
    if layout == "a hidden terminal":
        window.type(f"{CONTROL_W}:q\r")
    if layout == "a terminal beside the text":
        window.type(f"{CONTROL_W}k")


def has_texts(home, window, wanted, who):
    user, found = home.user(window), {}
    window.type(f"{ESCAPE}{CONTROL_W}o")  # In several windows, each look would jump to another one.
    user.settle()
    for _ in user.open_texts("now"):
        text, = [text for text in user.open_texts("now") if text.active]
        found[Path(text.path).name] = text.words.rstrip("\n")
        user.command("bn")
        user.settle()
    missing = {name: found.get(name) for name in wanted if found.get(name) != wanted[name]}
    assert not missing, f"{who} shows {missing}, not {wanted}"


def detached(owner, clients):
    """The clients come one after the other, and the first one is killed. The terminal's shell goes on."""
    session = check_sessions.Session("terminal", owner.path, owner.path)
    try:
        with open(session.config / "config.toml", "a") as file:
            file.write('\n[terminal]\nshell = "/bin/sh"\n')
        window = session.start()
        check_sessions.insert(window, "FIRST")
        check_sessions.leave(window)

        session.client = clients[0].path
        window = session.attach()
        assert check_sessions.shows(window, "FIRST"), f"{clients[0].name} doesn't show the text: {screen(window)}"
        out = session.home / "out"
        window.type(":terminal\r")
        window.read(0.6)
        window.type(f"echo one > {out}\r")
        until(out.exists, "no terminal", window)
        check_sessions.ends(window, signal.SIGKILL)

        session.client = clients[1].path
        window = attach_to_terminal(session, clients[1])
        window.type(f"echo two >> {out}\r")
        until(lambda: out.read_text() == "one\ntwo\n", "the shell didn't go on", window)
        window.type(f"{CONTROL_W}:q\r")
        window.read(0.4)
        check_sessions.insert(window, "SECOND")
        check_sessions.write(session, window, "SECOND")
        check_sessions.leave(window)
        assert "FIRST" in session.file.read_text() and session.alive(), "the text or its owner is gone"
    finally:
        session.close()


def attach_to_terminal(session, client):
    """The status line names the terminal instead of a mode. The owner has to notice first that the last client is gone."""
    for _ in range(20):
        window = session.window("--attach", "work")
        if check_sessions.shows(window, "@shell", 3):
            return window
        check_sessions.ends(window, None if b"already has" in window.seen else signal.SIGKILL)
    raise AssertionError(f"{client.name} never drew the session: {screen(window)}")
