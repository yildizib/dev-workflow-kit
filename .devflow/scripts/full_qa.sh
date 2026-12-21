#!/usr/bin/env bash
# Full QA (epic gate).
#   .devflow/scripts/full_qa.sh --freeze <epic>      tag the code, start full QA in the background in a separate worktree
#   .devflow/scripts/full_qa.sh <label> [report-dir]   run full QA on the code in this directory
set -u
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"

if [ "${1:-}" = "--freeze" ]; then
  EPIC=${2:?epic label required, e.g. E01}
  TAG="epic-$EPIC-rc"; N=1
  # If the same epic runs again (after a red report), avoid a tag clash: -rc2, -rc3 ...
  while git -C "$ROOT" rev-parse -q --verify "refs/tags/$TAG" >/dev/null; do N=$((N + 1)); TAG="epic-$EPIC-rc$N"; done
  # E16: the local grant state of .claude/settings.json (unstaged only) is not part of the tag, so it does not count.
  if [ -n "$(git -C "$ROOT" status --porcelain | grep -v '^ M \.claude/settings\.json$')" ]; then
    echo "There are uncommitted changes. Commit first." >&2; exit 1
  fi
  git -C "$ROOT" tag "$TAG" || exit 1
  WT="$ROOT/../.qa-worktrees/$(basename "$ROOT")-$TAG"   # the folder is shared by projects next to each other
  git -C "$ROOT" worktree add --detach "$WT" "$TAG" || { git -C "$ROOT" tag -d "$TAG" >/dev/null; exit 1; }
  mkdir -p "$ROOT/docs/logs/qa"
  export FULL_QA_SRC="$ROOT" FULL_QA_TAG="$TAG"
  nohup bash "$WT/.devflow/scripts/full_qa.sh" "$EPIC" "$ROOT/docs/logs/qa" > "$ROOT/docs/logs/qa/$EPIC.out" 2>&1 &
  echo "Full QA started in the background. Tag: $TAG  Report: docs/logs/qa/$EPIC.md"
  exit 0
fi

