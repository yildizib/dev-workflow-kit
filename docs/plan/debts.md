# Debts

Known shortcuts, the newest last.

- 2026-12-22, E12: devflow status cuts the fingerprint of the last verify result with a byte slice (note[..12]); a result file with a multi-byte character there would stop status with a panic
- 2026-12-22, E12: epic cancel: after the record is pushed, a branch that cannot be deleted is reported and kept and the rest goes on; only the order of the remote deletes was fixed in E12
- 2026-12-22, E16: decision record 0007 says that a commit of the agent is refused when no model is recorded, and that the tag must be the recorded model; the hook writes the model to `.git/devflow/agent/<session>`, but nothing reads it, so the git hook only checks that a tag line has the form AI-<vendor>-<model>
- 2026-12-22, E16: the kit file `src/core/kit/gitignore` still lists the files of Claude Code (`.claude/settings.local.json`, `.claude/worktrees/`, `CLAUDE.local.md`); the lines of a tool belong to its adapter
- 2026-12-22, E16: kit/gitignore still lists the files of Claude Code; the lines of a tool belong to its adapter (docs/plan/debts.md)
- 2026-12-22, E17: The real sessions were tried with 'opencode run' and 'codex exec', not in the TUIs; the commands of the agent may differ there. Codex hooks were run with --dangerously-bypass-hook-trust, the normal trust step in /hooks was not tried.
- 2026-12-22, E14: E14-T01-C2 is covered by a test that only shows the socket check sees a file; the real tmux socket is shown by the fix and C1 alone. E14-T02-C1 was tried in a throwaway project, not in this repository, so that a failed hook could never push to the real main.
- 2026-12-22, E09-T02: The release branch rule trusts DEVFLOW_COMMIT=1, which an agent can set in its own git commit; the pre-tool-use hook does not look for it. Documented in docs/commands.md.
- 2026-12-22, E09-T03: release verify runs in the foreground, unlike epic verify which runs in the background; a long full QA can outlast the time an agent tool waits. The agent can start it as a background command of its tool.
- 2026-12-23, E09-T04: release package trusts the build commands of the tagged config.yml, which run with the rights of the developer; and tar/shasum come from the PATH of the machine. Packages for a target are built on the machine that runs the command, so a target of another platform needs a build command that cross-compiles.
- 2026-12-23, E09-T05: release ship has no real GitHub run: it is tested with a stand-in gh. A resumed ship that already published a release would make gh fail on the duplicate release, which is reported but not skipped. The tag is pushed before the packages are built, so a failed build leaves a tag without a release; the same command goes on.
- 2026-12-23, E09-T06: The pages step of the release (6.10 step 8, a pull request into gh-pages) is not built: release ship does not update pages. The checks of release finish run in the foreground, like release verify.
- 2026-12-23, E09: release ship and release finish were tested only with a stand-in gh; no real GitHub run exists yet. The first real release is the first real test.
- 2026-12-23, E09: release ship merges, tags and pushes before it builds the packages; a failed build leaves a tag without a published release, and the same command goes on. A release that was already published would make gh fail on the duplicate.
- 2026-12-23, E09: The YAML key rule of .devflow/config.yml now allows digits after the first sign (needed for macos_arm64 and linux_x64); it is a small widening outside the release commands.
- 2026-12-23, E09: The rebuild of the packages from the tag, after the tag is set, can still fail; the same command goes on. A release that was already published would make gh fail on the duplicate.
- 2026-12-23, E13-T01: Merging a hotfix back into develop can conflict in plan.md, because both sides edit it near the end; fix finish (T06) must handle plan.md
- 2026-12-23, E13: fix ship and fix finish were only run against a stand-in gh, never against real GitHub; the first real hotfix or release will be the test
- 2026-12-23, E13: The release notes of a release do not list release-fix epics
- 2026-12-23, E15: install.sh and the packages were only run against a local release folder, never against a real GitHub release: the first real use is the release 0.2.0, whose linux_x64 package is built in Docker by scripts/build-package.sh
- 2026-12-23, E15: The page of gh-pages (PR 303) is already published, but its install line has no package to fetch until release 0.2.0 is shipped
- 2026-12-23, E15: install.sh resolves the latest version by the redirect of github.com/.../releases/latest and takes any later release, also one that is not for this platform; no signature of the packages, only their checksum
- 2026-12-23, E10: update, migrate kit and migrate all have no run against a real GitHub release or a real old project; only stand-ins and fixtures
- 2026-12-23, E10: the old plan is converted by the agent with the developer's approval; migrate all --apply only moves files and writes the kit
- 2026-12-23, E10: the release package has no signature, only a checksum
- 2026-12-23, E10: migrate all --apply asks on standard input only and has no flag for a run without questions
- 2026-12-23, E09: release 0.2.0 shipped a program that reports 0.1.0, because `Cargo.toml` and `.devflow/version` were never raised and no command compares them with the release; `devflow update` takes the release for newer on every run. E21 pays it, release 0.3.0 is the first with the right number
- 2026-12-23, E15: the Linux package is built on Debian in Docker and links glibc, so it can fail on an older Linux; a build for `x86_64-unknown-linux-musl` would run on any
- 2026-12-23, E09: a local build of the Linux package needs a Docker that runs x86 well (OrbStack); under qemu it hangs. E23 adds the build on the host of the code
- 2026-12-23, E21: The version check in release ship (and in fix ship through full_qa) has no test of its own, because ship needs the developer's terminal; the same check is proven in release verify. E23 pays it.
