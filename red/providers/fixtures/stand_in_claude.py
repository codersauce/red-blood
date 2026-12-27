#!/usr/bin/env python3
"""A small Claude Code for `tools/check-editor`, which lets red run it as a real program.

It answers what red needs for a conversation. A line of the user's message can ask for a tool of red's, as in
stand_in_codex.py: "call: TOOL ARGUMENTS", with the arguments as JSON and % in place of @. As the real one does, it first
asks whether it may use the tool. Any other message gets a short reply. It never talks to anyone but red.

$HOME/agent.log gets the same lines as from the stand-in for Codex: what red asks for, and "written" with what the tool
says at the end of a turn. It ends when red closes the input, and by itself after a minute at the latest.
"""
import json
import os
import signal
import sys

TOOLS = ["request_terminal", "read_terminal", "run_in_terminal"]
ANSWERS = {
    "initialize": {"models": [{"value": "default"}]},
    "get_settings": {"applied": {"model": "opus"}},
}


class Conversation:
    def __init__(self, session, log):
        self.session, self.log, self.calls = session, log, 0
        self.wanted = None

    def notes(self, line):
        with open(self.log, "a") as file:
            file.write(line + "\n")

    def send(self, kind, **fields):
        print(json.dumps({"type": kind, "session_id": self.session, **fields}), flush=True)

    def says(self, *content):
        self.send("assistant", message={"content": list(content)})

    def ends(self, told):
        self.says({"type": "text", "text": "Done."})
        self.send("result", subtype="success", is_error=False, result="Done.")
        self.notes(f"written {json.dumps(told)}")

    def wants_tool(self, name, arguments):
        self.calls += 1
        self.wanted = name
        call, tool = f"tool-{self.calls}", f"mcp__red__{name}"
        self.says({"type": "tool_use", "id": call, "name": tool, "input": arguments})
        self.send("control_request", request_id=f"may-{call}", request={
            "subtype": "can_use_tool", "tool_name": tool, "tool_use_id": call, "input": arguments
        })

    def calls_tool(self, arguments):
        call = f"tool-{self.calls}"
        self.send("control_request", request_id=call, request={
            "subtype": "mcp_message", "server_name": "red", "message": {
                "jsonrpc": "2.0", "id": self.calls, "method": "tools/call",
                "params": {"name": self.wanted, "arguments": arguments, "_meta": {"claudecode/toolUseId": call}}
            }
        })

    def takes_message(self, message):
        self.notes("turn/start")
        self.send("system", subtype="init", model="opus", tools=[f"mcp__red__{name}" for name in TOOLS],
                  capabilities=["interrupt_receipt_v1", "interrupt_cancel_queued_v1"],
                  mcp_servers=[{"name": "red", "source": "sdk", "status": "connected"}])
        self.send("user", isReplay=True, uuid=message["uuid"])
        content = message["message"]["content"]
        text = content if isinstance(content, str) else "\n".join(part.get("text", "") for part in content)
        call = next((line.removeprefix("call: ") for line in text.splitlines() if line.startswith("call: ")), None)
        if call is None:
            return self.ends(None)
        name, arguments = call.replace("%", "@").split(" ", 1)
        self.wants_tool(name, json.loads(arguments))

    def listens(self):
        for line in sys.stdin:
            said = json.loads(line)
            if said["type"] == "user":
                self.takes_message(said)
            elif said["type"] == "control_request":
                kind = said["request"]["subtype"]
                self.notes(kind)
                self.send("control_response", response={
                    "subtype": "success", "request_id": said["request_id"], "response": ANSWERS.get(kind, {})
                })
            elif said["type"] == "control_response":
                answer = said["response"]["response"]
                if answer.get("behavior") == "allow":
                    self.calls_tool(answer["updatedInput"])
                elif "behavior" in answer:
                    self.ends(answer)
                else:
                    result = answer["mcp_response"]["result"]
                    self.ends({"contentItems": result["content"], "isError": result["isError"]})


def main():
    if sys.argv[1:] == ["--version"]:
        return print("2.1.322 (Claude Code)")
    signal.alarm(60)
    if "--session-id" in sys.argv:
        session = sys.argv[sys.argv.index("--session-id") + 1]
        Conversation(session, os.path.join(os.environ["HOME"], "agent.log")).listens()
    else:  # red asks for the list of models at any time.
        Conversation("models", os.devnull).listens()


if __name__ == "__main__":
    main()