LABEL=${1:-manual}
OUT=${2:-$ROOT/docs/logs/qa}
cd "$ROOT" || exit 2
# shellcheck disable=SC1091
[ -f .devflow/qa.conf ] && . .devflow/qa.conf
export EPIC="$LABEL"   # commands can use this to filter the epic's tagged scenarios (e.g. pytest -k "$EPIC")
export JUNIT_GLOB="${JUNIT_GLOB:-}" TEST_DIRS="${TEST_DIRS:-tests test src/test __tests__ spec}"
# E18: which files the epic changed, in the variables of quick.sh, so a command in qa.conf can limit itself to them.
# QUICK_ALL=1 (check everything) for a release or any other label, and when no commit names an issue of the epic.
QUICK_ALL=1; CHANGED_FILES=""; CHANGED_SH=""; CHANGED_PY=""; EPIC_COMMITS=""; SCOPE="everything"
if echo "$LABEL" | grep -Eq '^E[0-9]+$' && [ -f .devflow/scripts/verify.py ] && command -v python3 >/dev/null; then
  CHANGED_FILES="$(python3 .devflow/scripts/verify.py scope "$LABEL")" || CHANGED_FILES=""
  if [ -n "$CHANGED_FILES" ]; then
    QUICK_ALL=0
    EPIC_COMMITS="$(python3 .devflow/scripts/verify.py scope "$LABEL" --commits)"
    while IFS= read -r f; do
      [ -f "$f" ] || continue   # deleted since; it stays in CHANGED_FILES
      case "$f" in
        *.py) CHANGED_PY="$CHANGED_PY $f" ;;
        *.sh|.devflow/scripts/hooks/*) CHANGED_SH="$CHANGED_SH $f" ;;
      esac
    done <<< "$CHANGED_FILES"
    CHANGED_PY="${CHANGED_PY# }"; CHANGED_SH="${CHANGED_SH# }"
    SCOPE="$(echo "$CHANGED_FILES" | wc -l | tr -d ' ') files changed by $LABEL"
  else
    SCOPE="everything (no commit found that names an issue of $LABEL)"
  fi
fi
export QUICK_ALL CHANGED_FILES CHANGED_SH CHANGED_PY EPIC_COMMITS
mkdir -p "$OUT"
REPORT="$OUT/$LABEL.md"
STATUS=GREEN
{
  echo "# Full QA: $LABEL"
  echo "commit: $(git rev-parse --short HEAD 2>/dev/null || echo none)"
  echo "date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "- scope: $SCOPE"
} > "$REPORT"

step() {
  local name=$1 cmd=$2 t0 t1 res
  if [ -z "$cmd" ]; then echo "- $name: SKIPPED" >> "$REPORT"; return; fi
  t0=$(date +%s)
  if bash -c "$cmd" > "$OUT/$LABEL.$name.log" 2>&1; then res=PASS; else res=FAIL; STATUS=RED; fi
  t1=$(date +%s)
  echo "- $name: $res ($((t1 - t0)) s)" >> "$REPORT"
  if [ "$res" = FAIL ]; then
    tail -n 15 "$OUT/$LABEL.$name.log" | sed 's/^/    /' >> "$REPORT"
    if [ "${FAIL_FAST:-0}" = 1 ]; then
      echo "- (FAIL_FAST: stopped at the first failure, remaining steps did not run)" >> "$REPORT"
      echo "RESULT: RED" >> "$REPORT"; exit 1
    fi
  fi
}

# An empty configuration must not look like a pass: at least one step that runs tests is required.
if [ -z "${QUICK_TEST_CMD:-}${CONTRACT_CMD:-}${INTEGRATION_CMD:-}${REGRESSION_CMD:-}${COVERAGE_CMD:-}${SCREEN_CMD:-}${SMOKE_CMD:-}" ]; then
  echo "- configuration: FAIL (no test command in .devflow/qa.conf)" >> "$REPORT"; STATUS=RED
fi
# The frozen copy is a fresh checkout without installed dependencies (node_modules, .venv): install them first.
step setup "${SETUP_CMD:-}"
step static-check "${STATIC_CMD:-}"
step format "${FORMAT_CMD:-}"
step unused-imports "${UNUSED_CMD:-}"
step build "${BUILD_CMD:-}"
step targeted-tests "${QUICK_TEST_CMD:-}"
step contract-test "${CONTRACT_CMD:-}"
step integration "${INTEGRATION_CMD:-}"
step regression "${REGRESSION_CMD:-}"
step coverage "${COVERAGE_CMD:-}"
step screen-tests "${SCREEN_CMD:-}"
step db-check "${DB_CHECK_CMD:-}"
step smoke-test "${SMOKE_CMD:-}"
step real-push "${PUSH_CMD:-}"
step secrets-scan "${SECRETS_CMD:-}"
step dependency-scan "${DEPS_CMD:-}"
# Evidence linking: links test results to acceptance criteria (E01-C1), writes docs/plan/epics/<epic>/evidence.json + verification.md.
# When running in a frozen copy, the evidence is written to the main working directory (it must be committed).
if echo "$LABEL" | grep -Eq '^E[0-9]+$' && [ -f .devflow/scripts/verify.py ] && command -v python3 >/dev/null; then
  EVIDENCE_OUT=$(python3 .devflow/scripts/verify.py evidence "$LABEL" --tag "${FULL_QA_TAG:-$LABEL}" \
    --commit "$(git rev-parse --short HEAD 2>/dev/null || echo none)" --junit "$JUNIT_GLOB" \
    --write "${FULL_QA_SRC:-$ROOT}" --source "$ROOT" 2>&1) && echo "- evidence-linking: PASS ($EVIDENCE_OUT)" >> "$REPORT" \
    || { echo "- evidence-linking: FAIL ($EVIDENCE_OUT)" >> "$REPORT"; STATUS=RED; }
fi
echo "RESULT: $STATUS" >> "$REPORT"
[ "$STATUS" = GREEN ]
