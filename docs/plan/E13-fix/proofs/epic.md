# E13 fix: proof

Written by `devflow epic verify` on 2026-12-23. It is never edited by hand.

Fingerprint: b5fcfb39839470d8a405493222330063b3cd2c7f

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E13-T01-C1 | `devflow fix start <topic>` takes the next free epic ID from the plan on `develop`, cuts `hotfix/E<ID>-<topic>` from `main`, writes `epic.md` and `tasks.md` frames, and adds the epic to `plan.md` on that branch in a release of its own, the next patch version after the last tag. | core::fix::tests::e13_t01_c1_the_hotfix_is_a_release_of_its_own_before_the_change_log<br>fix::e13_t01_c1_a_hotfix_is_cut_from_main_with_the_next_id_and_its_own_release | green |
| E13-T01-C2 | It works while another epic is open, which stays as it is, and refuses a second fix epic while one is open, a topic that is not a plain word, and a project without a tag or without `main`. | fix::e13_t01_c2_it_refuses_a_bad_topic_no_tag_and_no_main<br>fix::e13_t01_c2_it_works_beside_an_open_epic_and_refuses_a_second_fix | green |
| E13-T02-C1 | `devflow fix start <topic> --release <version>` cuts the fix branch from `release/<version>` and writes one task for each failed check of the proof that `devflow release verify` wrote, with the epic in the release it fixes. | core::fix::tests::e13_t02_c1_a_release_fix_joins_its_release_and_a_task_is_made_for_each_failure<br>fix::e13_t02_c1_a_release_fix_is_cut_from_the_release_with_a_task_for_each_failure | green |
| E13-T02-C2 | It refuses a release with no release branch, with no proof, or with a proof that is green. | fix::e13_t02_c2_it_refuses_no_release_branch_no_proof_and_a_green_proof | green |
| E13-T03-C1 | `devflow fix verify` runs the task-level checks on the fix branch, runs the tests of the criteria, and writes the proof of the epic; a red check or a criterion without a test is named. | fix::e13_t03_c1_the_checks_of_a_task_and_every_criterion_run_and_the_proof_is_written | green |
| E13-T03-C2 | `devflow epic review` works on a fix branch and the proof and the review are for the same code; there is no medium QA and no acceptance step for a fix epic. | fix::e13_t03_c2_the_review_works_on_a_fix_branch_for_the_code_of_the_proof | green |
| E13-T04-C1 | `devflow fix ship <version>` for a hotfix refuses without the review, a green proof, a version that is the next patch after the last tag, and a green full QA for exactly this code; the answer of the developer in a terminal of their own is required. | fix::e13_t04_c1_a_hotfix_ships_only_with_review_proof_version_qa_and_the_developer | green |
| E13-T04-C2 | It writes the release notes as one commit by devflow, opens the pull request into `main` and merges it with a merge commit, sets the tag, builds the packages and publishes the release, as `release ship` does. | fix::e13_t04_c2_a_hotfix_is_merged_into_main_tagged_and_published | green |
| E13-T05-C1 | `devflow fix ship` for a release fix refuses without the review and a green proof, opens the pull request into `release/<version>` and merges it with a squash after the answer of the developer in a terminal of their own. | fix::e13_t05_c1_a_release_fix_needs_proof_and_review_and_is_squashed_into_the_release | green |
| E13-T05-C2 | After the merge it writes `completed` for the epic, closes its issue, deletes the fix branch, and says that `devflow release verify` runs again on the release branch. | fix::e13_t05_c2_after_the_merge_the_epic_is_completed_its_issue_closed_and_its_branch_gone | green |
| E13-T06-C1 | `devflow fix finish` for a hotfix runs the checks of a task on the merge into `develop`, writes `completed` on the fix branch, opens the pull request into `develop`, merges it with a merge commit and closes the issue with that merge. | core::fix::tests::e13_t06_c1_the_block_of_a_hotfix_is_taken_into_another_plan<br>fix::e13_t06_c1_finish_merges_the_hotfix_into_develop_by_pull_request_and_closes_the_issue<br>fix::e13_t06_c1_a_plan_that_changed_on_both_sides_is_brought_together | green |
| E13-T06-C2 | It deletes the fix branch locally and on the remote only after both pull requests are merged, keeps the tag, and does not call the fix finished before. | fix::e13_t06_c2_the_branches_go_after_the_merge_the_tag_stays_and_an_unshipped_hotfix_is_refused | green |
| E13-T07-C1 | `devflow status` shows an open fix epic beside the open epic, and the agent may run `fix start` and `fix verify`, while `fix ship` and `fix finish` are the developer's. | core::steps::tests::e13_t07_c1_the_agent_opens_and_verifies_a_fix_but_ships_and_finishes_it_only_with_the_developer<br>fix::e13_t07_c1_status_shows_the_fix_epic_beside_the_open_epic | green |
| E13-T07-C2 | The hooks apply to a fix branch as to an epic branch: messages start with its epic ID, a push needs the checks, and the open epic is not mistaken for the fix epic. | fix::e13_t07_c2_the_hooks_treat_a_fix_branch_as_an_epic_branch | green |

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

1. `git switch epic/E13-fix`; the code has the fingerprint b5fcfb39839470d8a405493222330063b3cd2c7f.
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
- coverage of the changed code: the tests reach 4542 of 5138 lines of the changed code, and the threshold is 80%

The review of the epic is not complete: the epic has no review, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-23.

Accepted code: b5fcfb39839470d8a405493222330063b3cd2c7f
