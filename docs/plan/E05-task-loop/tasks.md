# E05 task-loop: tasks

## T01 fingerprint
status: completed | issue: github#158 | branch: feature/E05-T01-fingerprint | pr: #170 (f6000f1) | depends: none
Goal: The code of a commit has one identity that a proof can be bound to.
- [ ] E05-T01-C1: The same code gives the same fingerprint on every branch; a change under `docs/`, in `AGENTS.md` or in `CLAUDE.md` does not change it, any other change does, a changed file mode included.
- [ ] E05-T01-C2: Uncommitted changes to a file that counts are named, a file git does not track included; changes to files that do not count are not.
Out of scope: using it (T06)
Documents: none

## T02 status-cycle
status: completed | issue: github#159 | branch: feature/E05-T02-status-cycle | pr: #171 (aa2b11c) | depends: none
Goal: A status in the plan moves only the way the product document allows.
- [ ] E05-T02-C1: Every allowed move of a task and of an epic is written into its line and nothing else in the file changes; every other move is refused and names the allowed ones.
- [ ] E05-T02-C2: A `verified` task whose fingerprint no longer matches is shown as `in_progress` by `devflow status`.
Out of scope: the statuses `verified` and `accepted` of an epic (E08)
Documents: README (status)

## T03 test-results
status: completed | issue: github#160 | branch: feature/E05-T03-test-results | pr: #172 (c5c4b5f) | depends: none
Goal: The result of every criterion is read from the output of the tests.
- [ ] E05-T03-C1: From the output of `cargo test` and from JUnit XML a criterion is green when all tests with its ID in their name passed, red when one failed, and empty when none ran; an ignored test counts as not run.
- [ ] E05-T03-C2: Output that breaks off or cannot be read is a mistake and never green.
Out of scope: running the tests (T06)
Documents: README (configuration)

## T04 epic-start
status: completed | issue: github#161 | branch: feature/E05-T04-epic-start | pr: #173 (0ea78e8) | depends: T02
Goal: `devflow epic start` opens an epic.
- [ ] E05-T04-C1: It is refused while another epic is open, or while an epic this one depends on is not in `develop`; the message names that epic.
- [ ] E05-T04-C2: It creates the epic branch from `develop`, the frame of `epic.md` and `tasks.md`, and sets the epic to `in_progress`.
- [ ] E05-T04-C3: `epic start --approved` is refused until `epic check` passes; then the approved plan is the first commit on the epic branch.
Out of scope: the epic issue (E06), fix epics (E09)
Documents: README (epic)

## T05 task-start
status: completed | issue: github#162 | branch: feature/E05-T05-task-start | pr: #174 (12aca92) | depends: T04
Goal: `devflow task start` opens a task.
- [ ] E05-T05-C1: It is refused while the plan of the epic is not approved, another task is open, or a task it depends on is not completed; otherwise the task branch exists and the task is `in_progress`.
- [ ] E05-T05-C2: From then on a changed, removed or relabelled criterion of the task is found, and `epic check` refuses it.
- [ ] E05-T05-C3: `task block` demands a reason and records it; `task unblock` brings the task back to `in_progress`.
Out of scope: the issue (E06), refusing the edit itself (E07)
Documents: README (task)

## T06 task-verify
status: completed | issue: github#163 | branch: feature/E05-T06-task-verify | pr: #175 (066e86b) | depends: T01, T03, T05
Goal: `devflow task verify` checks a task and writes its proof.
- [x] E05-T06-C1: It runs the checks of the task level and writes `proofs/T0X.md` with one row per criterion: test, result and fingerprint; `[epic]` and `[manual]` criteria are listed as open.
- [x] E05-T06-C2: Only when every check and every other criterion is green are the proven criteria ticked and the task set to `verified`; otherwise the task stays `in_progress` and what is red or empty is named.
- [x] E05-T06-C3: It refuses to start while a file that counts has uncommitted changes, and when the code changed during the run nothing is recorded.
Out of scope: functional and screen tests as a level of their own, coverage (E08)
Documents: README (task)

