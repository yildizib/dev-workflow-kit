# E11 hardening: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E11-T01-C2 [epic]: ..., and one
that no test can prove E11-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E11-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 github-proof
status: completed | issue: github#211 | branch: feature/E11-T01-github-proof | pr: local (1c751f0) | depends: none
Goal: The `gh` write commands of devflow are tried against a real GitHub without touching this repository.
- [x] E11-T01-C1: `scripts/github-proof.sh <owner/repo>` runs the steps of `task finish`, `epic close` and `epic cancel` that write to GitHub (open and merge a pull request with a merge commit, close an issue as not planned) in the given repository, and prints what each step did.
- [x] E11-T01-C2: The script refuses the repository this project pushes to, and a repository that is not private.
- [x] E11-T01-C3 [manual]: The developer ran it against a throwaway private repository and every step worked; a difference that was found is corrected or written into `docs/plan/debts.md`.
Out of scope: switching on `trackers: github` here (T05)
Documents: docs/commands.md (the proof of the GitHub commands)

## T02 epic-cancel-complete
status: completed | issue: github#212 | branch: feature/E11-T02-epic-cancel-complete | pr: local (7335870) | depends: T01
Goal: `epic cancel --approved` finishes the cancellation without work by hand.
- [x] E11-T02-C1: `devflow epic cancel --approved "<reason>"` makes a `docs/` branch from `develop` that carries the plan folder and the change of `plan.md`, and says which branch it made.
- [x] E11-T02-C2: It deletes the epic branch and the branches of its finished tasks, here and on the remote, only after the `docs/` branch is made; a branch with unmerged commits is kept and named.
- [x] E11-T02-C3: A failing step changes nothing, and the same command goes on.
Out of scope: merging the `docs/` branch (the developer's pull request)
Documents: docs/commands.md (`epic cancel`)

## T03 verify-background
status: completed | issue: github#213 | branch: feature/E11-T03-verify-background | pr: local (c48ba7f) | depends: none
Goal: `epic verify` runs in the background, as the product document says.
- [x] E11-T03-C1: `devflow epic verify` starts the medium QA on the frozen copy in the background and returns at once; a second start while one runs is refused.
- [x] E11-T03-C2: `devflow status` says that the run is going on, and shows the result when it is done.
- [x] E11-T03-C3: A run that stops half way writes no green proof, and the next `epic verify` starts anew.
Out of scope: a new command to read the run
Documents: docs/commands.md (`epic verify`)

## T04 platform-tests
status: completed | issue: github#214 | branch: feature/E11-T04-platform-tests | pr: local (54081f7) | depends: none
Goal: The commands are tested on macOS and on Linux without touching the developer's own machine state.
- [x] E11-T04-C1: `scripts/test-macos.sh` runs every check command in a new tmux session with its own temporary home and git configuration, and ends the session.
- [x] E11-T04-C2: `scripts/test-linux.sh` runs the same in a Docker container from a copy of the source, and leaves nothing behind.
- [x] E11-T04-C3: Both scripts exit non-zero when a check fails, and name it.
- [x] E11-T04-C4 [manual]: The developer saw both scripts green on the final code of the epic.
Out of scope: the packages of the release, other Linux platforms
Documents: AGENTS.md (the two scripts), docs/commands.md (no change: the scripts are not commands of devflow)

## T05 trackers-on
status: completed | issue: github#215 | branch: feature/E11-T05-trackers-on | pr: #209 (8c56ae8) | depends: T01, T02, T03, T04
Goal: This project carries its work to GitHub.
- [x] E11-T05-C1: `.devflow/config.yml` has `trackers: github`, and `devflow setup check` and `devflow sync status` show GitHub as connected.
- [x] E11-T05-C2: The three debts of E08 are removed from `docs/plan/debts.md`.
Out of scope: more trackers
Documents: docs/plan/debts.md, docs/commands.md (no change: no command changes)

## T06 verify-marker
status: completed | issue: github#216 | branch: feature/E11-T06-verify-marker | pr: #217 (3eade76) | depends: none
Goal: The mark of the background run of `epic verify` stays with the run and does not pass to what the run starts.
- [x] E11-T06-C1: The check commands that a run of `epic verify` starts, and the tests they run, do not see the variable that marks the run.
- [ ] E11-T06-C2 [epic]: Every functional test is green when it runs inside a run of `epic verify`, on the frozen copy, so that `epic verify` of a test project is a call of its own and not the run of the outer one.
Out of scope: other variables, a new command
Documents: docs/commands.md (no change: the behaviour is the one it describes)
