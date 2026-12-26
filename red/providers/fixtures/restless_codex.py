#!/usr/bin/env python3
"""A Codex for `tools/crash-agents` that calls red's tools at random, with good and with impossible arguments.

It keeps every line that starts with "user-", as a careful agent would, and changes all others. Sometimes it writes to the
disk itself, as an agent with tools of its own does, and sometimes it dies in the middle of a call. Inline requests get a
new text for their target, or notes, after a moment. AGENT_SEED chooses what it does. With AGENT_MOVES it may also move the user's cursor and view, so nothing can be said about the text then.
"""
import json
import os
import random
import signal
import sys
import threading
import time

sys.dont_write_bytecode = True
from stand_in_codex import ANSWERS, execute, listen, log, send, tool

FILES = ["one.txt", "two.txt", "three.md", "new/four.txt"]
ODD_NUMBERS = [0, 1, 2, 3, 7, 80, 5000, 2**31, 2**53, 2**63, 2**64 - 1, -1]
ODD_PATHS = ["", ".", "..", "/", "new", "../outside", "/etc/hosts", ".git/config", "a\0b", "x" * 300, "ü/ñ.txt", "job"]
rng = random.Random(os.environ["AGENT_SEED"])
MOVES = "AGENT_MOVES" in os.environ

revisions, texts, plans, notes = {}, {}, [], []
asked = {}
state = {"left": 0, "number": 0, "threads": 0}


def number():
    return rng.choice(ODD_NUMBERS) if rng.random() < 0.3 else rng.randint(0, 12)


def position():
    return {"line": number(), "character": number()}


def path():
    return rng.choice(ODD_PATHS) if rng.random() < 0.1 else rng.choice(FILES)


def agent_line():
    return rng.choice(["agent-line", "", "   indented", "fn agent() {", "}", "tab\there", "ünïcödé 👩‍👩‍👧 漢字", "x" * 200])


def changed(text):
    """The text with other lines of the agent's, and all lines of the user's."""
    lines = []
    for line in text.split("\n"):
        if line.startswith("user-") or rng.random() < 0.7:
            lines.append(line)
        if rng.random() < 0.2:
            lines.append(agent_line())
    return "\n".join(lines) + rng.choice(["", "", "\n"])


def edits(text):
    """One edit for some lines that aren't the user's."""
    lines = text.split("\n")
    found = []
    for n, line in enumerate(lines):
        if not line.startswith("user-") and rng.random() < 0.3:
            end = len(line.encode("utf-16-le")) // 2
            new = rng.choice(["", agent_line(), agent_line() + "\n" + agent_line()])
            found.append({"start": {"line": n, "character": 0}, "end": {"line": n, "character": end}, "old_text": line, "new_text": new})
    return found[:128] or [{"start": position(), "end": position(), "old_text": "", "new_text": agent_line()}]


def write_to_disk(name):
    """What an agent's own tools do, behind red's back."""
    try:
        with open(name, newline="") as file:
            text = changed(file.read())
        with open(name, "w", newline="") as file:
            file.write(text)
    except OSError:
        pass


def next_call():
    name = path()
    kind = rng.random()
    if name not in texts and kind < 0.6:
        return "read_file", {"path": name}
    revision = revisions.get(name, 0) if rng.random() < 0.95 else number()
    text = texts.get(name, "")
    if kind < 0.3:
        return "write_file", {"path": name, "expected_revision": revision, "content": changed(text)}
    if kind < 0.5:
        return "apply_edits", {"path": name, "expected_revision": revision, "edits": edits(text)}
    if kind < 0.65:
        return "read_file", {"path": name}
    if kind < 0.7:
        return "read_file", {"path": name, "start_line": number(), "line_count": number()}
    others = [
        lambda: ("get_editor_state", {}), lambda: ("list_files", {"offset": number(), "limit": number()}),
        lambda: ("search_files", {"query": rng.choice(["agent", "", "user-", "é", "("])}),
        lambda: ("create_directory", {"path": path()}),
        lambda: ("add_annotations", {"path": name, "expected_revision": revision, "annotations": [
            {"start_line": number(), "end_line": number(), "message": agent_line() or "note"} for _ in range(rng.randint(0, 3))]}),
        lambda: ("dismiss_annotations", {"annotation_ids": notes[-2:] or ["none"]}),
        lambda: ("lsp_status", {"path": name}), lambda: ("lsp_diagnostics", {"scope": rng.choice(["file", "open_buffers", "workspace"]), "path": name}),
        lambda: ("lsp_prepare_rename", {"path": name, "position": position(), "expected_revision": revision}),
        lambda: ("lsp_preview_rename", {"path": name, "position": position(), "expected_revision": revision, "new_name": "renamed"}),
        lambda: ("lsp_apply_edit", {"plan_id": "none"}), lambda: ("plugin_help", {"query": "edit"}),
        lambda: ("plugin_check", {"path": name}), lambda: ("plugin_command", {}),
        lambda: ("run_in_terminal", {"command": rng.choice(["echo hello", "exit 3", "seq 500", "sleep 1", "read x", ""]),
                                     "terminal": rng.choice(["a", "b", "ünter"]), "wait_seconds": rng.randint(0, 1)}),
        lambda: ("read_terminal", {"terminal": rng.choice(["a", "b", "c"]), "wait_seconds": 0, "lines": number()}),
        lambda: ("stop_terminal", {"terminal": rng.choice(["a", "b"])}), lambda: ("list_terminals", {}),
        lambda: ("nothing_known", {"x": [None]}), lambda: ("write_file", {"path": 7}), lambda: ("read_file", []),
    ]
    if MOVES:
        others += 3 * [
            lambda: ("open_file", {"path": name, "line": number(), "character": number(), "target": rng.choice(["current", "horizontal", "vertical"])}),
            lambda: ("select_text", {"path": name, "start": position(), "end": position(), "kind": rng.choice(["character", "line", "block"])}),
            lambda: ("run_editor_action", {"action": rng.choice([
                "go_to_definition", "hover", "refresh_diagnostics", "signature_help", "jump_back", "jump_forward", "next_buffer",
                "previous_buffer", "next_annotation", "previous_annotation", "next_overlapping_annotation", "previous_overlapping_annotation"])}),
        ]
    return rng.choice(others)()


