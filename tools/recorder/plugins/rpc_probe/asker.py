"""Makes the requests that a recording asks for, and stores each answer and notification where the recorder can see them.

Like probe.lua, but as a program of its own that speaks JSON-RPC. The replays have a stand-in for it in
red/editor/plugin_recordings/asker.blood, and both have to do the same.
"""
import json
import re
import sys

stored, last, numbered = 0, {}, {}


def send(message):
    print(json.dumps({"jsonrpc": "2.0"} | message, separators=(",", ":"), ensure_ascii=False), flush=True)


def shorten(value):
    """IDs of changes are random, so they get a number."""
    if isinstance(value, str):
        return re.sub(r"[0-9a-f]+(-[0-9a-f]+){4}", lambda found: numbered.setdefault(found[0], f"id {len(numbered) + 1}"), value)
    if isinstance(value, dict):
        return {key: shorten(each) for key, each in value.items()}
    return [shorten(each) for each in value] if isinstance(value, list) else value


def store(name, value, why="store"):
    global stored
    stored += 1
    send({"id": f"{why} {stored}", "method": "red/StorageSet", "params": {"key": f"{stored:04} {name}", "value": shorten(value)}})


def argument(value):
    """"$name" stands for a part of an earlier answer."""
    if isinstance(value, str) and value.startswith("$"):
        return last.get(value[1:], value)
    if isinstance(value, dict):
        return {key: argument(each) for key, each in value.items()}
    return [argument(each) for each in value] if isinstance(value, list) else value


def messages():
    for line in sys.stdin:
        yield json.loads(line)


incoming = messages()
later = []


def ask(method, params):
    send({"id": "ask", "method": method, "params": argument(params)})
    for message in incoming:
        if message.get("id") == "ask" and "method" not in message:
            break
        if "method" in message:
            later.append(message)
    result = message.get("result")
    if isinstance(result, dict):
        last.update(result)
    store(method, {"error": message["error"]} if "error" in message else {"result": result})


def handle(message):
    method, params = message.get("method"), message.get("params")
    if method == "initialize":
        commands = [{"name": "Ask", "metadata": {"title": "Ask", "arguments": True}}, {"name": "Other"}]
        send({"id": message["id"], "result": {"protocol_version": 1, "commands": commands, "events": ["file:opened", "file:saved"]}})
    elif method == "command/execute":
        answer = {"result": None}
        for name, asked in json.loads(params["raw_args"].removeprefix("calls=") or "[]"):
            if name == "answer":
                answer = asked
            elif name == "exit":
                sys.exit(3)
            else:
                ask(name, asked)
        send({"id": message["id"]} | answer)
    elif method == "shutdown":
        send({"id": message["id"], "result": None})
    elif method == "exit":
        sys.exit(0)
    elif method and method != "initialized":
        store(method, params, "heard")  # The recorder waits for these.


for message in incoming:
    handle(message)
    while later:
        handle(later.pop(0))
