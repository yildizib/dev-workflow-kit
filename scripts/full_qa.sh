#!/usr/bin/env bash
# Tam QA (epik kapısı).
#   scripts/full_qa.sh --freeze <epik>      kodu etiketle, ayrı worktree'de arka planda tam QA başlat
#   scripts/full_qa.sh <etiket> [rapor-dizini]   tam QA'yı bu dizindeki kodda çalıştır
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

if [ "${1:-}" = "--freeze" ]; then
  EPIC=${2:?epik etiketi gerekli, örn: E01}
  TAG="epic-$EPIC-rc"; N=1
  # Aynı epik tekrar koşulursa (kırmızı rapordan sonra) etiket çakışmasın: -rc2, -rc3 ...
  while git -C "$ROOT" rev-parse -q --verify "refs/tags/$TAG" >/dev/null; do N=$((N + 1)); TAG="epic-$EPIC-rc$N"; done
  if [ -n "$(git -C "$ROOT" status --porcelain)" ]; then
    echo "Commit edilmemiş değişiklik var. Önce commit edin." >&2; exit 1
  fi
  git -C "$ROOT" tag "$TAG" || exit 1
  WT="$ROOT/../.qa-worktrees/$TAG"
  git -C "$ROOT" worktree add --detach "$WT" "$TAG" || exit 1
  mkdir -p "$ROOT/logs/qa"
  export FULL_QA_SRC="$ROOT" FULL_QA_TAG="$TAG"
  nohup bash "$WT/scripts/full_qa.sh" "$EPIC" "$ROOT/logs/qa" > "$ROOT/logs/qa/$EPIC.out" 2>&1 &
  echo "Tam QA arka planda başladı. Etiket: $TAG  Rapor: logs/qa/$EPIC.md"
  exit 0
fi

LABEL=${1:-manual}
OUT=${2:-$ROOT/logs/qa}
cd "$ROOT" || exit 2
# shellcheck disable=SC1091
[ -f scripts/qa.conf ] && . scripts/qa.conf
export EPIC="$LABEL"   # komutlar epiğin etiketli senaryolarını süzmek için kullanabilir (örn. pytest -k "$EPIC")
export JUNIT_GLOB="${JUNIT_GLOB:-}" TEST_DIRS="${TEST_DIRS:-tests test src/test __tests__ spec}"
mkdir -p "$OUT"
REPORT="$OUT/$LABEL.md"
STATUS=GREEN
{
  echo "# Tam QA: $LABEL"
  echo "commit: $(git rev-parse --short HEAD 2>/dev/null || echo yok)"
  echo "tarih: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
} > "$REPORT"

step() {
  local name=$1 cmd=$2 t0 t1 res
  if [ -z "$cmd" ]; then echo "- $name: ATLANDI" >> "$REPORT"; return; fi
  t0=$(date +%s)
  if bash -c "$cmd" > "$OUT/$LABEL.$name.log" 2>&1; then res=PASS; else res=FAIL; STATUS=RED; fi
  t1=$(date +%s)
  echo "- $name: $res ($((t1 - t0)) sn)" >> "$REPORT"
  if [ "$res" = FAIL ]; then
    tail -n 15 "$OUT/$LABEL.$name.log" | sed 's/^/    /' >> "$REPORT"
    if [ "${FAIL_FAST:-0}" = 1 ]; then
      echo "- (FAIL_FAST: ilk hatada duruldu, kalan adımlar koşmadı)" >> "$REPORT"
      echo "RESULT: RED" >> "$REPORT"; exit 1
    fi
  fi
}

step kod-kontrolu "${STATIC_CMD:-}"
step format "${FORMAT_CMD:-}"
step gereksiz-import "${UNUSED_CMD:-}"
step derleme "${BUILD_CMD:-}"
step hedefli-testler "${QUICK_TEST_CMD:-}"
step sozlesme-testi "${CONTRACT_CMD:-}"
step entegrasyon "${INTEGRATION_CMD:-}"
step regresyon "${REGRESSION_CMD:-}"
step coverage "${COVERAGE_CMD:-}"
step ekran-testleri "${SCREEN_CMD:-}"
step db-dogrulama "${DB_CHECK_CMD:-}"
step duman-testi "${SMOKE_CMD:-}"
step gercek-push "${PUSH_CMD:-}"
step gizli-bilgi-taramasi "${SECRETS_CMD:-}"
step bagimlilik-taramasi "${DEPS_CMD:-}"
# Kanıt bağlama: test sonuçlarını kabul kriterlerine (E01-K1) bağlar, plan/epics/<epik>/kanit.json + verification.md yazar.
# Dondurulmuş kopyada koşuyorsa kanıt ana çalışma dizinine yazılır (commit edilmesi gerekir).
if echo "$LABEL" | grep -Eq '^E[0-9]+$' && [ -f scripts/dogrula.py ] && command -v python3 >/dev/null; then
  KANIT_OUT=$(python3 scripts/dogrula.py kanit "$LABEL" --etiket "${FULL_QA_TAG:-$LABEL}" \
    --commit "$(git rev-parse --short HEAD 2>/dev/null || echo yok)" --junit "$JUNIT_GLOB" \
    --yaz "${FULL_QA_SRC:-$ROOT}" --kaynak "$ROOT" 2>&1) && echo "- kanit-baglama: PASS ($KANIT_OUT)" >> "$REPORT" \
    || { echo "- kanit-baglama: FAIL ($KANIT_OUT)" >> "$REPORT"; STATUS=RED; }
fi
echo "RESULT: $STATUS" >> "$REPORT"
[ "$STATUS" = GREEN ]
