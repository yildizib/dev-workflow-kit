# E24 debts: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E24-T01-C2 [epic]: ..., and one
that no test can prove E24-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E24-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 commit-variable
status: completed | issue: github#332 | branch: feature/E24-T01-commit-variable | pr: #333 (2e461b8) | depends: none
Goal: An agent cannot set `DEVFLOW_COMMIT` in a command and so pass for devflow in the rule of a release branch.
- [x] E24-T01-C1: The hook of a tool blocks a shell command of an agent that sets `DEVFLOW_COMMIT`, written inline (`DEVFLOW_COMMIT=1 git commit`), with `export` or with `env`, and names the reason.
- [x] E24-T01-C2: A command without the variable, and a commit that devflow makes itself, are not blocked.
Out of scope: other variables of the environment
Documents: docs/commands.md (the rule of the release branch)

## T02 ignored-files-of-adapters
status: completed | issue: github#334 | branch: feature/E24-T02-ignored-files-of-adapters | pr: #335 (a8be15a) | depends: T01
Goal: The lines of an agent tool in `.gitignore` come from the adapter of that tool, not from the kit.
- [x] E24-T02-C1: Each adapter names the files of its tool that `.gitignore` must hold, and `src/core/kit/gitignore` names none of them.
- [x] E24-T02-C2: `init` and `migrate kit` write the same `.gitignore` block as before, made of the lines of every adapter, and the test of the own kit passes.
- [x] E24-T02-C3: An architecture test fails when the kit names a file of an agent tool.
Out of scope: a choice of the tools for `.gitignore`
Documents: none

## T03 recorded-model
status: completed | issue: github#336 | branch: feature/E24-T03-recorded-model | pr: #337 (ded974a) | depends: T02
Goal: The git hook uses the model that the hook of the tool recorded for the session.
- [x] E24-T03-C1: An agent commit whose tag `AI-<vendor>-<model>` does not end in the recorded model is refused, and the message names both.
- [x] E24-T03-C2: After a change of the model the recorded model is the new one, and a commit with the old tag is refused.
- [x] E24-T03-C3: Without a record for the session the commit goes on as before, and a commit of the developer is not looked at.
Out of scope: refusing a commit without a record (decision record 0007, point 4, stays a debt until each adapter proves that it records the model)
Documents: docs/architecture/adr/0007-mark-of-the-agent.md (point 4: what is done and what is left)

## T04 release-fix-notes
status: completed | issue: github#338 | branch: feature/E24-T04-release-fix-notes | pr: #339 (5f3900a) | depends: T03
Goal: The release notes name the release-fix epics of the release.
- [x] E24-T04-C1: The notes of a release list each completed release-fix epic with its goal and its criteria, after the epics of the plan.
- [x] E24-T04-C2: A release without a release-fix epic gets the same notes as before.
Out of scope: hotfix epics, which belong to the release after them
Documents: docs/commands.md (`release start`: the notes)

## T05 install-latest-with-package
status: completed | issue: github#340 | branch: feature/E24-T05-install-latest-with-package | pr: #341 (d1598e9) | depends: T04
Goal: `install.sh` installs the newest release that has a package for the platform.
- [x] E24-T05-C1: Without a version, `install.sh` takes the newest release that holds the package of this platform, and skips a newer release that has none; with a version it behaves as before. A test runs it against a local stand-in of the releases.
- [x] E24-T05-C2 [manual]: The developer confirms that the page fetches `install.sh` from `main`, that the change reaches users with release 0.3.0, and that nothing is sent to `gh-pages`.
Out of scope: signing the packages; the page itself
Documents: none

## T06 close-the-paid-records
status: completed | issue: github#342 | branch: feature/E24-T06-close-the-paid-records | pr: #343 (f1fa2c2) | depends: T05
Goal: `docs/plan/debts.md` shows what is paid, and what proves it.
- [x] E24-T06-C1: The records of E12 (the byte slice in `status`) and E13 (the plan of a hotfix that changed on both sides) end in `(paid: <what proves it>)`, and the records that T01 to T05 pay do the same.
- [x] E24-T06-C2: The doubled record of E16 about the lines of the agent tools in `.gitignore` is one record.
Out of scope: the debts that stay open
Documents: docs/plan/debts.md

