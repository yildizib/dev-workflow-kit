# E14 loose-ends: proof

Written by `devflow epic verify` on 2026-12-22. It is never edited by hand.

Fingerprint: ea6f85fe7e081431dbb8a5d77600983c21500372

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E14-T01-C1 | After `scripts/test-macos.sh` has run, its tmux socket file and its other temporary files are gone, whether the checks passed or failed. | platform_tests::e14_t01_c1_the_macos_script_leaves_no_socket_file_whether_the_checks_pass_or_fail | green |
| E14-T01-C2 | A test or a check of the script itself fails when a file of the run stays behind. | platform_tests::e14_t01_c2_a_socket_file_that_stays_behind_is_seen_by_the_test | green |
| E14-T02-C1 [manual] | With `devflow setup claude` run in this project, a real session of Claude Code is denied a write on `CLAUDE.md` and `git push origin develop:main`. |  | yes |
| E14-T02-C2 | The sentence in section 10 of the product document that says Claude Code is the first agent supported, and the other places that say it, name Claude Code, Codex and OpenCode as adapters. | init_agents::e14_t02_c2_the_product_document_names_the_three_adapters_and_not_one_first_agent | green |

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

1. `git switch epic/E14-loose-ends`; the code has the fingerprint ea6f85fe7e081431dbb8a5d77600983c21500372.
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
- coverage of the changed code: the report names none of the changed files, so there is nothing to reach

The review of the epic is not complete: the epic has no review, and this project demands one. `devflow epic review` shows what to read.

## Acceptance

Accepted by the developer on 2026-12-22.

Accepted code: ea6f85fe7e081431dbb8a5d77600983c21500372
