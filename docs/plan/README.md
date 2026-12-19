# docs/plan/

This is the source of truth; GitHub issues mirror it. For a new epic:

1. Create the folder `epics/E01-short-name/`.
2. Copy `.devflow/templates/epic.md` there as `epic.md`. Do not copy `verification.md` or `evidence.json`; `.devflow/scripts/verify.py` generates them when the full QA runs.
3. Write the sub-tasks under `epics/E01-short-name/tasks/` using `.devflow/templates/task.md`.

`docs/plan/STATUS.md` is the "where did we leave off" file shared across sessions; its template is `.devflow/templates/status.md`, and it is not committed to git (.devflow/workflow/session-handoff.md).

Details: .devflow/workflow/planning-and-tracking.md
