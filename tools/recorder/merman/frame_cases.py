"""Small, valid diagrams with frames in frames, directions of their own, arrows to a frame, and notes beside states.

Usage, from the root of the repository:
    python3 tools/recorder/merman/frame_cases.py [COUNT] \
        | cargo run --release --manifest-path tools/recorder/merman/Cargo.toml -- record-jsonl \
        > pkg/merman/fixtures/frames.jsonl

COUNT is how many of each kind, 80 in the repository.
"""
import json
import random
import sys

SEED = 20270101
TITLES = "Client Server Build Deploy Storage Workers".split()
LABELS = ["yes", "no", "retry", "on failure"]


def tree(rng, boxes, frames):
    """Puts every box and every frame but the first into one of the frames before it, or at the top."""
    inside = {frame: [] for frame in range(frames)} | {None: []}
    for frame in range(frames):
        inside[rng.choice([None, *range(frame)])].append(("frame", frame))
    for box in range(boxes):
        inside[rng.choice([None, *range(frames), *range(frames)])].append(("box", box))
    for frame in range(frames):  # A frame without anything isn't drawn.
        if not inside[frame]:
            inside[frame].append(("box", boxes))
            boxes += 1
    return inside, boxes


def arrows(rng, count):
    pairs = [(rng.randrange(i), i) for i in range(1, count)]
    return pairs + [tuple(rng.sample(range(count), 2)) for _ in range(rng.choice([0, 0, 1])) if count > 1]


def flowchart(rng):
    frames = rng.randrange(1, 5)
    inside, boxes = tree(rng, rng.randrange(2, 7), frames)
    title = rng.sample(TITLES, frames)

    def lines_of(frame, depth):
        for kind, index in inside[frame]:
            if kind == "box":
                yield f"{'  ' * depth}{chr(65 + index)}"
                continue
            yield f"{'  ' * depth}subgraph {title[index]}"
            if rng.random() < 0.4:
                yield f"{'  ' * depth}  direction {rng.choice(['LR', 'TB', 'RL', 'BT'])}"
            yield from lines_of(index, depth + 1)
            yield f"{'  ' * depth}end"

    lines = ["flowchart " + rng.choice(["TD", "TD", "LR", "LR", "BT", "RL"]), *lines_of(None, 1)]
    ends = [chr(65 + index) for index in range(boxes)]
    for a, b in arrows(rng, boxes):
        to = rng.choice(title) if rng.random() < 0.1 else ends[b]
        text = f"|{rng.choice(LABELS)}|" if rng.random() < 0.2 else ""
        lines.append(f"  {ends[a]} {rng.choice(['-->', '-->', '-.->', '---'])}{text} {to}")
    return lines


def state(rng):
    frames = rng.choice([0, 1, 1, 2, 3])
    inside, boxes = tree(rng, rng.randrange(2, 6), frames)
    title = rng.sample(TITLES, frames)
    names = [f"S{index}" for index in range(boxes)]

    def lines_of(frame, depth):
        space = "  " * depth
        own = [names[index] for kind, index in inside[frame] if kind == "box"]
        for a, b in arrows(rng, len(own)):
            yield f"{space}{own[a]} --> {own[b]}" + (f" : {rng.choice(LABELS)}" if rng.random() < 0.2 else "")
        if len(own) < 2:
            yield from (space + name for name in own)
        for name in own:
            if rng.random() < 0.25:
                yield f"{space}note {rng.choice(['left', 'right'])} of {name} : {rng.choice(LABELS)}"
        for kind, index in inside[frame]:
            if kind == "frame":
                yield f"{space}state {title[index]} {{"
                yield from lines_of(index, depth + 1)
                if rng.random() < 0.2:
                    yield f"{space}  --"
                    yield f"{space}  P{index} --> Q{index}"
                yield f"{space}}}"
        if frame is None and own and rng.random() < 0.5:
            yield f"{space}[*] --> {own[0]}"

    lines = ["stateDiagram-v2"]
    if rng.random() < 0.3:
        lines.append("  direction " + rng.choice(["LR", "RL", "BT"]))
    return lines + list(lines_of(None, 1))


for name, family, make, layout in [("frames", "flowchart", flowchart, "Auto"), ("states", "state", state, "Standard")]:
    for number in range(int(sys.argv[1]) if len(sys.argv) > 1 else 80):
        body = "\n".join(make(random.Random(f"{SEED} {name} {number}")))
        print(json.dumps({"name": f"{name}_{number}", "family": family, "body": body, "width": 100, "ascii": False,
                          "layout_profile": layout, "graph_presentation": "Adaptive"}, ensure_ascii=False))
