"""Plays every scenario in Rust red and the port in turns, and compares what it cost. Above 1.00, the port is faster."""
import concurrent.futures
import datetime
import itertools
import json
import math
import os
import shutil
import statistics
import subprocess
import tempfile
from pathlib import Path

from . import counters, files
from .scenarios import SCENARIOS
from .terminal import Editor

ROOT = Path(__file__).resolve().parents[2]
BOARD = ROOT / "red/speed-board.json"
PAGE = ROOT / "SPEED.md"
BEGIN, END = "<!-- The table, written by tools/time-red -->", "<!-- End of the table -->"
QUIET_LOAD = 6  # Above it, times say little on this Mac, only instructions do.
COUNTED = ("instructions", "processor_ms", "children_ms", "output")  # also when several scenarios run at once
MEASURES = ("instructions", "processor_ms", "time_ms", "output")


def compare(rust, port, names, rounds, port_environment=None, at_once=1):
    """Returns the results by scenario. With several at once, only the counters mean something, so the times are left out."""
    folder = Path(tempfile.mkdtemp(prefix="time-red-files-")).resolve()
    try:
        files.prepare(folder)
        editors = {"rust": (rust, None), "port": (port, port_environment)}
        for binary, environment in editors.values():  # macOS checks a new program at its first start
            once(SCENARIOS["start-rust"], binary, folder, environment)
        with concurrent.futures.ProcessPoolExecutor(at_once) as workers:
            results = dict(zip(names, workers.map(pairs, names, *map(itertools.repeat, (editors, folder, rounds, at_once == 1)))))
        return results
    finally:
        shutil.rmtree(folder, ignore_errors=True)


def made_from(rust):
    """The commit of a Rust red. `record-all red-plain` notes it in `target/built`. A copy needs a note beside it, NAME.commit."""
    notes = [note for note in (rust.with_name(f"{rust.name}.commit"), rust.parents[1] / "built") if note.exists()]
    return notes[0].read_text().strip() if notes else None


def pairs(name, editors, folder, rounds, timed):
    """Plays one scenario. The order changes in every round, so a slower moment hits both editors."""
    each = {"rust": [], "port": []}
    loads = []
    for number in range(rounds):
        for side in sorted(each, reverse=number % 2 == 0):
            binary, environment = editors[side]
            each[side].append(once(SCENARIOS[name], binary, folder, environment))
        loads.append(os.getloadavg()[0])
    result = summary(each, loads, timed and SCENARIOS[name].timed)
    show(name, result)
    return result


def once(scenario, binary, folder, environment):
    used, first, done, output, memory = counters.Counters(), [], [], 0, 0
    for _ in range(scenario.runs):
        editor = Editor(binary, folder, environment)
        try:
            scenario.play(editor)
            editor.finish()
        finally:
            editor.close()
        used += editor.used
        output += editor.output
        memory = max(memory, editor.memory)
        first.append(editor.first)
        done.append(editor.done)
    keys = [statistics.median(key) for key in zip(*done)]
    return {"instructions": used.instructions / scenario.runs, "processor_ms": used.processor_ms / scenario.runs,
            "children_ms": used.children_ms / scenario.runs, "output": output / scenario.runs, "memory_mb": memory,
            "keys": keys, "time_ms": sum(keys),
            "first_ms": sum(statistics.median(key) for key in zip(*first))}


def summary(each, loads, timed):
    """The middle value of both editors, and the ratio of each pair: its middle, least and most."""
    result = {"load": [round(min(loads), 1), round(max(loads), 1)], "rounds": len(loads)}
    for side, runs in each.items():
        names = [name for name in runs[0] if name != "keys" and (timed or not name.endswith("_ms") or name in COUNTED)]
        numbers = {name: statistics.median(run[name] for run in runs) for name in names}
        keys = sorted(statistics.median(key) for key in zip(*(run["keys"] for run in runs)))
        if timed:
            numbers |= {"p50_ms": percentile(keys, 50), "p95_ms": percentile(keys, 95)}
        result[side] = {name: round(number, 3) for name, number in numbers.items()}
    result["ratio"] = {}
    for name in MEASURES if timed else COUNTED:
        ratios = sorted(old[name] / new[name] for old, new in zip(each["rust"], each["port"]) if old[name] and new[name])
        if ratios:
            result["ratio"][name] = [round(number, 3) for number in (statistics.median(ratios), ratios[0], ratios[-1])]
    return result


