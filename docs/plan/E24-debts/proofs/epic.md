# E24 debts: proof

Written by `devflow epic verify` on 2026-12-23. It is never edited by hand.

Fingerprint: a0932d48b8c5063c57bb269ea08b04d368393da4

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E24-T01-C1 | The hook of a tool blocks a shell command of an agent that sets `DEVFLOW_COMMIT`, written inline (`DEVFLOW_COMMIT=1 git commit`), with `export` or with `env`, and names the reason. | core::steps::tests::e24_t01_c1_an_agent_cannot_set_the_mark_of_a_commit_of_devflow | green |
| E24-T01-C2 | A command without the variable, and a commit that devflow makes itself, are not blocked. | core::steps::tests::e24_t01_c2_a_command_that_only_names_the_variable_is_not_blocked | green |
| E24-T02-C1 | Each adapter names the files of its tool that `.gitignore` must hold, and `src/core/kit/gitignore` names none of them. | adapters::agents::tests::e24_t02_c1_every_adapter_names_the_files_of_its_tool_and_the_kit_names_none | green |
| E24-T02-C2 | `init` and `migrate kit` write the same `.gitignore` block as before, made of the lines of every adapter, and the test of the own kit passes. | adapters::agents::tests::e24_t02_c2_the_block_of_the_adapters_is_the_one_that_the_kit_had | green |
| E24-T02-C3 | An architecture test fails when the kit names a file of an agent tool. | agent_names::e24_t02_c3_the_kit_names_no_file_of_an_agent_tool | green |
| E24-T03-C1 | An agent commit whose tag `AI-<vendor>-<model>` does not end in the recorded model is refused, and the message names both. | core::message::tests::e24_t03_c1_a_tag_that_does_not_end_in_the_recorded_model_is_refused<br>hook_message::e24_t03_c1_a_tag_that_is_not_the_recorded_model_is_refused_and_names_both | green |
| E24-T03-C2 | After a change of the model the recorded model is the new one, and a commit with the old tag is refused. | hook_message::e24_t03_c2_after_the_model_changed_the_old_tag_is_refused | green |
| E24-T03-C3 | Without a record for the session the commit goes on as before, and a commit of the developer is not looked at. | core::message::tests::e24_t03_c3_without_a_record_or_a_tag_this_rule_asks_nothing<br>hook_message::e24_t03_c3_without_a_record_or_for_the_developer_the_tag_is_not_compared | green |
| E24-T04-C1 | The notes of a release list each completed release-fix epic with its goal and its criteria, after the epics of the plan. | core::release::tests::e24_t04_c1_a_release_fix_is_added_to_the_end_of_the_notes_once<br>fix::e24_t04_c1_a_release_fix_is_named_in_the_notes_of_its_release | green |
| E24-T04-C2 | A release without a release-fix epic gets the same notes as before. | core::release::tests::e24_t04_c2_the_notes_of_a_release_without_a_fix_are_as_before | green |
| E24-T05-C1 | Without a version, `install.sh` takes the newest release that holds the package of this platform, and skips a newer release that has none; with a version it behaves as before. A test runs it against a local stand-in of the releases. | install::e24_t05_c1_without_a_version_the_newest_release_with_a_package_for_the_platform_is_taken | green |
| E24-T05-C2 [manual] | The developer confirms that the page fetches `install.sh` from `main`, that the change reaches users with release 0.3.0, and that nothing is sent to `gh-pages`. |  | yes |
| E24-T06-C1 | The records of E12 (the byte slice in `status`) and E13 (the plan of a hotfix that changed on both sides) end in `(paid: <what proves it>)`, and the records that T01 to T05 pay do the same. | debts::e24_t06_c1_the_records_that_are_paid_end_in_what_proves_it | green |
| E24-T06-C2 | The doubled record of E16 about the lines of the agent tools in `.gitignore` is one record. | debts::e24_t06_c2_the_gitignore_debt_of_the_agent_tools_is_one_record | green |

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

1. `git switch epic/E24-debts`; the code has the fingerprint a0932d48b8c5063c57bb269ea08b04d368393da4.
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
- coverage of the changed code: the tests reach 3379 of 3733 lines of the changed code, and the threshold is 80%

The review of the epic is not complete: the epic has no review, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-23.

Accepted code: a0932d48b8c5063c57bb269ea08b04d368393da4
