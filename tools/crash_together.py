"""Two or three reds at the same time in one folder, for tools/crash-files --together.

They work on the same two files and on texts without a name, and start and end in any order, as in tools/crash_nameless.py.
Its two rules hold here, too. And:
  - A new red, also with `--resume`, shows nothing of what was typed in one that's still running, unless it's saved.
  - Sometimes the newest file of the folder's workspace gets damaged while no red runs. The next red then shows the version
    before it, and the damaged file stays as damaged.json.
"""
import json

from crash_nameless import FILES, Reds, check_all


def damage(first, rng):
    """Cuts off the end of the workspace's newest file and starts red. Returns where the damaged file has to be then, and
    what's in it. None if there's no version before it."""
    for folder in first.home.glob(".config/red*/workspace-sessions/*"):
        latest, previous = folder / "latest.json", folder / "previous.json"
        if not latest.exists() or not previous.exists():
            continue
        whole = latest.read_bytes()
        rest = whole[:-rng.randint(2, len(whole) // 2)]
        latest.write_bytes(rest)
        first.tell(f"  the workspace loses its last {len(whole) - len(rest)} bytes")
        assert first.start(), "plain red doesn't start with a damaged workspace"
        before = [saved["contents"] for saved in json.loads(previous.read_text())["buffers"] if not saved.get("path")]
        shown = [text.words for text in first.all_texts()]
        away = [text for text in before if text.strip() and text not in shown]
        assert not away, f"red doesn't show {away} of the version before the damaged one, only {shown}"
        return folder / "damaged.json", rest
    return None


def shows_nothing_of(running, new):
    """What was typed in a red that's still running belongs to that one."""
    unsaved = [word for word in new.missing() for red in running if word in red.user.fresh]
    if unsaved:
        taken = [word for word in unsaved if any(word in text.words for text in new.all_texts())]
        assert not taken, f"a new red shows {taken}, which another one that's still running has:\n" + "\n".join(new.story)


def run(crash_files, binary, home, rng, windows):
    first = Reds(crash_files, binary, home, rng, windows)
    first.name = "1"
    reds = [first] + [Reds(crash_files, binary, home, rng, windows, first) for _ in range(rng.choice([1, 1, 2]))]
    count, together, damaged = 0, 0, None
    for _ in range(rng.randint(10, 40)):
        red = rng.choice(reds)
        running = [other for other in reds if other.running]
        if not running and not damaged and rng.random() < 0.3:
            damaged = damage(first, rng)
            count += damaged is not None
        elif red.running and rng.random() < 0.15:
            red.finish()
        elif red.running:
            red.step()
        else:
            way = rng.choice([[], [], ["--resume"], ["--resume"], [FILES[0]], [FILES[0]], [FILES[1]]])
            if not red.start(*way):
                assert red.start(), "plain red doesn't start"
            count += 1
            together += bool(running)
            shows_nothing_of(running, red)
        for other in reds:
            if other.running:  # A terminal that nobody reads stops the program in it.
                other.user.alive(0.01)  # With 0 it would read nothing.
    while running := [red for red in reds if red.running]:
        rng.choice(running).finish()
    if not damaged and rng.random() < 0.4:
        damaged = damage(first, rng)
        if damaged:
            count += 1
            first.finish()

    looks, tries = check_all(first, count, rng.random() < 0.5)
    if damaged:
        path, rest = damaged
        assert path.exists() and path.read_bytes() == rest, "red doesn't keep the damaged file:\n" + "\n".join(first.story)
    return {"windows": count, "beside another one": together, "lines kept": len(first.user.typed), "damaged": bool(damaged),
            "times --resume to look": looks, "times --resume to save": tries,
            "saves slower than 0.3 s": first.slowest > 0.3, "not finished": first.user.unfinished}
