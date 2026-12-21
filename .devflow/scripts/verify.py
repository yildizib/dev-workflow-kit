#!/usr/bin/env python3
"""Evidence and audit script (Python 3 standard library only).

Goal: make the test run, not a human or the assistant, write the proof of "done".

  verify.py evidence <epic> --tag TAG --commit HASH [--junit 'glob'] [--write ROOT]
      Reads test results (JUnit XML), links them to acceptance criteria (E01-C1),
      and produces evidence.json and verification.md in the epic folder.
      The full QA script (full_qa.sh) calls this itself.
  verify.py ask <epic>
      Asks you yes/no for criteria that cannot be tested automatically ([manual]),
      and writes the answer with a date into evidence.json. Without a terminal it
      lists the questions and exits with code 3.
  verify.py approve <CRITERION> yes|no [--note "..."]
      Lets the assistant record the answer you gave in chat.
  verify.py audit [--epic E01] [--strict] [--remote]
      Audits the plan files, lists flags, writes docs/logs/qa/audit.md.
      With --strict, exits with code 1 if there is an ERROR.
      With --remote, also compares the plan with the PRs and issues on GitHub (needs gh).
  verify.py close <epic>
      Epic closing gate: ask + strict audit. If it passes, sets the epic.md status to completed.
      Does NOT close the issue (remote system, needs user approval).
"""
import argparse, datetime, glob, json, os, re, subprocess, sys
import xml.etree.ElementTree as ET

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
ID_RE = re.compile(r"^E\d+-C\d+$")
CRITERION_RE = re.compile(
    r"^\s*[-*]\s*(?:\[[ xX]\]\s*)?(E\d+-C\d+)\s*(?:\[(manual|automatic)\])?\s*:\s*(.+?)\s*$", re.I)
SECTION_RE = re.compile(r"^#{1,6}\s+(.*?)\s*#*$")
ITEM_RE = re.compile(r"^(?:[-*+]|\d+[.)])\s+\S")
# What may change after the full QA without making its evidence stale.
NOT_CODE = (":(exclude)docs/plan", ":(exclude)docs/logs", ":(exclude).devflow/version", ":(exclude).devflow/manifest.tsv")
BRANCH_RE = re.compile(r"^(?:feature|hotfix)/(\d+)/[a-z0-9][a-z0-9-]*$")
BRANCH_ALLOWED = re.compile(
    r"^(main|develop|release/[0-9][A-Za-z0-9._-]*|hotfix/\d+/[a-z0-9][a-z0-9-]*|feature/\d+/[a-z0-9][a-z0-9-]*)$")


def now():
    return datetime.datetime.now().astimezone().strftime("%Y-%m-%d %H:%M")


def git(*a, root=None):
    try:
        r = subprocess.run(["git", "-C", root or ROOT, *a], capture_output=True, text=True)
        return r.returncode, r.stdout.strip()
    except OSError:
        return 127, ""


def frontmatter(path):
    """Simple 'key: value' front matter. '# text' is a comment, '#5' is a value."""
    text = open(path, encoding="utf-8").read()
    data, body = {}, text
    if text.startswith("---"):
        parts = text.split("---", 2)
        if len(parts) >= 3:
            for line in parts[1].splitlines():
                if ":" in line and not line.lstrip().startswith("#"):
                    k, v = line.split(":", 1)
                    data[k.strip()] = re.sub(r"(^|\s)#(?!\d).*$", "", v).strip()
            body = parts[2]
    return data, body


def epic_folder(root, epic):
    candidates = sorted(glob.glob(os.path.join(root, "docs", "plan", "epics", epic + "*")))
    candidates = [c for c in candidates if os.path.isdir(c)
                  and re.match(re.escape(epic) + r"(?![0-9])", os.path.basename(c))]
    return candidates[0] if candidates else None


def list_epics(root):
    result = []
    for d in sorted(glob.glob(os.path.join(root, "docs", "plan", "epics", "E*"))):
        m = re.match(r"(E\d+)", os.path.basename(d))
        if os.path.isdir(d) and m:
            result.append(m.group(1))
    return result


