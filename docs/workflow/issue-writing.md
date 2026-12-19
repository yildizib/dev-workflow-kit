# Issue writing guideline

Every task starts with an issue. A good issue says up front where the work ends. When working with an AI assistant, a clear issue means clear code.

## Required sections

1. **Goal:** One sentence. Why is this work being done?
2. **Acceptance criteria:** Measurable, testable items. "It should work well" is not a criterion. Every criterion has an ID (`E01-C1`; epic number + C + sequence) and becomes a row in the verification file ([planning guideline](planning-and-tracking.md)). Criteria that cannot be tested automatically are marked `[manual]`.
3. **Out of scope:** What is deliberately not done in this issue. It prevents scope creep.

## Optional sections

- **Context:** Links to related issues, decision records, docs.
- **Notes:** Technical hints, risks, dependencies.

## Rules

- The title starts with a verb and describes the work: "Add pagination to the message list".
- One issue corresponds to one sub-task. If it exceeds a few days, split it.
- The issue number is written into the task file; the branch name and commit messages carry this number ([Git workflow](git-workflow.md)).
- If an acceptance criterion changes later, the issue and the task file are updated together.

## Out of scope: examples and reasons

An out-of-scope item lists things that "could be done but will not be done in this issue". Typical examples:

| Out-of-scope example | Why |
|---|---|
| Side-track refactoring | Inflates the diff and misleads whoever hunts for bugs. It becomes a separate issue. |
| Performance improvement | Make it correct first. Optimizing without measurement is guessing. |
| New feature idea ("let's add this too") | Silently grows the acceptance criteria. The idea becomes a new issue. |
| UI polish and visual fine-tuning | Evaluated separately once the functional work is done. |
| Migrating old data | Its risk is separate; it needs its own test and rollback plan. |
| Hunting the same bug in other modules | Stay limited to the place fixed in this issue; findings become new issues. |
| Documentation site or extensive writing | Delays the code. Anything beyond short code notes is separate work. |

Rule: if you find something out of scope during the work, do not do it; open a new issue and link it to this one.

### Example issue

```
Title: Add pagination to the message list

## Goal
Fetch the message list page by page instead of all at once when it is long.

## Acceptance criteria
- [ ] E02-C1: GET /messages accepts `limit` (at most 100) and returns a `next` cursor.
- [ ] E02-C2: Following the cursor through all pages skips no message and repeats none.
- [ ] E02-C3: On the last page `next` is empty.

## Out of scope
- Infinite-scroll UI (why: separate screen work, issue #44)
- Message search (why: new feature)

## Context
Decision record: docs/architecture/adr/0003-cursor-based-pagination.md
```

## Template

Ready on GitHub as `.github/ISSUE_TEMPLATE/task.md`; it shows up automatically when opening a new issue. Local task file template: `docs/plan/_templates/task.md`.

## Instructions for Claude

- When drafting a plan, write the goal, acceptance criteria, and out of scope for every sub-task; do not open an issue without acceptance criteria.
- If you see a vague criterion, ask the user to make it testable.
