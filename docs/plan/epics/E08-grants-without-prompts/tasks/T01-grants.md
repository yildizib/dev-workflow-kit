---
id: T01
epic: E08
title: Grants for all routine steps; no questions once granted
status: in_progress
issue: 32
branch: feature/32/grants-without-prompts
pr: 33
---
## Goal
Close the gaps between what `/devflow permissions` can grant and the routine steps, and make the guard hooks consistent with the grants: a granted step is not asked about by the ask rules, the guard or the git hooks; an ungranted step is asked as before.

## Acceptance criteria
- E08-C1: `grants.py` has a grant for each of: issue create, issue close, issue edit and comment, PR create, PR merge, PR close, PR edit and comment, git push (one feature branch to origin), cleanup (`cleanup.sh --apply`), and shows which are granted. (`git commit` has no ask rule, so nothing is granted for it.)
- E08-C2: Granting a step removes its ask rules from `.claude/settings.json`; revoking puts them back. `grant` and `revoke` are run by the user, never by the agent.
- E08-C3: With a step granted, `claude-guard.py` produces no question for it, in every command form the ask rules cover (`git -c k=v push`, `bash -c`, subshells, wrappers, `gh` and `glab`).
- E08-C4: With a step not granted, Claude Code or the guard still asks, also for the forms the prefix rules miss.
- E08-C5: One table (step, ask rules, guard check, proof needed) is the single source for `settings.json`, the guard and the docs; a test fails when they drift.
- E08-C6: Granting never opens: direct commit or push to a protected branch, force push, `--no-verify`, tags and releases, or merging a PR that changes the agent's own rules.
- E08-C7: `glab` has the same grants as `gh`.
- E08-C9: `main`, `develop` and `gh-pages` can never be committed to directly or deleted, with or without a grant: the guard and the git hooks block commits, pushes, local deletion (`git branch -d`, `-D`, `-m`, `update-ref -d`) and remote deletion (`git push --delete`, `:branch`, `gh api` DELETE of the ref) of these branches; `gh-pages` is protected exactly like the other two, and the list lives in one place.
- E08-C8 [manual]: The user confirms that a session with all grants given runs from issue to merged PR to cleanup without a question, except the steps in C6.

## Out of scope
- New permissions beyond the routine steps above
- Separate guard bug fixes from the same review (see Notes)

## Notes
- Source: review of a downstream project's local kit patches (`push`, `pr-close`, `pr-edit`, `issue-edit` added by hand). They should become kit features so projects need no local patches.
- Inspection result (kit 0.8.0 on develop): `.devflow/scripts/grants.py` has 5 grants: `issue-open`, `pr-open`, `pr-merge`, `issue-close`, `cleanup`. Each removes its ask rules from `.claude/settings.json`; the guard still asks when the proof is missing (git-workflow.md, section 10).
- Not grantable today: `git push`, PR close, PR edit and comment, issue edit and comment, and every `glab` step (E03 left GitLab out of scope). `git commit` has no ask rule: the git hooks block protected branches and need the quick-layer receipt, so there is nothing to grant.
- E03 deliberately keeps push, tags, releases and issue edits "always asked". Granting push (one feature branch to origin, no force, no tag, no second ref) reverses that decision; the user approved it for this epic on 2026-12-21.
- Already fixed in 0.8.0: wrappers such as `sudo -u` and `timeout` (`WRAPPERS`); `glab mr close` and `gh pr review` ask. Still open: `pre-commit` and `commit-msg` use `git rev-parse --abbrev-ref HEAD` (prints `HEAD` on an unborn branch, so protection is skipped; `prepare-commit-msg` already uses `symbolic-ref`); `git branch -D` passes without a question; protected branches are listed in four places.
- C9 was added by the user on 2026-12-21: `main`, `develop` and `gh-pages` are never committed to directly and never deleted. Today the list is `("main", "develop")` in the guard and hard-coded in `pre-commit`, `pre-push` and `prepare-commit-msg`; deleting is not blocked (`git branch -D` passes without a question). It shares the single list with C5.
- Epic number: E03 was taken by the permissions epic, so this one is E08. Issue #32 still names the criteria E03-C1 to E03-C8.
