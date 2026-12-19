---
name: devflow
description: Set up and maintain the dev-workflow-kit in a project, and run its QA gates. `/devflow init` adds the workflow skeleton (AGENTS.md, docs, scripts, plan, git hooks) to the current project; `/devflow update` brings an existing project up to the installed kit version; `/devflow gate` runs the layered QA and epic closing gate; `/devflow permissions` shows which steps the agent may do without asking. Also use when planning epics or sub-tasks, finishing a sub-task or an epic, or when told "run QA" or "close the epic".
---

# devflow

One skill for the whole kit. The project directory is the current working directory unless the user names another.

The helper script lives next to this file: `scripts/devflow.sh`. Call it by its absolute path (this skill's directory plus `scripts/devflow.sh`).

## `/devflow init`

1. Run `scripts/devflow.sh init --project <project-dir>`. It copies the skeleton without overwriting anything that exists, installs the git hooks and writes `.devflow/version` and `.devflow/manifest.tsv` (commit both).
2. Resolve every `ATTENTION` line the script printed: show the user a merged version of that file and write it after they agree.
3. Fill in `scripts/qa.conf` (next section) and `docs/project-profile.md`.
4. Tell the user to set the default branch to `develop` and enable branch protection for `main` and `develop` (see `docs/workflow/git-workflow.md`).

### Filling `scripts/qa.conf`

Derive the commands from the project; do not guess and do not ask the user what the repository already answers.

1. **Read the evidence**, in this order: CI workflows, `Makefile`/`justfile`, the scripts in `package.json`, then tool configuration (`pyproject.toml`, `tox.ini`, `build.gradle`, `pubspec.yaml`, `Cargo.toml`, `go.mod`, linter and formatter configs), lock files (they tell the package manager) and the test folders. A command the project already uses wins over a generic one.
2. **Fill only what exists.** Use a tool only if the project configures or depends on it. Leave the rest empty and add a comment with the reason, e.g. `CONTRACT_CMD=""  # no contract tests yet`. Never put in `true` or `echo` to get a green result.
3. **Keep the quick layer quick** (seconds): check-only formatter, linter, unit tests. Slow, network or device tests go to the epic gate steps. Set `JUNIT_GLOB` together with the test option that writes JUnit XML, and `TEST_DIRS` to the real test folders. Set `SETUP_CMD` to the command that installs the dependencies (`npm ci`, `uv sync`, ...): full QA runs it first, because the frozen copy is a fresh checkout without them.
4. **Try it.** Run the quick-layer commands once with `scripts/quick.sh`. Before running anything else, read what it does; do not run commands that deploy, send, or touch shared or production systems. If a command fails, tell apart a wrong command (fix it) from a real problem in the project (report it, do not hide it).
5. **Show the user a table**: step, command, where it came from, result of the trial run. Then list the gaps (e.g. no secrets scanner, no coverage threshold) as suggestions. Do not install tools or add dependencies without approval.

On `/devflow update`, `qa.conf` is not overwritten. If the project gained a tool or test folder since, propose the change and write it after the user agrees.

## `/devflow update`

1. Run `scripts/devflow.sh update --project <project-dir>` (dry run). Show the user the list (`ADD` also covers project-owned files the project lacks, such as `docs/project-profile.md`), `REMOVE` lines in particular (files the kit no longer has; only unchanged ones are removed).
2. After the user approves, run it again with `--apply`.
3. For every `<file>.new` it wrote (a file the project had changed itself), merge the new kit content into the project file by hand, show the user the result, then delete the `.new` file. If `AGENTS.md` conflicts and the project's copy still holds the old "Project profile" block, move its values into `docs/project-profile.md` while merging.
4. Commit the updated `.devflow/` files with the rest, following the project's git workflow.

The script never overwrites project-owned files: `scripts/qa.conf`, `docs/project-profile.md`, `plan/epics/`, `plan/STATUS.md` and `logs/`. The plan README and templates under `plan/` are kit files and are updated. Change `qa.conf` only together with the user (see above).

## `/devflow permissions`

1. Run `python3 scripts/grants.py` in the project and show the result.
2. Ask which permissions the user wants to grant or revoke, if they did not say. They can choose single names or `all`.
3. Give them the command to run in their own terminal, e.g. `python3 scripts/grants.py grant pr-open pr-merge`. Never run `grant` or `revoke` yourself and never edit `.claude/settings.json` for this: the agent does not give itself permissions.

A granted step still needs its proof (`docs/workflow/git-workflow.md`, section 10). If the guard asks, the proof is missing: say which one.

## `/devflow gate`

Layered QA and epic closing gate. Read `docs/qa/epic-qa-gate.md` in the project and follow it: quick layer on every change, contract test when a sub-task finishes, full QA in the background when an epic finishes (`scripts/full_qa.sh --freeze <epic>`), close with `scripts/verify.py close <epic>`.

If the project has no `docs/qa/epic-qa-gate.md`, run `/devflow init` first.
