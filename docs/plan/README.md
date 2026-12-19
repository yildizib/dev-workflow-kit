# docs/plan/

This is the source of truth; GitHub issues mirror it. For a new epic:

1. Create the folder `epics/E01-short-name/`.
2. Copy `_templates/epic.md` there as `epic.md`. Do not copy `verification.md` or `evidence.json`; `docs/scripts/verify.py` generates them when the full QA runs.
3. Write the sub-tasks under `epics/E01-short-name/tasks/` using `_templates/task.md`.

`docs/plan/STATUS.md` is the "where did we leave off" file shared across sessions; its template is `_templates/status.md`, and it is not committed to git (docs/workflow/session-handoff.md).

Details: docs/workflow/planning-and-tracking.md
