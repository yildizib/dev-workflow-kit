# E02 install: tasks

## T01 config-reader
status: completed | issue: github#99 | branch: feature/E02-T01-config-reader | pr: #106 (af44f71) | depends: none
Goal: devflow understands `.devflow/config.yml`.
- [ ] E02-T01-C1: The commands, the result paths, the checks that are not applicable with their reason, and the values a project may change are read; a value that is not set has its default.
- [ ] E02-T01-C2: Everything outside the YAML subset, an unknown key and a key given twice are refused with file and line.
- [ ] E02-T01-C3: A coverage threshold under 80 and a check that has a command and is also not applicable are refused.
- [ ] E02-T01-C4: The configuration of this repository is read without an error.
Out of scope: writing the configuration, trackers (E06)
Documents: none

## T02 setup-check-commands
status: completed | issue: github#100 | branch: feature/E02-T02-setup-check-commands | pr: #107 (a425d4b) | depends: T01
Goal: `devflow setup check` runs every configured command once.
- [ ] E02-T02-C1: Every command runs from the root of the repository, also when an earlier one failed, and is shown as passed or failed; the output of a failed one is shown.
- [ ] E02-T02-C2: A failed, missing or empty command ends with exit code 1.
- [ ] E02-T02-C3: A check that is not applicable is shown with its reason, never as passed.
- [ ] E02-T02-C4: Without a configuration it exits with 2 and names `devflow init`.
Out of scope: proofs (E05), the list of changed files (E03)
Documents: README (setup check)

## T03 setup-check-files
status: completed | issue: github#101 | branch: feature/E02-T03-setup-check-files | pr: #108 (21c0b7c) | depends: T02
Goal: `devflow setup check` finds what is wrong with the files of the kit.
- [ ] E02-T03-C1: A tracked file that an ignore rule names is reported and ends with exit code 1.
- [ ] E02-T03-C2: A file that `AGENTS.md` refers to and that does not exist is reported and ends with exit code 1; `docs/session.md` is excepted.
- [ ] E02-T03-C3: A missing file of the kit is reported with the command that restores it, and hooks that are switched off are named.
Out of scope: rights and agent hooks (E07), a missing `gh` (E06)
Documents: README (setup check)

## T04 init-new-repository
status: completed | issue: github#102 | branch: feature/E02-T04-init-new-repository | pr: #109 (8f6668a) | depends: T01
Goal: `devflow init` turns an empty folder into a project.
- [ ] E02-T04-C1: In a folder without a repository, and in a repository without commits, it makes the first commit and the branches `main`, `develop` and `gh-pages`, and ends on `develop`.
- [ ] E02-T04-C2: The commit holds the configuration, `.devflow/version`, the hook files, the `.gitignore` block, `AGENTS.md`, `CLAUDE.md` and the folders for documents, and nothing the developer had there before.
- [ ] E02-T04-C3: It pushes nothing and names the next steps, with the first push when there is a remote.
- [ ] E02-T04-C4: When it cannot finish, for example without a name for commits, it says why and leaves the folder as it was.
Out of scope: the agent hooks (E07)
Documents: README (init)

## T05 init-existing-repository
status: completed | issue: github#103 | branch: feature/E02-T05-init-existing-repository | pr: #110 (6fd047c) | depends: T04
Goal: `devflow init` adds devflow to a project that already has code.
- [ ] E02-T05-C1: It works on the branch `kit/devflow-install`, leaves the existing branches where they are, creates the missing permanent ones and names the pull request into `develop`.
- [ ] E02-T05-C2: An existing `.gitignore`, `AGENTS.md` and `CLAUDE.md` keep every line; devflow adds only its own part, between two marker lines where the file has them.
- [ ] E02-T05-C3: Uncommitted changes, a project that has devflow already and a project that has a plan are refused without changing a file; for a plan it names `devflow migrate all`.
Out of scope: converting a plan (E10)
Documents: README (init)

## T06 program-copy
status: completed | issue: github#104 | branch: feature/E02-T06-program-copy | pr: #111 (1f1ba33) | depends: T04
Goal: Every project runs its own devflow.
- [ ] E02-T06-C1: `init` puts a copy into `.devflow/bin/devflow`; git ignores it, and `.devflow/version` names its version.
- [ ] E02-T06-C2: The installed program hands over to the copy, with the same arguments, output and exit code.
- [ ] E02-T06-C3: A missing copy is put back when the installed version is the one the project names; another version is refused with both numbers.
- [ ] E02-T06-C4: A worktree uses the copy of the main working copy.
Out of scope: fetching a version (E10)
Documents: README (init), `AGENTS.md` (how to run devflow while developing it)

## T07 kit-of-this-repository
status: completed | issue: github#105 | branch: feature/E02-T07-kit-of-this-repository | pr: #112 (4f22512) | depends: T03, T05, T06
Goal: devflow itself is a devflow project.
- [ ] E02-T07-C1: The kit files of this repository are the ones `init` writes; a test compares them.
- [ ] E02-T07-C2 [epic]: `devflow setup check` is green in this repository.
- [ ] E02-T07-C3 [manual]: The developer approves the new part of `AGENTS.md` and the cleaned `.gitignore`.
Out of scope: running the flow with devflow (E05)
Documents: `AGENTS.md` (the part of devflow), `.gitignore`

## T08 trusted-copy
status: completed | issue: github#113 | branch: feature/E02-T08-trusted-copy | pr: #114 (e1fdf79) | depends: T06, T07
Goal: A program that came with the repository never runs in the place of devflow.
- [ ] E02-T08-C1: A copy without a note of devflow in the git folder, or whose hash is not the one in the note, is never run by a command; the installed program replaces it when it has the version the project names, and refuses otherwise with that version.
- [ ] E02-T08-C2: The hook files compare the same way; when it does not fit, they stop the step and name the command that puts the copy right.
- [ ] E02-T08-C3: Nothing is written through a `.devflow/bin` that is a link.
Out of scope: changes to the hook files or to the commands in `.devflow/config.yml`, which are code of the project
Documents: decision record 0002, README (init)
