#!/bin/sh
# Written by devflow; never edited by hand. The git hooks call it with their name.
# A worktree uses the program of the main working copy.
own=$(git rev-parse --path-format=absolute --git-dir) || exit 1
common=$(git rev-parse --path-format=absolute --git-common-dir) || exit 1
if [ "$own" = "$common" ]; then
    root=$(git rev-parse --show-toplevel) || exit 1
else
    root=${common%/*}
fi
program="$root/.devflow/bin/devflow"
if [ ! -x "$program" ]; then
    echo "devflow: $program is missing, so nothing could be checked." >&2
    echo "Run \`devflow status\` to put it back, then try again." >&2
    exit 1
fi
# Only the program that devflow put there runs, never one that came with the repository.
hash=$(git hash-object --no-filters -- "$program") || exit 1
if [ "$(cat "$common/devflow/program" 2>/dev/null)" != "$hash" ]; then
    echo "devflow: $program is not the one that devflow put there, so it was not run." >&2
    echo "Run \`devflow status\` to replace it, then try again." >&2
    exit 1
fi
exec "$program" hook "$@"
