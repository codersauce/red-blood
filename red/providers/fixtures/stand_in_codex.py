#!/usr/bin/env python3
"""A small Codex app-server for `tools/check-editor`, which lets red run it as a real program.

It answers what red needs for a conversation. In each turn it reads the file "text", writes it back in capitals, and says
what it did. An inline request gets the comment "Too quiet." on its first line, or the new line X if it says "make it X".
A line of the user's message can ask for something else:
- "run: COMMAND" runs that in red's terminal.
- "call: TOOL ARGUMENTS" calls that tool of red's, with its arguments as JSON. A % stands for @, because a name of a
  terminal with @ would share that terminal.
- "allow: COMMAND" asks the user for permission to run it, and runs nothing.
It never talks to anyone but red.

$HOME/agent.log gets one line per message: the method, or "answer", and what red's tools say at the end of a turn. "shares a
terminal" follows a message that brings the text of one of the user's terminals. The first line is the process id, and "end"
comes last, when red closes the input. It ends by itself after a minute at the latest.
"""
import base64
import fcntl
import json
import os
import pty
import re
import signal
import struct
import sys
import termios
import threading


def log(line):
    with open(os.path.join(os.environ["HOME"], "agent.log"), "a") as file:
        file.write(line + "\n")


SENDING = threading.Lock()


def send(**message):
    with SENDING:
        print(json.dumps(message), flush=True)


def tool(number, name, thread="thread", **arguments):
    send(id=number, method="item/tool/call", params={
        "threadId": thread, "turnId": "turn", "callId": f"call-{number}", "tool": name, "arguments": arguments
    })


def result(message):
    """What red's tool says, from the text that Codex would show to the model."""
    return json.loads(message["result"]["contentItems"][0]["text"])


ANSWERS = {
    "initialize": {"userAgent": "codex/0.0.0 (stand-in)"},
    "account/read": {"account": {"type": "stand-in"}},
    "config/read": {"config": {"mcp_servers": {}}},
    "configRequirements/read": {"requirements": None},
    "thread/start": {"thread": {"id": "thread"}, "approvalPolicy": "on-request", "sandbox": {"type": "workspaceWrite"}},
    "turn/start": {"turn": {"id": "turn"}},
    "model/list": {"data": [], "nextCursor": None},
}


def execute(message):
    """`command/exec` as red uses it: a program in a terminal of its own, without a sandbox here. It loses that terminal
    when the stand-in ends."""
    wanted = message["params"]
    child, terminal = pty.fork()
    if child == 0:
        os.chdir(wanted["cwd"])
        os.execvpe(wanted["command"][0], wanted["command"], {**os.environ, **wanted["env"]})
    fcntl.ioctl(terminal, termios.TIOCSWINSZ, struct.pack("HHHH", wanted["size"]["rows"], wanted["size"]["cols"], 0, 0))

    def follow():
        while True:
            try:
                printed = os.read(terminal, 4096)
            except OSError:  # Linux says it like this when the program is gone.
                break
            if not printed:
                break
            send(method="command/exec/outputDelta", params={
                "processId": wanted["processId"], "deltaBase64": base64.b64encode(printed).decode()
            })
        status = os.waitstatus_to_exitcode(os.waitpid(child, 0)[1])
        send(id=message["id"], result={"exitCode": status if status >= 0 else 128 - status})

    threading.Thread(target=follow, daemon=True).start()


def wish_in(message, word):
    """What follows the word at the start of a line of the user's message, or None."""
    lines = [line for item in message["params"]["input"] for line in item.get("text", "").splitlines()]
    return next((line.removeprefix(word) for line in lines if line.startswith(word)), None)


def answer(message):
    method = message.get("method")
    if method is None:
        if message["id"] == 3:
            send(method="turn/completed", params={"threadId": "inline", "turn": {"id": "turn", "status": "completed"}})
        elif message["id"] == 1:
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
        if method == "turn/start" and "The user mentioned @" in json.dumps(message["params"]):
            log("shares a terminal")
        if method == "command/exec":
            return execute(message)
        params = message.get("params") or {}
        inline = params.get("threadId") == "inline" or params.get("serviceName") == "red-inline-assist"
        if inline and method == "thread/start":
            send(id=message["id"], result={**ANSWERS[method], "thread": {"id": "inline"}})
        elif method in ANSWERS:
            send(id=message["id"], result=ANSWERS[method])
        else:
            send(id=message["id"], error={"code": -32601, "message": "the stand-in doesn't know this"})
        if method == "turn/start" and inline:
            if wanted := re.search(r"make it (\w+)", json.dumps(params["input"])):
                tool(3, "submit_replacement", thread="inline", replacement=f"{wanted[1]}\n")
            else:
                tool(3, "submit_comments", thread="inline", comments=[{"start_line": 1, "message": "Too quiet."}])
        elif method == "turn/start" and (command := wish_in(message, "run: ")):
            tool(2, "run_in_terminal", command=command, terminal="job", wait_seconds=2)
        elif method == "turn/start" and (call := wish_in(message, "call: ")):
            name, arguments = call.replace("%", "@").split(" ", 1)
            tool(2, name, **json.loads(arguments))
        elif method == "turn/start" and (command := wish_in(message, "allow: ")):
            send(id=2, method="item/commandExecution/requestApproval", params={
                "threadId": "thread", "turnId": "turn", "itemId": "item", "command": command, "cwd": os.getcwd()
            })
        elif method == "turn/start":
            tool(1, "read_file", path="text")


def listen(answers):
    log(str(os.getpid()))
    for line in sys.stdin:
        said = json.loads(line)
        log(said.get("method", "answer"))
        answers(said)
    log("end")


if __name__ == "__main__":
    signal.alarm(60)
    listen(answer)
