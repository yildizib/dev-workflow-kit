# E10 update-and-migrate: proof

Written by `devflow epic verify` on 2026-12-23. It is never edited by hand.

Fingerprint: 2d7ac108f0e41d3b69cbc998093b9a1efaf7a2a7

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E10-T01-C1 | `devflow update` finds the newest release, fetches the package of this platform and its checksum, checks it, and replaces the program of the devflow home with it; it then says the old and the new version. It needs no project and changes none. | core::update::tests::e10_t01_c1_the_platforms_with_a_package_and_the_name_of_it<br>core::update::tests::e10_t01_c1_the_version_is_read_from_the_address_of_the_release<br>update::e10_t01_c1_update_brings_the_newest_release_and_changes_no_project | green |
| E10-T01-C2 | It says the program is the newest already, and changes nothing, when the release is not newer than the running version. | core::update::tests::e10_t01_c2_a_version_is_newer_only_when_a_number_is_higher<br>update::e10_t01_c2_a_release_that_is_not_newer_changes_nothing | green |
| E10-T01-C3 | A checksum that does not match, a missing package, a release that cannot be found and a program that does not run from a devflow home each stop it with a message that names the cause, and the installed program stays as it was. | update::e10_t01_c3_a_bad_checksum_a_missing_package_and_a_program_outside_the_home_change_nothing | green |
| E10-T02-C1 | `devflow migrate kit` on a project with a clean working copy cuts `kit/devflow-update` from `develop`, renews the program copy, the git hooks, `.devflow/version`, the hooks and guide of each agent tool that the project uses, and the devflow part of `AGENTS.md` and of `.gitignore`, commits that, and names the pull request into `develop` for the developer. | migrate_kit::e10_t02_c1_the_kit_is_renewed_in_one_commit_on_a_branch_of_its_own | green |
| E10-T02-C2 | The plan, everything under `docs/`, `.devflow/config.yml`, the rights and the project part of `AGENTS.md` are the same before and after; a project whose kit is current says so and makes no branch. | migrate_kit::e10_t02_c2_what_belongs_to_the_project_is_kept_and_a_current_kit_makes_no_branch | green |
| E10-T02-C3 | It refuses a project without devflow (and names `init` or `migrate all`), a project that a newer devflow wrote (and names `update`), a working copy with changes, and a branch of an earlier migration that exists still. | migrate_kit::e10_t02_c3_a_project_without_devflow_a_newer_one_changes_and_an_old_branch_are_refused | green |
| E10-T03-C1 | `devflow migrate all` without `--apply` changes nothing, and lists the obstacles first (a branch with a name the plan does not use and whether it has an open pull request, a missing `develop`, changes that are not committed), then each file of an older layout (the plan files, `scripts/`, `plan/` and `logs/` in the root, the kit under `docs/`, `.devflow/qa.conf`) with where it would go. | core::migrate::tests::e10_t03_c1_a_file_whose_new_place_is_taken_is_a_clash<br>core::migrate::tests::e10_t03_c1_a_survey_finds_plans_old_kit_parts_and_the_folders_of_an_older_layout<br>core::migrate::tests::e10_t03_c1_the_branches_that_devflow_uses_are_known<br>migrate_all::e10_t03_c1_changes_that_are_not_committed_are_an_obstacle<br>migrate_all::e10_t03_c1_the_preview_lists_obstacles_old_plans_and_what_would_move_and_changes_nothing | green |
| E10-T03-C2 | It refuses a project that has devflow already (and names `migrate kit`) and a project without a repository, and on a project with no plan or old layout it says there is nothing to bring. | migrate_all::e10_t03_c2_a_project_with_devflow_no_repository_and_nothing_to_bring_are_refused | green |
| E10-T04-C1 | `devflow migrate all --apply` asks the developer, and only after `yes` writes: the kit through a `kit/` branch as `migrate kit` does, and the moved files of the older layout through a `docs/` branch with `git mv`, so their history stays. | migrate_all::e10_t04_c1_it_writes_only_after_yes_through_a_kit_branch_and_a_branch_for_the_moves | green |
| E10-T04-C2 | An old plan file, a branch with an open pull request and every project file that the survey did not name are not deleted, overwritten or renamed; a plan file gets the line that says it is kept as history only when the developer agrees to that line. | migrate_all::e10_t04_c2_nothing_is_deleted_overwritten_or_renamed_and_the_history_line_needs_a_yes | green |
| E10-T04-C3 | When the move fails, the branches are taken back and the project is as it was; when it works, `devflow setup check` is the next step it names, and the conversion of the plan is left to the agent with the rules of `docs/commands.md`. | migrate_all::e10_t04_c3_a_failure_takes_the_branches_back | green |
| E10-T05-C1 | The test of `update` run inside a project passes under the measurement of coverage, because the program it starts writes its coverage profile where the measurement says, not into the project. | update::e10_t05_c1_update_in_a_project_leaves_no_file_there_also_under_a_measurement_of_coverage | green |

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

1. `git switch epic/E10-update-and-migrate`; the code has the fingerprint 2d7ac108f0e41d3b69cbc998093b9a1efaf7a2a7.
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
- coverage of the changed code: the tests reach 2371 of 2644 lines of the changed code, and the threshold is 80%

The review of the epic is not complete: the epic has no review, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-23.

Accepted code: 2d7ac108f0e41d3b69cbc998093b9a1efaf7a2a7
