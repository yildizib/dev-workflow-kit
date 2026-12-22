# Rust rewrite

Status: planned as E01 to E10 (`docs/plan/plan.md`).

## Question

How is devflow built as commands that run directly, without libraries?

## Direction

One Rust program with the standard library only (decision records 0001 to 0006). Local work and GitHub come in 0.1.

## Rough tasks

A sketch, not a commitment: the tasks of an epic get their criteria when the epic starts. The tasks of E01 are worked out and come with the first commit of its epic branch.

### E02 install

1. config-reader: the YAML subset with line numbers in errors
2. git-write: create branches and the first commit
3. init-new: permanent branches, document skeleton, configuration in an empty repository
4. init-existing: `kit/devflow-install` branch, existing files kept
5. program-copy: `.devflow/bin`, `.devflow/version`, handing over, fresh clone
6. ignore-and-guide: the `.gitignore` block, `AGENTS.md`, `CLAUDE.md`
7. setup-check: run every command, "not applicable", missing programs, references

### E03 git-hooks

1. hook-entry: `devflow hook`, hook files, stop without the program copy
2. branch-rules: permanent branches, epic branch, what each branch accepts
3. commit-message: the ID that fits the branch, the AI tag
4. staged-checks: format, lint, imports and compile on the staged content; ignored files
5. secret-scanner: known patterns, entropy, private data
6. secret-review: `secrets review` and `secrets allow`, bound to the staged content
7. pre-push: what each branch demands

### E04 plan

1. plan-writer: change only the owned lines
2. plan-check: IDs, dependencies without a cycle, must-have lists, references
3. plan-commands: `plan new`, `show`, `change`
4. product-and-brainstorm: `product`, `brainstorm`
5. epic-check: structure and rules of `epic.md` and `tasks.md`

### E05 task-loop

1. fingerprint
2. status-cycle: allowed moves, falling back
3. test-results: JUnit XML and `cargo test`, linked to the criteria
4. epic-start: branch, one open epic, approval of the tasks
5. task-start: branch, dependencies, criteria lock, `block` and `unblock`
6. task-verify: light QA and the proof file
7. task-review: the optional review as a note
8. task-finish: own recheck, manual criteria, local squash merge
9. task-clean-next: cleanup list, next task, both in `devflow status`
10. epic-update: approved changes to an open epic, only the changed criterion loses its proof
11. push-proof: `pre-push` uses a valid proof

### E06 github

1. json-reader
2. gh-adapter: login, errors, no connection
3. issues: open, link, close
4. pull-requests: open, squash merge, write the number back
5. sync-status: show differences, change nothing silently
6. sync-push: catch up after working offline, stop when the remote moved

### E07 claude-code

1. rights: `show`, `grant`, `revoke`, stored inside `.git`
2. decision: allow, ask or block by right and proof
3. shell-hook: git, `gh` and devflow commands, the agent mark
4. edit-hook: proofs, statuses, locked criteria, kit, check commands
5. session: `start` and `stop`, `docs/session.md`
6. stop-and-after-merge: done without proof, cleanup reminder, sub-agents blocked
7. skill: the agent's instructions for the flow

### E08 epic-close

1. epic-review: recorded for a fingerprint
2. frozen-copy: a worktree and a run in the background
3. coverage: LCOV on changed code
4. epic-verify: medium QA, `proofs/epic.md` with the demo part
5. epic-accept: manual criteria, the developer only
6. epic-close: status commit, merge by pull request or locally, cleanup
7. epic-cancel
8. status-epic: proofs, waiting decisions, an epic that says `completed` without its merge

### E09 release

1. release-check-start: branch, version, notes
2. full-qa: `release verify`, secret scan over the history
3. release-ship-finish: `main`, tag, the way back into `develop`
4. fix-start-verify: the open epic is `blocked` meanwhile
5. fix-ship-finish: hotfix and release fix

### E10 update-and-migrate

1. spike: how a version is fetched and checked
2. update
3. migrate-kit
4. migrate-all-preview: show what would change
5. migrate-all-apply: plan, documents, open branches

## Open questions

- How the agent's commands are marked and where the model name comes from: E01-T03.
- How a version of devflow is fetched and checked: E10.
