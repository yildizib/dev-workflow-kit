# AGENTS.md

This file is the entry point of the project. The AI assistant and the developer read it first. **At the start of every session, `docs/plan/STATUS.md` is read next** (where we left off, the next step); it is updated at the end of the session. Details: [.devflow/workflow/session-handoff.md](.devflow/workflow/session-handoff.md)

The rules in detail live under `.devflow/` (the kit; do not edit it in a project, `/devflow update` maintains it, except `.devflow/qa.conf`). What the project writes lives under `docs/`. When starting a relevant task, read the relevant file.

## Rules that always apply

1. **Do not open a branch without an issue.** Never commit directly to `main` or `develop`. Branch name: `feature/<issue-no>/<short-description>`. Every change goes to `develop` via a PR. Details: [.devflow/workflow/git-workflow.md](.devflow/workflow/git-workflow.md)
2. **On every change:** static check, format, cleanup of unused imports, re-evaluation of affected places, targeted tests for the change and its effects. Not a full build or full test run. Order for a commit: `git add`, `.devflow/scripts/quick.sh`, `git commit` (`pre-commit` accepts a commit with code only when a green `quick.sh` left a receipt for exactly that content). Details: [.devflow/qa/general-qa-standard.md](.devflow/qa/general-qa-standard.md)
3. **When a sub-task is done:** quick layer and contract test green. **When an epic is done:** the code is tagged and the full QA runs in the background on a frozen copy; if green, the epic closes. Details: [.devflow/qa/epic-qa-gate.md](.devflow/qa/epic-qa-gate.md)
4. **Every issue** contains a goal, testable acceptance criteria, and out of scope. Details: [.devflow/workflow/issue-writing.md](.devflow/workflow/issue-writing.md)
5. **The plan lives in local files** (the `docs/plan/` folder); GitHub issues mirror it. The assistant updates task files itself; **the script generates the verification file** (`.devflow/scripts/verify.py`), the assistant or developer never writes it by hand. Acceptance criteria carry an ID such as `E01-C1`, and the proving test carries the ID in its name. If there is an EMPTY or RED verification row, the epic does not close (gate: `verify.py close`). Details: [.devflow/workflow/planning-and-tracking.md](.devflow/workflow/planning-and-tracking.md)
6. **Bug fixes start with a test:** first a red test that reproduces the bug, then the fix. Details: [.devflow/qa/bug-fixing.md](.devflow/qa/bug-fixing.md)
7. **Secrets never enter code, the repo, or the assistant.** A secret scan before commit, a dependency scan at the end of an epic. Details: [.devflow/security/security.md](.devflow/security/security.md)
8. **Language: everything produced is in English.** The conversation with the user may be in the user's language (including Turkish), but commit messages, PR and issue texts, `.md` files, code comments, and all other repo content must be written in English, whatever language the user speaks. The only exception is the Turkish section of `README.md`. Details: [.devflow/workflow/git-workflow.md](.devflow/workflow/git-workflow.md)
9. **Single agent.** Never start a sub-agent, agent team or multi-agent workflow, even if a tool or skill suggests it. The same agent may switch roles (planner, developer, reviewer, QA). Details: [.devflow/workflow/single-agent.md](.devflow/workflow/single-agent.md)
10. **Green is earned.** Never delete, skip or loosen a test or lint rule to get green, and never say a check passed without running it. If the same check is still red after 3 fix rounds, stop and report. Details: [.devflow/qa/general-qa-standard.md](.devflow/qa/general-qa-standard.md)
11. **AI trail.** A commit made by an AI agent ends with `AI-Model: <model-id>`, and the squash message repeats it. The commit author stays the person. Details: [.devflow/workflow/git-workflow.md](.devflow/workflow/git-workflow.md), section 11
12. **Code follows the project's own conventions** in [docs/coding-standards.md](docs/coding-standards.md). If they leave a question open, look at the neighbouring code, then ask the user; record the answer there.

## Steps that need user approval

The following affect the remote system or are hard to undo. Do not do them unless the user explicitly asks or has granted the step (`python3 .devflow/scripts/grants.py` shows the grants; only the user changes them):

