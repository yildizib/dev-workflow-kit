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
mkdir -p "$OUT"
REPORT="$OUT/$LABEL.md"
STATUS=GREEN
{
  echo "# Full QA: $LABEL"
  echo "commit: $(git rev-parse --short HEAD 2>/dev/null || echo none)"
  echo "date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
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
