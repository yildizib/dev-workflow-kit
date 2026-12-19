---
name: devflow
description: Set up and maintain the dev-workflow-kit in a project, and run its QA gates. `/devflow init` adds the workflow skeleton (AGENTS.md, docs, scripts, plan, git hooks) to the current project; `/devflow update` brings an existing project up to the installed kit version; `/devflow gate` runs the layered QA and epic closing gate. Also use when planning epics or sub-tasks, finishing a sub-task or an epic, or when told "run QA" or "close the epic".
---

# devflow

One skill for the whole kit. The project directory is the current working directory unless the user names another.

The helper script lives next to this file: `scripts/devflow.sh`. Call it by its absolute path (this skill's directory plus `scripts/devflow.sh`).

## `/devflow init`

1. Run `scripts/devflow.sh init --project <project-dir>`. It copies the skeleton without overwriting anything that exists, installs the git hooks and writes `.devflow/version` and `.devflow/manifest.tsv` (commit both).
2. Inspect the project (language, build tool, test runner, repo provider) and fill in `scripts/qa.conf` and the "Project profile" section of `AGENTS.md`. Show the user what you wrote.
3. Tell the user to set the default branch to `develop` and enable branch protection for `main` and `develop` (see `docs/workflow/git-workflow.md`).

## `/devflow update`

1. Run `scripts/devflow.sh update --project <project-dir>` (dry run). Show the user the list.
2. After the user approves, run it again with `--apply`.
3. For every `<file>.new` it wrote (a file the project had changed itself), merge the new kit content into the project file by hand, show the user the result, then delete the `.new` file.
4. Commit the updated `.devflow/` files with the rest, following the project's git workflow.

Never touch project-owned files: `scripts/qa.conf`, `plan/`, `logs/`. The script already skips them.

## `/devflow gate`

Layered QA and epic closing gate. Read `docs/qa/epic-qa-gate.md` in the project and follow it: quick layer on every change, contract test when a sub-task finishes, full QA in the background when an epic finishes (`scripts/full_qa.sh --freeze <epic>`), close with `scripts/verify.py close <epic>`.

If the project has no `docs/qa/epic-qa-gate.md`, run `/devflow init` first.