- Push to the remote repo
- Opening and merging a PR
- Creating tags and releases (except the epic gate's local `epic-<epic>-rc` tag, which is part of that workflow; sending it to the remote repo needs approval)
- Opening, closing, or editing issues
- Deleting files or branches (except deleting a merged feature branch, which is part of the workflow). A merge is not finished before the cleanup: check that the issue is closed, update `develop`, then `.devflow/scripts/cleanup.sh` lists first, show the list, get approval, then `--apply`.

Grants exist for opening, closing and editing issues, opening, merging, closing and editing PRs (into `develop`), pushing one feature branch to `origin`, and `cleanup.sh --apply`. A grant replaces the approval only while the proof exists; when the guard still asks, the user decides. A PR that changes the agent's own rules (this file, `.devflow/`, `.claude/`, `.github/`) is always merged by the user's decision. Tags, releases, merging into `main`, force push, and any direct commit to, push to or deletion of `main`, `develop` or `gh-pages` always need the user (the last ones are blocked). Details: [.devflow/workflow/git-workflow.md](.devflow/workflow/git-workflow.md), section 10

## Which guideline when

| Situation | Read |
|---|---|
| You are starting or ending a session | .devflow/workflow/session-handoff.md |
| An idea is still open, you are discussing options or a first draft | docs/brainstorm/ (copy `.devflow/templates/brainstorm.md`), .devflow/workflow/planning-and-tracking.md section 5 |
| You are planning a new feature, writing an epic or sub-task | .devflow/workflow/planning-and-tracking.md |
| You are writing an issue or defining a sub-task | .devflow/workflow/issue-writing.md |
| You are opening a branch, committing, opening a PR, cutting a release | .devflow/workflow/git-workflow.md |
| You want to delegate, parallelise or review your own work | .devflow/workflow/single-agent.md |
| You are changing code | docs/coding-standards.md, .devflow/qa/general-qa-standard.md |
| You are closing a sub-task or an epic | .devflow/qa/epic-qa-gate.md |
| The topic involves keys, tokens, dependencies, or giving data to the assistant | .devflow/security/security.md |
| You are making a significant technology or structure choice, or looking for an old decision | .devflow/workflow/decision-records.md |
| You are writing tests, or the topic is scenarios, coverage, or test speed | .devflow/qa/test-structure.md |
| You are fixing a bug | .devflow/qa/bug-fixing.md |
| You wonder why the process is this way | .devflow/qa/trial-results.md |

## Project profile

Project facts (language, tools, repo provider, risk level, commands) live in [docs/project-profile.md](docs/project-profile.md). It is project-owned: `/devflow update` never overwrites it. Read it together with `docs/plan/STATUS.md` at the start of a session.

## Notes

- If you use Claude Code, write a single line in the project root's `CLAUDE.md`: `@AGENTS.md`. That way the same entry file is used.
- Remote operations use the `gh` CLI on GitHub and the `glab` CLI on GitLab (details: .devflow/workflow/git-workflow.md, section 0).
- **Enforcement layer:** compliance with the rules is not left to the guidelines alone. `.devflow/scripts/install-hooks.sh` enables the git hooks (no commit or push to main/develop, branch name, issue number and AI model in the commit message, secret and privacy scan). `.claude/settings.json` blocks the hook-skipping flag and force push in Claude Code, stops sub-agents with a warning, and asks you on push/PR/issue/tag steps. `python3 .devflow/scripts/verify.py audit` audits the plan; with `--remote` it also compares it with GitHub.
- Skill installation: `docs/install-skill.sh` (kit repository) installs the `devflow` skill (Claude Code, Codex, and OpenCode); use `/devflow init` (new project), `/devflow migrate` (project already under way) and `/devflow update` in a project. Details in README.md, which also has a Turkish section.
- `docs/plan/` is the home of the planning files, `docs/logs/` of the full QA reports and outputs (`docs/logs/qa/`). Commands are defined in the `.devflow/qa.conf` file.
