"""Another program that replaces a file while red saves it, for tools/crash-files --replaced.

The other program renames new files over the old one, again and again around the moment of `:w!`. If red then counts the text
as saved, it was in the file at that path, at the end or until one of those renames took it away. Otherwise red still has it
as unsaved text.
"""
import os
import time

SAVES = 12


def replace_again_and_again(path, seconds, gap):
    """What the other program does. Returns what was in each file right after it lost its place."""
    taken_away = []
    new = path.with_name("new")
    end = time.perf_counter() + seconds
    while time.perf_counter() < end:
        new.write_text(f"theirs {len(taken_away)}\n")
        with open(path, "rb") as old:
            os.rename(new, path)
            taken_away.append(old.read().decode())
        pause = time.perf_counter() + gap
        while time.perf_counter() < pause:
            pass
    return taken_away


def run(crash_files, binary, home, rng, windows):
    path = home / "folder/one.txt"
    path.write_text("file one.txt\n")
    user = crash_files.User(home, rng, False)
    user.window = window = crash_files.crash_red.Window(binary, home, path.name)
    windows.append(window)
    assert window.wait_for(rb"NORMAL"), f"no text shows: {crash_files.plain(window.seen)[-600:]}"
    counts = {"saves": 0, "saves that failed": 0, "saved and then replaced": 0}
    for _ in range(SAVES):
        user.type_line()
        user.settle()
        line = user.typed[-1]
        window.type(f"{crash_files.TO_THE_TEXT}:w!")
        user.alive(0.1)
        window.type("\r")
        taken_away = replace_again_and_again(path, rng.uniform(0.005, 0.08), rng.choice([0, 0.0001, 0.001]))
        user.settle()
        text, = [text for text in user.open_texts("after a save") if text.path == str(path)]
        # Only now. On a busy computer, red may still have been saving before it answered. But not after it.
        at_the_end, written = path.read_text(), path.stat().st_mtime_ns
        answered = min(file.stat().st_mtime_ns for file in (home / "texts").glob("text-*[0-9]"))
        counts["saves"] += 1
        if text.dirty:
            counts["saves that failed"] += 1
            assert line in text.words, f"the save of {line} failed, and red doesn't have it any more: {text.words!r}"
        elif line in at_the_end:
            assert written <= answered, f"red counted {line} as saved {(written - answered) / 1e6:.1f} ms before it was in the file"
        else:
            counts["saved and then replaced"] += 1
            assert any(line in old for old in taken_away), f"red counts {line} as saved, but it was never in the file at that path"
        # Nobody disturbs this one, so the next round starts with a text that's saved.
        window.type(f"{crash_files.TO_THE_TEXT}:w!\r")
        user.settle()
    window.type(f"{crash_files.TO_THE_TEXT}:qa!\r")
    assert window.end(None) == 0, "quitting ended with an error"
    return counts
