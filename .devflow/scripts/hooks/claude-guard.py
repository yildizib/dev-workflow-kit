#!/usr/bin/env python3
"""Claude Code PreToolUse guard (Bash commands).

Exit code 2 = block; stderr goes back to Claude as feedback.
Every other `git push` is turned into a question to the user, also in forms the permissions.ask
prefix rules in .claude/settings.json miss (e.g. `git -c key=value push`).
Opening an issue or PR, merging and closing are turned into a question when their proof is missing, also
when the user granted the step (.devflow/scripts/grants.py). Other gh and glab commands that change the remote,
recording the user's manual answers and cleanup.sh --apply are asked too. The guard only adds questions, it never
approves. As a PostToolUse hook it reminds of the cleanup after a merge.

The command is split into shell words, so text that merely mentions git (messages, PR bodies,
heredocs) does not trigger, while subshells, env prefixes and `bash -c` are looked into.
This catches mistakes, not determined evasion; the git hooks are the second layer.
"""
import json, os, re, shlex, subprocess, sys

PROTECTED = ("main", "develop")
SEPARATOR = set("();&|\n")
SHELLS = ("bash", "sh", "zsh")
PREFIX_WORDS = {"if", "then", "else", "elif", "do", "while", "until", "!", "{", "time",
                "command", "exec", "nohup", "eval"}
# Commands that run another command, with those of their short options that take a value.
WRAPPERS = {"env": "uSCP", "sudo": "ugpCDhrtTUR", "timeout": "ks", "gtimeout": "ks", "nice": "n", "xargs": "nPILsdEaJRS"}
# The same rule as .devflow/scripts/hooks/pre-commit and verify.py.
BRANCH_OK = re.compile(r"(feature|hotfix)/[0-9]+/[a-z0-9][a-z0-9-]*|release/[0-9][A-Za-z0-9._-]*")
HEREDOC = re.compile(r"<<-?[ \t]*(['\"]?)(\w+)\1([^\n]*)\n(.*?)(?:\n[ \t]*\2(?=\s|\)|$)|\Z)", re.S)
SUBSTITUTION = re.compile(r"\$\(([^)]*)|(?<!\\)`([^`]*)`")
QUOTED = re.compile(r"'[^']*'|\"((?:\\.|[^\"\\])*)\"", re.S)

# What steers or checks the agent: a PR that changes it is merged by the user's decision, also with a grant.
OWN_RULES = re.compile(r"(AGENTS|CLAUDE)\.md$|\.claude/|\.github/|\.devflow/|docs/(skills|install-skill)", re.I)
# gh and glab: what these groups do changes the remote, except for the verbs that only read.
GROUPS = {"issue", "pr", "mr", "release", "repo", "secret", "variable", "workflow", "run", "ci", "label", "ruleset", "cache",
          "gist", "snippet", "project", "milestone", "schedule", "token", "ssh-key", "gpg-key", "deploy-key", "codespace"}
READS = {"list", "ls", "view", "show", "status", "diff", "checks", "check", "checkout", "co", "clone", "watch", "download", "get",
         "field-list", "item-list", "search", "lint", "trace", "artifact", "verify", "verify-asset", "set-default", "issues",
         "contributors", "archive-download", "ports", "logs"}
SETTINGS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".claude", "settings.json")
AI_MODEL = re.compile(r"^AI-Model:[ \t]*(\S+)", re.M | re.I)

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


def after_wrapper(words, i):
    """Index of the command that the wrapper at words[i] runs."""
    name, i = os.path.basename(words[i]), i + 1
    while i < len(words) and words[i].startswith("-"):
        i += 2 if re.fullmatch(r"-[%s]" % WRAPPERS[name], words[i]) else 1
    return i + 1 if name.endswith("timeout") else i  # timeout: the duration comes first


def command_start(words):
    """Index of the command itself, behind variables, shell keywords and wrappers."""
    i = 0
    while i < len(words) and words[i] != "eval":
        if os.path.basename(words[i]) in WRAPPERS:
            i = after_wrapper(words, i)
        elif words[i] in PREFIX_WORDS or words[i].startswith("-") or re.match(r"^\w+=", words[i]):
            i += 1
        else:
            break
    return i


