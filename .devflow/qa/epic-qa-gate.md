# Epic QA Gate

Goal: move fast without compromising quality. Heavy tests run at the right point, not at every step.

> For test layers, scenarios, speed and the coverage threshold: [Test structure](test-structure.md).

> This guideline is used together with the **General QA Standard**, which describes the daily working rules ([General QA standard](general-qa-standard.md)). The general standard applies to every change; this guideline applies to the epic gate.

## Three layers

### Layer 1: Quick layer (on every change)
Takes seconds. Run after every code change:
- Format check (formatter / linter)
- Syntax and quick build (changed module only)
- Unused import and dead code check
- Unit tests
- Tests with mocks (frontend with mock services, server with its own internal mocks)
- Tests of the modules affected by the change

**Tests are classified by cost, not by type.** Every test that takes seconds is in the quick layer, whatever its type. In particular, put these in the quick layer:
- Boundary value tests (exactly above and below a limit)
- A test that walks through all pages (pagination, cursor)
- Persistence check: reading back from a file database over a second connection, different from the one that wrote the data (catches a forgotten commit)
- Resource-based rule test (does a limit or authorization affect one user and not another, are GET requests also subject to authorization)
Only truly slow, real-world-dependent tests (real network, real push, devices) are left to the epic gate.

### Layer 2: Sub-task gate (when a sub-task finishes)
A sub-task counts as "done" only when both conditions hold:
1. Quick layer green.
2. Contract test green: both the client mock and the server response are verified against the same API definition (OpenAPI/schema). Drift between mock and real is caught here.

### Layer 3: Epic gate (when an epic finishes, full QA)
Heavy tests run only here:
- Full build (all modules, clean build)
- All unit + integration tests
- Regression tests
- Functional tests of all screens
- Coverage threshold (`COVERAGE_CMD`: 80% on changed code, 90% on the critical core; does not replace evidence)
- The epic's tagged scenarios (filtered with `$EPIC`) and a small smoke set; the full end-to-end set only before release
- Verification in the database of data entered on screen (end-to-end)
- Real component interaction with container/environment settings (mobile <-> server <-> DB)
- Format, syntax, unused import, warning check (whole project)
- Smoke test (see below)

## Epic rules
- An epic contains 5-10 sub-tasks and lasts at most 1-2 weeks. Split it if it runs longer.
- If risk is high (money, security, health), make epics smaller and run full QA more often.
- The critical core (encryption, payment calculation, authorization) does not wait for the end of an epic; it is protected on every change with unit tests (fixed test vectors, an "A encrypts, B decrypts" test, no server).
- Things tied to the real world (does the push notification arrive, size limit, key access in the background) are tested at the epic gate; they cannot be verified with mocks.

## Mobile projects (screen tests and real push)

Two more steps enter the epic gate in mobile apps. This section has not yet been verified in a trial project; it should be updated with the results in the first mobile project.

- **Screen test (`SCREEN_CMD`):** All screens are opened with automated UI tests on an emulator or a real device and the main flows are run (example tools: Flutter `integration_test`, Espresso, XCUITest, Maestro). Data entered on screen is verified in the server database with `DB_CHECK_CMD`.
- **Real push (`PUSH_CMD`):** A notification is sent from the server to a test device through the real notification service (FCM, APNs) and receipt by the device is verified. The size limit, receipt while the app is in the background and while it is closed, and key accessibility in the background are tried separately. If it cannot be fully automated, a short manual checklist is recorded as a `[manual]` criterion, answered with `verify.py approve <criterion> yes|no --note "device, OS version, result"`; the verification table then shows the answer and its date.
- Everything that cannot be verified with mocks (notification arrival, background behavior, device-specific permissions) is tested at this gate; only tests with mocks run in the quick layer.

## How to run full QA (no CI/CD, the laptop is the CI server)

0. Each acceptance criterion's ID (`E01-C1`) must also be in the name of the test that proves it (`test_E01_C1_...`; a comment is not enough); tests must produce JUnit XML (`JUNIT_GLOB`, `.devflow/qa.conf`). The script fills the evidence table from this output.
1. The project has a single command: `.devflow/scripts/full_qa.sh`. Commands are defined per project in `.devflow/qa.conf`. Order: setup (`SETUP_CMD` installs the dependencies; the frozen copy is a fresh checkout without them) -> code check -> format -> import cleanup -> build -> unit -> contract -> integration -> regression -> screen tests -> DB verification -> smoke test -> secret scan -> dependency scan.
2. When an epic finishes, freeze the code: `.devflow/scripts/full_qa.sh --freeze <epic>` creates the `epic-<epic>-rc` tag locally (`-rc2`, `-rc3` if run again), opens a separate worktree and starts full QA in that frozen copy. New changes in the main working directory do not disturb the test. Working tree changes must be committed.
3. Full QA runs in the background and writes its report to `docs/logs/qa/<epic>.md` (step, duration, failure summary, result: GREEN or RED). Detailed outputs are in the `.log` files in the same folder.
4. While QA runs, the user can move on to the next epic. The next epic's code changes only in the main directory. Its commits do not block closing this one, as long as each names the issue of the other epic (`#<issue-no>`, which `commit-msg` requires) and that issue is in the plan. A later commit of this epic, or one that names no known issue, makes the evidence stale: run full QA again.
5. When the report is done:
   - GREEN: run `python3 .devflow/scripts/verify.py close <epic>`. The script asks you the manual criteria, audits the evidence and the report; if it passes, the epic becomes `completed` in its file, and the evidence files (`evidence.json`, `verification.md`) are committed with the closing PR. Do not close the epic before the gate passes. Then delete the worktree (`git worktree remove --force ../.qa-worktrees/<project>-<tag>`), keep the tag. Pushing the tag to the remote repository needs user approval. After the epic is merged and closed, clean up temporary branches, worktrees and images with `.devflow/scripts/cleanup.sh` (list, get approval, apply).
   - RED: reopen the epic, add the failures as sub-tasks, make the fixes, run full QA again.

## Smoke test (skeleton)
At the very start of the project, set up a single thin end-to-end flow and run it at the end of every epic. Example: the app opens -> a message is sent -> the server receives it -> it appears on the other device. It must not take minutes. The same line is extended in every epic.

## Trial result (20 iterations, 11 seeded bugs)
Tried on a small example project: 11 of 11 bugs were caught, 0 escaped. 4 were caught in the quick layer (unused import, mock drift, fixed nonce, TTL unit error), 7 at the epic gate. Those caught at the epic gate surfaced 0-4 iterations late. Most of these 7 bugs could have been caught in the quick layer by the cheap tests above; that is why the classification-by-cost rule was added. Details: [Trial results](trial-results.md).

## Definition of done
Write it at the start of every project: "If these N scenarios work, the first release is complete." Perfectionist QA must not stop the project from finishing; if the first-release criteria are green, ship, and leave the rest to later epics.

## Profile to fill in for a new project

Fill in `docs/project-profile.md` (project-owned): risk level, maximum epic duration, critical core, the quick layer, contract test and full QA commands, the smoke test scenario and the definition of done for the first release.

## Working instructions (for Claude)
- When finishing a sub-task, run Layers 1 and 2; if not green, do not say done.
- When finishing an epic, start Layer 3 in the background with the frozen copy flow above, do not wait for the report; give the user the report path.
- If the report is red, summarize the cause and propose fix sub-tasks.
- Do not write the verification table and evidence.json by hand; `verify.py` produces them. Never answer yes to a manual criterion without getting the answer from the user.
- Do not run Layer 3 tests per sub-task unless the user explicitly asks.
