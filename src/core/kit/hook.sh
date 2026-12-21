#!/bin/sh
# Written by devflow; never edited by hand. A worktree uses the program of the main working copy.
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
exec "$program" hook "${0##*/}" "$@"