def check_simple(words, state):
    i = command_start(words)
    if words[i:i + 1] == ["eval"]:
        return check(" ".join(words[i + 1:]), state)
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
    elif name in ("gh", "glab") and args[:1] == ["api"]:
        check_api(name, args[1:])
    elif name == "gh":
        check_gh(args, state.cwd)
    elif name == "glab":
        check_group(name, args)
    for j, word in enumerate(words[i:-1], i):
        if os.path.basename(word) == "grants.py" and words[j + 1] in ("grant", "revoke"):
            block("only the user changes permissions. Show them the command to run in their own terminal.")
    check_script(name, words[i:])


def ask(reason):
    global ask_reason
    ask_reason = reason


def check_script(name, words):
    """Scripts of the kit whose effect the user decides, however they are called."""
    interpreter = name in SHELLS or name.startswith("python")
    if interpreter:
        words = [w for w in words[1:] if not re.fullmatch(r"-[A-Za-z]+", w)]
    script = os.path.basename(words[0]) if words else ""
    if script == "verify.py" and "approve" in words[1:]:
        ask("verify.py approve records your answer to a manual criterion.")
    elif script == "cleanup.sh" and "--apply" in words[1:] and not cleanup_granted():
        ask("cleanup.sh --apply deletes what it listed.")


def cleanup_granted():
    """Granted means that the ask rules are gone (.devflow/scripts/grants.py)."""
    try:
        with open(SETTINGS, encoding="utf-8") as f:
            return not any("cleanup.sh --apply" in r for r in json.load(f)["permissions"]["ask"])
    except (OSError, ValueError, KeyError, TypeError):
        return False


def check_group(tool, args):
    """Asks before a gh or glab command that changes the remote (beyond the steps check_gh knows)."""
    if "--help" in args or "-h" in args:
        return
    i = 0
    while i < len(args) and args[i].startswith("-"):
        i += 2 if args[i] in ("-R", "--repo") else 1
    verbs = [a for a in args[i + 1:] if not a.startswith("-")]
    if i < len(args) and args[i] in GROUPS and verbs and verbs[0] not in READS:
        ask("%s %s %s changes data on the remote system." % (tool, args[i], verbs[0]))


def option(args, *names):
    """Value of the last `--name value`, `--name=value` or `-n value`."""
    value = None
    for i, a in enumerate(args):
        if a in names and i + 1 < len(args):
            value = args[i + 1]
        elif a.startswith("--") and a.split("=")[0] in names and "=" in a:
            value = a.split("=", 1)[1]
    return value


def gh_json(cwd, *args):
    try:
        r = subprocess.run(["gh", *args], capture_output=True, text=True, cwd=cwd, timeout=20)
        return json.loads(r.stdout) if r.returncode == 0 else None
    except (OSError, ValueError, subprocess.TimeoutExpired):
        return None


def has_receipt(cwd, commit):
    """Did .devflow/scripts/quick.sh last pass on exactly the content of this commit (in this worktree)?"""
    tree = git_out(cwd, "rev-parse", "-q", "--verify", commit + "^{tree}")
    try:
        with open(os.path.join(git_out(cwd, "rev-parse", "--absolute-git-dir"), "devflow-quick-receipt")) as f:
            return bool(tree) and f.read().strip() == tree
    except OSError:
        return False


def check_gh(args, cwd):
    """Asks the user when the proof for a workflow step is missing."""
    global ask_reason
    words = [a for a in args if not a.startswith("-")]
    checks = {("issue", "create"): issue_create, ("issue", "close"): issue_close,
              ("pr", "create"): pr_create, ("pr", "merge"): pr_merge}
    for j in range(len(words) - 1):
        proof = checks.get((words[j], words[j + 1]))
        if proof:
            if tuple(args[:2]) != (words[j], words[j + 1]) or any(re.match(r"-R|--repo", a) for a in args):
                missing = "the command names another repository"
            else:
                missing = proof(args[2:], cwd)
            if missing:
                ask_reason = "gh %s %s: %s." % (words[j], words[j + 1], missing)
            return
    check_group("gh", args)


def issue_create(args, cwd):
    body = option(args, "--body", "-b") or ""
    path = option(args, "--body-file", "-F")
    if path:
        try:
            with open(os.path.join(cwd, os.path.expanduser(path)), encoding="utf-8") as f:
                body = f.read()
        except (OSError, ValueError):
            return "the issue text could not be read"
    if not re.search(r"acceptance criteria", body, re.I):
        return "the issue text has no acceptance criteria"


