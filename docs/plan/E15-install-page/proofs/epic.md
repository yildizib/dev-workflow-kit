# E15 install-page: proof

Written by `devflow epic verify` on 2026-12-23. It is never edited by hand.

Fingerprint: 096be448e95e95535ebf4208f0a5d5b06d928d3d

## Criteria

| Criterion | What it shows | Tests | Result |
|---|---|---|---|
| E15-T01-C1 | `.devflow/config.yml` has a `package:` with the name `devflow`, the file `target/release/devflow` and a build command for `macos_arm64` and `linux_x64`; `devflow setup check` reports it complete. | release::e15_t01_c1_devflow_describes_its_own_package_for_both_platforms | green |
| E15-T01-C2 | `devflow release package` on a project with this description writes `devflow-<version>-<target>.tar.gz` and its `.sha256`, and the archive holds the single file `devflow` at its root. | release::e15_t01_c2_the_archive_of_a_package_holds_the_single_file_devflow_at_its_root | green |
| E15-T02-C1 | On macOS arm64 and Linux x64 the script takes the package of the platform and its `.sha256` from the release, checks them, unpacks `devflow` into `~/.devflow/bin`, links it into `~/.local/bin`, and says so; running it again replaces the program and does not fail. | install::e15_t02_c1_the_package_of_the_platform_is_checked_unpacked_and_linked | green |
| E15-T02-C2 | A package whose checksum does not match, a missing package, and a platform that is not supported (another system or another processor) each stop the script with a message that names the cause, and leave `~/.devflow` and `~/.local/bin` as they were. | install::e15_t02_c2_a_bad_checksum_a_missing_package_and_an_unknown_platform_change_nothing | green |
| E15-T02-C3 | When `~/.local/bin` is not on the `PATH` the script says what to add and changes no file of the shell; on macOS it removes the quarantine mark from the program when there is one. | install::e15_t02_c3_the_path_is_told_about_the_profile_is_left_alone_and_the_mark_goes_on_a_mac | green |
| E15-T03-C1 | `README.md` has an Install part with the `curl -fsSL ... \| sh` line for `install.sh` on `main` and the two platforms, below the part that says what devflow is and solves and above the part on how it works; its status note is right for 0.2.0. | install::e15_t03_c1_the_readme_has_the_install_part_below_what_devflow_solves_and_a_status_that_is_right | green |
| E15-T03-C2 [manual] | The page of `gh-pages` keeps its design and has an Install part below "Why it exists" (the same line, a copy button, the two platforms, in English and in Turkish) with an Install entry in the menu, and its status part is right for 0.2.0; the developer has seen the page and agrees that it goes onto `gh-pages`, which nothing changed before. |  | yes |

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

1. `git switch epic/E15-install-page`; the code has the fingerprint 096be448e95e95535ebf4208f0a5d5b06d928d3d.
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

Accepted by the developer on 2026-12-23.

Accepted code: 096be448e95e95535ebf4208f0a5d5b06d928d3d
