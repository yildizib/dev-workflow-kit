---
id: T01
epic: E02
title: Fix inconsistencies found by the full project review
status: completed
issue: 7
branch: feature/7/review-fixes
pr: 8
---
## Goal
Remove the inconsistencies between directives, scripts, hooks and plan files that a full project review found, so that what the kit says and what it does are the same.

## Acceptance criteria
- E02-C1: Every `verify.py approve` example in the docs uses an answer the script accepts (`yes` or `no`).
- E02-C2: The E01 plan files match reality: T01 is completed with its PR number, and `verify.py audit --epic E01 --strict` reports no error.
- E02-C3: `VERSION` is bumped for the changes shipped since 0.2.0, and the README states when to bump it.
- E02-C4: No directive tells anyone to write notes into the generated verification file.
- E02-C5: README and `SKILL.md` describe `update` correctly: it refreshes kit files under `plan/` (README, templates) and never touches `scripts/qa.conf`, `plan/epics/`, `plan/STATUS.md` or `logs/`.
- E02-C6: One branch-name rule (`feature/N/slug`, `hotfix/N/slug`, `release/X.Y`, lowercase slug) is enforced identically by the Claude guard, the pre-commit hook and `verify.py audit`.
- E02-C7: `develop` is required: the workflow doc, the PR template and `SKILL.md` say so, and `init` points out a missing `develop` branch.
- E02-C8: The workflow doc explains that `git branch -d` fails after a squash merge and points to `scripts/cleanup.sh`.
- E02-C9: `AGENTS.md` rule 2 states the order `git add`, `scripts/quick.sh`, `git commit`.
- E02-C10: Commits that change only documentation (`.md`), `plan/` or `.devflow/` need no quick-layer receipt.
- E02-C11: The project profile lives only in `docs/project-profile.md`, which `update` never overwrites but adds when the project lacks it; `AGENTS.md` only points to it.
- E02-C12: `cleanup.sh` keeps a branch that was never pushed and has no commits of its own, wherever it was created from.
- E02-C13: `qa.conf` has `SETUP_CMD`, which `full_qa.sh` runs first (a failing setup makes the report RED), so the frozen copy can install its dependencies.
- E02-C14: `install-skill.sh` and `devflow.sh` ship the same kit items (a test fails on drift).
- E02-C15: `.gitignore` ignores build archives but not `gradle/wrapper/gradle-wrapper.jar`.
- E02-C16: The Claude guard asks the user before `gh api` calls that change data, and `gh pr edit`, `gh pr comment`, `gh issue comment` and `gh issue reopen` (and the `glab` equivalents) are in the ask list.
- E02-C17: `commit-msg`, `pre-push`, `full_qa.sh --freeze`, and `verify.py` `evidence`, `approve` and `close` have tests.
- E02-C18: The README status note says plainly whether this repository runs its own gate (it did not at first; since E06 it does).
- E02-C19: A merge, rebase, cherry-pick or revert commit on a feature branch needs no issue number in its message.
- E02-C20: Projects next to each other can freeze the same epic label (the frozen copy's folder carries the project name), and a failed freeze leaves no tag behind.
- E02-C21: `cleanup.sh` checks feature branches against `develop` only (never `main`; without `develop` they are kept) and hotfix and release branches against `main`.
## Out of scope
- New features beyond the items above (for example a separate `qa.local.conf` so the kit can run its own receipt check)
- CI for this repository
- A trial of `/devflow init` inside a real AI tool on a real project
- Static analysis of the shell scripts (`shellcheck`)

## Notes
- Design choices: `develop` is required (decided by the user on 2026-12-19); the project profile moves out of `AGENTS.md` into the project-owned `docs/project-profile.md`, so `update` stops conflicting on `AGENTS.md`. Projects that already filled the profile in `AGENTS.md` move it by hand once.
- Found by the project review in the session of 2026-12-19; builds on #3 and #5.
