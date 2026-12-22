# E08 epic-close: proof

Written by `devflow epic verify` on 2026-12-22. It is never edited by hand.

Fingerprint: 13877858b9fe048b548318e9271a1a5c104a45ec

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E08-T01-C1 | `devflow epic review` shows what the review has to read: the changes of the epic against `develop`, the criteria, the out-of-scope list and the coding standards. | epic_review::e08_t01_c1_the_review_shows_what_to_read | green |
| E08-T01-C2 | `devflow epic review clean` and `devflow epic review finding open\|fixed\|debt <what>` record the result in `proofs/epic.md` for the fingerprint of the code; a debt is added to `docs/plan/debts.md`. | formats::review::tests::e08_t01_c2_the_review_of_an_epic_is_read_like_the_one_of_a_task<br>epic_review::e08_t01_c2_a_clean_review_and_the_findings_are_recorded_for_the_code<br>epic_review::e08_t01_c2_a_review_that_was_changed_by_hand_is_not_extended | green |
| E08-T01-C3 | A review recorded for older code is out of date, and the epic does not close with it. | core::review::tests::e08_t01_c3_the_words_of_the_problem_name_the_epic_review<br>epic_review::e08_t01_c3_a_review_of_older_code_is_out_of_date | green |
| E08-T01-C4 | The gate before it stops while a task or a cleanup is open, and names it. | epic_review::e08_t01_c4_the_review_waits_for_the_last_task_and_the_cleanup | green |
| E08-T02-C1 | `devflow epic verify` runs every check command and the tests of all task criteria on a frozen copy of the epic branch, and a failed check is named. | epic_verify::e08_t02_c1_every_check_runs_on_a_frozen_copy_and_a_failure_is_named<br>epic_verify::e08_t02_c1_the_tests_of_every_criterion_run_again_on_the_final_code | green |
| E08-T02-C2 | Every `[epic]` criterion must have turned green, and the coverage threshold holds on the code the epic changed. | core::coverage::tests::e08_t02_c2_only_the_changed_files_count<br>core::coverage::tests::e08_t02_c2_the_threshold_is_a_floor<br>epic_verify::e08_t02_c2_an_epic_criterion_must_turn_green<br>epic_verify::e08_t02_c2_the_coverage_of_the_changed_code_must_reach_the_threshold | green |
| E08-T02-C3 | `proofs/epic.md` lists every criterion with its result and carries the fingerprint, and a demo part that says how to start it and what was tried. | epic_verify::e08_t02_c3_the_proof_has_the_fingerprint_and_a_demo_to_follow | green |
| E08-T02-C4 | A red result names the failures so they can become tasks of the epic. | epic_verify::e08_t02_c4_only_committed_code_of_a_finished_epic_is_verified | green |
| E08-T03-C1 | The `[manual]` criteria that are still open are asked, and only the developer answers them. | formats::proof::tests::e08_t03_c1_the_proof_of_an_epic_knows_its_result_its_open_rows_and_its_acceptance<br>epic_accept::e08_t03_c1_a_manual_criterion_that_the_developer_answered_is_not_asked_again<br>epic_accept::e08_t03_c1_a_manual_criterion_that_is_still_open_is_asked | green |
| E08-T03-C2 | `devflow epic accept` is the developer's step: a command of the agent is refused, and without a terminal that asks nothing changes. | epic_accept::e08_t03_c2_only_the_developer_in_a_terminal_accepts | green |
| E08-T03-C3 | It refuses an epic without a current review or without a green verify, and the acceptance is recorded for the fingerprint. | epic_accept::e08_t03_c3_new_code_takes_the_acceptance_away<br>epic_accept::e08_t03_c3_an_epic_without_a_current_review_or_a_green_proof_is_not_accepted | green |
| E08-T04-C1 | `devflow epic close` stops when the proof or the acceptance does not match the code, and names what to run again. | epic_close::e08_t04_c1_the_epic_closes_only_for_the_code_that_was_reviewed_verified_and_accepted | green |
| E08-T04-C2 | It takes the current `develop` in; when that brings code, review, verify and acceptance are asked again. | epic_close::e08_t04_c2_develop_is_taken_in_and_code_that_it_brings_asks_for_the_steps_again | green |
| E08-T04-C3 | It sets the epic to `completed` in `plan.md` as the last commit, touching only the plan folder. | epic_close::e08_t04_c3_the_status_is_the_last_commit_of_the_epic_and_touches_only_the_plan | green |
| E08-T04-C4 | It merges into `develop` with a merge commit, by pull request with GitHub and locally without, closes the epic issue and cleans up the branch. | epic_close::e08_t04_c4_without_github_the_merge_is_made_here_as_a_merge_commit<br>epic_close::e08_t04_c4_with_github_a_pull_request_is_merged_with_a_merge_commit_and_the_issue_closes | green |
| E08-T04-C5 | `devflow status` reports an epic that says `completed` without a merge. | epic_close::e08_t04_c5_an_epic_that_says_completed_without_its_merge_is_reported_and_goes_on | green |
| E08-T05-C1 | `devflow epic cancel` shows the merged tasks, the open tasks, the branches and the issues. | epic_cancel::e08_t05_c1_the_cancel_shows_what_exists_and_changes_nothing | green |
| E08-T05-C2 | When merged work should stay, the remaining tasks are cancelled with `devflow epic update` and the epic closes the normal way with the smaller scope. | epic_cancel::e08_t05_c2_merged_work_that_should_stay_points_to_the_smaller_scope | green |
| E08-T05-C3 | A cancellation is the developer's step and is recorded in `plan.md` and in the change log. | core::steps::tests::e08_t05_c3_only_the_approved_cancellation_is_the_developers<br>epic_cancel::e08_t05_c3_an_epic_is_cancelled_on_its_own_branch<br>epic_cancel::e08_t05_c3_the_cancellation_is_recorded_in_the_plan_the_tasks_and_the_change_log<br>epic_cancel::e08_t05_c3_with_github_the_open_issues_are_closed_as_not_planned | green |

## Checks

| Check | Result |
|---|---|
| format | passed |
| lint | passed |
| unused_imports | passed |
| compile | passed |
| build | passed |
| tests | passed |
| architecture | passed |
| functional | passed |
| screen | not applicable: a command-line tool has no screens |
| end_to_end | passed |
| coverage | passed |
| dependency_scan | not applicable: there are no dependencies, and a test keeps it so |

## Result

verified

## Demo

How to start it, on a clean copy of the epic:

1. `git switch epic/E08-epic-close`; the code has the fingerprint 13877858b9fe048b548318e9271a1a5c104a45ec.
2. Build it: `cargo build --release`
3. Run the whole suite: `cargo test`

What was tried, for each criterion that shows the epic as a whole:

- no criterion is marked `[epic]`; every criterion of the tasks ran again above.

What came out:

- format: passed
- lint: passed
- unused_imports: passed
- compile: passed
- build: passed
- tests: passed
- architecture: passed
- functional: passed
- screen: not applicable: a command-line tool has no screens
- end_to_end: passed
- coverage: passed
- dependency_scan: not applicable: there are no dependencies, and a test keeps it so
- coverage of the changed code: the tests reach 4326 of 4680 lines of the changed code, and the threshold is 80%

The review of the epic is complete for this code.

## Acceptance

Accepted by the developer on 2026-12-22.

Accepted code: 13877858b9fe048b548318e9271a1a5c104a45ec
