#!/usr/bin/env python3
"""Claude Code PreToolUse guard (Bash commands).

Exit code 2 = block; stderr goes back to Claude as feedback.
For steps that need approval (push, PR, issue, tag, release), the permissions.ask rules in
.claude/settings.json ask the user; this script only blocks hard prohibitions.
"""
import json, re, subprocess, sys

try:
    data = json.load(sys.stdin)
    command = data.get("tool_input", {}).get("command", "") or ""
except Exception:
    sys.exit(2)


def block(reason):
    print("BLOCKED: " + reason, file=sys.stderr)
    sys.exit(2)


if re.search(r"\bgit\b", command) and re.search(r"--no-verify|\bcommit\b[^|;&]*\s-[a-zA-Z]*n\b", command):
    block("--no-verify (-n) is forbidden; hooks cannot be skipped. Fix whatever the hook blocked.")
if re.search(r"git\s+push\b[^|;&]*(--force|--force-with-lease|\s-f(\s|$))", command):
    block("force push is forbidden.")
if re.search(r"git\s+push\b[^|;&]*[\s:/](main|develop)(\s|$)", command):
    block("no direct push to main/develop; use a PR.")
if re.search(r"git\s+(commit|merge|rebase|cherry-pick)\b", command):
    try:
        branch = subprocess.run(["git", "rev-parse", "--abbrev-ref", "HEAD"],
                             capture_output=True, text=True).stdout.strip()
    except OSError:
        branch = ""
    if branch in ("main", "develop"):
        block("you are on %s; no direct commit/merge. Create a feature/<issue-no>/... branch from an issue." % branch)
if re.search(r"git\s+(checkout\s+-b|switch\s+-c)\s+(?!feature/\d+/|hotfix/\d+/|release/)", command):
    block("branch name must be feature/<issue-no>/<short-description> (no branch without an issue).")
sys.exit(0)
