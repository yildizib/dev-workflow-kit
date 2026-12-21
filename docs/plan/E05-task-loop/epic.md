# E05 task-loop

Status: accepted (2026-12-21)

Issue: github#157

Goal: A task goes from start to merge with proof, on this machine.

Out of scope: pull requests and issues (E06), rights and the hooks of the agent (E07), closing an epic (E08), parallel tasks.

## Epic criteria

- In a new project a task can be walked from `devflow epic start` to its merge into the epic branch with the commands alone, and every step says what comes next.
- No task reaches `completed` with a red or empty criterion, or with a proof for other code.
- Every check command ran once more on the final code of the epic, on macOS and on Linux.

## Decisions

- **The parts come first (T01 to T03), the commands that use them after.** The fingerprint, the status moves and the test results are the critical core of this epic.
- **`task finish` merges locally until E06.** It makes the squash merge into the epic branch on this machine; the epic branch is then pushed. The pull request of a task comes back with E06.
- **A status is written only by a command.** The refusal of a hand edit in the editor comes with E07; until then the finishing command compares the plan with the proof and with git.
- **The developer approves in the conversation; the agent records it with `--approved`**, as in E04. An answer to a `[manual]` criterion is asked in the terminal and never given by a flag.
- **The functional tests of this project belong to the task level (T06).** Most criteria of devflow are proven by them, and they take seconds. The developer agreed to add them to the command `tests` in `.devflow/config.yml`.
- **E05 itself is run by hand** until its commands exist. A command is used on this repository from the task after it on.

## Change log

- 2026-12-21: first draft, approved by the developer.
