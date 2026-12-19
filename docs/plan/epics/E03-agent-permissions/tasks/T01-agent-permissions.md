---
id: T01
epic: E03
title: Evidence-based permissions for the agent
status: completed
issue: 9
branch: feature/9/agent-permissions
pr: 10
---
## Goal
The user can let the single agent open issues, open and merge PRs, close issues and clean up without a question each time, one permission at a time or all at once, as long as there is proof that the step is justified. The agent can never give itself a permission.

## Acceptance criteria
- E03-C1: `scripts/grants.py` without arguments lists every permission (`issue-open`, `pr-open`, `pr-merge`, `issue-close`, `cleanup`) and whether it is granted; nothing is granted by default.
- E03-C2: `grants.py grant <name>...|all` and `revoke <name>...|all` remove and restore exactly the matching ask rules in `.claude/settings.json`; every other rule and hook stays as it was.
- E03-C3: The Claude guard blocks the agent from running `grants.py grant` or `revoke`, and the settings ask before the agent edits `.claude/` files.
- E03-C4: Whether granted or not, the guard asks when the proof is missing: issue without acceptance criteria; PR with a wrong base, uncommitted changes or no quick-layer receipt for HEAD; merge of a PR that does not target `develop`, has checks that are not green, or whose last commit has no receipt; closing an issue without a merged PR.
- E03-C5: With the proof present the guard adds no question of its own.
- E03-C6: `cleanup.sh --apply` is in the ask list until `cleanup` is granted.
- E03-C7: `/devflow permissions` is described in `SKILL.md`, and `AGENTS.md` and the workflow doc say which approvals a grant replaces and which steps always need the user.
- E03-C8: The E02 plan files match reality: T01 is completed with its PR number.

## Out of scope
- Force push, push to `main` or `develop`, tags, releases, editing issues, and merging into `main`: no permission opens these.
- A permission for `git push`: the guard keeps asking (remote branches are deleted by `gh pr merge --delete-branch`).
- GitLab (`glab`): its commands keep asking, because the proof checks use `gh`.

## Notes
- The ask list in `.claude/settings.json` is the only record of a permission: an ask rule that is there is not granted. Claude Code applies ask rules even when a hook answers "allow", so a separate grants file would not work.
- The user changes it with `scripts/grants.py` in their own terminal. The guard only ever adds questions; it never answers "allow".
