#!/usr/bin/env bash
# Birleşme ve testler bittikten sonra son adım: bilinen geçici şeyleri temizler.
#   scripts/temizle.sh            yalnızca LİSTELER (varsayılan, hiçbir şey silmez)
#   scripts/temizle.sh --uygula   listelenenleri siler
# Silinenler (yalnızca bunlar):
#   1. develop'a birleşmiş yerel feature/* ve hotfix/* dalları
#   2. Bitmiş dondurulmuş QA kopyaları (../.qa-worktrees/*) ve eskimiş worktree kayıtları
#   3. Uzak dalı silinmiş izleme dalları (git fetch --prune)
#   4. qa.conf içindeki TEMP_PATHS ve TEMP_DOCKER_IMAGES (yalnızca orada adı yazılanlar)
# Silinmeyenler: main, develop, release/*, açık epik worktree'si, loglar/raporlar, etiketler.
set -u
cd "$(dirname "$0")/.." || exit 2
[ -f scripts/qa.conf ] && . scripts/qa.conf
APPLY=0; [ "${1:-}" = "--uygula" ] && APPLY=1
say() { echo "$@"; }
run() { if [ "$APPLY" = 1 ]; then "$@"; fi; }

cur=$(git rev-parse --abbrev-ref HEAD)
say "== Birleşmiş yerel dallar =="
for b in $(git branch --merged develop --format='%(refname:short)' | grep -E '^(feature|hotfix)/' ); do
  [ "$b" = "$cur" ] && { say "  (atlandı, bulunulan dal) $b"; continue; }
  say "  dal: $b"; run git branch -d "$b"
done

say "== QA worktree'leri =="
for w in $(git worktree list --porcelain | awk '/^worktree /{print $2}' | grep '/\.qa-worktrees/'); do
  lbl=$(basename "$w" | sed -n 's/^epic-\(E[0-9]*\)-rc[0-9]*$/\1/p')
  if [ -n "$lbl" ] && ! grep -q '^RESULT:' "logs/qa/$lbl.md" 2>/dev/null; then
    say "  ATLANDI (tam QA henüz bitmedi veya raporu yok): $w"; continue
  fi
  say "  worktree: $w"; run git worktree remove --force "$w"
done
run git worktree prune

say "== Uzakta silinmiş izleme dalları =="
git remote | grep -q . && { if [ "$APPLY" = 1 ]; then git fetch --prune; else git remote prune --dry-run origin 2>/dev/null | sed 's/^/  /'; fi; } || say "  (uzak depo yok)"

say "== Geçici dosyalar =="
for p in ${TEMP_PATHS:-}; do
  case "$p" in /*|*..*) say "  ATLANDI (güvensiz yol): $p"; continue ;; esac
  [ -e "$p" ] && { say "  yol: $p"; run rm -rf -- "$p"; }
done

say "== Geçici Docker imajları =="
if [ -z "${TEMP_DOCKER_IMAGES:-}" ]; then say "  (qa.conf'ta TEMP_DOCKER_IMAGES boş, Docker'a dokunulmadı)"
elif ! command -v docker >/dev/null; then say "  (docker yok)"
else for im in $TEMP_DOCKER_IMAGES; do
    if docker image inspect "$im" >/dev/null 2>&1; then say "  imaj: $im"; run docker image rm "$im"; fi
  done
fi

[ "$APPLY" = 1 ] && say "Temizlik tamam." || say "Hiçbir şey silinmedi. Silmek için: scripts/temizle.sh --uygula (önce kullanıcıya göster, onay al)."
