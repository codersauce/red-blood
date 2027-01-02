"""Small, valid diagrams with frames in frames, directions of their own, arrows to a frame, and notes beside states.
Classes in namespaces and entities in groups are among them too.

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


def tree(rng, boxes, frames, keep_empty=False):
    """Puts every box and every frame but the first into one of the frames before it, or at the top."""
    inside = {frame: [] for frame in range(frames)} | {None: []}
    for frame in range(frames):
        inside[rng.choice([None, *range(frame)])].append(("frame", frame))
    for box in range(boxes):
        inside[rng.choice([None, *range(frames), *range(frames)])].append(("box", box))
    for frame in range(frames):
        if not inside[frame] and not keep_empty:
            inside[frame].append(("box", boxes))
            boxes += 1
    return inside, boxes


def arrows(rng, count):
    pairs = [(rng.randrange(i), i) for i in range(1, count)]
    return pairs + [tuple(rng.sample(range(count), 2)) for _ in range(rng.choice([0, 0, 1])) if count > 1]


def flowchart(rng, keep_empty=False):
    frames = rng.randrange(2 if keep_empty else 1, 5)
    inside, boxes = tree(rng, rng.randrange(1, 4) if keep_empty else rng.randrange(2, 7), frames, keep_empty)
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
        to = rng.choice(title) if rng.random() < (0.4 if keep_empty else 0.1) else ends[b]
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


def empty_frames(rng):
    return flowchart(rng, keep_empty=True)


def empty_parts(rng):
    """States with several parts, some of them without anything."""
    lines = ["stateDiagram-v2", *rng.choice([[], [], ["  direction LR"], ["  direction BT"]])]
    for frame in range(rng.choice([1, 1, 2])):
        lines.append(f"  state {TITLES[frame]} {{")
        parts = rng.randrange(2, 5)
        full = rng.randrange(parts)
        for part in range(parts):
            lines += ["  --"] if part else []
            if part == full or rng.random() < 0.4:
                lines.append(f"    A{frame}{part} --> B{frame}{part}")
        lines.append("  }")
    if rng.random() < 0.6:
        lines.append(rng.choice(["  [*] --> Client", "  Client --> Done", "  Before --> A00" if "A00 " in " ".join(lines)
                                 else "  Client --> [*]"]))
    return lines


def namespaces(rng):
    frames = rng.randrange(1, 4)
    inside, boxes = tree(rng, rng.randrange(2, 6), frames)
    title = rng.sample(TITLES, frames)
    names = rng.sample("Account Order Invoice Address Payment Basket Shipment Customer Voucher Ledger".split(), boxes)

    def lines_of(frame, depth):
        space = "  " * depth
        for kind, index in inside[frame]:
            if kind == "frame":
                part = rng.choice(["", "", "", ".Core"])
                label = rng.choice(["", "", "", f'["{title[index]} part"]'])
                yield f"{space}namespace {title[index]}{part}{label} {{"
                yield from lines_of(index, depth + 1)
                yield f"{space}}}"
            elif rng.random() < 0.4:
                yield f"{space}class {names[index]} {{"
                yield from (f"{space}  {member}" for member in rng.sample(["+String name", "+int total", "+save()"], 2))
                yield f"{space}}}"
            else:
                yield f"{space}class {names[index]}"
        if frame is not None and rng.random() < 0.15:
            yield f'{space}note "{rng.choice(LABELS)}"'

    lines = ["classDiagram", *rng.choice([[], [], ["  direction LR"], ["  direction BT"]]), *lines_of(None, 1)]
    for a, b in arrows(rng, boxes) if rng.random() < 0.85 else []:
        to = rng.choice([names[b]] * 9 + [title[0]])
        sign = rng.choice(["-->", "--|>", "<|--", "--*", "o--", "..>", "--"])
        lines.append(f"  {names[a]} {sign} {to}" + (f" : {rng.choice(LABELS)}" if rng.random() < 0.2 else ""))
    if rng.random() < 0.2:
        lines.append(f'  note for {names[0]} "{rng.choice(LABELS)}"')
    return lines


def groups(rng):
    frames = rng.randrange(1, 4)
    inside, boxes = tree(rng, rng.randrange(2, 6), frames)
    title = rng.sample(TITLES, frames)
    names = rng.sample("CUSTOMER ORDER INVOICE ADDRESS PAYMENT BASKET SHIPMENT ACCOUNT VOUCHER LEDGER".split(), boxes)

    def lines_of(frame, depth):
        space = "  " * depth
        for kind, index in inside[frame]:
            if kind == "frame":
                yield f"{space}subgraph {title[index]}" + rng.choice(["", "", f' ["{title[index]} part"]'])
                if rng.random() < 0.4:
                    yield f"{space}  direction {rng.choice(['LR', 'TB', 'RL', 'BT'])}"
                yield from lines_of(index, depth + 1)
                yield f"{space}end"
            elif rng.random() < 0.4:
                yield f"{space}{names[index]} {{"
                yield from (f"{space}  {column}" for column in rng.sample(["int id PK", "string name", "date made"], 2))
                yield f"{space}}}"
            else:
                yield f"{space}{names[index]}"

    lines = ["erDiagram", *rng.choice([[], [], ["  direction LR"], ["  direction BT"]]), *lines_of(None, 1)]
    for a, b in arrows(rng, boxes) if rng.random() < 0.9 else []:
        to = rng.choice([names[b]] * 9 + [title[0]])
        lines.append(f"  {names[a]} {rng.choice(['||--o{', '||--|{', '}o..||', '|o--o|'])} {to} : {rng.choice(['has', 'owns', '\"\"'])}")
    return lines


# New kinds stand at the end, so the lines of the others stay as they are.
KINDS = [("frames", "flowchart", flowchart, "Auto", "Adaptive"),
         ("states", "state", state, "Standard", "Adaptive"),
         ("empty_frames", "flowchart", empty_frames, "Auto", "Adaptive"),
         ("empty_parts", "state", empty_parts, "Standard", "Adaptive"),
         ("namespaces", "class", namespaces, "Standard", "Strict"), ("groups", "er", groups, "Standard", "Strict")]
for name, family, make, layout, presentation in KINDS:
    for number in range(int(sys.argv[1]) if len(sys.argv) > 1 else 80):
        body = "\n".join(make(random.Random(f"{SEED} {name} {number}")))
        print(json.dumps({"name": f"{name}_{number}", "family": family, "body": body, "width": 100, "ascii": False,
                          "layout_profile": layout, "graph_presentation": presentation}, ensure_ascii=False))
