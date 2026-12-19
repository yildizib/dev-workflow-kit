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
GUARDED_SUBCOMMANDS = {"commit", "merge", "rebase", "cherry-pick"}
GIT_SUBCOMMAND = re.compile(r"^\s*git(?:\s+-[cC]\s+\S+)*\s+([a-z][a-z-]*)")


def runs_guarded_subcommand(cmd):
    """True if any command segment is `git <commit|merge|rebase|cherry-pick>`.
    Matching the subcommand exactly keeps `git merge-base` and text inside messages from triggering."""
    for segment in re.split(r"&&|\|\||;|\||\n", cmd):
        m = GIT_SUBCOMMAND.match(segment)
        if m and m.group(1) in GUARDED_SUBCOMMANDS:
            return True
    return False


if runs_guarded_subcommand(command):
    # Ask git about the directory the command runs in (a worktree can be on another branch
    # than the directory the hook was started from).
    cwd = data.get("cwd") or None
    try:
        branch = subprocess.run(["git", "rev-parse", "--abbrev-ref", "HEAD"],
                                capture_output=True, text=True, cwd=cwd).stdout.strip()
    except OSError:
        branch = ""
    if branch in ("main", "develop"):
        block("you are on %s; no direct commit/merge. Create a feature/<issue-no>/... branch from an issue." % branch)
if re.search(r"git\s+(checkout\s+-b|switch\s+-c)\s+(?!feature/\d+/|hotfix/\d+/|release/)", command):
    block("branch name must be feature/<issue-no>/<short-description> (no branch without an issue).")
sys.exit(0)