def read_tasks(root, epic):
    """Returns: list of tasks; each task is {file, meta, criteria[(id,kind,text)], unread[line]}.

    unread: list items under "Acceptance criteria" that do not have the form of a criterion."""
    d = epic_folder(root, epic)
    tasks = []
    if not d:
        return tasks
    for path in sorted(glob.glob(os.path.join(d, "tasks", "*.md"))):
        meta, body = frontmatter(path)
        crit, unread, in_criteria = [], [], False
        for line in body.splitlines():
            section = SECTION_RE.match(line)
            if section:
                in_criteria = section.group(1).lower().startswith("acceptance criteria")
            m = CRITERION_RE.match(line)
            if not m and in_criteria and ITEM_RE.match(line):
                unread.append(line.strip())
            if m:
                crit.append((m.group(1).upper(), (m.group(2) or "automatic").lower(), m.group(3)))
        tasks.append({"file": os.path.relpath(path, root), "meta": meta, "criteria": crit, "unread": unread})
    return tasks


def tag_regex(cid):
    # E01-C1 or E01_C1; must not be confused with E01-C10
    return re.compile(r"(?<![0-9A-Za-z])" + cid.replace("-", "[-_]") + r"(?![0-9])")


def test_dirs(root):
    """TEST_DIRS from the environment (full_qa.sh exports it), else from .devflow/qa.conf, else the usual names."""
    if os.environ.get("TEST_DIRS"):
        return os.environ["TEST_DIRS"].split()
    try:
        with open(os.path.join(root, ".devflow", "qa.conf"), encoding="utf-8") as f:
            found = re.findall(r"""(?m)^TEST_DIRS=(?:"([^"]*)"|'([^']*)'|(\S*))""", f.read())
    except OSError:
        found = []
    value = "".join(found[-1]) if found else ""
    return (value or "tests test src/test __tests__ spec").split()


def search_in_test_files(root, cids):
    dirs = test_dirs(root)
    found = {c: [] for c in cids}
    regexes = {c: tag_regex(c) for c in cids}
    for dz in dirs:
        for dir_path, _, files in os.walk(os.path.join(root, dz)):
            if any(p in dir_path for p in ("node_modules", ".git", "__pycache__")):
                continue
            for f in files:
                path = os.path.join(dir_path, f)
                try:
                    if os.path.getsize(path) > 1_000_000:
                        continue
                    content = open(path, encoding="utf-8").read()
                except (OSError, UnicodeDecodeError):
                    continue
                for c, rx in regexes.items():
                    if rx.search(content):
                        found[c].append(os.path.relpath(path, root))
    return found


def read_junit(pattern, root):
    """Returns: [(name, status)] status: passed|failed|skipped. Only the name links a test to a criterion, not its output."""
    result = []
    for path in sorted(glob.glob(os.path.join(root, pattern), recursive=True)):
        try:
            xml_root = ET.parse(path).getroot()
        except ET.ParseError:
            continue
        for tc in xml_root.iter("testcase"):
            name = (tc.get("classname") or "") + "." + (tc.get("name") or "")
            if tc.find("failure") is not None or tc.find("error") is not None:
                d = "failed"
            elif tc.find("skipped") is not None:
                d = "skipped"
            else:
                d = "passed"
            result.append((name.strip("."), d))
    return result


def evidence_path(folder):
    return os.path.join(folder, "evidence.json")


