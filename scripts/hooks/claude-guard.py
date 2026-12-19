#!/usr/bin/env python3
"""Claude Code PreToolUse guard (Bash commands).

Exit code 2 = block; stderr goes back to Claude as feedback.
Every other `git push` is turned into a question to the user, also in forms the permissions.ask
prefix rules in .claude/settings.json miss (e.g. `git -c key=value push`).

The command is split into shell words, so text that merely mentions git (messages, PR bodies,
heredocs) does not trigger, while subshells, env prefixes and `bash -c` are looked into.
This catches mistakes, not determined evasion; the git hooks are the second layer.
"""
import json, os, re, shlex, subprocess, sys

PROTECTED = ("main", "develop")
SEPARATOR = set("();&|\n")
SHELLS = ("bash", "sh", "zsh")
PREFIX_WORDS = {"if", "then", "else", "elif", "do", "while", "until", "!", "{", "time",
                "env", "sudo", "command", "exec", "nohup", "xargs", "eval"}
# The same rule as scripts/hooks/pre-commit and verify.py.
BRANCH_OK = re.compile(r"(feature|hotfix)/[0-9]+/[a-z0-9][a-z0-9-]*|release/[0-9][A-Za-z0-9._-]*")
HEREDOC = re.compile(r"<<-?[ \t]*(['\"]?)(\w+)\1([^\n]*)\n(.*?)(?:\n[ \t]*\2(?=\s|\)|$)|\Z)", re.S)
SUBSTITUTION = re.compile(r"\$\(([^)]*)|(?<!\\)`([^`]*)`")
QUOTED = re.compile(r"'[^']*'|\"((?:\\.|[^\"\\])*)\"", re.S)

ask_reason = None


def block(reason):
    print("BLOCKED: " + reason, file=sys.stderr)
    sys.exit(2)


def git_out(cwd, *args):
    try:
        r = subprocess.run(["git", *args], capture_output=True, text=True, cwd=cwd)
        return r.stdout.strip() if r.returncode == 0 else ""
    except OSError:
        return ""


def drop_heredoc(m):
    """Heredoc bodies are data, unless they are fed to a shell."""
    line = m.string[m.string.rfind("\n", 0, m.start()) + 1:m.start()]
    if re.search(r"(^|[\s/;&|(])(bash|sh|zsh)\b[^;&|]*$", line):
        return m.group(3) + "\n" + m.group(4) + "\n"
    return m.group(3) + "\n"


def segments(command):
    """Splits a command line into simple commands (lists of words)."""
    lexer = shlex.shlex(command, posix=True, punctuation_chars="();<>|&\n")
    lexer.whitespace = " \t\r"
    lexer.whitespace_split = True
    lexer.commenters = ""
    words = []
    for token in lexer:
        if token and set(token) <= SEPARATOR:
            if words:
                yield words
            words = []
        else:
            words.append(token)
    if words:
        yield words


class State:
    """Directory and branch as they will be when the next simple command runs."""

    def __init__(self, cwd):
        self.cwd, self.branches = cwd, {}

    def resolve(self, path, base=None):
        return os.path.normpath(os.path.join(base or self.cwd, os.path.expanduser(path)))

    def branch(self, cwd):
        return self.branches.get(cwd) or git_out(cwd, "symbolic-ref", "--short", "-q", "HEAD")


def check(command, state):
    command = HEREDOC.sub(drop_heredoc, command.replace("\\\n", " "))
    # Command substitutions run too; single-quoted text does not.
    live = QUOTED.sub(lambda m: m.group(1) or "", command)
    for m in SUBSTITUTION.finditer(live):
        inner = m.group(1) or m.group(2) or ""
        if "git" in inner and inner != command:
            check(inner, state)
    try:
        parts = list(segments(command))
    except ValueError:  # unbalanced quotes: cannot be parsed, fall back to a coarse check
        if re.search(r"\bgit\b[^\n]*\b(commit|merge|rebase|cherry-pick|push)\b", command):
            block("the command could not be parsed (unbalanced quotes); simplify it.")
        return
    for words in parts:
        check_simple(words, state)


def check_simple(words, state):
    i = 0
    while i < len(words) and (words[i] in PREFIX_WORDS or words[i].startswith("-")
                              or re.match(r"^\w+=", words[i])):
        if words[i] == "eval":
            return check(" ".join(words[i + 1:]), state)
        i += 1
    if i >= len(words):
        return
    name, args = os.path.basename(words[i]), words[i + 1:]
    if name == "cd" and args:
        state.cwd = state.resolve(args[-1])
    elif name in SHELLS:
        for j, a in enumerate(args[:-1]):
            if re.match(r"^-[a-z]*c$", a):
                return check(args[j + 1], state)
    elif name == "git":
        check_git(args, state)
    elif name == "gh" and args[:1] == ["api"]:
        check_gh_api(args[1:])


