# Session handoff guideline

An AI assistant starts every session without memory. This guideline answers "where did I leave off today" on a single page: `docs/plan/STATUS.md`. The planning files carry the whole work; the status file carries only **the present moment**.

## Status file (`docs/plan/STATUS.md`)

- One page, never longer than one screen. Template: `.devflow/templates/status.md`.
- **Not committed to git** (it is in `.gitignore`). Reason: a frequently changing file keeps dirtying the working tree, and the epic freeze (`full_qa.sh --freeze`) requires a clean tree. If lost, it is rebuilt from the planning files, `git log`, and open PRs/issues.
- The assistant writes and updates it. The source of truth is still the `docs/plan/` files; if they conflict, `docs/plan/` is right and the status file gets corrected.

Contents:

1. **Last updated:** date, time.
2. **Active work:** epic, sub-task, issue number, branch name.
3. **Where we left off:** 3-5 sentences. What is done, what is half done.
4. **Next step:** one concrete action (e.g. "write the contract test for T04").
5. **Open problems and blockers:** why it is waiting, what or whom it depends on.
6. **Watch out:** things not to touch, workarounds, places left half done.
7. **Last QA status:** the quick layer and the result of the latest full QA report (`docs/logs/qa/...`). If a full QA is running in the background, the tag it started with.
8. **Recent decisions:** brief only; important ones go to a decision record (ADR).

## At session start (assistant)

1. Read `AGENTS.md`.
2. Read `docs/plan/STATUS.md`. If missing, rebuild it from the checks in step 3.
3. Check consistency: `git status`, the current branch, `git log -5`, open PRs and issues (`gh` or `glab`), the latest report under `docs/logs/qa/`.
4. Run `python3 .devflow/scripts/verify.py audit --remote` (GitLab: without `--remote`); add the flags (ERROR, WARNING) to the list. If it reports branches left behind by merged PRs, do the cleanup now: `.devflow/scripts/cleanup.sh`, show the list, get approval, `--apply`.
5. Report **briefly** to the user the differences between the status file and reality (being on another branch, uncommitted changes, a red report).
6. Propose continuing with the "Next step" and proceed once confirmed.

## At session end (assistant)

1. If work is half done, bring it to a safe point: a working quick layer, a descriptive commit (on the active feature branch).
2. Update `docs/plan/STATUS.md`; make "Next step" clear enough to be the first action of the next session.
3. Sync the status of the task files and the verification file.
4. If a full QA is running in the background, note it in the status file; the result is checked at the next session start.
5. Give the user a two-sentence summary: what was done, what is next.

## When to update in between

Do not wait for session end; also update at these moments: when a sub-task finishes, when a red QA result arrives, when a blocker appears, when the branch changes.

## Instructions for Claude

- The first thing in every session is reading the status file; look at it and at the git state before asking the user "where did we leave off".
- Do not write guesses into the file. Write what you do not know as "unknown".
- Do not commit the status file and do not send it anywhere else without the user's approval.