def read_evidence(folder):
    try:
        with open(evidence_path(folder), encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def write_evidence(folder, data):
    with open(evidence_path(folder), "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False, indent=2)
        f.write("\n")


def generate_table(folder, epic, root, data):
    tasks = {g["file"]: g for g in read_tasks(root, epic)}
    pr_of = {}
    for g in tasks.values():
        for cid, _, _ in g["criteria"]:
            pr_of[cid] = (g["meta"].get("id", ""), g["meta"].get("pr", ""))
    lines = ["# Verification: " + epic, "",
             "> This file is generated by `.devflow/scripts/verify.py` (source: evidence.json). **Do not edit by hand.**", "",
             "Tag: `%s`  Commit: `%s`  Date: %s" % (data.get("tag", "-"), data.get("commit", "-"), data.get("date", "-")),
             "", "| Criterion | Sub-task | Kind | Proving test | PR | Result | Date |", "|---|---|---|---|---|---|---|"]
    for cid, k in sorted(data.get("criteria", {}).items()):
        sub, pr = pr_of.get(cid, (k.get("subtask", ""), ""))
        tests = "<br>".join("`%s`" % t for t in k.get("tests", [])) or ("your answer" if k.get("kind") == "manual" else "-")
        lines.append("| %s %s | %s | %s | %s | %s | %s | %s |" % (
            cid, k.get("text", "")[:60], sub, k.get("kind", ""), tests, ("#" + pr.lstrip("#")) if pr else "-",
            k.get("result", "EMPTY"), k.get("date", "")))
    lines += ["", "Result values: GREEN, RED, EMPTY. The epic does not close while any row is EMPTY or RED.", ""]
    open(os.path.join(folder, "verification.md"), "w", encoding="utf-8").write("\n".join(lines))


# ---------------------------------------------------------------- evidence
def same_code(root, old, new):
    """Is the code of two commits the same? False also when one of them is unknown."""
    if not old or not new:
        return False
    return git("diff", "--quiet", old, new, "--", ".", *NOT_CODE, root=root)[0] == 0


def cmd_evidence(a):
    root = os.path.abspath(a.write or ROOT)
    folder = epic_folder(root, a.epic)
    if not folder:
        print("Epic folder not found: docs/plan/epics/%s*" % a.epic, file=sys.stderr)
        return 2
    tasks = read_tasks(root, a.epic)
    criteria = [(cid, kind, text, g["meta"].get("id", "")) for g in tasks for cid, kind, text in g["criteria"]]
    old = read_evidence(folder) or {}
    old_c = old.get("criteria", {})
    tests_in_files = search_in_test_files(os.path.abspath(a.source or root), [k[0] for k in criteria])
    junit = read_junit(a.junit, os.path.abspath(a.source or root)) if a.junit else []
    unchanged = same_code(root, old.get("commit"), a.commit)
    new = {}
    for cid, kind, text, sub in criteria:
        rx = tag_regex(cid)
        if kind == "manual":
            # An answer holds for the code and the text it was given for; after a change the user is asked again.
            o = old_c.get(cid, {})
            if not unchanged or o.get("text") != text:
                o = {}
            new[cid] = {"kind": "manual", "subtask": sub, "text": text, "result": o.get("result", "EMPTY"),
                        "date": o.get("date", ""), "note": o.get("note", "")}
            continue
        matching = [(name, d) for name, d in junit if rx.search(name)]
        if any(d == "failed" for _, d in matching):
            result = "RED"
        elif matching and all(d == "passed" for _, d in matching):
            result = "GREEN"
        else:
            result = "EMPTY"  # no test, did not run, or skipped
        new[cid] = {"kind": "automatic", "subtask": sub, "text": text, "result": result, "date": now(),
                    "tests": [name for name, _ in matching], "test_file": tests_in_files.get(cid, [])}
    data = {"epic": a.epic, "tag": a.tag, "commit": a.commit, "date": now(), "criteria": new}
    write_evidence(folder, data)
    generate_table(folder, a.epic, root, data)
    summary = {s: sum(1 for k in new.values() if k["result"] == s) for s in ("GREEN", "RED", "EMPTY")}
    print("Evidence written: %s  %s" % (os.path.relpath(folder, root), summary))
    return 0


# ---------------------------------------------------------------- ask / approve
def pending_manual(data):
    return [(k, v) for k, v in sorted(data.get("criteria", {}).items())
            if v.get("kind") == "manual" and v.get("result") != "GREEN"]


def cmd_ask(a, root=None):
    root = root or ROOT
    folder = epic_folder(root, a.epic)
    data = read_evidence(folder) if folder else None
    if not data:
        print("Run full QA first (evidence.json missing): .devflow/scripts/full_qa.sh --freeze %s" % a.epic, file=sys.stderr)
        return 2
    pending = pending_manual(data)
    if not pending:
        print("No criteria awaiting manual approval.")
        return 0
    if not sys.stdin.isatty():
        print("Criteria awaiting manual approval (ask the user; answer with: verify.py approve <CRITERION> yes|no):")
        for k, v in pending:
            print("  %s: %s" % (k, v.get("text", "")))
        return 3
    for k, v in pending:
        while True:
            c = input("%s: %s\n  Correct? (yes/no/skip): " % (k, v.get("text", ""))).strip().lower()
            if c in ("yes", "y", "no", "n", "skip", ""):
                break
        if c in ("skip", ""):
            continue
        v["result"] = "GREEN" if c in ("yes", "y") else "RED"
        v["date"] = now()
    write_evidence(folder, data)
    generate_table(folder, a.epic, root, data)
    return 0


def cmd_approve(a):
    m = re.match(r"(E\d+)-C\d+$", a.criterion.upper())
    if not m:
        print("Criterion ID must look like E01-C1", file=sys.stderr)
        return 2
    epic = m.group(1)
    folder = epic_folder(ROOT, epic)
    data = read_evidence(folder) if folder else None
    if not data or a.criterion.upper() not in data.get("criteria", {}):
        print("No evidence.json entry for this criterion; run full QA first.", file=sys.stderr)
        return 2
    k = data["criteria"][a.criterion.upper()]
    if k.get("kind") != "manual":
        print("This criterion is proven by an automated test; manual approval is not accepted.", file=sys.stderr)
        return 2
    k["result"] = "GREEN" if a.answer.lower() in ("yes", "y") else "RED"
    k["date"] = now()
    if a.note:
        k["note"] = a.note
    write_evidence(folder, data)
    generate_table(folder, epic, ROOT, data)
    print("%s: %s (%s)" % (a.criterion.upper(), k["result"], k["date"]))
    return 0


# ---------------------------------------------------------------- audit
class Findings:
    def __init__(self):
        self.items = []

    def add(self, severity, where, message):
        self.items.append((severity, where, message))

    def has_error(self):
        return any(s == "ERROR" for s, _, _ in self.items)


def epic_issues(root, epic):
    """The issue numbers of an epic and its sub-tasks."""
    path = os.path.join(epic_folder(root, epic), "epic.md")
    metas = [frontmatter(path)[0]] if os.path.exists(path) else []
    metas += [g["meta"] for g in read_tasks(root, epic)]
    return {m.get("issue", "").lstrip("#") for m in metas} - {""}


def epic_changes(root, epic):
    """(the commits that name an issue of this epic, the files they changed): the scope of its gate.

    Both are empty when nothing is found or the history is incomplete; then everything must be checked."""
    own = epic_issues(root, epic)
    if not own or git("rev-parse", "--is-shallow-repository", root=root)[1].strip() != "false":
        return [], []
    rc, out = git("-c", "core.quotepath=off", "log", "--no-merges", "--no-renames", "--name-only",
                  "--format=%x1e%H%x1f%B%x1f", root=root)
    commits, files = [], set()
    for entry in out.split("\x1e") if rc == 0 else []:
        parts = entry.split("\x1f")  # git() strips the output, separators included: the first and last may lack one
        if len(parts) == 3 and own & set(re.findall(r"#(\d+)", parts[1])):
            commits.append(parts[0])
            files.update(n for n in parts[2].split("\n") if n)
    return commits, sorted(files)


def late_changes(root, epic, tag):
    """Code changes after the tag that may belong to this epic.

    The next epic may go on while the full QA runs: a commit that names an issue of another epic, and none of this
    one, does not count. Everything that cannot be attributed does."""
    if same_code(root, tag, "HEAD"):
        return []
    if git("merge-base", "--is-ancestor", tag, "HEAD", root=root)[0] != 0:
        return ["the tag is not in the history of this branch"]
    own = epic_issues(root, epic)
    others = set().union(*(epic_issues(root, e) for e in list_epics(root) if e != epic)) - own
    rc, out = git("log", "--no-merges", "--format=%H", tag + "..HEAD", "--", ".", *NOT_CODE, root=root)
    if rc != 0:
        return ["the commits after it could not be read"]
    late = []
    for commit in out.split():
        message = git("log", "-1", "--format=%B", commit, root=root)[1]
        named = set(re.findall(r"#(\d+)", message))
        if named & own or not named & others:
            late.append("%s %s" % (commit[:7], message.split("\n")[0][:60]))
    return late


def audit_epic(root, epic, b, closing=False):
    folder = epic_folder(root, epic)
    epic_path = os.path.join(folder, "epic.md")
    epic_meta = frontmatter(epic_path)[0] if os.path.exists(epic_path) else {}
    epic_status = epic_meta.get("status", "")
    closed = closing or epic_status == "completed"
    missing_level = "ERROR" if closed else "WARNING"
    tasks = read_tasks(root, epic)
    if not tasks:
        b.add("WARNING", epic, "no sub-task files")
    all_c = {}
    for g in tasks:
        u, where = g["meta"], g["file"]
        status, issue, branch, pr = u.get("status", ""), u.get("issue", ""), u.get("branch", ""), u.get("pr", "")
        if not issue:
            b.add("WARNING" if status in ("", "created") else "ERROR", where, "issue number missing")
        if branch:
            m = BRANCH_RE.match(branch)
            if not m:
                b.add("ERROR", where, "branch name violates the rule: %s (feature|hotfix/<issue-no>/<short-description>)" % branch)
            elif issue and m.group(1) != issue.lstrip("#"):
                b.add("ERROR", where, "issue no in the branch name (%s) differs from the issue field (%s)" % (m.group(1), issue))
        elif status in ("in_progress", "completed"):
            b.add("WARNING", where, "branch field is empty")
        if status == "completed" and not pr:
            b.add("ERROR", where, "completed but pr field is empty")
        if closing and status != "completed":
            b.add("ERROR", where, "sub-task is not completed while closing the epic (status: %s)" % (status or "empty"))
        if not g["criteria"]:
            b.add("ERROR", where, "no acceptance criteria (must be written as E01-C1: ...)")
        for line in g["unread"]:
            b.add("ERROR" if closing or status not in ("", "created") else "WARNING", where,
                  "not read as a criterion (write it as \"- E01-C1: ...\" or \"- E01-C1 [manual]: ...\"): %s" % line)
        for cid, kind, _ in g["criteria"]:
            if not cid.startswith(epic + "-"):
                b.add("ERROR", where, "%s: criterion ID must start with the epic prefix %s" % (cid, epic))
            if cid in all_c:
                b.add("ERROR", where, "%s: criterion ID is duplicated (%s)" % (cid, all_c[cid]))
            all_c[cid] = (where, kind)
    data = read_evidence(folder)
    tests = search_in_test_files(root, [k for k, (_, t) in all_c.items() if t == "automatic"])
    for cid, (where, kind) in all_c.items():
        if kind == "automatic" and not tests.get(cid):
            b.add(missing_level, where, "%s: no tagged test found (write %s in the test's name)" % (cid, cid))
    if closed or closing:
        if not data:
            b.add("ERROR", epic, "evidence.json missing: full QA has not run")
            return
    if not data:
        if all_c:
            b.add("WARNING", epic, "no evidence run yet (produced when full QA runs)")
        return
    for cid in all_c:
        k = data.get("criteria", {}).get(cid)
        if k is None:
            b.add(missing_level, epic, "%s: no evidence record (criterion added later; rerun full QA)" % cid)
        elif k.get("result") != "GREEN":
            hint = ""
            if k.get("result") == "EMPTY" and k.get("test_file") and not k.get("tests"):
                hint = " (%s mentions it, but the ID must be in the name of a test that ran)" % ", ".join(k["test_file"][:3])
            b.add(missing_level, epic, "%s: result %s%s" % (cid, k.get("result"), hint))
    if closed:
        tag, cm = data.get("tag", ""), data.get("commit", "")
        # Only at the gate: later code does not reopen a completed epic, and its tag may exist on one machine only.
        if closing and git("rev-parse", "-q", "--verify", "refs/tags/" + tag, root=root)[0] != 0:
            b.add("ERROR", epic, "evidence tag %s does not exist in the repo" % tag)
        elif closing:
            for reason in late_changes(root, epic, tag):
                b.add("ERROR", epic, "code changed after tag %s; rerun full QA (%s)" % (tag, reason))
        report = os.path.join(root, "docs", "logs", "qa", epic + ".md")
        if os.path.exists(report):
            r = open(report, encoding="utf-8").read()
            if "RESULT: GREEN" not in r:
                b.add("ERROR", epic, "full QA report is not green (docs/logs/qa/%s.md)" % epic)
            m = re.search(r"commit:\s*(\w+)", r)
            if m and cm and not cm.startswith(m.group(1)) and not m.group(1).startswith(cm):
                b.add("ERROR", epic, "report commit (%s) differs from evidence commit (%s)" % (m.group(1), cm[:7]))
        else:
            b.add("WARNING", epic, "full QA report is not on this machine (docs/logs/qa/%s.md); trusting only the evidence file" % epic)


def audit_general(root, b):
    rc, branch = git("rev-parse", "--abbrev-ref", "HEAD", root=root)
    if rc == 0 and branch != "HEAD" and not BRANCH_ALLOWED.match(branch):
        b.add("ERROR", "git", "branch name violates the rule: %s" % branch)
    status = os.path.join(root, "docs", "plan", "STATUS.md")
    if not os.path.exists(status):
        b.add("WARNING", "docs/plan/STATUS.md", "missing (session handoff directive)")
    else:
        rc, t = git("log", "-1", "--format=%ct", root=root)
        if rc == 0 and t.isdigit() and os.path.getmtime(status) < int(t):
            b.add("WARNING", "docs/plan/STATUS.md", "older than the last commit; may not have been updated at session end")
    rc, dirty = git("status", "--porcelain", root=root)
    if rc == 0 and dirty:
        b.add("WARNING", "git", "there are uncommitted changes")


def gh_list(root, *args):
    """JSON from gh, or None when it could not be read."""
    try:
        r = subprocess.run(["gh", *args], capture_output=True, text=True, cwd=root, timeout=60)
        return json.loads(r.stdout) if r.returncode == 0 else None
    except (OSError, ValueError, subprocess.TimeoutExpired):
        return None


def audit_remote(root, epics, b, whole_plan):
    """Compares the sub-task files with the PRs and issues on GitHub, in both directions."""
    prs = gh_list(root, "pr", "list", "--state", "all", "--limit", "1000", "--json", "number,state,baseRefName,headRefName")
    issues = gh_list(root, "issue", "list", "--state", "all", "--limit", "1000", "--json", "number,state")
    if prs is None or issues is None:
        b.add("ERROR", "GitHub", "PRs and issues could not be read (gh installed, logged in, online?)")
        return
    prs = {str(p["number"]): p for p in prs}
    issue_state = {str(i["number"]): i["state"] for i in issues}
    known = set()  # issue numbers the plan knows
    for epic in epics:
        path = os.path.join(epic_folder(root, epic), "epic.md")
        known.add((frontmatter(path)[0] if os.path.exists(path) else {}).get("issue", "").lstrip("#"))
        for g in read_tasks(root, epic):
            u, where = g["meta"], g["file"]
            issue, number, branch = u.get("issue", "").lstrip("#"), u.get("pr", "").lstrip("#"), u.get("branch", "")
            known.add(issue)

            def add(severity, message):
                b.add(severity, where, "GitHub: " + message)
            if u.get("status") != "completed":
                for n, p in prs.items():
                    if branch and p["headRefName"] == branch and p["state"] == "MERGED":
                        add("ERROR", "PR #%s is merged, but the sub-task is not completed (status: %s)" % (n, u.get("status") or "empty"))
                continue
            if not number:
                continue  # already reported by the local audit
            pr = prs.get(number)
            if pr is None:
                add("ERROR", "PR #%s does not exist" % number)
                continue
            if branch and pr["headRefName"] != branch:
                add("ERROR", "PR #%s belongs to branch %s, not %s" % (number, pr["headRefName"], branch))
            if pr["state"] == "OPEN":
                add("WARNING", "PR #%s is open, waiting for the merge" % number)
                continue
            if pr["state"] != "MERGED":
                add("ERROR", "PR #%s was closed, not merged" % number)
                continue
            if pr["headRefName"].startswith("feature/") and pr["baseRefName"] != "develop":
                add("WARNING", "PR #%s was merged into %s, not develop" % (number, pr["baseRefName"]))
            view = gh_list(root, "pr", "view", number, "--json", "statusCheckRollup")
            if view is None:
                add("ERROR", "the checks of PR #%s could not be read" % number)
            elif any((c.get("conclusion") or c.get("state")) not in ("SUCCESS", "NEUTRAL", "SKIPPED")
                     for c in view.get("statusCheckRollup") or []):
                add("ERROR", "PR #%s was merged with checks that are not green" % number)
            if issue and issue_state.get(issue) != "CLOSED":
                add("ERROR", "issue #%s is still open" % issue if issue in issue_state else "issue #%s does not exist" % issue)
    for n, p in sorted(prs.items(), key=lambda x: int(x[0])) if whole_plan else []:
        m = BRANCH_RE.match(p["headRefName"])
        if m and p["state"] == "MERGED" and m.group(1) not in known:
            b.add("WARNING", "GitHub", "PR #%s (%s) is merged, but no sub-task file has its issue" % (n, p["headRefName"]))
        name = p["headRefName"]
        left = [short for ref, short in (("refs/heads/" + name, name), ("refs/remotes/origin/" + name, "origin/" + name))
                if git("rev-parse", "-q", "--verify", ref, root=root)[0] == 0]
        if left and p["state"] == "MERGED" and name not in ("main", "develop"):
            b.add("WARNING", "GitHub", "PR #%s is merged, but the cleanup is missing (%s); run .devflow/scripts/cleanup.sh" % (n, ", ".join(left)))


def write_report(root, b, title):
    lines = ["# Audit: " + title, "date: " + now(), ""]
    if not b.items:
        lines.append("No findings.")
    for s, where, m in b.items:
        lines.append("- %s  %s: %s" % (s, where, m))
    os.makedirs(os.path.join(root, "docs", "logs", "qa"), exist_ok=True)
    open(os.path.join(root, "docs", "logs", "qa", "audit.md"), "w", encoding="utf-8").write("\n".join(lines) + "\n")
    print("\n".join(lines))


def cmd_audit(a):
    b = Findings()
    audit_general(ROOT, b)
    epics = [e for e in ([a.epic] if a.epic else list_epics(ROOT)) if epic_folder(ROOT, e)]
    for e in epics:
        audit_epic(ROOT, e, b)
    if a.remote:
        audit_remote(ROOT, epics, b, whole_plan=not a.epic)
    write_report(ROOT, b, a.epic or "whole plan")
    return 1 if (a.strict and b.has_error()) else 0


def cmd_scope(a):
    commits, files = epic_changes(ROOT, a.epic)
    print("\n".join(commits if a.commits else files))
    return 0


def cmd_close(a):
    folder = epic_folder(ROOT, a.epic)
    if not folder:
        print("Epic not found: " + a.epic, file=sys.stderr)
        return 2
    rc = cmd_ask(a)
    if rc == 3:
        print("\nCannot close: manual approvals are pending.")
        return 3
    if rc != 0:
        return rc
    b = Findings()
    audit_epic(ROOT, a.epic, b, closing=True)
    write_report(ROOT, b, a.epic + " closing")
    if b.has_error():
        print("\nEPIC NOT CLOSED: the ERROR lines above must be resolved.")
        return 1
    ep = os.path.join(folder, "epic.md")
    if os.path.exists(ep):
        s = open(ep, encoding="utf-8").read()
        s = re.sub(r"(?m)^status:[ \t]*[^\s#]*", "status: completed", s, count=1)
        open(ep, "w", encoding="utf-8").write(s)
    print("\nEPIC CLOSED (file): %s completed. Ask for user approval to close the issue." % a.epic)
    return 0


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="command", required=True)
    k = s.add_parser("evidence"); k.add_argument("epic"); k.add_argument("--tag", default="-")
    k.add_argument("--commit", default="-"); k.add_argument("--junit", default=os.environ.get("JUNIT_GLOB", ""))
    k.add_argument("--write", help="project root the evidence is written to (default: this root)")
    k.add_argument("--source", help="root containing the test files and JUnit output (default: --write)")
    so = s.add_parser("ask"); so.add_argument("epic")
    o = s.add_parser("approve"); o.add_argument("criterion"); o.add_argument("answer", choices=["yes", "no", "y", "n"])
    o.add_argument("--note", dest="note")
    d = s.add_parser("audit"); d.add_argument("--epic"); d.add_argument("--strict", action="store_true")
    d.add_argument("--remote", action="store_true", help="also compare the plan with the PRs and issues on GitHub (gh)")
    sc = s.add_parser("scope", help="the files changed by the commits of an epic (used by full_qa.sh)"); sc.add_argument("epic")
    sc.add_argument("--commits", action="store_true", help="the commits instead of the files")
    c = s.add_parser("close"); c.add_argument("epic")
    a = p.parse_args()
    return {"evidence": cmd_evidence, "ask": cmd_ask, "approve": cmd_approve, "audit": cmd_audit, "scope": cmd_scope,
            "close": cmd_close}[a.command](a)


if __name__ == "__main__":
    sys.exit(main())
