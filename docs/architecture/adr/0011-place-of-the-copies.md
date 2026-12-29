# 0011: The copies lie in the devflow home

Status: accepted (2026-12-29)

## Context

devflow checks and builds a frozen content in a working copy of its own: the staged files, an epic, a release, a package. Until now these copies lay in the git folder, in `.git/devflow/<name>`.

That is inside the project. Node, and other tools, look for an installed package in the folder they run in and in every folder above it. From `.git/devflow/release` they reach `node_modules` of the working copy. So a release was verified although its `setup:` did not install a package that it needs, and only the user of the release would have found out.

## Options

- **The git folder, as before.** Nothing stays behind when the project is deleted, but no copy proves what `setup:` installs.
- **The temporary folder of the system.** It is outside, but the system empties it when it likes, so every copy would be built from the start again and again. On Linux other users can write into the same folder.
- **A folder beside the project.** It is outside, but devflow would write into a folder of the developer that has nothing to do with it, and a folder above that holds several projects can have packages of its own.
- **The devflow home.** It is outside, it belongs to the user and to devflow, and it stays.

## Decision

- The copies lie in `~/.devflow/copies/<project>-<number>/<name>`. `DEVFLOW_HOME` moves them, as it moves the installed program.
- The number is made of the path of the git folder of the working copy. Two projects with the same name and two worktrees of one project each have a place of their own.
- A copy is a worktree of the project, as before, and it is used again. When git does not know it as one, because the project was deleted and another one lies at its path now, it is made again.
- The copies that an older devflow made in the git folder are removed when the next copy is needed. The proofs and the packages of the releases stay in `.git/devflow/release/`, and so do the other records.

## Consequences

- A package that `setup:` does not install is missing in the copy, and the check is red. A project that was green before can become red; its `setup:` was not complete.
- A tool still finds what lies above the devflow home, such as packages in the home folder of the user. That is not part of the project, and devflow does not look for it.
- The copies of a deleted project stay behind, and so do those of a project that was moved to another folder. devflow does not remove them, because it does not know whether the project comes back. The folder `~/.devflow/copies/` can be deleted at any time; the next command makes the copy that it needs again.
- When neither `DEVFLOW_HOME` nor `HOME` is set there is no place for a copy, and the command stops and says so.
- A project whose folder is the home folder of the user holds the devflow home itself. Its copies are inside the project, unless `DEVFLOW_HOME` names another place.