def check_gh_api(args):
    """`gh api` reads by default; a method other than GET, or any field or input, writes: ask the user."""
    global ask_reason
    writes = False
    for i, a in enumerate(args):
        if a in ("-X", "--method") and i + 1 < len(args):
            writes = writes or args[i + 1].upper() != "GET"
        elif a.startswith("--method=") or (a.startswith("-X") and len(a) > 2):
            writes = writes or a.split("=")[-1].lstrip("-X").upper() != "GET"
        elif a in ("-f", "-F", "--field", "--raw-field", "--input") or a.startswith(("--field=", "--raw-field=", "--input=")):
            writes = True
    if writes:
        ask_reason = "gh api changes data on the remote system."


def check_git(args, state):
    cwd, i = state.cwd, 0
    while i < len(args) and args[i].startswith("-"):
        if args[i] == "-C" and i + 1 < len(args):
            cwd = state.resolve(args[i + 1], cwd)
        if args[i] == "-c" and i + 1 < len(args) and args[i + 1].lower().startswith("core.hookspath"):
            block("overriding core.hooksPath skips the git hooks.")
        i += 2 if args[i] in ("-C", "-c", "--git-dir", "--work-tree", "--namespace") else 1
    if i >= len(args):
        return
    sub, args = args[i], args[i + 1:]
    if sub in ("commit", "merge", "rebase", "cherry-pick", "push"):
        if skips_hooks(sub, args):
            block("--no-verify (-n) is forbidden; hooks cannot be skipped. Fix whatever the hook blocked.")
    if sub in ("commit", "merge", "rebase", "cherry-pick"):
        branch = state.branch(cwd)
        if branch in PROTECTED:
            block("you are on %s; no direct commit/merge. Create a feature/<issue-no>/... branch from an issue." % branch)
    elif sub == "push":
        check_push(args, state.branch(cwd))
    elif sub in ("checkout", "switch"):
        check_switch(sub, args, state, cwd)


def skips_hooks(sub, args):
    takes_value = {"-m", "-F", "-C", "-c", "-t", "--message", "--file", "--author", "--date", "--template",
                   "--reuse-message", "--reedit-message", "--fixup", "--squash", "--trailer", "-o", "--push-option"}
    i = 0
    while i < len(args) and args[i] != "--":
        a = args[i]
        if len(a) > 5 and "--no-verify".startswith(a):
            return True
        if sub == "commit" and re.match(r"^-[a-zA-Z]", a):
            for k, letter in enumerate(a[1:], 1):
                if letter == "n":
                    return True
                if letter in "mFCctSu":  # the rest of the cluster (or the next word) is its value
                    if k == len(a) - 1 and letter in "mFCct":
                        i += 1
                    break
        elif a in takes_value:
            i += 1
        i += 1
    return False


def check_push(args, current):
    global ask_reason
    positional, i = [], 0
    while i < len(args):
        a = args[i]
        if a.startswith("--force") or a == "--mirror" or re.match(r"^-[a-zA-Z]*f", a):
            block("force push is forbidden.")
        if a in ("--all", "--branches"):
            block("no direct push to main/develop (%s includes them); push one branch and use a PR." % a)
        if a in ("-o", "--push-option", "--repo", "--receive-pack", "--exec"):
            i += 1
        elif not a.startswith("-"):
            positional.append(a)
        i += 1
    refspecs = positional[1:]
    if not refspecs and "--tags" not in args:
        refspecs = ["HEAD"]
    for spec in refspecs:
        if spec.startswith("+"):
            block("force push is forbidden (+refspec).")
        target = re.sub(r"^refs/heads/", "", spec.split(":")[-1])
        if target in ("HEAD", "@"):
            target = current
        if target in PROTECTED:
            block("no direct push to main/develop; use a PR.")
    ask_reason = "git push sends commits to the remote repository."


def check_switch(sub, args, state, cwd):
    create = {"checkout": ("-b", "-B"), "switch": ("-c", "-C", "--create", "--force-create")}[sub]
    for j, a in enumerate(args):
        if a in create and j + 1 < len(args):
            if not BRANCH_OK.fullmatch(args[j + 1]):
                block("branch name must be feature/<issue-no>/<short-description> (no branch without an issue).")
            state.branches[cwd] = args[j + 1]
            return
    names = [a for a in args if not a.startswith("-")]
    if len(names) == 1 and "--" not in args and git_out(cwd, "rev-parse", "-q", "--verify", "refs/heads/" + names[0]):
        state.branches[cwd] = names[0]


def main():
    try:
        data = json.load(sys.stdin)
        command = data.get("tool_input", {}).get("command", "") or ""
    except Exception:
        sys.exit(2)
    check(command, State(data.get("cwd") or os.getcwd()))
    if ask_reason:
        print(json.dumps({"hookSpecificOutput": {
            "hookEventName": "PreToolUse", "permissionDecision": "ask",
            "permissionDecisionReason": ask_reason}}))


if __name__ == "__main__":
    main()