## T07 task-review
status: completed | issue: github#164 | branch: feature/E05-T07-task-review | pr: #176 (3da7934) | depends: T06
Goal: `devflow task review` records the reading of a task.
- [x] E05-T07-C1: The review is written into the proof file as a note, bound to the fingerprint; a later code change marks it as outdated.
- [x] E05-T07-C2: A finding is recorded as open, fixed or a debt, and a debt also reaches `docs/plan/debts.md`.
- [x] E05-T07-C3: When the configuration demands the review, a task without a valid one cannot be finished.
Out of scope: the review of the epic (E08)
Documents: README (task, configuration)

## T08 task-finish
status: completed | issue: github#165 | branch: feature/E05-T08-task-finish | pr: #177 (3f82f80) | depends: T07
Goal: `devflow task finish` checks a task again and merges it into the epic branch.
- [x] E05-T08-C1: It trusts neither the hooks nor the status: a missing proof, one for other code, one changed by hand, a red or empty criterion, or a branch without the current epic branch is refused, and nothing is changed.
- [x] E05-T08-C2: It asks the `[manual]` criteria in an interactive terminal, refuses without one, and refuses a command marked as run by an agent; the answer reaches the proof file.
- [x] E05-T08-C3: A document the task names that was not changed is refused, until the task says why it needs no change.
- [x] E05-T08-C4: The merge is one commit with the ID and the tag of the agent; the task is `completed` with the merge commit written down, in a commit that touches only the plan folder. When a step fails, both branches are as before.
Out of scope: the pull request and the issue (E06)
Documents: README (task)

## T09 task-clean-next
status: completed | issue: github#166 | branch: feature/E05-T09-task-clean-next | pr: #178 (b0baaca) | depends: T08
Goal: `devflow task clean` removes what a finished task left, and `devflow task next` names what comes next.
- [x] E05-T09-C1: `clean` first lists and then deletes only what devflow created for this task or the configuration names; a branch with commits that are not merged is kept and named.
- [x] E05-T09-C2: `task start` is refused while the cleanup list of a finished task is not empty.
- [x] E05-T09-C3: `next` names the first task without an open dependency, or that the epic is ready to close; `devflow status` shows the same.
Out of scope: worktrees and parallel tasks
Documents: README (task, status)

## T10 epic-update
status: completed | issue: github#167 | branch: feature/E05-T10-epic-update | pr: #179 (04bf8ee) | depends: T07
Goal: `devflow epic update` makes a change of the open epic visible and records it.
- [x] E05-T10-C1: It shows what differs from the approved tasks, which proofs drop and which tasks wait, and records the change with date and reason only once it is approved.
- [x] E05-T10-C2: Only the changed criterion loses its proof and its tick; the others of the task keep theirs.
- [x] E05-T10-C3: A change of a completed or cancelled task is refused; a task is cancelled only with a reason.
Out of scope: cancelling an epic (E08)
Documents: README (epic)

## T11 push-proof
status: completed | issue: github#168 | branch: feature/E05-T11-push-proof | pr: #180 (be26bf6) | depends: T06
Goal: A push of a task branch does not repeat what is already proven.
- [x] E05-T11-C1: With a green proof for exactly the pushed code the checks do not run again, and the output says so.
- [x] E05-T11-C2: Without one, or with one for other code or changed by hand, the checks of the task level run as before.
Out of scope: the proof of an epic (E08)
Documents: README (hook)

## T12 hook-state
status: completed | issue: github#169 | branch: feature/E05-T12-hook-state | pr: #181 (4f59ad6) | depends: none
Goal: `devflow setup check` says why the hooks are off.
- [x] E05-T12-C1: Hooks that are missing and hooks that the project wrote itself are told apart, and each message names the right next step.
Out of scope: changing the hooks of a project
Documents: none
