# E03 git-hooks: tasks

## T01 branch-rules
status: completed | issue: github#118 | branch: feature/E03-T01-branch-rules | pr: #126 (1234c34) | depends: none
Goal: `devflow hook pre-commit` refuses a commit in the wrong place.
- [ ] E03-T01-C1: A commit on `main`, `develop` or `gh-pages` is refused, and the message names the kind of branch to use: for `gh-pages` a `pages/<topic>` branch that starts from it, where a commit is accepted.
- [ ] E03-T01-C2: On an epic branch only a commit that touches nothing but the plan folder, or a merge from `develop`, is accepted.
- [ ] E03-T01-C3: A staged file that an ignore rule names is refused with its name.
Out of scope: the checks of the code (T03)
Documents: README (hook)

## T02 commit-message
status: completed | issue: github#119 | branch: feature/E03-T02-commit-message | pr: #127 (9e5bc4c) | depends: none
Goal: `devflow hook commit-msg` demands the ID that fits the branch.
- [ ] E03-T02-C1: On a task branch the task ID is demanded, on an epic or fix branch the epic ID; `docs/`, `pages/`, `kit/` and release branches and merge commits need none.
- [ ] E03-T02-C2: A commit of the agent without a well-formed tag `AI-<vendor>-<model>` on a line of its own is refused; a commit of the developer needs none.
Out of scope: comparing the tag with the model that is running (E07)
Documents: README (hook)

## T03 commit-checks
status: completed | issue: github#120 | branch: feature/E03-T03-commit-checks | pr: #128 (47c0ba0) | depends: T01
Goal: A commit runs the quick checks on what is staged.
- [ ] E03-T03-C1: Format, lint, unused imports and compile run before a commit with staged code, and a failed one stops it with its output; no test runs.
- [ ] E03-T03-C2: The checks see the staged content, also when the working copy differs from it.
- [ ] E03-T03-C3: The commands receive the list of staged files, and a commit that holds only documents runs none of them.
Out of scope: tests before a push (T06)
Documents: README (configuration)

## T04 secret-scan
status: completed | issue: github#121 | branch: feature/E03-T04-secret-scan | pr: #129 (4b82c72) | depends: none
Goal: `devflow secrets scan` finds secrets in the staged content.
- [ ] E03-T04-C1: Known patterns of passwords, tokens, keys, connection strings and private data, and strings of high entropy, are found in code and documents alike.
- [ ] E03-T04-C2: A finding stops the commit with file and line, and the secret itself is never shown in full.
- [ ] E03-T04-C3: This repository is scanned without a false alarm.
Out of scope: the reading by the agent (T05)
Documents: README (secrets)

## T05 secret-review
status: completed | issue: github#122 | branch: feature/E03-T05-secret-review | pr: #130 (89cdf88) | depends: T01, T04
Goal: The agent reads the staged diff too, and only the developer releases a false alarm.
- [ ] E03-T05-C1: A commit of the agent without the record of `devflow secrets review` for exactly the staged content, or with a finding in it, is refused.
- [ ] E03-T05-C2: `devflow secrets allow` releases one finding with a reason, and refuses a call by the agent.
Out of scope: the rights of the agent (E07)
Documents: README (secrets)

## T06 push-checks
status: completed | issue: github#123 | branch: feature/E03-T06-push-checks | pr: #131 (588b728) | depends: T03, T04
Goal: `devflow hook pre-push` checks what fits the branch.
- [ ] E03-T06-C1: A push to `main`, `develop` or `gh-pages` is refused, whatever branch is checked out; the first push that creates them on the remote is accepted.
- [ ] E03-T06-C2: On a task or fix branch the checks and tests of a task run, and a failed one stops the push; on `docs/`, `pages/` and `kit/` branches the secret scan runs, and a clean one lets the push through for its pull request.
Out of scope: looking up a proof (E05), the plan check (E04)
Documents: README (hook)

## T07 switch-on
status: completed | issue: github#124 | branch: feature/E03-T07-switch-on | pr: #132 (6b950fa) | depends: T02, T05, T06
Goal: The hooks work in every working copy and on every branch.
- [ ] E03-T07-C1: After `init`, and after the first devflow command in a fresh clone, git calls the hooks of devflow.
- [ ] E03-T07-C2: They also stop a commit on a branch without the kit, such as `gh-pages`, and in a worktree.
- [ ] E03-T07-C3: Hooks that the project has already are never overwritten or switched off without a word.
- [ ] E03-T07-C4 [manual]: The developer approves the decision record about the place of the hooks.
Out of scope: the hooks of the agent (E07)
Documents: a decision record, README (init), product document (14)

## T08 hooks-of-this-repository
status: completed | issue: github#125 | branch: feature/E03-T08-hooks-of-this-repository | pr: #133 (a3dadbb) | depends: T07
Goal: The commits of devflow itself go through its hooks.
- [ ] E03-T08-C1 [epic]: `devflow setup check` is green here and shows the hooks as switched on.
- [ ] E03-T08-C2: A commit and a push of this repository run through the hooks in a trial, one that is accepted and one that is refused.
Out of scope: running the flow with devflow (E05)
Documents: `AGENTS.md`

## T09 push-corrections
status: completed | issue: github#134 | branch: feature/E03-T09-push-corrections | pr: #135 (a4aab0e) | depends: T06
Goal: The two findings of the epic review about a push are corrected.
- [ ] E03-T09-C1: A push works while a merge with a conflict is open in the working copy, and the checks see the pushed commit.
- [ ] E03-T09-C2: A pushed tag is scanned for secrets in every commit the remote does not have yet; a released false alarm lets it through.
Out of scope: commits that git makes without calling a hook, such as `git revert` (named in the README; the push checks them)
Documents: README (hook)
