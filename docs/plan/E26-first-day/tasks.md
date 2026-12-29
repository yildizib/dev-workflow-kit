# E26 first-day: tasks

## T01 branch-from-the-name
status: completed | issue: github#403 | branch: feature/E26-T01-branch-from-the-name | pr: #404 (6b4a2e2) | depends: none
Goal: The name of a task may be written as people write it.
- [x] E26-T01-C1: `## T02 Card registration` starts on the branch `feature/E03-T02-card-registration`: lower case, and one `-` for everything between that is no letter and no digit.
- [x] E26-T01-C2: `epic check` refuses a name that has no letter and no digit, with its line, so `task start` never fails on the name of a branch.
- [x] E26-T01-C3: A task that is open already keeps the branch that its status line names, and every command finds it there.
Out of scope: the names of epics
Documents: docs/commands.md

## T02 host-at-init
status: completed | issue: github#405 | branch: feature/E26-T02-host-at-init | pr: #406 (53c908e) | depends: T01
Goal: A new project names its host in the first command, and can change its settings before it has code.
- [x] E26-T02-C1: `init --tracker github` writes `trackers: github` and the release workflow in the same commit as the rest; a name that devflow does not know is refused with the known names, and nothing is written.
- [x] E26-T02-C2: Without the option `init` asks for the tracker in a terminal; an empty answer, or no terminal, writes what `init` writes today.
- [x] E26-T02-C3: While the project has no code, a commit that changes only `.devflow/config.yml` beside documents needs no check command; the secret scanner still reads it.
- [x] E26-T02-C4: When the project has code, the same commit is refused without the check commands, as today.
Out of scope: making the repository on the host, logging in to it
Documents: docs/commands.md

## T03 missing-workflow
status: completed | issue: github#407 | branch: feature/E26-T03-missing-workflow | pr: #408 (1dcae5a) | depends: T02
Goal: The developer learns that the host could build the packages.
- [x] E26-T03-C1: `setup check` names a missing release workflow when `trackers:` names a host that has one, and names the command that writes it; its exit does not change.
- [x] E26-T03-C2: The named command writes the workflow also when the kit of the project is current.
- [x] E26-T03-C3: A project without such a host is told nothing about it.
Out of scope: running the workflow
Documents: docs/commands.md

## T04 release-raises-the-version
status: completed | issue: github#409 | branch: feature/E26-T04-release-raises-the-version | pr: #410 (ecbeec8) | depends: T03
Goal: `release start` raises the version with the command of the project.
- [x] E26-T04-C1: `raise_version:` is read from `.devflow/config.yml`; a command without `{version}` is refused with its line.
- [x] E26-T04-C2: `release start` runs it on the release branch with the number of the release, commits what it changed in a commit of its own, and then compares the version that the project reports.
- [x] E26-T04-C3: When the command fails, or the project reports another number after it, `release start` says so and takes back the branch and every change.
- [x] E26-T04-C4: With `raise_version:`, `release check` does not ask that `develop` has the number already; without it, both commands work as today.
- [x] E26-T04-C5: A change of `raise_version:` by an agent is always asked to the developer.
Out of scope: a command that devflow brings for a language
Documents: docs/commands.md

## T05 hotfix-raises-the-version
status: completed | issue: github#411 | branch: feature/E26-T05-hotfix-raises-the-version | pr: #412 (6f93521) | depends: T04
Goal: A hotfix has its number before its first line of code.
- [x] E26-T05-C1: After the commit of the approved plan of a hotfix, `epic start --approved` runs `raise_version:` with the next patch number and commits what it changed in a commit of its own.
- [x] E26-T05-C2: When the command fails, the approval stays, its changes are taken back, and the message says how to go on.
- [x] E26-T05-C3: A release fix and a normal epic run no such command, and without the setting a hotfix works as today.
- [ ] E26-T05-C4 [epic]: A project made with `init --tracker github` goes to a verified release and a verified hotfix, and the version is raised by devflow in both.
Out of scope: raising the version on develop after a release
Documents: docs/commands.md
