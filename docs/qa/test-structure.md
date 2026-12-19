# Test structure: layers, scenarios, speed and coverage

This guideline works together with the [General QA standard](general-qa-standard.md) and [Epic QA Gate](../../skills/epic-qa-gate/SKILL.md). They answer *when*; this guideline answers *which tests and how many*.

## 1. Layers (pyramid)

Many fast, small tests at the bottom; few slow, large tests at the top.

| Layer | Tests | When it runs |
|---|---|---|
| Every change | format, build (changed module), unused imports, unit tests, small integrations (two parts together, e.g. app and database), tests with mocks | On every change, seconds |
| Sub-task gate | contract test (do client and server speak the same thing) + tests of affected places | When a sub-task is finished |
| Epic gate (full QA) | the epic's tagged scenarios, small smoke set, full integration, screen tests, coverage threshold, scan steps | When an epic is finished, in the background on a frozen copy |
| Pre-release | full end-to-end set, real external services (such as push) once | On the `release/<version>` branch |

**Rule:** If a bug is caught in an upper layer, add a small test that catches the same bug in a lower layer. This way bugs are caught in an ever cheaper layer over time. Placement-by-cost rule: [general QA standard, section 4](general-qa-standard.md).

## 2. Scenarios (behavior-focused tests)

Main flows are written as a scenario from the user's point of view, start to finish ("Given this state, when I do this, then this happens"). No tool is required: you can use something like Cucumber/Gherkin, but for small and medium projects plain test names are enough and much cheaper to maintain.

- **Which flows:** the ones most expensive when wrong: money, security, the main user journey. For small and medium projects a total of **3-5 scenarios**. Adjust to risk (many for encrypted messaging, almost none for a notes app).
- **Tied to an acceptance criterion:** each scenario carries a criterion ID (`E03-C1`). Example test name: `test_E03_C1_logged_in_user_sends_message_and_other_side_sees_it`. The script links the scenario to its criterion by this ID ([planning guideline](../workflow/planning-and-tracking.md)).
- **In the user's language:** what the user does, not a screen, function or class name.
- **One thing proves:** Do not write long adventures; one scenario proves one behavior.
- **The happy path is not enough:** At least one failure scenario for every critical flow (wrong password, network loss, expired key).
- Consider a heavy tool only when the number of scenarios grows and plain names no longer suffice. The ID tag and evidence table stay the same.

## 3. Speed: end-to-end without slowing down

End-to-end tests are slow and sometimes break for no reason; keep their number low and do not let them block the development flow (they already run at the end of an epic, in the background).

- **A targeted set instead of the full set per epic:** The epic's tagged scenarios (filtered with the `$EPIC` environment variable) and the small smoke set run. The full end-to-end set only before release.
- **Run in parallel** (with the tool's parallel option) and if needed **stop at first failure**: `FAIL_FAST=1` in `scripts/qa.conf`. The report comes out immediately, the rest is not awaited.
- **Fake external dependencies:** Services such as push notifications, payments and email are normally tested with a fake/stub service; the real one is tried once, before release. This is the biggest time saver.
- **Keep containers ready:** Do not set up from scratch on every run; use ready images and a pre-warmed environment. Temporary images are deleted in the [cleanup step](../workflow/git-workflow.md) when the work is done.

## 4. Coverage threshold

Coverage shows that code was executed, not that it was tested correctly; it can be inflated with empty tests. So it is **an extra gate, not a substitute for evidence.** Evidence is still the tests carrying IDs.

- **80% on changed and newly written code** (not the whole project; if you force it on old code it is red on day one and the gate becomes meaningless). Example tools: `diff-cover` (Python/general), `jacoco` + `diff-cover`, local methods without Codecov.
- **90% on the critical core** (encryption, payment calculation, authorization; [general QA standard, section 5](general-qa-standard.md)).
- The threshold is defined with `COVERAGE_CMD` in `scripts/qa.conf`; the command must exit non-zero when below the threshold (e.g. `pytest --cov --cov-fail-under=80`, `diff-cover coverage.xml --fail-under=80`). It runs as the `coverage` step in full QA; if red, the report is red.
- The assistant must not write meaningless tests to pass the threshold; that is a violation. In self-review, check that new tests really verify behavior.

## 5. Instructions for Claude

- For new behavior, first write a test in a lower layer (unit, small integration); if it is a main flow, add a scenario with an ID.
- Write at least one failure scenario for every critical flow.
- Add the lower-layer counterpart test of a bug found in an upper layer.
- Do not write meaningless tests for coverage; if below the threshold, test the missing behavior.
- Do not run end-to-end tests per sub-task; leave them to the epic gate and pre-release.