def pr_create(args, cwd):
    if option(args, "--base", "-B") != "develop":
        return "the base branch is not explicitly develop"
    if option(args, "--head", "-H"):
        return "the PR is for another branch than the current one"
    if git_out(cwd, "status", "--porcelain") or not git_out(cwd, "rev-parse", "HEAD"):
        return "there are uncommitted changes"
    if git_out(cwd, "rev-parse", "-q", "--verify", "@{u}") != git_out(cwd, "rev-parse", "HEAD"):
        return "the last commit is not pushed"
    if not has_receipt(cwd, "HEAD"):
        return ".devflow/scripts/quick.sh has not passed on the last commit"


def pr_merge(args, cwd):
    if any(a.startswith(("--admin", "--auto")) for a in args):
        return "--admin and --auto skip the checks"
    target = args[:1] if args and not args[0].startswith("-") else []
    if not target and any(not a.startswith("-") for a in args):
        return "the PR number must come first, so that the right PR is checked"
    pr = gh_json(cwd, "pr", "view", *target, "--json",
                 "number,headRefOid,headRefName,baseRefName,state,statusCheckRollup,files,changedFiles,commits")
    if not isinstance(pr, dict):
        return "the PR could not be read"
    if pr.get("baseRefName") != "develop":
        return "the PR does not target develop"
    missing, head = [], pr.get("headRefOid") or "-"
    if any((c.get("conclusion") or c.get("state")) not in ("SUCCESS", "NEUTRAL", "SKIPPED")
           for c in pr.get("statusCheckRollup") or []):
        missing.append("not every check is green")
    if not has_receipt(cwd, head):
        missing.append(".devflow/scripts/quick.sh has not passed on the last commit of the PR")
    paths = [f.get("path", "") for f in pr.get("files") or []]
    rules = [p for p in paths if OWN_RULES.match(p)]
    if rules:
        missing.append("it changes the agent's own rules (%s%s)" % (", ".join(rules[:3]), ", ..." if len(rules) > 3 else ""))
    elif (pr.get("changedFiles") or 0) > len(paths):  # gh lists at most 100 files
        missing.append("it changes too many files to rule out a change of the agent's own rules")
    missing += [m for m in (plan_gap(cwd, head, pr), lost_models(args, cwd, pr)) if m]
    return "; ".join(missing)


def plan_gap(cwd, head, pr):
    """The task file in the PR must already say completed and carry the PR number."""
    issue = re.match(r"(?:feature|hotfix)/(\d+)/", pr.get("headRefName") or "")
    for path in git_out(cwd, "ls-tree", "-r", "--name-only", head, "docs/plan/epics/").splitlines() if issue else []:
        if "/tasks/" not in path:
            continue
        text = git_out(cwd, "show", "%s:%s" % (head, path))
        meta = {k: v.lstrip("#") for k, v in re.findall(r"^(issue|status|pr):[ \t]*(\S*)", text.split("\n---", 1)[0], re.M)}
        if meta.get("issue") == issue.group(1) and (meta.get("status"), meta.get("pr")) != ("completed", str(pr.get("number"))):
            return "%s in the PR does not say status: completed and pr: %s" % (path, pr.get("number"))


def lost_models(args, cwd, pr):
    """A squash merge writes a new message: the AI-Model lines survive only when it repeats them."""
    if any(a in ("--merge", "-m", "--rebase", "-r") for a in args):
        return None
    models = {m for c in pr.get("commits") or [] for m in AI_MODEL.findall(c.get("messageBody") or "")}
    body = option(args, "--body", "-b") or ""
    path = option(args, "--body-file", "-F")
    if path:
        try:
            with open(os.path.join(cwd, os.path.expanduser(path)), encoding="utf-8") as f:
                body = f.read()
        except (OSError, ValueError):
            pass
    lost = sorted(models - set(AI_MODEL.findall(body)))
    if lost:
        return "the squash message (--body or --body-file) lacks " + ", ".join("AI-Model: " + m for m in lost)


def issue_close(args, cwd):
    number = args[0].lstrip("#") if args else ""
    merged = gh_json(cwd, "pr", "list", "--state", "merged", "--limit", "200", "--json", "headRefName")
    if not number.isdigit() or not any(re.match(r"(feature|hotfix)/%s/" % number, p.get("headRefName", "")) for p in merged or []):
        return "no merged PR was found for this issue"


