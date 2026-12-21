#!/usr/bin/env bash
# Final step after merge and tests: cleans up known temporary things.
#   .devflow/scripts/cleanup.sh            only LISTS (default, deletes nothing)
#   .devflow/scripts/cleanup.sh --apply    deletes the listed items
# Deleted (only these):
#   1. local branches whose merge is confirmed: feature/* into develop (never main: without a develop branch
#      they are KEPT), hotfix/* and release/* into main. Confirmed means: contained in that branch, or
#      squash-merged (the remote branch is gone and gh shows a merged PR into that branch whose last commit
#      is the local tip). A branch that was never pushed, or that cannot be confirmed, is KEPT.
#      --apply deletes only branches that the previous listing showed, at the commit it showed.
#   2. Finished frozen QA copies (../.qa-worktrees/*) and stale worktree records
#   3. Tracking branches whose remote branch was deleted (git fetch --prune)
#   4. TEMP_PATHS and TEMP_DOCKER_IMAGES in qa.conf (only those named there)
# Not deleted: main, develop, unmerged branches, an open epic worktree, logs/reports, tags.
set -u
cd "$(dirname "$0")/../.." || exit 2
[ -f .devflow/qa.conf ] && . .devflow/qa.conf
APPLY=0; [ "${1:-}" = "--apply" ] && APPLY=1
say() { echo "$@"; }
run() { if [ "$APPLY" = 1 ]; then "$@"; fi; }

cur=$(git symbolic-ref --short -q HEAD || echo HEAD)
LIST="$(git rev-parse --absolute-git-dir)/cleanup-list"
[ "$APPLY" = 1 ] || : > "$LIST"
say "== Merged local branches (feature into develop; hotfix and release into main) =="
has_branch() { git show-ref --verify --quiet "refs/heads/$1"; }
delete_branch() {
  local b=$1 sha; sha=$(git rev-parse "refs/heads/$b")
  if [ "$APPLY" = 0 ]; then say "  branch: $b"; echo "$b $sha" >> "$LIST"
  elif grep -qxF "$b $sha" "$LIST" 2>/dev/null; then say "  branch: $b"; git branch -D "$b"
  else say "  SKIPPED (not listed before; run without --apply first): $b"; fi
}
merged_pr_at() {  # is there a merged PR for branch $1 into base $3 whose last commit is $2?
  command -v gh >/dev/null && gh pr list --state merged --head "$1" --base "$3" --json headRefOid --jq '.[].headRefOid' 2>/dev/null | grep -qxF "$2"
}
# Asks the remote without changing anything locally; if it cannot be reached, no branch counts as gone.
if remote_heads=$(git ls-remote --heads origin 2>/dev/null); then remote_ok=1; else remote_ok=0; fi
for b in $(git for-each-ref --format='%(refname:short)' refs/heads/feature refs/heads/hotfix refs/heads/release); do
  [ "$b" = "$cur" ] && { say "  (skipped, current branch) $b"; continue; }
  case "$b" in feature/*) base=develop ;; *) base=main ;; esac
  if ! has_branch "$base"; then say "  KEPT (no $base branch, the merge cannot be confirmed): $b"; continue; fi
  if [ -z "$(git config "branch.$b.merge")" ]; then  # never pushed: a new branch looks the same as a merged one
    git merge-base --is-ancestor "$b" "$base" && say "  KEPT (never pushed and no commits beyond $base; delete it by hand if unused): $b"
    continue
  fi
  if ! git merge-base --is-ancestor "$b" "$base"; then
    [ "$remote_ok" = 1 ] || continue
    echo "$remote_heads" | cut -f2 | grep -qxF "refs/heads/$b" && continue
    if ! merged_pr_at "$b" "$(git rev-parse "refs/heads/$b")" "$base"; then
      say "  KEPT (remote branch gone, but no merged PR into $base matches the local commits): $b"; continue
    fi
  fi
  note=""
  if [ "$base" = main ] && has_branch develop && ! git merge-base --is-ancestor "$b" develop; then
    note="    NOTE: $b is not contained in develop; make sure it was merged back (git-workflow.md, sections 6 and 7)."
  fi
  delete_branch "$b"
  [ -n "$note" ] && say "$note"
done
[ "$APPLY" = 1 ] && rm -f "$LIST"

say "== QA worktrees =="
git worktree list --porcelain | sed -n 's/^worktree //p' | grep '/\.qa-worktrees/' | while IFS= read -r w; do
  lbl=$(basename "$w" | sed -n 's/^.*epic-\(.*\)-rc[0-9]*$/\1/p')  # an epic (E01) or another label (release-1.4.0)
  if [ -z "$lbl" ] || ! grep -q '^RESULT:' "docs/logs/qa/$lbl.md" 2>/dev/null; then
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

[ "$APPLY" = 1 ] && say "Cleanup done." || say "Nothing was deleted. To delete: .devflow/scripts/cleanup.sh --apply (show the user first, get approval)."
