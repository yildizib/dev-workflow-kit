# E26 first-day

Status: accepted (2026-12-29)

Issue: github#402

Goal: A new project gets its host, its task branches and its version number without a detour.

Out of scope: other hosts than GitHub

## Epic criteria

- A new project names its host at `init`, and its first epic opens its issue and its pull requests there, without a commit that a hook refuses.
- A task name as people write it, with spaces and capitals, gives a branch.
- A release and a hotfix raise the version of the project with its own command; no branch or epic is opened by hand for it.
- A project without these settings works as before.

## Decisions

- Letters and digits of every language stay in the name of a branch, because git allows them; everything else becomes `-`.
- A missing workflow of the host is named, but it does not fail `setup check`: the packages can be built here too.
- `raise_version:` is a command of the project. devflow puts the number in the place of `{version}`, runs it and commits what it changed; it knows no build tool. This changes what E21 left out of scope.
- The commit of the raised version is one of devflow: the scanner reads it, and the agent need not. The command is approved by the developer, who alone changes it.
- A release fix raises nothing, because its release branch has the number already.

## Change log
