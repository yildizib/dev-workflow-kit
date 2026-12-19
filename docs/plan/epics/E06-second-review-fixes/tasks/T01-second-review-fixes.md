---
id: T01
epic: E06
title: Fix the evidence gate, guard and cleanup gaps found by the second full review
status: completed
issue: 17
branch: feature/17/review-fixes
pr: 18
---
## Goal
Fix what the second full review of the kit found.

## Acceptance criteria
- E06-C1: An epic closes although code of another epic landed after its tag, when every such commit names an issue of another epic in the plan; a commit of the epic itself, or one that cannot be attributed, still blocks closing. A completed epic is not flagged again by later code.
- E06-C2: A list item under "Acceptance criteria" that is not read as a criterion is reported; it is an ERROR once work has started and blocks closing.
- E06-C3: A manual answer is kept in a new evidence run only when neither the code nor the text of the criterion changed since; otherwise it is asked again.
- E06-C4: The guidelines and messages say that the criterion ID must be in the test's name (that is what the results are linked by); a comment alone is no longer described as enough.
- E06-C5: `verify.py close` sets the status correctly when the field is empty.
- E06-C6: `cleanup.sh` never removes a QA worktree whose run has not finished, whatever its label (e.g. a release), and handles paths with spaces.
- E06-C7: The guard blocks `git config` changing `core.hooksPath`, blocks `git revert` and `git am` on main/develop, and looks behind `timeout`, `sudo -u`, `nice`, `env -u` and `xargs`; the first commit of an empty repository is allowed.
- E06-C8: The guard asks before `gh`/`glab` commands and `glab api` calls that change the remote, before `verify.py approve`, and before `cleanup.sh --apply` under any path unless granted. Editing the hooks folder is asked.
- E06-C9: The git hooks stop merges, reverts and cherry-picks that create a commit on main/develop, and require `AI-Model` from an agent on release branches too.
- E06-C10: A missing guard file makes Claude Code ask instead of blocking every command.
- E06-C11: The staged secret scan has its own command (`SECRETS_STAGED_CMD`, falling back to `SECRETS_CMD`), with correct gitleaks examples; a documentation-only commit with a non-ASCII file name needs no receipt.
- E06-C12: `devflow.sh` refuses to init or update a project with an older kit than the installed one.
- E06-C13: README, SKILL.md and the guidelines match the kit: tried commands, `permissions`, AI trail in the Turkish part, first commit of a new repository, merge commit for releases; `VERSION` is bumped.
- E06-C14: Projects get an empty `qa.conf` from `.devflow/templates/qa.conf` (also on `update` when it is missing); the kit's own settings are never copied.
- E06-C15: The kit's own `qa.conf` is filled: lint of shell and Python, all tests with JUnit XML, and a secret scan of the staged content and of the history.
- E06-C16: The skill tells the assistant to evaluate the project, to settle what the repository does not answer with questions to the user, and to fill `qa.conf` from that; `/devflow qa` starts it at any time.
- E06-C17: The cleanup after a merge is not skipped: Claude Code reminds the assistant right after a merge command, `verify.py audit --remote` reports branches left behind by merged PRs, and the rules call the cleanup part of the merge.

## Out of scope
- CI, branch protection, a license (why: separate decisions)
- Catching deliberate evasion of the guard (why: the git hooks and the user are the next layers)

## Notes
- Later code is attributed to an epic through the issue number in the commit message.
- `VERSION` becomes 0.7.0 (new behavior).
- Filling the kit's own `qa.conf` was out of scope at first; the user added it, the questions of the skill and the cleanup after a merge later.
- E02-C18 said that the kit does not run its own gate. That is no longer true; its wording and test follow the new state.
