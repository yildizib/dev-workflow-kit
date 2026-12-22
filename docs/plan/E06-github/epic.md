# E06 github

Status: accepted (2026-12-22)

Issue: github#183

Goal: Issues and pull requests of a task are opened, merged and closed by the flow.

Out of scope: GitLab, Jira, the rights of the agent for `gh` (E07), closing an epic by pull request (E08), releases (E09)

## Epic criteria

- With GitHub connected, a task can be walked from `devflow task start` to its merged pull request with the commands alone: the issue is opened at the start, the pull request is opened and squash-merged at the finish, the issue is closed, and the numbers stand in `tasks.md`.
- Without a remote, or offline, the same walk works on this machine, every step that needed the remote is recorded as pending, and `devflow sync push` catches up when the connection is back.
- A change made in the tracker is never taken over silently: `devflow sync status` shows it as a difference.
- Every check command ran once more on the final code of the epic, on macOS and on Linux.

## Decisions

- **The local files are the source.** The plan files change first; `devflow sync` carries the change to GitHub and writes the returned numbers back (product document, section 12).
- **GitHub only through `gh`, started as a child process with an argument list** (decision record 0003). devflow stores no token and sends nothing over the network itself.
- **The tests never touch the network.** The functional tests put a stand-in `gh` first in the path; it answers from files and writes down what it was asked.
- **Three states of the connection:** no remote (local only), a remote that cannot be reached or a `gh` that is not logged in (offline), and connected. The state is found anew by each command; a command never fails because of it, it records what is pending.
- **A step that needed the remote is written as `pending`** in the `issue:` or `pr:` field of the task (or the `Issue:` line of the epic) until `sync push` has the number.
- **The tracker is named in `.devflow/config.yml`** (`trackers: github`); without it a project is local only. A change of this value is the developer's, like every other value of the configuration.
- **A pull request of a task is merged as one commit (squash) into the epic branch**; the issue is closed by devflow, because the merge is not into the default branch.
- **The epic itself still enters `develop` by a pull request opened by hand** until E08.

## Change log
