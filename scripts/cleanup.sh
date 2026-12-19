#!/usr/bin/env bash
# Final step after merge and tests: cleans up known temporary things.
#   scripts/cleanup.sh            only LISTS (default, deletes nothing)
#   scripts/cleanup.sh --apply    deletes the listed items
# Deleted (only these):
#   1. local feature/* and hotfix/* branches merged into develop (or main if there is no develop), and
#      squash-merged ones: the remote branch is gone and gh confirms a merged PR whose last commit is the
#      local tip. Anything that cannot be confirmed is KEPT. --apply deletes only branches that the
#      previous listing showed, at the commit it showed.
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
LIST="$(git rev-parse --absolute-git-dir)/cleanup-list"
[ "$APPLY" = 1 ] || : > "$LIST"
say "== Merged local branches (base: $BASE) =="
delete_branch() {
  local b=$1 sha; sha=$(git rev-parse "refs/heads/$b")
  if [ "$APPLY" = 0 ]; then say "  branch: $b"; echo "$b $sha" >> "$LIST"
  elif grep -qxF "$b $sha" "$LIST" 2>/dev/null; then say "  branch: $b"; git branch -D "$b"
  else say "  SKIPPED (not listed before; run without --apply first): $b"; fi
}
merged_pr_at() {  # is there a merged PR for branch $1 whose last commit is $2?
  command -v gh >/dev/null && gh pr list --state merged --head "$1" --json headRefOid --jq '.[].headRefOid' 2>/dev/null | grep -qxF "$2"
}
# Asks the remote without changing anything locally; if it cannot be reached, no branch counts as gone.
if remote_heads=$(git ls-remote --heads origin 2>/dev/null); then remote_ok=1; else remote_ok=0; fi
for b in $(git for-each-ref --format='%(refname:short)' refs/heads/feature refs/heads/hotfix); do
  [ "$b" = "$cur" ] && { say "  (skipped, current branch) $b"; continue; }
  if git merge-base --is-ancestor "$b" "$BASE"; then delete_branch "$b"; continue; fi
  [ "$remote_ok" = 1 ] && [ -n "$(git config "branch.$b.merge")" ] || continue
  echo "$remote_heads" | cut -f2 | grep -qxF "refs/heads/$b" && continue
  if merged_pr_at "$b" "$(git rev-parse "refs/heads/$b")"; then delete_branch "$b"
  else say "  KEPT (remote branch gone, but no merged PR matches the local commits): $b"; fi
done
[ "$APPLY" = 1 ] && rm -f "$LIST"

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