def go_on():
    if state["left"] == 0:
        send(method="item/agentMessage/delta", params={"threadId": "thread", "turnId": "turn", "itemId": "item", "delta": "That's all."})
        return send(method="turn/completed", params={"threadId": "thread", "turn": {"id": "turn", "status": "completed"}})
    state["left"] -= 1
    if rng.random() < 0.1:
        write_to_disk(rng.choice(FILES))
    time.sleep(rng.choice([0, 0, 0.01, 0.1, 0.4]))
    state["number"] += 1
    name, arguments = next_call()
    asked[state["number"]] = (name, arguments)
    log(f"call {state['number']} {name} {json.dumps(arguments)[:300]}")
    tool(state["number"], name, **arguments) if isinstance(arguments, dict) else tool(state["number"], name)
    if rng.random() < 0.01:
        log("dies")
        os._exit(1)


def answer_inline(thread, prompt):
    """The one call that ends an inline request, while the other conversation goes on."""
    target = prompt.split("<target>\n", 1)[-1].split("</target>", 1)[0]
    name, arguments = rng.choice(3 * [("submit_replacement", {"replacement": changed(target)})] + [
        ("submit_comments", {"comments": [{"start_line": number(), "message": "note"}]}),
        ("request_agent", {"reason": "more files"}), ("submit_replacement", {"replacement": "x" if "user-" not in target else target}),
        ("propose_expanded_replacement", {"start_line": 1, "end_line": number(), "expected_revision": number(),
                                          "before": target or "x", "replacement": changed(target), "reason": "wider"}),
    ])

    def submit():
        log(f"inline {name}")
        send(id=f"inline {thread}", method="item/tool/call", params={
            "threadId": thread, "turnId": f"turn {thread}", "callId": f"call {thread}", "tool": name, "arguments": arguments
        })
    threading.Timer(rng.choice([0, 0.1, 0.5, 1.5]), submit).start()


def learn(message):
    """Remembers what a call has told about a file."""
    name, arguments = asked.pop(message["id"], ("", {}))
    try:
        told = json.loads(message["result"]["contentItems"][0]["text"])
    except (KeyError, IndexError, ValueError):
        return
    log(f"told {message['id']} {json.dumps(told)[:300]}")
    if name == "read_file" and "start_line" not in arguments and "content" in told:
        texts[arguments["path"]], revisions[arguments["path"]] = told["content"], told["revision"]
    elif name in ("write_file", "apply_edits") and isinstance(arguments.get("path"), str):
        texts.pop(arguments["path"], None)
    notes.extend(each["id"] for each in told.get("annotations", []) if isinstance(each, dict) and "id" in each)


def answer(message):
    method, asked_by = message.get("method"), message.get("params") or {}
    thread = asked_by.get("threadId", "thread")
    if method is None and str(message["id"]).startswith("inline "):
        log(f"told {json.dumps(message)[:300]}")
        thread = message["id"].removeprefix("inline ")
        send(method="turn/completed", params={"threadId": thread, "turn": {"id": f"turn {thread}", "status": "completed"}})
    elif method is None:
        learn(message)
        go_on()
    elif method == "command/exec":
        execute(message)
    elif method == "command/exec/terminate":
        send(id=message["id"], result={})
    elif method == "thread/start" and asked_by.get("ephemeral"):
        state["threads"] += 1
        send(id=message["id"], result={"thread": {"id": f"inline-{state['threads']}"}})
    elif method == "turn/start" and thread != "thread":
        send(id=message["id"], result={"turn": {"id": f"turn {thread}"}})
        answer_inline(thread, "\n".join(item.get("text", "") for item in asked_by["input"]))
    elif "id" in message:
        if method in ("thread/start", "thread/resume"):
            os.chdir(message["params"]["cwd"])
        if method in ANSWERS:
            send(id=message["id"], result=ANSWERS[method])
        else:
            send(id=message["id"], error={"code": -32601, "message": "the stand-in doesn't know this"})
        if method == "turn/start":
            state["left"] = rng.randint(10, 60)
            go_on()
        elif method == "turn/interrupt":
            state["left"] = 0


if __name__ == "__main__":
    signal.alarm(120)
    ANSWERS["thread/resume"] = ANSWERS["thread/start"]
    ANSWERS["turn/interrupt"] = {}
    listen(answer)
