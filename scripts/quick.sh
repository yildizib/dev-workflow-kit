#!/usr/bin/env bash
# Hızlı katman: qa.conf içindeki hızlı komutları sırayla çalıştırır, ilk hatada durur.
set -u
cd "$(dirname "$0")/.." || exit 2
# shellcheck disable=SC1091
[ -f scripts/qa.conf ] && . scripts/qa.conf

run() {
  local name=$1 cmd=$2
  if [ -z "$cmd" ]; then echo "- $name: ATLANDI (qa.conf'ta komut yok)"; return 0; fi
  echo "- $name: $cmd"
  if ! bash -c "$cmd"; then echo "KIRMIZI: $name"; exit 1; fi
}

run "kod-kontrolu" "${STATIC_CMD:-}"
run "format" "${FORMAT_CMD:-}"
run "gereksiz-import" "${UNUSED_CMD:-}"
run "etkilenen-yerler" "${IMPACT_CMD:-}"
run "hedefli-testler" "${QUICK_TEST_CMD:-}"
run "sozlesme-testi" "${CONTRACT_CMD:-}"
echo "YESIL"
