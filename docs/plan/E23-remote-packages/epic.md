# E23 remote-packages

Status: accepted (2026-12-23)

Issue: github#362

Goal: At `release ship` the developer chooses whether the packages are built here or on the host of the code, and a release counts as shipped only with its checked packages.

Out of scope: signing the packages; building other targets than `macos_arm64` and `linux_x64`

## Epic criteria

- At `release ship` the developer chooses to build the packages here or on the host of the code; on the host, devflow waits for the run and stops when it fails or when a package is missing.
- A package that cannot be built leaves no tag without a release, and a release is never published twice.
- The version check in `release ship` and in `fix ship` has tests of its own, driven through a terminal of the test.
- The wait for a run of the host is part of the contract of E22, and the core still names no host.

## Decisions

- `local` stays as it is (Docker, OrbStack); `remote` is the adapter of the host. For GitHub it is a workflow `.github/workflows/release.yml` that the tag and a manual run with the tag as input start.
- The workflow file comes from the adapter, and `init` and `migrate kit` write it through the contract; the core names no `.github`.
- The ship writes the packages before it pushes the tag when they are built here, and after it when the host builds them; a failed run leaves the tag and the same command goes on.
- Only a real run on GitHub can prove the workflow; the tests prove the file, the calls and the waiting with a stand-in `gh`. The first real release is the first real test, a debt that stays recorded.
- The closing of an epic when the host did not answer gets a clear next step; the cause of the one that did not open a pull request for E22 is looked for in T01.

## Change log
