# E09 release: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E09-T01-C2 [epic]: ..., and one
that no test can prove E09-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E09-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->
## T01 check-and-start
status: completed | issue: github#263 | branch: feature/E09-T01-check-and-start | pr: #264 (0c8b96b) | depends: none
Goal: A release can be checked for readiness and cut from `develop`.
- [x] E09-T01-C1: `devflow release check [<version>]` lists every epic of the release that is not completed and merged into `develop`, refuses a release with an empty must-have list, and prints the must-have list for the developer to read; it exits 0 only when no epic is left and the list is not empty.
- [x] E09-T01-C2: `devflow release start <version>` cuts `release/<version>` from `develop` when the check is clean, and refuses a version that is not higher than the last tag, a version that is not well formed, or a release that is not ready.
Out of scope: the notes, the QA, the tag
Documents: docs/commands.md (`release`)
## T02 release-notes
status: completed | issue: github#265 | branch: feature/E09-T02-release-notes | pr: #266 (e427279) | depends: T01
Goal: The release notes are made from the closed epics and committed on the release branch.
- [x] E09-T02-C1: `devflow release start` writes the notes of the release from the goal and the criteria of each closed epic, and commits them on the release branch with a message that names the version.
- [x] E09-T02-C2: The release branch accepts no other direct commit than the one that devflow writes; a hook refuses any other.
Out of scope: the version file of the project (it belongs to the project)
Documents: docs/commands.md (`release`)
## T03 release-verify
status: completed | issue: github#267 | branch: feature/E09-T03-release-verify | pr: #268 (45ebe95) | depends: T02
Goal: The full QA runs on the release branch and leaves a proof for its fingerprint.
- [x] E09-T03-C1: `devflow release verify` runs every check of the project, narrowed to nothing, on the release branch, and writes a proof for the fingerprint of that code.
- [x] E09-T03-C2: The secret scan of the same run covers the whole history of the release branch, not only the changes.
- [x] E09-T03-C3: A failed check names itself, and the proof says that the QA is not green.
Out of scope: the fix epic for the findings (E13)
Documents: docs/commands.md (`release`)
## T04 packages
status: completed | issue: github#269 | branch: feature/E09-T04-packages | pr: #270 (bc9537a) | depends: T01
Goal: The packages of a release are built from the tag in a clean copy, with their checksums.
- [x] E09-T04-C1: The packages for macOS on Apple Silicon and Linux x64 are described under `package:` in `.devflow/config.yml`, and `devflow setup check` reports a description that is missing or not understood.
- [x] E09-T04-C2: A package is built from the tag in a clean copy, holds only compiled files and no source, and has a checksum file; nothing of it is committed to git.
Out of scope: publishing the packages (T05)
Documents: docs/commands.md (`release`), .devflow/config.yml (no change: this project ships no compiled files yet; the `package:` part is described in docs/commands.md)
## T05 ship
status: completed | issue: github#271 | branch: feature/E09-T05-ship | pr: #272 (50660f5) | depends: T03, T04
Goal: A verified release reaches `main`, is tagged and is published with its notes and packages.
- [x] E09-T05-C1: `devflow release ship` refuses without a green full QA for exactly this fingerprint, and without the answer of the developer in a terminal of their own.
- [x] E09-T05-C2: `ship` opens the pull request from the release branch into `main`, merges it with a merge commit, sets the tag `v<version>` on that merge commit, and publishes the release with its notes and its packages.
Out of scope: pages, the way back into `develop`
Documents: docs/commands.md (`release`)
## T06 finish
status: completed | issue: github#273 | branch: feature/E09-T06-finish | pr: #274 (6b00efd) | depends: T05
Goal: The release comes back into `develop` and its branch is gone.
- [x] E09-T06-C1: `devflow release finish` opens the pull request from the release branch back into `develop` and merges it with a merge commit after the checks of a task ran on the merged result.
- [x] E09-T06-C2: The release branch is deleted locally and on the remote only after that merge, the tag stays, and a release is not called finished before it.
Out of scope: hotfix and release fix (E13)
Documents: docs/commands.md (`release`), docs/devflow-product-plan.md (6.10, if it differs)
## T07 macos-cleanup-test
status: completed | issue: github#275 | branch: feature/E09-T07-macos-cleanup-test | pr: #276 (bc887ed) | depends: none
Goal: The test of the cleanup of `scripts/test-macos.sh` proves the script itself, not a helper of the test.
- [x] E09-T07-C1: A test runs `scripts/test-macos.sh` with a stand-in of `tmux` that leaves its socket file as the real one does, and fails when the script does not remove that file, whether its checks passed or failed.
- [x] E09-T07-C2: The same test, run with the cleanup line of the script taken out, fails.
Out of scope: `scripts/test-linux.sh`
Documents: none

## T08 ship-preflight
status: completed | issue: github#277 | branch: feature/E09-T08-ship-preflight | pr: #278 (1a73053) | depends: T05
Goal: A package that cannot be built stops `devflow release ship` before anything is done outside this machine.
- [x] E09-T08-C1: `devflow release ship` builds the packages from the release commit in a clean copy before it pushes, opens a pull request, merges or sets a tag; when a build fails it names the target and nothing is changed on GitHub, in the remote or in the tags.
- [x] E09-T08-C2: After the merge, `ship` sets the tag only when the content of the merge commit is the content of the release commit; otherwise it stops before the tag and says so.
Out of scope: deleting a tag; the packages are still built from the tag after it is set
Documents: docs/commands.md (`release`)
