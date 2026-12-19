# General QA standard

This guideline applies to every development change. Goal: never skip the fast, cheap checks on any change, and run the heavy tests at the right place (at the end of an epic).

**Link to full QA:** the heavy, epic-level test process is described in the [Epic QA Gate guideline](epic-qa-gate.md). This standard and that guideline work together: this standard governs every change, that guideline governs epic closure.

## 1. What to do on every change (in order)

1. **Code check.** Run the language's static checks (linter, type check) on the changed files. Do not proceed on errors.
2. **Formatting.** Code follows [coding-standards.md](../../docs/coding-standards.md). The formatter runs automatically and the change is committed formatted. No manual formatting debates.
3. **Dead code cleanup.** Remove unused imports, variables and dead code. Also remove code that became useless because of the change.
4. **Impact assessment (not a full build).** Find the places that use the changed symbols, functions and contracts: callers, dependent modules, implementers of the same interface. Rebuild and type-check these affected places. Not the whole project, only the change plus what it affects.
5. **Targeted tests.** Run only the tests of the change and the places it affects: unit tests and tests with mocks. If there is new behavior or a bug fix, add or update a test for it. A bug fix is not done without a test that would have caught that bug beforehand.
6. **Criterion ID.** Put the ID of an acceptance criterion in the name of the test that proves it (`test_E01_C1_...`). Results are linked by that name; an ID only in a comment does not count.
7. **Result record.** Write which checks ran and their result in the commit or task note. If it is not green, the work is not done. The record is also enforced: `git add` what you commit, run `.devflow/scripts/quick.sh`, then commit; `pre-commit` checks the receipt that a green run leaves ([details](../workflow/git-workflow.md), section 10).

## 2. When a sub-task is finished

- Steps 1-5 above must be green.
- The **contract test** must be green: both the client mock and the real server response are verified against the same API or data definition. Drift between mock and real is caught here.

When both conditions hold, the sub-task is done.

## 3. When an epic is finished

When an epic is finished, full QA runs. For details, commands, code freezing and the run-in-background rule, see the [Epic QA Gate guideline](epic-qa-gate.md). Summary:

- Full build, all unit and integration tests, regression, functional tests of all screens.
- Verification in the database of data entered on screen.
- Runs on a frozen copy, in the background; if green the epic closes, if red the failures are reopened as sub-tasks.

## 4. Which test goes where: decide by cost

For layers, scenarios, speed and coverage see [Test structure](test-structure.md). Duration determines placement, not test type. Every test that takes seconds runs in the quick layer (step 5). Examples:

- Boundary value test (exactly above and below a limit)
- A test that walks through all pages of a pagination
- Reading back from a file database over a different connection than the one that wrote the data (catches a forgotten commit)
- Resource-based rule test: one user's limit must not affect another's, and GET requests must also be subject to authorization

Only slow or real-world-dependent tests (real network, real push notifications, devices) are left to the epic gate.

## 5. Critical core

Code that is most expensive when wrong (encryption, payment calculation, authorization) does not wait for the end of an epic. It is protected on every change with unit tests using fixed test vectors.

## 6. Change done checklist

- [ ] Static check clean
- [ ] Format applied, code follows `docs/coding-standards.md`
- [ ] No unused imports or dead code
- [ ] Affected places rebuilt and checked
- [ ] Tests for the change and its effects are green
- [ ] There is a test for the new behavior or fix and it carries the criterion ID (E01-C1)
- [ ] (When closing a sub-task) contract test green
- [ ] (When closing an epic) full QA report green, coverage threshold passed
- [ ] (After merge) temporary items cleaned up with `.devflow/scripts/cleanup.sh` (with approval)

## 7. Adapting to a project

This standard is the same in every project; only the commands change. They are written once, in `docs/project-profile.md` (for people and the assistant) and in `.devflow/qa.conf` (for the scripts).

## 8. Instructions for Claude

- Write the criterion ID in the name of the test that proves the criterion.
- After every code change run steps 1-5; target only the changed files and what they affect.
- If any result is red, do not continue; fix the cause first. After 3 fix rounds on the same red check, stop and report.
- Never delete, skip or loosen a test or a lint rule to get green. If a test itself is wrong, say why and let the user decide.
- Never say that a check passed without having run it on this content.
- Run the contract test when closing a sub-task.
- When closing an epic, start full QA according to the Epic QA Gate guideline; do not wait for the result, give the report path.
- Do not run full QA per sub-task unless the user explicitly asks.
