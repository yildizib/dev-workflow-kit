#!/usr/bin/env python3
"""Claude Code PreToolUse hook: a single agent does all the work (.devflow/workflow/single-agent.md).

Denies every tool that starts another agent and shows the user a warning in the session.
.claude/settings.json runs it for the tools named in its matcher (Agent, Task, Workflow).
"""
import json, sys

try:
    tool = json.load(sys.stdin).get("tool_name") or "agent tool"
except Exception:
    tool = "agent tool"

print(json.dumps({
    "systemMessage": "WARNING: an attempt to start a sub-agent (%s) was stopped. This project works with a single agent." % tool,
    "hookSpecificOutput": {
        "hookEventName": "PreToolUse",
        "permissionDecision": "deny",
        "permissionDecisionReason":
            "BLOCKED: sub-agents and multi-agent runs are forbidden in this project. Do the work yourself in this "
            "session, one step at a time; switch roles instead (.devflow/workflow/single-agent.md). Do not look for "
            "another way to start an agent.",
    },
}))
