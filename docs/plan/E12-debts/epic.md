# E12 debts

Status: accepted (2026-12-22)

Issue: github#222

Goal: The three shortcuts that E11 left in `docs/plan/debts.md` are paid, before the release commands rely on the same GitHub steps.

Out of scope: new commands, the release commands (E09)

## Epic criteria

- After `devflow sync push`, `devflow sync status` shows no difference for a task that the plan says is completed, whatever its `pr:` says and whether its issue was opened before or by this push.
- `devflow status` says for which code the last `epic verify` ran, and does not call a result for older code the proof of the code of now.
- `devflow epic cancel --approved` deletes nothing on the remote before the `docs/` branch with the record has reached it.
- `docs/plan/debts.md` holds none of the three shortcuts of E11.
- Every check command ran once more on the final code of the epic, on macOS and on Linux.

## Decisions

- **The plan is the source, as everywhere in devflow.** A task that the plan says is completed is done, whatever way it was merged (`pending (local …)`, `local (…)` or a pull request); its open issue is closed. The cause of the debt: `sync push` knew only `pr: pending (local …)`.
- **The result of a background run carries the fingerprint of its code.** `devflow status` compares it with the code of now; nothing else changes in the proof of the epic.
- **Nothing on the remote is deleted before the record is there.** The epic branch on the remote is the only copy of the code besides this machine; the `docs/` branch is pushed first, and a failed push keeps every branch.

## Change log
