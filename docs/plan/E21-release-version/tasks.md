# E21 release-version: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E21-T01-C2 [epic]: ..., and one
that no test can prove E21-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E21-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 version-check
status: completed | issue: github#322 | branch: feature/E21-T01-version-check | pr: #323 (9f94336) | depends: none
Goal: The version that the project reports is compared with the version number of a release or a hotfix, where devflow decides to go on.
- [x] E21-T01-C1: `.devflow/config.yml` takes `version: <command>`; a file without the key is read as before, and the key with no command, or with a second line under it, is refused with its line number.
- [x] E21-T01-C2: The version of the project is what the command prints, without surrounding white space, run in a clean copy of the commit that is meant; a command that fails or prints nothing is an error that names the command and what it said.
- [x] E21-T01-C3: `release check` and `release start` stop when the version of `develop` is not the number of the release, say both numbers and the setting, and make no branch; `release verify` and `release ship` stop again on the release branch before anything is pushed.
- [x] E21-T01-C4: `fix verify` and `fix ship` stop on a difference between the version of the fix branch and the number of the hotfix; `fix start` does not check.
- [x] E21-T01-C5: Without the setting these commands go on, and each says that the version was not checked and names the setting.
Out of scope: writing the version into a file; a version for each target
Documents: none

## T02 this-repository-0-3-0
status: completed | issue: github#324 | branch: feature/E21-T02-this-repository-0-3-0 | pr: #325 (f8eea32) | depends: T01
Goal: This repository names the command of its version, and reports 0.3.0 in the files that carry it.
- [x] E21-T02-C1: `Cargo.toml` and `Cargo.lock` say 0.3.0, `devflow --version` prints it, and `.devflow/config.yml` has the `version:` command that prints 0.3.0.
- [x] E21-T02-C2: `.devflow/version` is written from the kit, the test that compares the kit of this repository with the one that `init` writes passes, and the copy in `.devflow/bin` is renewed, so the git hooks run 0.3.0.
- [x] E21-T02-C3 [manual]: The developer approves the new `version:` line in `.devflow/config.yml`, which is part of the fingerprint.
Out of scope: starting the release 0.3.0
Documents: none

## T03 documents
status: completed | issue: github#326 | branch: feature/E21-T03-documents | pr: #327 (3817eb2) | depends: T02
Goal: The documents say what is checked, where, and what a project has to name.
- [x] E21-T03-C1: The product document names the setting in section 13, the commands and the place of each check in 6.10 and 6.11, and says that a hotfix raises its own version; `docs/commands.md` lists the setting and the messages.
Out of scope: none
Documents: docs/devflow-product-plan.md (6.10, 6.11, 13), docs/commands.md (the setting `version`)
