"""Which tests the quick layer runs for the staged files (E14).

quick.sh sets QUICK_ALL (1 = no usable list) and CHANGED_FILES. This prints a pytest -k filter of test classes, or
nothing when the whole suite must run: no list, a file that is not mapped, or a file every test depends on
(qa.conf, quick.sh, the tests themselves). The epic gate runs the full suite and does not use this.
"""
import fnmatch
import os
import re
import sys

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
    ".devflow/scripts/verify.py": ["VerifyTest", "EvidenceTest", "AuditRemoteTest"],
    ".devflow/scripts/full_qa.sh": ["QaTest"],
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


def select(files):
    """The set of test class names for these files, or None when the whole suite must run."""
    if not files:
        return None
    names = set()
    for f in files:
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
        got = select([f for f in os.environ.get("CHANGED_FILES", "").split("\n") if f])
        if got:
            sys.stdout.write(" or ".join(sorted(got)))
