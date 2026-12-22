# E12 debts: proof

Written by `devflow epic verify` on 2026-12-22. It is never edited by hand.

Fingerprint: 640b9ed0216bd5f2550e5a83c86be90b46789e2c

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E12-T01-C1 | `devflow sync push` closes the GitHub issue of a completed task that is still open there, whatever its `pr:` says: `pending (local …)`, `local (…)` or a pull request. | cli::sync::push::tests::e12_t01_c1_the_commit_of_each_form_of_pr_is_found<br>sync_push::e12_t01_c1_the_issue_of_a_completed_task_is_closed_whatever_its_pr_says | green |
| E12-T01-C2 | An issue that is closed already is left alone, and the issue of a task that is not completed stays open. | sync_push::e12_t01_c2_a_closed_issue_and_a_task_under_way_are_left_alone | green |
| E12-T01-C3 | After it, `devflow sync status` says that the plan and GitHub agree, also for the tasks whose issues the same push opened. | sync_push::e12_t01_c3_after_the_push_the_plan_and_github_agree | green |
| E12-T02-C1 | A background run of `epic verify` writes the fingerprint of the code it ran on into its result. | epic_verify::e12_t02_c1_a_run_writes_the_fingerprint_of_its_code_into_its_result | green |
| E12-T02-C2 | `devflow status` says that the last run is for the code of now, or that it is for older code and the verify has to run again. | epic_verify::e12_t02_c2_the_status_says_whether_the_last_run_is_for_the_code_of_now | green |
| E12-T02-C3 | A result for older code is never called a proof that is written and ready to commit. | epic_verify::e12_t02_c3_a_result_for_older_code_is_never_called_a_proof_to_commit | green |
| E12-T03-C1 | With a remote, `devflow epic cancel --approved` pushes the `docs/` branch to it before it deletes any branch on the remote. | epic_cancel::e12_t03_c1_the_docs_branch_is_pushed_before_any_branch_on_the_remote_is_deleted | green |
| E12-T03-C2 | When that push fails, no branch is deleted here or on the remote, the reason is named, and the report says what to do by hand. | epic_cancel::e12_t03_c2_a_push_that_fails_keeps_every_branch_and_says_what_to_do_by_hand | green |
| E12-T03-C3 | Without a remote the branches are deleted here as before. | epic_cancel::e12_t03_c3_without_a_remote_the_branches_are_deleted_here_as_before | green |
| E12-T03-C4 [manual] | The developer saw `scripts/test-macos.sh` and `scripts/test-linux.sh` green on the final code of the epic. |  | yes |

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

1. `git switch epic/E12-debts`; the code has the fingerprint 640b9ed0216bd5f2550e5a83c86be90b46789e2c.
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
- coverage of the changed code: the tests reach 872 of 999 lines of the changed code, and the threshold is 80%

The review of the epic is complete for this code.

## Acceptance

Accepted by the developer on 2026-12-22.

Accepted code: 640b9ed0216bd5f2550e5a83c86be90b46789e2c