def check_api(tool, args):
    """`gh api` and `glab api` read by default; a method other than GET, or any field or input, writes: ask the user."""
    writes = False
    for i, a in enumerate(args):
        if a in ("-X", "--method") and i + 1 < len(args):
            writes = writes or args[i + 1].upper() != "GET"
        elif a.startswith("--method=") or (a.startswith("-X") and len(a) > 2):
            writes = writes or a.split("=")[-1].lstrip("-X").upper() != "GET"
        elif a in ("-f", "-F", "--field", "--raw-field", "--input") or re.match(r"--(field|raw-field|input)=|-[fF].", a):
            writes = True
    if writes:
        ask("%s api changes data on the remote system." % tool)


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
    if sub in ("commit", "merge", "rebase", "cherry-pick", "am", "push"):
        if skips_hooks(sub, args):
            block("--no-verify (-n) is forbidden; hooks cannot be skipped. Fix whatever the hook blocked.")
    if sub == "config":
        check_config(args)
    elif sub in ("commit", "merge", "rebase", "cherry-pick", "revert", "am"):
        branch = state.branch(cwd)
        if branch in PROTECTED and not (sub == "commit" and first_commit(cwd)):
            block("you are on %s; no direct commit/merge. Create a feature/<issue-no>/... branch from an issue." % branch)
    elif sub == "push":
        check_push(args, state.branch(cwd))
    elif sub in ("checkout", "switch"):
        check_switch(sub, args, state, cwd)


def first_commit(cwd):
    """An empty repository needs a commit before any other branch can exist."""
    return bool(git_out(cwd, "rev-parse", "--git-dir")) and not git_out(cwd, "rev-list", "-n", "1", "--all")


def check_config(args):
    """core.hooksPath may be read, or set to the kit's hooks; everything else turns the git hooks off."""
    words = [a for a in args if not a.startswith("-")]
    verb = words.pop(0) if words and words[0] in ("get", "set", "unset", "list") else ""
    if not words or words[0].lower() != "core.hookspath":
        return
    reads = verb in ("get", "list") or any(a.startswith("--get") for a in args)
    removes = verb == "unset" or any(a.startswith("--unset") for a in args)
    if removes or (not reads and len(words) > 1 and words[1] != ".devflow/scripts/hooks"):
        block("changing core.hooksPath turns the git hooks off. Install them with .devflow/scripts/install-hooks.sh.")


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


def merges_pr(command):
    """Does the command merge a PR (gh) or MR (glab)?"""
    try:
        parts = list(segments(HEREDOC.sub(drop_heredoc, command.replace("\\\n", " "))))
    except ValueError:
        return False
    for words in parts:
        words = words[command_start(words):]
        args, i = words[1:], 0
        while i < len(args) and args[i].startswith("-"):
            i += 2 if args[i] in ("-R", "--repo") else 1
        if words and (os.path.basename(words[0]), *args[i:i + 2]) in (("gh", "pr", "merge"), ("glab", "mr", "merge")):
            return True
    return False


def remind(command):
    """After a merge: the cleanup belongs to it and is easily forgotten."""
    if merges_pr(command):
        print(json.dumps({"hookSpecificOutput": {
            "hookEventName": "PostToolUse",
            "additionalContext": "If the PR is merged now, the merge is finished only after the last steps "
                                 "(.devflow/workflow/git-workflow.md, section 3, steps 8 to 10): check that the issue is closed, "
                                 "update develop, run .devflow/scripts/cleanup.sh, show the user its list and, after their "
                                 "approval or with the cleanup grant, run it with --apply."}}))


def main():
    try:
        data = json.load(sys.stdin)
        command = data.get("tool_input", {}).get("command", "") or ""
    except Exception:
        sys.exit(2)
    if data.get("hook_event_name") == "PostToolUse":
        return remind(command)
    check(command, State(data.get("cwd") or os.getcwd()))
    if ask_reason:
        print(json.dumps({"hookSpecificOutput": {
            "hookEventName": "PreToolUse", "permissionDecision": "ask",
            "permissionDecisionReason": ask_reason}}))


if __name__ == "__main__":
    main()
