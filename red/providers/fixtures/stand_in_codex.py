#!/usr/bin/env python3
"""A small Codex app-server for `tools/check-editor`, which lets red run it as a real program.

It answers what red needs for a conversation. In each turn it reads the file "text", writes it back in capitals, and says
what it did. It never talks to anyone but red.

$HOME/agent.log gets one line per message: the method, or "answer". The first line is the process id, and "end" comes last,
when red closes the input. It ends by itself after a minute at the latest.
"""
import json
import os
import signal
import sys


def log(line):
    with open(os.path.join(os.environ["HOME"], "agent.log"), "a") as file:
        file.write(line + "\n")


def send(**message):
    print(json.dumps(message), flush=True)


def tool(number, name, **arguments):
    send(id=number, method="item/tool/call", params={
        "threadId": "thread", "turnId": "turn", "callId": f"call-{number}", "tool": name, "arguments": arguments
    })


def result(message):
    """What red's tool says, from the text that Codex would show to the model."""
    return json.loads(message["result"]["contentItems"][0]["text"])


ANSWERS = {
    "initialize": {"userAgent": "codex/0.0.0 (stand-in)"},
    "account/read": {"account": {"type": "stand-in"}},
    "config/read": {"config": {"mcp_servers": {}}},
    "configRequirements/read": {"requirements": None},
    "thread/start": {"thread": {"id": "thread"}},
    "turn/start": {"turn": {"id": "turn"}},
    "model/list": {"data": [], "nextCursor": None},
}


def answer(message):
    method = message.get("method")
    if method is None:
        if message["id"] == 1:
            read = result(message)
            tool(2, "write_file", path="text", expected_revision=read["revision"], content=read["content"].upper())
        else:
            log(f"written {json.dumps(message.get('result', message.get('error')))}")
            send(method="item/agentMessage/delta", params={
                "threadId": "thread", "turnId": "turn", "itemId": "item", "delta": "Louder now."
            })
            send(method="turn/completed", params={
                "threadId": "thread", "turn": {"id": "turn", "status": "completed"}
            })
    elif "id" in message:
        if method in ANSWERS:
            send(id=message["id"], result=ANSWERS[method])
        else:
            send(id=message["id"], error={"code": -32601, "message": "the stand-in doesn't know this"})
        if method == "turn/start":
            tool(1, "read_file", path="text")


signal.alarm(60)
log(str(os.getpid()))
for line in sys.stdin:
    said = json.loads(line)
    log(said.get("method", "answer"))
    answer(said)
log("end")
