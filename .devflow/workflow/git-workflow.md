# Git workflow guideline

The same in every project. It applies even when working alone: the PR is your quality gate when you work by yourself.

## 0. Tool: gh or glab

If the repo is **on GitHub, all remote operations use the `gh` CLI**: opening and closing issues, opening and merging PRs, releases and tags. On GitLab, use `glab`. Whichever the project uses is written in `docs/project-profile.md`.

| Task | GitHub (`gh`) | GitLab (`glab`) |
|---|---|---|
| Log in | `gh auth login` | `glab auth login` |
| Open issue | `gh issue create --title "..." --body-file ...` | `glab issue create --title "..." --description "..."` |
| Open PR / MR | `gh pr create --base develop --title "#42 ..." --body "Closes #42"` | `glab mr create --target-branch develop --title "#42 ..." --description "Closes #42"` |
| Merge | `gh pr merge --squash --delete-branch` | `glab mr merge --squash --remove-source-branch` |
| Release | `gh release create v1.4.0 --notes-file ...` | `glab release create v1.4.0 --notes-file ...` |
| Check status | `gh pr checks` | `glab ci status` |

GitLab settings: default branch `develop`, `main` and `develop` protected (direct push disabled, merge request required to merge), "delete source branch on merge" and "squash" enabled. On GitLab too, `Closes #42` closes the issue only when merged into the default branch.

`gh` and `glab` credentials are kept in their own keychains; no token is written to any file or the repo ([security guideline](../security/security.md)).

## 1. Core rules

- **Never commit directly** to `main` or `develop`. Every change is made on a branch and merged with a PR.
- Every task starts with an **issue**. No branch is opened without an issue.
- The branch name derives from the issue number. Commit messages carry the issue number too.
- A PR does not merge until the quick layer (format, imports, unit, mock) and the contract test are green.
- On merge, the issue closes and the local and remote branches are deleted.

## 2. Branches

| Branch | Created from | Merged into | Note |
|---|---|---|---|
| `main` | | | Released versions only. Every merge is tagged. |
| `develop` | | | Continuous integration branch. Feature PRs land here. |
| `feature/<issue-no>/<short-description>` | `develop` | `develop` | Example: `feature/42/message-pagination` |
| `release/<version>` | `develop` | `main` and `develop` | Example: `release/1.4.0` |
| `hotfix/<issue-no>/<short-description>` | `main` | `main` and `develop` | For an urgent bug in production |

**`develop` is required.** Feature PRs always land on `develop`; `main` only receives releases and hotfixes and is never the target of a feature branch. A project without a `develop` branch is not set up yet: create it from `main` and make it the default branch (section 4). `/devflow init` points out a missing `develop`, and `.devflow/scripts/cleanup.sh` deletes no feature branch without it.

The short description is lowercase, hyphen-separated, at most 4-5 words.

## 3. Lifecycle of a task

1. **Plan:** The work is written as a local task file ([Planning and tracking guideline](planning-and-tracking.md)).
2. **Issue:** For each task a GitHub (or GitLab) issue is opened with the user's approval ([issue writing guideline](issue-writing.md), template: `.github/ISSUE_TEMPLATE/task.md`). The number is written back into the task file.
3. **Branch:** `develop` is updated and the branch is created as `feature/<issue-no>/<short-description>`. The branch name is written into the task file and the status becomes `in_progress`.
4. **Development:** The [General QA standard](../qa/general-qa-standard.md) applies to every change. The commit message has the form `#42 short description` and is written in **English** (commit messages, PR/issue texts, and all `.md` files in the repo are in English, whatever language the conversation is in).
5. **Self-review before the PR:** Before opening the PR, the change (`git diff develop...HEAD`) is reviewed in a separate pass. If an AI assistant is used, this review is a separate pass by the assistant and looks at the code independently of the context in which it was written. Checked:
   - Is every acceptance criterion met, and is there a test that proves it?
   - Is there any change outside the scope? (files or behavior not named in the issue)
   - Is there any secret, unused code or import, or forgotten debug line?
   - Were the affected places and their tests evaluated?
   - Does the code follow [coding-standards.md](../../docs/coding-standards.md)?
   Findings are fixed; remaining notes go in the PR description under a "Self-review" heading.
