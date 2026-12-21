# E06 github: tasks

## T01 connection
status: completed | issue: github#184 | branch: feature/E06-T01-connection | pr: local (515ba56) | depends: none
Goal: devflow knows whether GitHub can be reached, and says what to do when it cannot.
- [x] E06-T01-C1: The state is one of local only (no remote), offline (a remote that does not answer, `gh` missing or not logged in) and connected; each message names the next step.
- [x] E06-T01-C2: `gh` is started with an argument list and never through a shell, and a project without `trackers: github` in its configuration is local only whatever its remote is.
- [x] E06-T01-C3: `devflow sync status` shows the state, and nothing else changes.
Out of scope: opening anything on GitHub
Documents: README (configuration, sync)

## T02 task-issue
status: completed | issue: github#185 | branch: feature/E06-T02-task-issue | pr: local (fa4a345) | depends: T01
Goal: `devflow task start` opens the issue of the task.
- [x] E06-T02-C1: Connected, it opens an issue with the goal and the criteria of the task and writes `github#<number>` into the `issue:` field, in the commit that starts the task.
- [x] E06-T02-C2: Local only or offline, the task starts all the same and its `issue:` field says `pending`.
- [x] E06-T02-C3: A task that has an issue already is not given a second one.
Out of scope: the epic issue (T03), closing the issue (T04)
Documents: README (task)

## T03 epic-issue
status: completed | issue: github#186 | branch: feature/E06-T03-epic-issue | pr: local (88af0d9) | depends: T01
Goal: `devflow epic start` opens the issue of the epic.
- [x] E06-T03-C1: Connected, it opens an issue with the goal and the criteria of the epic and writes `Issue: github#<number>` into `epic.md`.
- [x] E06-T03-C2: Local only or offline, the epic starts and `epic.md` says `Issue: pending`.
Out of scope: closing the issue of the epic (E08)
Documents: README (epic)

## T04 task-pull-request
status: completed | issue: github#187 | branch: feature/E06-T04-task-pull-request | pr: local (a8b249e) | depends: T02
Goal: `devflow task finish` opens the pull request of the task, merges it and closes the issue.
- [x] E06-T04-C1: Connected, it checks everything as before, pushes the branch, opens the pull request into the epic branch, merges it as one commit that is bound to the pushed head, and closes the issue.
- [x] E06-T04-C2: The pull request number and the merge commit are written into the task, as a commit that touches only the plan folder, as before.
- [x] E06-T04-C3: Local only or offline, the merge is made on this machine as before, and the task says `pr: pending` until `devflow sync push`.
- [x] E06-T04-C4: When a step on GitHub fails, the local branches stay as they were and the message names what was done there and what comes next.
- [ ] E06-T04-C5 [epic]: A task is walked from `task start` to its merged pull request and its closed issue with the commands alone.
Out of scope: the pull request of an epic (E08)
Documents: README (task)

## T05 sync-differences
status: completed | issue: github#188 | branch: feature/E06-T05-sync-differences | pr: local (0aac846) | depends: T01, T02
Goal: `devflow sync status` shows what is pending and where the tracker and the plan differ.
- [x] E06-T05-C1: It lists every pending issue, pull request and branch, and says that `devflow sync push` carries them.
- [x] E06-T05-C2: A difference, such as an issue closed by hand or a pull request that was merged or closed on GitHub, is shown with both sides and is never taken over.
- [x] E06-T05-C3: The command changes neither the plan files nor GitHub.
Out of scope: carrying anything (T06)
Documents: README (sync)

## T06 sync-push
status: completed | issue: github#189 | branch: feature/E06-T06-sync-push | pr: local (7e909fd) | depends: T04, T05
Goal: `devflow sync push` catches up with what was pending.
- [x] E06-T06-C1: It first looks whether the remote moved; when it did, it stops and shows what moved.
- [x] E06-T06-C2: It pushes the branches, including those that received a local merge, opens the issues and pull requests that are pending, closes what is done, and writes the numbers back as a commit that touches only the plan folder.
- [x] E06-T06-C3: A step that fails leaves the rest pending, and a second run carries on without opening anything twice.
- [ ] E06-T06-C4 [epic]: A project that worked offline for a whole task is brought up to date with one `devflow sync push`.
Out of scope: a merge into `main`, a tag and a release (E09)
Documents: README (sync)
