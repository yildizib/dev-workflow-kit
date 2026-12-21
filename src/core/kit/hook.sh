#!/bin/sh
# Written by devflow; never edited by hand. A worktree uses the program of the main working copy.
program="$(git rev-parse --git-common-dir)/../.devflow/bin/devflow"
if [ ! -x "$program" ]; then
    echo "devflow: $program is missing, so nothing could be checked." >&2
    echo "Run \`devflow status\` to put it back, then try again." >&2
    exit 1
fi
exec "$program" hook "${0##*/}" "$@"
