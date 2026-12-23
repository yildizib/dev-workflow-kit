# E23 remote-packages: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E23-T01-C2 [epic]: ..., and one
that no test can prove E23-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E23-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 epic-close-path
status: completed | issue: github#363 | branch: feature/E23-T01-epic-close-path | pr: #364 (f4b1356) | depends: none
Goal: `epic close` opens and merges the pull request when the host answers, and tells the truth and the next step when it merges on this machine.
- [x] E23-T01-C1: With a host that answers, `epic close` pushes the branch, opens the pull request into `develop` and merges it, which a test shows with a stand-in `gh` and its log of calls.
- [x] E23-T01-C2: With a host that is named but does not answer, `epic close` merges on this machine, says that it did, and names as its next step a pull request from a branch that holds the merge commit, not a push to `develop`.
Out of scope: finding why a run of E22 took the offline path once, when `gh` answered afterwards; the test only keeps both paths apart
Documents: none

## T02 wait-for-a-run
status: completed | issue: github#365 | branch: feature/E23-T02-wait-for-a-run | pr: #366 (4745a79) | depends: T01
Goal: The contract of a code host can start the run that builds a release, wait for it, and list what the release holds.
- [x] E23-T02-C1: The contract has the operations start a run for a tag, wait for it (success, failure, or no run found within the time) and list the files of the release of a tag, and a host that fills only the issues does not have to fill them.
- [x] E23-T02-C2: The GitHub adapter does them with `gh workflow run`, `gh run list`, `gh run watch` and `gh release view`, which tests show with a stand-in `gh`: success, a failed run, no run and a release without files.
- [x] E23-T02-C3: The local adapter refuses them, and the rules of the steps of an agent give the same answers as before for the commands of runs and releases.
Out of scope: the workflow file; the choice at `release ship`
Documents: docs/forge-adapters.md

## T03 release-workflow
status: completed | issue: github#367 | branch: feature/E23-T03-release-workflow | pr: #368 (35c5ff3) | depends: T02
Goal: A project on GitHub gets the workflow that builds its release packages on the host.
- [x] E23-T03-C1: The contract lets an adapter give files that its host needs in the project, and `init` and `migrate kit` write them for the host that `trackers:` names, without overwriting a file that the developer changed.
- [x] E23-T03-C2: The workflow of the GitHub adapter starts on a tag and by hand with the tag as input, builds each target of the package setting in a clean checkout of the tag on a runner of its platform, and attaches the archive and its checksum file under the names of `release package`; a test reads the generated file for each of these parts.
- [x] E23-T03-C3: This repository has the workflow file, equal to what the adapter writes.
Out of scope: a real run of the workflow (a debt that stays); signing; other targets than `macos_arm64` and `linux_x64`
Documents: docs/forge-adapters.md, docs/commands.md

## T04 ship-version-check-tests
status: completed | issue: github#369 | branch: feature/E23-T04-ship-version-check-tests | pr: #370 (d2db0a8) | depends: T03
Goal: A ship that needs the developer's terminal can be driven by a test, and the version check of `release ship` and `fix ship` has tests of its own.
- [x] E23-T04-C1: A functional test runs `release ship` with the answers on standard input and a stand-in `gh`, and shows that a project that reports another version than the release is refused before anything is asked of the host.
- [x] E23-T04-C2: The same for `fix ship`.
- [x] E23-T04-C3: With the right version both commands go on to the question of the developer, and a test shows that an agent still cannot answer it.
Out of scope: the package step
Documents: none

## T05 ship-local-order
status: completed | issue: github#371 | branch: feature/E23-T05-ship-local-order | pr: #372 (53ccdb8) | depends: T04
Goal: `release ship` asks where the packages are built, and a package that is built here is there before the tag is pushed and the release is published once.
- [x] E23-T05-C1: After the yes of the developer, `release ship` asks whether the packages are built here or on the host; the host is offered only when the adapter has a workflow and the project is connected.
- [x] E23-T05-C2: When they are built here, the packages exist before the tag is pushed, so a package that cannot be built leaves no tag on the remote; a test shows it with a target whose build fails.
- [x] E23-T05-C3: A release that the host already has for the tag is not published again: the same command skips that step and goes on, which a test shows with a stand-in `gh`.
Out of scope: the build on the host
Documents: docs/commands.md, docs/devflow-product-plan.md (6.10)

## T06 ship-on-the-host
status: completed | issue: github#373 | branch: feature/E23-T06-ship-on-the-host | pr: #374 (a67c146) | depends: T05
Goal: With the choice of the host, `release ship` pushes the tag, waits for the run of the workflow and counts the release as shipped only when its packages are there.
- [x] E23-T06-C1: With the host chosen, after the tag is pushed `release ship` starts or finds the run of the tag and waits for it, and it stops with the reason when the run fails or none starts.
- [x] E23-T06-C2: After a good run it checks that the release has the archive and the checksum file of every target of the package setting, and it stops naming what is missing; only then it says that the release is shipped.
- [x] E23-T06-C3: A stopped ship leaves the tag and the merge as they are, and the same command goes on from the run without a second tag or a second release.
- [x] E23-T06-C4: `fix ship` takes the same two ways to the packages, because it uses the same step.
Out of scope: signing; a real run on GitHub
Documents: docs/commands.md, docs/devflow-product-plan.md (6.10)
