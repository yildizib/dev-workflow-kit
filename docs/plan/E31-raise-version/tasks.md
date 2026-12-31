# E31 raise-version: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E31-T01-C2 [epic]: ..., and one
that no test can prove E31-T01-C3 [manual]: ...

    ## T01 name
    status: in_progress | issue: github#458 | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E31-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->

## T01 raise-version-script
status: completed | issue: github#458 | branch: feature/E31-T01-raise-version-script | pr: #459 (4f06e33) | depends: none
Goal: A script raises the version of this project in its three places, and the configuration names it.
- [x] E31-T01-C1: `scripts/raise-version.sh <number>` run on a copy of `Cargo.toml`, `Cargo.lock` and `.devflow/version` writes the number in each, and every other line stays as it was.
- [x] E31-T01-C2: The script stops with an error and changes no file when the number is not three numbers (`1.2`, `v1.2.3`, `1.2.3-rc1`) or is missing.
- [x] E31-T01-C3: `.devflow/config.yml` has `raise_version: sh scripts/raise-version.sh {version}`.
Out of scope: the release 0.3.1 itself; the other settings
Documents: none

