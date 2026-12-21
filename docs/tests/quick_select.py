"""Which tests the quick layer runs for the staged files (E14).

quick.sh sets QUICK_ALL (1 = no usable list) and CHANGED_FILES. This prints a pytest -k filter of test classes, or
nothing when the whole suite must run: no list, a file that is not mapped, or a file every test depends on
(qa.conf, quick.sh, this file, the shared part of the tests). Of test_scripts.py only the changed test classes run
(E18-C1). At the gate of an epic full_qa.sh gives the files and commits of the epic instead, and the tests of the
epic's criteria are always selected; any other full QA runs the whole suite.
"""
import ast
import fnmatch
import os
import re
import subprocess
import sys

TESTS = "docs/tests/test_scripts.py"

DOCS = ["MigrateDocsTest", "MigrateSkillTest", "ReviewDocsTest", "EvidenceTest", "VerifyTest", "AuditRemoteTest"]

MAP = {
    ".devflow/scripts/hooks/claude-guard.py": ["GuardTest", "GrantsTest", "HooksTest"],
    ".devflow/scripts/grants.py": ["GrantsTest", "GuardTest"],
    ".claude/settings.json": ["GrantsTest", "GuardTest", "HooksTest", "SingleAgentTest"],
    ".devflow/scripts/hooks/single-agent-guard.py": ["SingleAgentTest"],
    ".devflow/scripts/cleanup.sh": ["CleanupTest"],
    ".devflow/scripts/hooks/pre-commit": ["ReceiptTest", "HooksTest", "QaTest", "QuickScopeTest"],
    ".devflow/scripts/hooks/pre-push": ["HooksTest", "ReceiptTest"],
    ".devflow/scripts/hooks/commit-msg": ["HooksTest", "AiTrailTest"],
    ".devflow/scripts/hooks/prepare-commit-msg": ["HooksTest", "AiTrailTest"],
    ".devflow/scripts/hooks/privacy-scan.py": ["HooksTest"],
    ".devflow/scripts/verify.py": ["VerifyTest", "EvidenceTest", "AuditRemoteTest", "EpicScopeTest"],
    ".devflow/scripts/full_qa.sh": ["QaTest", "EpicScopeTest"],
    "docs/skills/devflow/scripts/devflow.sh": ["DevflowTest", "MigrateTest", "MigrateSkillTest", "InstallSettingsTest"],
    "docs/install-skill.sh": ["DevflowTest", "MigrateDocsTest", "InstallSettingsTest"],
    "docs/skills/devflow/SKILL.md": ["MigrateSkillTest", "MigrateDocsTest", "ReviewDocsTest"],
    "docs/plan/*": ["VerifyTest", "EvidenceTest", "ReviewDocsTest"],
    "*.md": DOCS,
}

# What every test depends on: the whole suite runs.
ALWAYS_FULL = [".devflow/qa.conf", ".devflow/scripts/quick.sh", "docs/tests/*", "VERSION"]


def naming(path):
    """The test classes whose code names this .md file, or that walk all of them (E17-C4)."""
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "test_scripts.py"), encoding="utf-8") as f:
        parts = re.split(r"(?m)^class (\w+)\(", f.read())
    base = os.path.basename(path)
    return {name for name, body in zip(parts[1::2], parts[2::2]) if base in body or "markdown_files()" in body}


def parts_of(source):
    """(the code outside the test classes, {test class: its code}); comments and layout do not count."""
    shared, classes = [], {}
    for node in ast.parse(source).body:
        if isinstance(node, ast.ClassDef) and node.name.endswith("Test"):
            classes[node.name] = ast.dump(node)
        else:
            shared.append(ast.dump(node))
    return shared, classes


def changed_classes(old, new):
    """The test classes that differ and those that use them; None when everything must run: the code outside the test
    classes changed, a class is gone, or a version is missing or cannot be parsed."""
    try:
        (old_shared, before), (new_shared, after) = parts_of(old), parts_of(new)
    except (SyntaxError, TypeError, ValueError):
        return None
    if old_shared != new_shared or set(before) - set(after):
        return None
    changed = {name for name in after if after[name] != before.get(name)}
    while True:
        users = {n for n, code in after.items() if any("id='%s'" % c in code for c in changed)} - changed
        if not users:
            return changed
        changed |= users


def version(rev):
    """test_scripts.py in this commit, or as staged for ""; None where git does not have it."""
    here = os.path.dirname(os.path.abspath(__file__))
    r = subprocess.run(["git", "-C", here, "show", rev + ":./test_scripts.py"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    return r.stdout.decode("utf-8") if r.returncode == 0 else None


def changed_by(commits):
    """The test classes these commits changed; None when one of them needs the whole suite."""
    names = set()
    for commit in commits:
        old, new = version(commit + "^"), version(commit)
        if old == new:
            continue
        changed = changed_classes(old, new)
        if changed is None:
            return None
        names |= changed
    return names


def select(files, changed=None):
    """The set of test class names for these files, or None when the whole suite must run.
    changed: the changed classes of test_scripts.py, None when they are not known."""
    if not files:
        return None
    names = set()
    for f in files:
        if f == TESTS and changed is not None:
            names |= changed
            continue
        if any(fnmatch.fnmatch(f, g) for g in ALWAYS_FULL):
            return None
        hit = [v for g, v in MAP.items() if fnmatch.fnmatch(f, g)]
        if not hit:
            return None
        for v in hit:
            names.update(v)
        if f.endswith(".md"):
            names |= naming(f)
    return names


if __name__ == "__main__":
    if os.environ.get("QUICK_ALL", "1") == "0":
        files = [f for f in os.environ.get("CHANGED_FILES", "").split("\n") if f]
        commits = os.environ.get("EPIC_COMMITS", "").split()
        known = None
        if TESTS in files:
            known = changed_by(commits) if commits else changed_classes(version("HEAD"), version(""))
        got = select(files, known)
        if got is not None and commits:
            got.add(os.environ["EPIC"] + "_C")
        if got:
            sys.stdout.write(" or ".join(sorted(got)))
