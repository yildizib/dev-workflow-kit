# E22 forge-core
Status: accepted (2026-12-23)

Issue: github#346
Goal: The core of devflow and the commands know no code host by name; local and GitHub are the first two adapters of a contract that another host can fill.
Out of scope: GitLab and Jira themselves; waiting for a run of the host (E23); the `sh -c` debt of E24
## Epic criteria
- No file under `src/core` or `src/cli` calls a host adapter directly or names a host, its program or its files, except the branch `gh-pages` and the files of the old kit; a test of the project fails when one does.
- GitHub behaves as before: the tests of today pass with the same expectations as on `develop`.
- A project without a tracker, and a GitHub project that cannot be reached, merge on this machine through one path of the core, as today.
## Decisions
- The connection has three answers, local (no tracker), offline (a tracker that cannot be reached now) and connected. Offline is a state of the host, not an adapter: it merges on this machine like local does, and is recorded as pending for `sync push`. The merge on this machine is one function of the core.
- The reference `github#41` in a plan names the adapter; no plan file changes.
- The rules for the program of the host that an agent runs come from its adapter, and none becomes weaker. The tests of today for `gh` are the proof.
- The branch `gh-pages` and the files of the old kit stay in the core; each is an entry with a reason in the allowlist of the test, not a call of a host.
- The wait for a run of the host is not here: E23 adds it where it is first used.
## Change log
