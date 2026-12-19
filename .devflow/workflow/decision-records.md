# Architecture decision records (ADR)

Why did you pick this database, this structure, this library? Write it down in a paragraph. Six months from now you will thank yourself, and the AI assistant will check the record instead of reopening the decision.

## When to write one

- When a technology or structural choice that is expensive to reverse is made (database, language, framework, messaging approach, encryption design, key exchange).
- When one of two reasonable options is chosen and the other is deliberately dropped.
- When an earlier decision is changed (the old record is not deleted; it is marked "superseded").

Small, easily reversible decisions need no record.

## How to write one

- File: `docs/architecture/adr/NNNN-short-title.md` (NNNN is a sequential number, starting at 0001).
- Template: `.devflow/templates/adr.md`. Keep it short: no more than one page.
- Status: `proposed`, `accepted`, `superseded (by NNNN)`.
- If the decision came from an issue, the record names the issue number; the PR that implements the decision links to the record.

## Instructions for Claude

- If you hit an important choice while designing, propose an ADR draft; write it if the user approves.
- Before starting a task, check the relevant ADRs; if you propose something that contradicts a decision, say so explicitly.
- When a decision that names a language, framework or other technology is accepted or superseded, prepare or update the draft of [coding-standards.md](../../docs/coding-standards.md) to match it and show it to the user.