def percentile(ordered, share):
    return ordered[(len(ordered) - 1) * share // 100]


def show(name, result):
    parts = [f"{name:<17}"]
    for measure, title in zip(MEASURES, ("instructions", "processor", "time", "bytes")):
        middle, least, most = result["ratio"].get(measure, (math.nan,) * 3)
        parts.append(f"{title} {middle:5.2f} ({least:.2f} to {most:.2f})")
    print("  ".join(parts), f" load {result['load'][0]:.0f} to {result['load'][1]:.0f}", flush=True)


def overall(results, measure):
    """The geometric mean of the ratios, and the scenarios where the port is slower."""
    ratios = {name: result["ratio"][measure][0] for name, result in results.items() if measure in result["ratio"]}
    if not ratios:
        return None, []
    mean = math.exp(statistics.fmean(math.log(ratio) for ratio in ratios.values()))
    return mean, sorted((name for name, ratio in ratios.items() if ratio < 1), key=ratios.get)


def report(results):
    for measure in ("instructions", "processor_ms", "time_ms"):
        mean, slower = overall(results, measure)
        if mean:
            print(f"{measure:<13} {mean:.2f} times as good as Rust red over all {len(results)}. Worse in: {', '.join(slower) or 'none'}")


# --- Keeping the results ---


def save(results, build, rust):
    """Adds this run to the board. A run of a few scenarios keeps the newest results of the others in the table."""
    commit = subprocess.run(["git", "describe", "--always", "--dirty", "--exclude=*"], cwd=ROOT, capture_output=True,
                            text=True, check=True).stdout.strip()
    runs = json.loads(BOARD.read_text()) if BOARD.exists() else []
    mac = subprocess.run(["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True, check=True).stdout.strip()
    runs.append({"commit": commit, "rust": rust, "mac": mac, "date": datetime.datetime.now().isoformat(" ", "minutes"), "build": build, "scenarios": results})
    BOARD.write_text(json.dumps(runs, indent=1) + "\n")
    before, _, rest = PAGE.read_text().partition(BEGIN)
    PAGE.write_text(before + BEGIN + "\n\n" + table(runs) + "\n" + END + rest.partition(END)[2])


def table(runs):
    newest = {name: (run, result) for run in runs for name, result in run["scenarios"].items() if not SCENARIOS[name].spare}
    results = {name: newest[name][1] for name in SCENARIOS if name in newest}
    lines = []
    for measure, title in (("instructions", "Instructions"), ("time_ms", "Time")):
        mean, slower = overall(results, measure)
        if not mean:
            lines.append(f"- **{title}:** not measured yet, this needs a quiet Mac.")
            continue
        names = ", ".join(SCENARIOS[name].title for name in slower) or "none"
        meaning = "times fewer than Rust red" if measure == "instructions" else "times as fast as Rust red"
        lines.append(f"- **{title}: {mean:.2f} {meaning}** over all scenarios. Worse in {len(slower)} of them: {names}.")
    lines += ["", "| Scenario | Instructions | Time | Rust red, p50 and p95 | Port, p50 and p95 | Memory, MB | Output, KB | Commit, date, load, Mac |",
              "|---|---|---|---|---|---|---|---|"]
    for name, result in results.items():
        run, rust, port = newest[name][0], result["rust"], result["port"]
        against = f" against {run['rust'][:8]}" if "rust" in run else ""
        noisy = " (busy)" if result["load"][1] > QUIET_LOAD else ""
        lines.append(" | ".join([
            f"| {SCENARIOS[name].title}", ratio(result, "instructions"), ratio(result, "time_ms") + (noisy if "p50_ms" in rust else ""),
            *(f"{side['p50_ms']:.1f} and {side['p95_ms']:.1f} ms" if "p50_ms" in side else "-" for side in (rust, port)),
            f"{rust['memory_mb']:.0f} → {port['memory_mb']:.0f}", f"{rust['output'] / 1e3:.0f} → {port['output'] / 1e3:.0f}",
            f"{run['commit']}{against}, {run['date'][:10]}, {result['load'][0]:.0f} to {result['load'][1]:.0f}, {run.get('mac', 'Apple M5 Max').removeprefix('Apple ')} |"]))
    return "\n".join(lines) + "\n"


def ratio(result, measure):
    if measure not in result["ratio"]:
        return "-"
    middle, least, most = result["ratio"][measure]
    text = f"{middle:.2f} ({least:.2f} to {most:.2f})"
    return f"**{text}**" if middle < 1 else text
