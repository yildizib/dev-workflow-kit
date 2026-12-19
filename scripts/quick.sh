#!/usr/bin/env bash
# Quick layer: runs the quick commands from qa.conf in order, stops at the first failure.
set -u
cd "$(dirname "$0")/.." || exit 2
# shellcheck disable=SC1091
[ -f scripts/qa.conf ] && . scripts/qa.conf

run() {
  local name=$1 cmd=$2
  if [ -z "$cmd" ]; then echo "- $name: SKIPPED (no command in qa.conf)"; return 0; fi
  echo "- $name: $cmd"
  if ! bash -c "$cmd"; then echo "RED: $name"; exit 1; fi
}

run "static-check" "${STATIC_CMD:-}"
run "format" "${FORMAT_CMD:-}"
run "unused-imports" "${UNUSED_CMD:-}"
run "impact" "${IMPACT_CMD:-}"
run "targeted-tests" "${QUICK_TEST_CMD:-}"
run "contract-test" "${CONTRACT_CMD:-}"
echo "GREEN"
