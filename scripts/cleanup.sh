#!/usr/bin/env bash
# Final step after merge and tests: cleans up known temporary things.
#   scripts/cleanup.sh            only LISTS (default, deletes nothing)
#   scripts/cleanup.sh --apply    deletes the listed items
# Deleted (only these):
#   1. local feature/* and hotfix/* branches merged into develop (or main if there is no develop),
#      or whose remote branch is gone (squash-merged and deleted on the remote)
#   2. Finished frozen QA copies (../.qa-worktrees/*) and stale worktree records
#   3. Tracking branches whose remote branch was deleted (git fetch --prune)
#   4. TEMP_PATHS and TEMP_DOCKER_IMAGES in qa.conf (only those named there)
# Not deleted: main, develop, release/*, an open epic worktree, logs/reports, tags.
set -u
cd "$(dirname "$0")/.." || exit 2
[ -f scripts/qa.conf ] && . scripts/qa.conf
APPLY=0; [ "${1:-}" = "--apply" ] && APPLY=1
say() { echo "$@"; }
run() { if [ "$APPLY" = 1 ]; then "$@"; fi; }

cur=$(git rev-parse --abbrev-ref HEAD)
BASE=develop; git show-ref --verify --quiet refs/heads/develop || BASE=main
say "== Merged local branches (base: $BASE) =="
if [ "$APPLY" = 1 ] && git remote | grep -q .; then git fetch --prune >/dev/null 2>&1; fi
merged=$(git branch --merged "$BASE" --format='%(refname:short)' 2>/dev/null | grep -E '^(feature|hotfix)/' || true)
gone=$(git for-each-ref --format='%(refname:short) %(upstream:track)' refs/heads | awk '$2=="[gone]"{print $1}' | grep -E '^(feature|hotfix)/' || true)
for b in $merged; do
  [ "$b" = "$cur" ] && { say "  (skipped, current branch) $b"; continue; }
  say "  branch: $b"; run git branch -d "$b"
done
for b in $gone; do
  echo "$merged" | grep -qx "$b" && continue
  [ "$b" = "$cur" ] && { say "  (skipped, current branch) $b"; continue; }
  say "  branch (remote gone, squash-merged): $b"; run git branch -D "$b"
done

say "== QA worktrees =="
for w in $(git worktree list --porcelain | awk '/^worktree /{print $2}' | grep '/\.qa-worktrees/'); do
  lbl=$(basename "$w" | sed -n 's/^epic-\(E[0-9]*\)-rc[0-9]*$/\1/p')
  if [ -n "$lbl" ] && ! grep -q '^RESULT:' "logs/qa/$lbl.md" 2>/dev/null; then
    say "  SKIPPED (full QA has not finished or has no report): $w"; continue
  fi
  say "  worktree: $w"; run git worktree remove --force "$w"
done
run git worktree prune

say "== Tracking branches deleted on the remote =="
git remote | grep -q . && { if [ "$APPLY" = 1 ]; then git fetch --prune; else git remote prune --dry-run origin 2>/dev/null | sed 's/^/  /'; fi; } || say "  (no remote)"

say "== Temporary files =="
for p in ${TEMP_PATHS:-}; do
  case "$p" in /*|*..*) say "  SKIPPED (unsafe path): $p"; continue ;; esac
  [ -e "$p" ] && { say "  path: $p"; run rm -rf -- "$p"; }
done

say "== Temporary Docker images =="
if [ -z "${TEMP_DOCKER_IMAGES:-}" ]; then say "  (TEMP_DOCKER_IMAGES is empty in qa.conf, Docker untouched)"
elif ! command -v docker >/dev/null; then say "  (no docker)"
else for im in $TEMP_DOCKER_IMAGES; do
    if docker image inspect "$im" >/dev/null 2>&1; then say "  image: $im"; run docker image rm "$im"; fi
  done
fi

[ "$APPLY" = 1 ] && say "Cleanup done." || say "Nothing was deleted. To delete: scripts/cleanup.sh --apply (show the user first, get approval)."
