#!/bin/sh
# Tries the `gh` write commands of devflow against a real GitHub, in a throwaway repository.
#
#   scripts/github-proof.sh <owner/repo>
#
# The repository must be private and must not be one this project pushes to. It runs the steps
# that `task finish` (squash merge), `epic close` (merge commit, issue close) and `epic cancel`
# (issue close as not planned) take, with the same arguments as src/adapters/github.rs, and
# checks what GitHub did. It leaves the repository alone afterwards; delete it yourself.
set -eu

usage() {
    echo "usage: scripts/github-proof.sh <owner/repo>" >&2
    exit 2
}

refuse() {
    echo "refused: $1" >&2
    exit 1
}

[ $# -eq 1 ] || usage
repo=$1
case $repo in
    */*/* | */ | /* | *' '* | '') usage ;;
    */*) ;;
    *) usage ;;
esac

project=$(cd "$(dirname "$0")/.." && pwd)
lower() { printf '%s' "$1" | tr '[:upper:]' '[:lower:]'; }

# The owner/name of every remote of this project.
own_repositories() {
    git -C "$project" remote -v 2>/dev/null |
        awk '{print $2}' |
        sed -e 's#.*[:/]\([^/:]*/[^/]*\)$#\1#' -e 's#\.git$##' |
        sort -u
}

wanted=$(lower "$repo")
for own in $(own_repositories); do
    [ "$(lower "$own")" = "$wanted" ] && refuse "$repo is a repository this project pushes to"
done

private=$(gh repo view "$repo" --json isPrivate --jq .isPrivate) ||
    refuse "$repo cannot be read; does it exist, and are you logged in to gh?"
[ "$private" = true ] || refuse "$repo is not private"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT INT TERM
stamp=$(date +%Y%m%d%H%M%S)

step() { printf 'step: %s\n' "$1"; }
ok() { printf '  ok: %s\n' "$1"; }
fail() {
    printf '  FAILED: %s\n' "$1" >&2
    exit 1
}

step "clone $repo"
gh repo clone "$repo" "$work/repo" -- --quiet
cd "$work/repo"
git config user.name "devflow proof"
git config user.email "devflow-proof@example.invalid"
if ! git rev-parse --verify --quiet HEAD >/dev/null; then
    git checkout -q -b main
    echo "throwaway repository for scripts/github-proof.sh" >README.md
    git add README.md
    git commit -q -m "Start the proof"
    git push -q -u origin main
fi
base=$(git rev-parse --abbrev-ref HEAD)
ok "work on $base"

# Opens a pull request from a new branch and merges it as `kind` (merge or squash); the merge
# commit has two parents, the squash commit one.
pull_request() {
    kind=$1
    parents_wanted=$2
    step "pull request merged with --$kind"
    branch="proof/$kind-$stamp"
    git checkout -q -b "$branch" "$base"
    echo "$kind $stamp" >"proof-$kind.txt"
    git add "proof-$kind.txt"
    git commit -q -m "Proof of --$kind"
    git push -q origin "$branch"
    number=$(gh pr create --base "$base" --head "$branch" \
        --title "Proof of --$kind" --body "Made by scripts/github-proof.sh." | sed 's#.*/##')
    ok "opened pull request $number"
    head=$(git rev-parse HEAD)
    gh pr merge "$number" "--$kind" --match-head-commit "$head" \
        --subject "Proof of --$kind (#$number)" --body "Made by scripts/github-proof.sh."
    state=$(gh pr view "$number" --json state --jq .state)
    [ "$state" = MERGED ] || fail "pull request $number is $state, not MERGED"
    commit=$(gh pr view "$number" --json mergeCommit --jq .mergeCommit.oid)
    parents=$(gh api "repos/$repo/commits/$commit" --jq '.parents | length')
    [ "$parents" = "$parents_wanted" ] ||
        fail "the commit of --$kind has $parents parents, expected $parents_wanted"
    ok "merged with --$kind as one commit with $parents parent(s)"
    git checkout -q "$base"
    git pull -q --ff-only origin "$base"
    git push -q origin --delete "$branch"
    git branch -q -D "$branch"
}

# Opens an issue and closes it with `reason` (empty: the plain close of `epic close`).
issue() {
    reason=$1
    wanted=$2
    step "issue closed${reason:+ as $reason}"
    url=$(gh issue create --title "Proof of the close of an issue" --body "Made by scripts/github-proof.sh.")
    number=${url##*/}
    ok "opened issue $number"
    if [ -n "$reason" ]; then
        gh issue close "$number" --reason "$reason" --comment "Closed by scripts/github-proof.sh."
    else
        gh issue close "$number" --comment "Closed by scripts/github-proof.sh."
    fi
    state=$(gh issue view "$number" --json state,stateReason --jq '.state + " " + .stateReason')
    [ "$state" = "$wanted" ] || fail "issue $number is \"$state\", expected \"$wanted\""
    ok "issue $number is $state"
}

pull_request squash 1
pull_request merge 2
issue "" "CLOSED COMPLETED"
issue "not planned" "CLOSED NOT_PLANNED"

echo "Every step worked in $repo."
echo "Delete it when you are done: gh repo delete $repo --yes"
