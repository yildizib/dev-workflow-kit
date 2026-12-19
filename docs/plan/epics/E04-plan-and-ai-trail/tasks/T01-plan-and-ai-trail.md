---
id: T01
epic: E04
title: Plan and GitHub cross-check, AI trail, privacy scan and merge hold
status: completed
issue: 12
branch: feature/12/plan-and-ai-trail
pr: 13
---
## Goal
The plan files stay true to what happened on GitHub, AI work stays traceable after a squash merge, and the agent cannot quietly merge changes to its own rules or commit private data.

## Acceptance criteria
- E04-C1: `verify.py audit --remote` reports a completed sub-task whose PR is missing, not merged or merged with red checks, or whose issue is still open; without `--remote` the audit makes no network call, and when GitHub cannot be read it reports an ERROR instead of passing.
- E04-C2: `verify.py audit --remote` reports a merged PR whose sub-task is not completed, and a merged `feature/<n>/...` PR that has no sub-task file.
- E04-C3: Plan bookkeeping is part of the PR: after opening it, the status and PR number are committed on the same branch, and the guard asks before a merge when they are missing.
- E04-C4: A commit made by an AI agent needs an `AI-Model:` line; `commit-msg` adds `AI-Thinking` and `AI-Agent` itself where they are known. Commits made by a person are not affected, and the commit author is never changed.
- E04-C5: The guard asks before a squash merge whose message would lose the `AI-Model` lines of the PR's commits.
- E04-C6: `pre-commit` blocks added lines with local home paths, personal e-mail addresses or private keys, without printing the value; `PRIVACY_ALLOW` in `qa.conf` lists exceptions.
- E04-C7: The guard asks before merging a PR that changes the agent's own rules (AGENTS.md, CLAUDE.md, workflow, QA and security docs, kit scripts and hooks, `.claude/`, `.github/`), also when `pr-merge` is granted.
- E04-C8: The docs say: stop after 3 fix rounds on the same red check and report; never delete, skip or loosen a test or lint rule to get green; how to filter the history by AI model.
- E04-C9: The E03 plan files match reality: T01 is completed with its PR number.
- E04-C10: The kit's folders live under `docs/` (`scripts`, `plan`, `logs`, and in the kit repository also `skills`, `tests` and `install-skill.sh`); only files that tools look for in the root stay there, and kit-only files are not copied into projects.
- E04-C11: `/devflow update` moves a project with the old layout: kit files, plan, QA reports and `qa.conf` move, the project's other files in those folders stay, nothing under `docs/` is overwritten, and granted permissions, guards and git hooks keep working; the dry run changes nothing.
- E04-C12: No README of the kit is copied into a project, and a project's own README is not touched.
- E04-C13: `docs/brainstorm/` has a template and a documented flow (draft, sketch, epic, sub-tasks); the kit's own drafts are not copied into projects and a project's drafts are never changed by an update.
- E04-C14: `docs/coding-standards.md` is a project-owned file; the skill says how to derive it from the code and when to ask the user.
- E04-C15: When there is no code yet but a decision record or the project profile names the language and technology, the assistant drafts `docs/coding-standards.md` from the conventions of that technology, marked as a draft with its source, and the user agrees to it.

## Out of scope
- CI workflow (separate issue)
- Changing the commit author to an AI name: a squash merge drops it
- Docker cleanup by task label, `CHANGELOG.md`
- Checking GitLab (`glab`)

## Notes
- C10 to C15 were added by the user while the work was in progress.
- The ideas come from another project of the user, rewritten in general form.
- `AI-Model` is a line in the message, not the author name: with squash merges the author of every commit on `develop` is the person who merged.
