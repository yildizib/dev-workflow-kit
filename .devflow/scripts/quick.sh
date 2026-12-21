#!/usr/bin/env bash
# Quick layer: runs the quick commands from qa.conf in order, stops at the first failure.
# A green run on a clean tree leaves a receipt (the fingerprint of the staged content, per worktree,
# in the git directory); the pre-commit hook accepts a commit only with a receipt for exactly that content.
set -u
cd "$(dirname "$0")/../.." || exit 2
# shellcheck disable=SC1091
[ -f .devflow/qa.conf ] && . .devflow/qa.conf

# A receipt is valid only for a green run of exactly this content: drop any older one first.
RECEIPT=""
if git rev-parse --git-dir >/dev/null 2>&1; then
  RECEIPT="$(git rev-parse --absolute-git-dir)/devflow-quick-receipt"
  rm -f "$RECEIPT"
fi

# E14: which files the staged change touches, so a command in qa.conf can limit itself to them.
# QUICK_ALL=1 when there is no usable list (not a git repository, nothing staged): check everything.
# CHANGED_FILES also names deleted files and the old name of a renamed one: their tests must run (E17-C3).
# CHANGED_SH and CHANGED_PY hold existing files only, space-separated; a name with a space is not supported.
QUICK_ALL=1; CHANGED_FILES=""; CHANGED_SH=""; CHANGED_PY=""
if git rev-parse --git-dir >/dev/null 2>&1; then
  EXISTING="$(git -c core.quotepath=off diff --cached --no-renames --name-only --diff-filter=ACMT)"
  if [ -n "$EXISTING" ]; then
    QUICK_ALL=0
    CHANGED_FILES="$(git -c core.quotepath=off diff --cached --no-renames --name-only)"
    while IFS= read -r f; do
      case "$f" in
        *.py) CHANGED_PY="$CHANGED_PY $f" ;;
        *.sh|.devflow/scripts/hooks/*) CHANGED_SH="$CHANGED_SH $f" ;;
      esac
    done <<< "$EXISTING"
    CHANGED_PY="${CHANGED_PY# }"; CHANGED_SH="${CHANGED_SH# }"
  fi
fi
export QUICK_ALL CHANGED_FILES CHANGED_SH CHANGED_PY

RAN=0
run() {
  local name=$1 cmd=$2
  if [ -z "$cmd" ]; then echo "- $name: SKIPPED (no command in qa.conf)"; return 0; fi
  echo "- $name: $cmd"; RAN=$((RAN + 1))
  if ! bash -c "$cmd"; then echo "RED: $name"; exit 1; fi
}

run "static-check" "${STATIC_CMD:-}"
run "format" "${FORMAT_CMD:-}"
run "unused-imports" "${UNUSED_CMD:-}"
run "impact" "${IMPACT_CMD:-}"
run "targeted-tests" "${QUICK_TEST_CMD:-}"
run "contract-test" "${CONTRACT_CMD:-}"
if [ "$RAN" = 0 ]; then echo "NOT CONFIGURED: no quick-layer command in .devflow/qa.conf, nothing was checked." >&2; exit 2; fi
if [ -n "$RECEIPT" ]; then
  # E15: the local grant state of .claude/settings.json (grants.py rewrites the working copy) is not part of what is
  # committed; tolerate it when that file is not staged. Any other unstaged change or untracked file still stops it.
  EXCLUDE=()
  git diff --cached --quiet -- .claude/settings.json && EXCLUDE=(':(exclude).claude/settings.json')
  if ! git diff --quiet -- . ${EXCLUDE[@]+"${EXCLUDE[@]}"} || [ -n "$(git ls-files --others --exclude-standard)" ]; then
    echo "- receipt: not saved, there are unstaged changes or untracked files. Stage everything you commit (git add) and set the rest aside, then run this again."
  elif tree=$(git write-tree 2>/dev/null); then
    echo "$tree" > "$RECEIPT"; echo "- receipt: saved for the staged content ($tree)"
  else
    echo "- receipt: not saved, the staged content could not be fingerprinted (unresolved merge?)"
  fi
fi
echo "GREEN"
