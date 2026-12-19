# dev-workflow-kit

**English** | [Türkçe](README.tr.md)

One development workflow for a solo developer who has no CI/CD server and runs everything on their own laptop: **issue → branch → PR → tests → evidence → close.** AI coding assistants (Claude Code, Codex, OpenCode) read these files and follow the same rules.

## Why this exists

It tries to solve three problems:

1. **Quality without slowing down.** Heavy tests do not run on every change. They run once per epic, on a frozen copy, in the background, so you never wait for them.
2. **Evidence for "done".** Acceptance criteria carry IDs (`E01-K1`). The evidence table is filled by the test run, not by the assistant or by hand. For criteria that cannot be tested automatically, the script asks you yes/no and records your answer with a date.
3. **Rules that are actually followed.** Research shows AI coding agents skip roughly half of written process rules. So the rules are enforced with git hooks, a Claude Code guard and an audit script instead of only being written down.

## What is inside

| Part | Where |
|---|---|
| Entry file for AI assistants and developers | `AGENTS.md` (`CLAUDE.md` just imports it) |
| Directives (Turkish) | `docs/`: git workflow, planning and tracking, issue writing, session handoff, QA standard, test structure, bug fixing, security, ADRs |
| Installable skill (epic QA gate) | `skills/epic-qa-gate/SKILL.md`, installer: `install-skill.sh` (Claude Code, Codex, OpenCode) |
| Scripts | `scripts/`: quick layer, full QA on a frozen copy, evidence and audit (`dogrula.py`), git hooks, post-merge cleanup |
| Templates | `plan/_templates/`, `.github/` issue and PR templates |
| Claude Code guard | `.claude/settings.json` (asks before push/PR/issue/tag, blocks `--no-verify` and force push) |

## How it works in short

- **Every change:** format, static check, unused imports, impacted modules, unit and mocked tests (seconds).
- **Sub-task done:** contract test plus affected-area tests.
- **Epic done:** the code is tagged and frozen in a git worktree, full QA runs in the background (tagged scenarios, smoke set, integration, screens, coverage threshold, secret and dependency scans). The script binds test results to criteria IDs and writes the verification table. Closing the epic goes through `scripts/dogrula.py kapat <epic>`; a red or empty row blocks it.
- **After merge:** `scripts/temizle.sh` lists known temporary branches, worktrees, files and images; it deletes only after you approve.
- Pushes, PRs, issues, tags and releases always need the user's explicit approval.

## Quick start

```
./install-skill.sh --init ~/my-project   # copy the scaffold and install the skill into a project
cd ~/my-project
scripts/hooks-kur.sh                     # enable git hooks (once)
# fill scripts/qa.conf and the "Project profile" in AGENTS.md
python3 scripts/dogrula.py denetle       # audit the plan files
```

Details (install paths for each tool, options, commands): [README.tr.md](README.tr.md). The directive files are written in Turkish.

## Status (honest note)

The mechanical parts (scripts, evidence generation, hooks) were tested on small throw-away projects. In a 20-iteration trial on a toy project, 11 of 11 seeded bugs were caught; that is not proof for a real project. The `gh`/`glab` commands were written from documentation, and the mobile section and the tools actually loading the skill have not been tried. The real test is running a few epics on a real project.

The audit gate looks only at traces in files. It answers "were our rules applied", not "is the software correct".