6. **PR:** (Push and opening the PR need the user's approval.) The base branch is `develop`. The PR description contains `Closes #42`. The quick layer and contract test must be green. Right after opening it, commit `status: completed` and the PR number in the task file on the same branch and push again, so the plan and the code are merged together.
   **If a check is red:** fix the cause, not the test. After 3 fix rounds on the same check, stop and report to the user: what fails, what was tried, what you suspect.
7. **Merge:** The PR is merged with the user's approval. The default method is *squash merge* (each task is one commit on develop). It writes a new message, so repeat the `AI-Model` lines of the commits in it (section 11): `gh pr merge 43 --squash --body-file <file>`.
8. **Closing:** The issue closes by itself. The remote branch is deleted (on GitHub "auto delete" is on). The local branch is deleted. Plain `git branch -d` fails after a squash merge ("not fully merged"), because the squash commit is not one of the branch's own commits, so `.devflow/scripts/cleanup.sh` (step 10) does it: it confirms the merge through the PR first.
   ```
   git checkout develop && git pull --prune
   .devflow/scripts/cleanup.sh
   ```
9. **Check:** `python3 .devflow/scripts/verify.py audit --remote` confirms that plan, PR and issue agree ([planning guideline](planning-and-tracking.md)).

10. **Cleanup (last step, never skipped):** The merge is not finished before it. In Claude Code a hook reminds the assistant right after a merge command; after a merge on the website, `verify.py audit --remote` reports the branches left behind. After the PR is merged, the issue is closed, and the relevant tests have passed (the quick layer and contract test for a sub-task, the full QA for an epic), the known temporary things are cleaned up: local branches whose merge is confirmed (feature branches into `develop`, hotfix and release branches into `main`), finished QA worktrees, stale remote-tracking branches, temporary files, and temporary Docker images named in `qa.conf`.
    ```
    .devflow/scripts/cleanup.sh            # only lists, deletes nothing
    .devflow/scripts/cleanup.sh --apply    # deletes what was listed
    ```
    List first, show the list to the user, get approval, then `--apply`. The script touches only known temporary things: `main`, `develop`, branches whose merge cannot be confirmed, an in-progress QA worktree, logs, reports, and tags are not deleted; Docker is touched only for images named in `TEMP_DOCKER_IMAGES`. Deleting a merged feature branch is part of the workflow; every other deletion needs user approval.

## 4. Setting required for automatic issue closing

GitHub and GitLab close the issue with `Closes #42` only when the PR merges into the **default branch**. Since feature PRs go to `develop`:

- **Make `develop` the default branch** in the repo. (Settings, Branches.)
- When a release merges into `main`, the related issues are already closed.

**New, empty repository:** `develop` needs a commit to start from. Make the first commit on `main` (the hooks and the guard allow it only while the repository has no commit), create `develop` from it, and push both. `pre-push` blocks pushing to `main` and `develop`, so the user does this first push before the hooks are installed.

## 5. Branch protection (repo setting)

For `main` and `develop`:
- Direct push disabled, PR required.
- Status check (quick layer) required.
- Administrators cannot bypass the rules ("include administrators").
- Merged branches are deleted automatically.

## 6. Release

1. When `develop` is stable, `release/<version>` is created.
2. On the release branch only bug fixes and the version number change.
3. The **full QA** runs on the release branch ([Epic QA Gate guideline](../qa/epic-qa-gate.md)). Do not proceed unless green.
4. It merges into `main` with a PR and a **merge commit** (`gh pr merge --merge`), never a squash: a squash gives `main` a commit `develop` does not have, and the two drift apart. The merge commit is tagged: `v1.4.0`. Hotfixes into `main` are merged the same way.
5. The same branch merges back into `develop` (so fixes are not lost).
6. The release branch is deleted. The release notes (which issues went in) are attached to the tag.

**Version number:** `MAJOR.MINOR.PATCH`.
- MAJOR: incompatible change
- MINOR: backward-compatible new feature
- PATCH: backward-compatible bug fix

## 7. Hotfix

For a bug in production, `hotfix/<issue-no>/<description>` is created from `main`, merged into `main` with a PR, a PATCH version is tagged, and it is merged back into `develop`. The quick layer and contract test are still required; the full QA runs if possible, otherwise right afterwards.

## 8. Instructions for Claude

- Do not open a branch without an issue. First create the task file and the issue, and write the number into the file.
- Do not commit on `main` or `develop`.
- Before opening the PR, run the quick layer and contract test and do the self-review in a separate pass; write the findings in the PR description.
- Do remote operations with `gh` (GitHub) or `glab` (GitLab) according to the repo provider; read the provider from `docs/project-profile.md`.
- After every merge, also one the user did on the website, do steps 8 to 10 of section 3 without being asked: is the issue closed, update `develop`, list with `.devflow/scripts/cleanup.sh`; show the list, get approval, then `--apply`. Do not delete anything that is not on the list.
- Merge only with the user's approval or grant, tag only with the user's approval; after the merge delete the local branch. The task file was already updated in the PR.
- Do not merge a PR that changes your own rules (section 10) without asking, also when `pr-merge` is granted.
- Never delete, skip or loosen a test or lint rule to get a check green; stop after 3 fix rounds and report.
- When closing an epic, send the evidence files (`evidence.json`, `verification.md`) in a PR on the `feature/<epic-issue-no>/closing` branch.
- Pushing to the remote, opening a PR, merging, and tagging are hard-to-reverse steps: do not do them without the user's explicit approval or, where one exists, a grant (section 10).

## 9. Starter commands (GitHub, `gh`)

```
gh issue create --title "..." --body-file docs/plan/epics/E01/tasks/T03.md
git checkout develop && git pull
git checkout -b feature/42/message-pagination
gh pr create --base develop --title "#42 Message pagination" --body "Closes #42"
```

GitLab (`glab`) equivalents:

```
glab issue create --title "..." --description "$(cat docs/plan/epics/E01/tasks/T03.md)"
git checkout develop && git pull
git checkout -b feature/42/message-pagination
glab mr create --target-branch develop --title "#42 Message pagination" --description "Closes #42"
```

Note: The `gh` commands are in use; the `glab` commands were written from documentation and have not been tried; the glab grants read the output of `glab issue create` and `glab mr create` the same way, and are untried against a real GitLab. Flag names may change between versions; verify with `gh <command> --help` / `glab <command> --help`.

## 10. Enforcement: git hooks and Claude Code guard

So that the rules do not stay merely written (studies show assistants skip nearly half of written process rules), there are three layers:

| Layer | Where | What it does |
|---|---|---|
| Git hooks | `.devflow/scripts/hooks/`, install: `.devflow/scripts/install-hooks.sh` | No commit, merge commit, revert, cherry-pick or push on `main`/`develop` (fast-forward pulls are fine); branch name `feature/<issue-no>/...`; commit message contains `#<issue-no>`; the secret scan (`SECRETS_STAGED_CMD`, or `SECRETS_CMD` if that is empty) must pass; the built-in privacy scan must pass ([security guideline](../security/security.md)); an agent's commit names its `AI-Model`, on every branch; a commit with code needs a quick-layer receipt (see below). Applies to every tool and human. |
| Claude Code guard | `.claude/settings.json`, `.devflow/scripts/hooks/claude-guard.py` | Blocks the hook-skipping flag (`--no-verify`), force push, commits and pushes on main/develop, changing `core.hooksPath`, and opening a branch without an issue. Asks the user on push, PR, issue, tag and release commands, on every other `gh`/`glab` command that changes the remote, on `verify.py approve` and `cleanup.sh --apply`, and before editing `.claude/` or the hooks. If the guard file is missing (an old branch), Claude Code asks for every command. |
| Audit script | `.devflow/scripts/verify.py audit` | Lists gaps in the plan files as flags; blocks when closing an epic. |

**Permissions (grants).** By default every step above is asked. The user can grant single steps, or all of them, in their own terminal (Claude Code and GitHub only):

```
python3 .devflow/scripts/grants.py                    # show
python3 .devflow/scripts/grants.py grant pr-merge     # or several names, or: all
python3 .devflow/scripts/grants.py revoke all
```

The guard asks anyway when the proof is missing:

| Permission | Step | Proof |
|---|---|---|
| `issue-open` | `gh issue create`, `glab issue create` | The text has acceptance criteria |
| `pr-open` | `gh pr create`, `glab mr create` | `--base develop`, nothing uncommitted, last commit pushed, quick-layer receipt for it |
| `pr-merge` | `gh pr merge` | The PR targets `develop`, every check is green, quick-layer receipt for its last commit; its task file says `completed` with the PR number; the squash message keeps the `AI-Model` lines; it does not change the agent's own rules |
| `issue-close` | `gh issue close` | A merged PR from the branch `feature/<issue-no>/...` |
| `push` | `git push` | One feature branch to `origin`, no force, delete, tag or second ref; never `main`, `develop` or `gh-pages` |
| `pr-close` | `gh pr close` | An open, unmerged PR into `develop` that this session opened; no `--delete-branch` |
| `pr-edit` | `gh pr edit`, `gh pr comment`, `glab mr update`, `glab mr note` | A PR that this session opened; only title and body options |
| `issue-edit` | `gh issue edit`, `gh issue comment`, `glab issue update`, `glab issue note` | An issue that this session opened; only title and body options |
| `cleanup` | `.devflow/scripts/cleanup.sh --apply` | Branches: listed before and merge confirmed. Worktrees: full QA finished. Files and images: named in `qa.conf` |

**Merge hold.** A PR that changes what steers or checks the agent is always asked, also with a grant: `AGENTS.md`, `CLAUDE.md`, `.devflow/`, `docs/skills/`, `.claude/`, `.github/`.

Without `QUICK_TEST_CMD` there is no receipt, so PRs are always asked. The remote branch is deleted with `gh pr merge --delete-branch`. Tags, releases and merging into `main` are always asked. Force push, committing or pushing to `main`, `develop` or `gh-pages`, and deleting them (locally or on the remote) stay blocked, with or without a grant. `glab issue create`, `glab mr create`, `glab mr update`, `glab mr note`, `glab issue update` and `glab issue note` follow the grants `issue-open`, `pr-open`, `pr-edit` and `issue-edit` with the same proofs (the merge request targets `develop` with `--target-branch`). `glab mr merge`, `glab mr close`, `glab issue close` and `glab release` are always asked. The opened PRs and issues are recorded per session in `devflow-opened.json` inside the git directory. The agent cannot change the grants: the guard blocks `grant` and `revoke`, and editing `.claude/` is asked. This catches mistakes, not determined evasion.

**Proof of testing.** When `QUICK_TEST_CMD` is set in `.devflow/qa.conf`, `pre-commit` accepts a commit only if `.devflow/scripts/quick.sh` was green on exactly the content being committed. A green run on a clean tree saves a receipt (the fingerprint of the staged content, `git write-tree`) in the git directory, one per worktree; the hook only compares, it never runs tests. Daily order: `git add`, `.devflow/scripts/quick.sh`, `git commit`. Details:

- Commits that change only documentation (`.md`), `docs/plan/` or the kit state (`.devflow/version`, `.devflow/manifest.tsv`) need no receipt, and neither do commits made while a rebase, merge or cherry-pick is replaying already-checked content.
- Unstaged changes or untracked files (not ignored) still let `quick.sh` run but prevent the receipt. To commit only part of your work, set the rest aside first.
- A red or unconfigured run removes any older receipt. The receipt proves that tests ran, not that they are good.

Hooks can be bypassed with `git commit --no-verify`; that is why this flag is blocked on the Claude Code side. In Codex and OpenCode only the git hooks and the audit script are active. Run `.devflow/scripts/install-hooks.sh` once in a new repo.

## 11. AI trail: which model wrote what

Commits made by an AI agent end with these lines, next to `Co-Authored-By`:

```
AI-Model: claude-opus-5-5
AI-Thinking: high
AI-Agent: claude-code
```

The agent writes `AI-Model`; `commit-msg` blocks an agent's commit without it and adds the other two where it knows them. An agent is recognised by `CLAUDECODE` or `AI_AGENT` in its environment; for other tools (Codex, OpenCode) set `AI_AGENT=<name>`. A person's commits are not affected.

The **author stays the person**: a squash merge makes whoever opened the PR the author of the commit on `develop`, so an AI name there would be lost, and these lines survive. Filter the history with:

```
git log --grep='^AI-Model: claude-opus'            # one model family
git log --grep='^AI-Model:' --format='%h %s | %(trailers:key=AI-Model,valueonly,separator=%x2C)'
git log --grep='^AI-Model:' --invert-grep          # without an AI model
```

## 12. .gitignore: what stays out of the repo

The repo ships a ready `.gitignore` (copied into the project with `/devflow init`). Rule: **nothing that can be regenerated, is personal, or is secret is committed.** Groups:

| Group | Examples | Why |
|---|---|---|
| Local files of AI tools | `.claude/settings.local.json`, `CLAUDE.local.md`, `.claude/worktrees/`, `.opencode/node_modules/`, `.codex/auth.json` | Personal; may contain permissions or credentials. |
| Build outputs and dependencies | `node_modules/`, `dist/`, `build/`, `target/`, `.venv/`, `__pycache__/`, `coverage/`, `*.jar`, `*.apk`, `*.aab`, `*.ipa`, `*.egg-info/` | Regenerated from source, bloat the repo, fill diffs with noise. |
| Temporary files and packages | `*.log`, `*.tmp`, `*.bak`, `tmp/`, `.cache/`, `*.zip`, `*.tar.gz`, `local.properties` | Regenerable or temporary; release packages are distributed via releases, not kept in the repo. |
| Editor and operating system | `.idea/`, `.vscode/`, `.DS_Store` | Machine-specific. |
| Secret key files | `.env*` (except `.env.example`), `*.pem`, `*.key`, `*.keystore` | Secrets never enter the repo ([security guideline](../security/security.md)). |
| Working records | `docs/logs/*`, `docs/plan/STATUS.md` | Change often; the epic freeze needs a clean tree. |

Shared settings (e.g. `.claude/settings.json`, `.claude/skills/`, `.codex/config.toml`) may be committed if they are common to the team or project; local ones are not. If the project has a specific build folder, add it to `.gitignore`.

For Claude: when a new kind of file is produced (build output, cache, local setting), check before committing whether `.gitignore` covers it, and add it if not. If a tracked file is to be ignored later, use `git rm --cached <file>` and tell the user.
