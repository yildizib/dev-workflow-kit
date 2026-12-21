# E07 claude-code: tasks

## T01 rights
status: completed | issue: github#192 | branch: feature/E07-T01-rights | pr: local (8b49f2c) | depends: none
Goal: The developer grants and revokes rights, and devflow remembers them in the clone.
- [x] E07-T01-C1: `devflow rights grant|revoke <group>` and `devflow rights show` work on the four groups (issue, pull request, git, cleanup) and their rights; the file lies in `.git/devflow/`, is not committed and leaves the working tree clean.
- [x] E07-T01-C2: Granting and revoking are the developer's step: a command of the agent is refused, and without an interactive terminal that asks, nothing is changed.
- [x] E07-T01-C3: `devflow rights show` also names what is always the developer's and what is always blocked, so nobody believes that a right opens them.
Out of scope: deciding a step (T02)
Documents: README (rights)

## T02 step-decision
status: completed | issue: github#193 | branch: feature/E07-T02-step-decision | pr: local (ac2c85c) | depends: T01
Goal: One function says whether a step of the agent is allowed, asked or stopped.
- [x] E07-T02-C1: A step with its right granted and a complete proof is allowed; with the right missing it is asked; with a missing proof it is stopped, whatever the right, and the missing check is named.
- [x] E07-T02-C2: A right belongs to the kind of step and not to the tool: `gh issue create` and `devflow task start` need the same right, and an unknown writing command such as `gh api` is asked.
- [x] E07-T02-C3: The steps that are always the developer's are asked although every right is granted, and the steps that are always blocked are refused: force push, a direct commit or push to `main`, `develop` and `gh-pages`, and skipped hooks.
- [x] E07-T02-C4: A command that cannot be taken apart (an unknown program, a pipe into a shell, a substitution) is asked, never allowed.
Out of scope: the format of the hook (T03)
Documents: README (rights)

## T03 hook-shell
status: completed | issue: github#194 | branch: feature/E07-T03-hook-shell | pr: local (74b720f) | depends: T02
Goal: `devflow hook pre-tool-use` answers Claude Code before every shell command.
- [x] E07-T03-C1: It reads the event as Claude Code gives it, writes the model to `.git/devflow/agent/<session id>` as decision record 0007 says, and answers `allow`, `ask` or `deny` with a reason that names the next step.
- [x] E07-T03-C2: Its decisions are the ones of T02; input that cannot be read, a tool that is not known, and a missing model are never allowed.
- [x] E07-T03-C3: The tools that start a sub-agent are denied, because there is one agent.
- [ ] E07-T03-C4 [epic]: An agent session is walked through the hook from `task start` to `task finish` with the rights granted, and a step without its right is asked on the way.
Out of scope: edits of files (T04)
Documents: README (hook)

## T04 hook-edit
status: completed | issue: github#195 | branch: feature/E07-T04-hook-edit | pr: local (ef52832) | depends: T02
Goal: `devflow hook pre-tool-use` also answers before the agent edits a file.
- [x] E07-T04-C1: A hand edit of a proof file, of a locked criterion, of the kit (with its part of `AGENTS.md`), of the rights and of the hooks is denied.
- [x] E07-T04-C2: A change of a check command, its removal, marking a check as not applicable, and a change of the approved coding standards or of the project part of `AGENTS.md` are asked.
- [x] E07-T04-C3: Every other edit is allowed, also in a folder with the same name as a protected one elsewhere.
Out of scope: shell commands (T03)
Documents: README (hook)

## T05 session
status: completed | issue: github#196 | branch: feature/E07-T05-session | pr: local (060ba67) | depends: none
Goal: A new session continues from one file.
- [x] E07-T05-C1: `devflow session stop` writes `docs/session.md` with the facts that a script knows (the branch, the open epic and task, what was done, what is left, where the work stopped, the checks, what waits for the developer, the next step as one command), overwrites it every time, and git ignores it.
- [x] E07-T05-C2: The agent adds its notes through the same command, and they stay in a part of their own.
- [x] E07-T05-C3: `devflow session start` compares the file with the real state, shows where they differ, trusts the real state, and then shows the status and the next step; without a file it rebuilds the facts.
Out of scope: the events of Claude Code (T06)
Documents: README (session)

## T06 hook-events
status: completed | issue: github#197 | branch: feature/E07-T06-hook-events | pr: local (690ea49) | depends: T03, T05
Goal: The other events of Claude Code are answered.
- [x] E07-T06-C1: SessionStart runs `session start` and SessionEnd runs `session stop` when it was not run.
- [x] E07-T06-C2: PostToolUse after a pull request, a merge or `task finish` reminds of the cleanup and names the next step.
- [x] E07-T06-C3: Stop names what is missing when a task is called done without its proof, and lets the agent stop when nothing is.
Out of scope: the decisions of PreToolUse (T03, T04)
Documents: README (hook)

## T07 install
status: completed | issue: github#198 | branch: feature/E07-T07-install | pr: local (bf1d75e) | depends: T03, T04, T06
Goal: A project has the hooks of Claude Code, and `devflow setup check` knows it.
- [x] E07-T07-C1: devflow writes its hooks into `.claude/settings.json` of the project and keeps what is there; a second run changes nothing, and it takes away only its own entries.
- [x] E07-T07-C2: `devflow setup check` says whether the hooks are in place and whether Claude Code is 2.1.345 or later, and `devflow status` says that rights are not enforced in a tool without an adapter.
Out of scope: other agent tools
Documents: README (install)

## T08 harden-steps
status: completed | issue: github#199 | branch: feature/E07-T08-harden-steps | pr: local (31be5e4) | depends: T02, T03, T04
Goal: The steps that are always blocked cannot be reached by another way round.
- [x] E07-T08-C1: Skipping the hooks by `git -c core.hooksPath=...`, by `git config core.hooksPath` or by an environment variable of git (`GIT_*`) is refused, and any other writing `git config` is asked.
- [x] E07-T08-C2: Going to a permanent branch and committing or pushing in the same command line is refused, and so is `git push` of `HEAD` or of nothing while a permanent branch is checked out.
- [x] E07-T08-C3: A redirection (`>`, `>>`) into a file that a command writes (a proof, the kit, the rights, the hooks) is refused, and into a file whose content decides (the configuration, `tasks.md`, the coding standards, `AGENTS.md`, `.gitignore`) is asked.
Out of scope: shell commands that cannot be taken apart, which are asked already
Documents: README (rights)
