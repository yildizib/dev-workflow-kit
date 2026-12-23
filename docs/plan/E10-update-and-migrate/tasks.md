# E10 update-and-migrate: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E10-T01-C2 [epic]: ..., and one
that no test can prove E10-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E10-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 update
status: completed | issue: github#306 | branch: feature/E10-T01-update | pr: #307 (426b1ed) | depends: none
Goal: The installed devflow is brought to the newest release, or stays as it was.
- [x] E10-T01-C1: `devflow update` finds the newest release, fetches the package of this platform and its checksum, checks it, and replaces the program of the devflow home with it; it then says the old and the new version. It needs no project and changes none.
- [x] E10-T01-C2: It says the program is the newest already, and changes nothing, when the release is not newer than the running version.
- [x] E10-T01-C3: A checksum that does not match, a missing package, a release that cannot be found and a program that does not run from a devflow home each stop it with a message that names the cause, and the installed program stays as it was.
Out of scope: the skill, a check of a signature, a schedule that updates by itself
Documents: docs/commands.md (a part `update`)

## T02 migrate-kit
status: completed | issue: github#308 | branch: feature/E10-T02-migrate-kit | pr: #309 (0e880a0) | depends: T01
Goal: A project that has devflow gets the kit of the newest program, on its own branch.
- [x] E10-T02-C1: `devflow migrate kit` on a project with a clean working copy cuts `kit/devflow-update` from `develop`, renews the program copy, the git hooks, `.devflow/version`, the hooks and guide of each agent tool that the project uses, and the devflow part of `AGENTS.md` and of `.gitignore`, commits that, and names the pull request into `develop` for the developer.
- [x] E10-T02-C2: The plan, everything under `docs/`, `.devflow/config.yml`, the rights and the project part of `AGENTS.md` are the same before and after; a project whose kit is current says so and makes no branch.
- [x] E10-T02-C3: It refuses a project without devflow (and names `init` or `migrate all`), a project that a newer devflow wrote (and names `update`), a working copy with changes, and a branch of an earlier migration that exists still.
Out of scope: the plan or the layout of an old project (T03, T04)
Documents: docs/commands.md (a part `migrate kit`)

## T03 migrate-all-preview
status: completed | issue: github#310 | branch: feature/E10-T03-migrate-all-preview | pr: #311 (c1732e1) | depends: T02
Goal: Before anything is changed in a project under way, the developer sees what devflow would do.
- [x] E10-T03-C1: `devflow migrate all` without `--apply` changes nothing, and lists the obstacles first (a branch with a name the plan does not use and whether it has an open pull request, a missing `develop`, changes that are not committed), then each file of an older layout (the plan files, `scripts/`, `plan/` and `logs/` in the root, the kit under `docs/`, `.devflow/qa.conf`) with where it would go.
- [x] E10-T03-C2: It refuses a project that has devflow already (and names `migrate kit`) and a project without a repository, and on a project with no plan or old layout it says there is nothing to bring.
Out of scope: writing anything (T04), the conversion of the plan
Documents: docs/commands.md (a part `migrate all`)

## T04 migrate-all-apply
status: completed | issue: github#312 | branch: feature/E10-T04-migrate-all-apply | pr: #313 (22c4115) | depends: T03
Goal: The kit and the files of an older layout are brought into the current layout, with the developer's approval.
- [x] E10-T04-C1: `devflow migrate all --apply` asks the developer, and only after `yes` writes: the kit through a `kit/` branch as `migrate kit` does, and the moved files of the older layout through a `docs/` branch with `git mv`, so their history stays.
- [x] E10-T04-C2: An old plan file, a branch with an open pull request and every project file that the survey did not name are not deleted, overwritten or renamed; a plan file gets the line that says it is kept as history only when the developer agrees to that line.
- [x] E10-T04-C3: When the move fails, the branches are taken back and the project is as it was; when it works, `devflow setup check` is the next step it names, and the conversion of the plan is left to the agent with the rules of `docs/commands.md`.
Out of scope: converting an old plan automatically, renaming branches
Documents: docs/commands.md (`migrate all`), docs/devflow-product-plan.md (no change: its table of commands in 14 lists the commands, not their options)

## T05 update-test-coverage-profile
status: completed | issue: github#314 | branch: feature/E10-T05-update-test-coverage-profile | pr: #315 (d8aa5d7) | depends: T04
Goal: The measurement of coverage passes: the test of `update` leaves no file in its project.
- [x] E10-T05-C1: The test of `update` run inside a project passes under the measurement of coverage, because the program it starts writes its coverage profile where the measurement says, not into the project.
Out of scope: any change of the program itself
Documents: none
