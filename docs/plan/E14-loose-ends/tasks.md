# E14 loose-ends: tasks

<!-- One part like this for each task. A task takes about a day at most. A criterion that only a
functional or screen test of the whole epic can prove is written E14-T01-C2 [epic]: ..., and one
that no test can prove E14-T01-C3 [manual]: ...

    ## T01 name
    status: planned | issue: | branch: | pr: | depends: none
    Goal: what is there when the task is done
    - [ ] E14-T01-C1: what is true then
    Out of scope: what is left out
    Documents: what the task changes in them, or none
-->
## T01 macos-test-cleanup
status: completed | issue: github#257 | branch: feature/E14-T01-macos-test-cleanup | pr: #258 (165e79e) | depends: none
Goal: The isolated macOS test leaves nothing of its own behind.
- [x] E14-T01-C1: After `scripts/test-macos.sh` has run, its tmux socket file and its other temporary files are gone, whether the checks passed or failed.
- [x] E14-T01-C2: A test or a check of the script itself fails when a file of the run stays behind.
Out of scope: `scripts/test-linux.sh`
Documents: AGENTS.md (no change: the build part only names the script)
## T02 claude-real-session
status: completed | issue: github#259 | branch: feature/E14-T02-claude-real-session | pr: #260 (af2294f) | depends: none
Goal: The hooks of Claude Code are shown to hold in a real session of this project, and the product document no longer says that Claude Code is the only agent.
- [x] E14-T02-C1 [manual]: With `devflow setup claude` run in this project, a real session of Claude Code is denied a write on `CLAUDE.md` and `git push origin develop:main`.
- [x] E14-T02-C2: The sentence in section 10 of the product document that says Claude Code is the first agent supported, and the other places that say it, name Claude Code, Codex and OpenCode as adapters.
Out of scope: new commands
Documents: docs/devflow-product-plan.md (sections 10, 11.2 and 14)

