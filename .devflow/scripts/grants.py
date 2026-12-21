#!/usr/bin/env python3
"""Shows and changes which workflow steps the agent may do without asking (Claude Code, GitHub).

  python3 .devflow/scripts/grants.py                       show the permissions (the agent may run this)
  python3 .devflow/scripts/grants.py grant  <name>...|all  stop asking for these steps
  python3 .devflow/scripts/grants.py revoke <name>...|all  ask again

grant and revoke are for the user, in their own terminal: the Claude guard blocks them for the agent,
and they refuse to run without a terminal. A permission is granted when its ask rules are absent from
.claude/settings.json. The guard (.devflow/scripts/hooks/claude-guard.py) still asks when the proof for a step
is missing. No permission opens force push, direct commits to or deletion of main, develop or gh-pages, tags or releases.
"""
import json, os, sys

SETTINGS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".claude", "settings.json")
GRANTS = {
    "issue-open": ("open issues", ["Bash(gh issue create:*)", "Bash(glab issue create:*)"]),
    "pr-open": ("open pull requests into develop", ["Bash(gh pr create:*)", "Bash(glab mr create:*)"]),
    "pr-merge": ("merge pull requests into develop", ["Bash(gh pr merge:*)"]),
    "issue-close": ("close issues whose PR is merged", ["Bash(gh issue close:*)"]),
    "push": ("push one feature branch to origin (no force, delete, tag or second ref)", ["Bash(git push:*)"]),
    "pr-close": ("close pull requests that this session opened", ["Bash(gh pr close:*)"]),
    "pr-edit": ("edit the title or text of, and comment on, pull requests that this session opened",
                ["Bash(gh pr edit:*)", "Bash(gh pr comment:*)", "Bash(glab mr update:*)", "Bash(glab mr note:*)"]),
    "issue-edit": ("edit the title or text of, and comment on, issues that this session opened",
                   ["Bash(gh issue edit:*)", "Bash(gh issue comment:*)", "Bash(glab issue update:*)",
                    "Bash(glab issue note:*)"]),
    "cleanup": ("delete what .devflow/scripts/cleanup.sh listed (merged branches, finished QA worktrees, TEMP_PATHS, "
                "TEMP_DOCKER_IMAGES)",
                ["Bash(.devflow/scripts/cleanup.sh --apply:*)", "Bash(./.devflow/scripts/cleanup.sh --apply:*)",
                 "Bash(bash .devflow/scripts/cleanup.sh --apply:*)"]),
}


def show(ask):
    for name, (text, rules) in GRANTS.items():
        granted = not any(r in ask for r in rules)
        print("%-12s %-12s %s" % (name, "granted" if granted else "not granted", text))


def main(argv):
    try:
        with open(SETTINGS, encoding="utf-8") as f:
            settings = json.load(f)
    except (OSError, ValueError) as e:
        sys.exit("Error: cannot read .claude/settings.json: %s" % e)
    ask = settings.setdefault("permissions", {}).setdefault("ask", [])
    if not argv:
        return show(ask)
    action, names = argv[0], argv[1:]
    if action not in ("grant", "revoke") or not names:
        sys.exit(__doc__)
    names = list(GRANTS) if names == ["all"] else names
    unknown = [n for n in names if n not in GRANTS]
    if unknown:
        sys.exit("Error: unknown permission: %s (known: %s, all)" % (", ".join(unknown), ", ".join(GRANTS)))
    if not sys.stdin.isatty():
        sys.exit("BLOCKED: only the user changes permissions, in their own terminal.")
    for rule in (r for n in names for r in GRANTS[n][1]):
        if action == "grant":
            ask[:] = [r for r in ask if r != rule]
        elif rule not in ask:
            ask.append(rule)
    with open(SETTINGS, "w", encoding="utf-8") as f:
        json.dump(settings, f, indent=2, ensure_ascii=False)
        f.write("\n")
    show(ask)
    print("Saved in .claude/settings.json; commit it on a feature branch to keep it for the project.")


if __name__ == "__main__":
    main(sys.argv[1:])
