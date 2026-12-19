#!/usr/bin/env bash
# Enables the git hooks in this repo (applies to humans and to any AI tool alike).
cd "$(dirname "$0")/../.." || exit 1
chmod +x .devflow/scripts/hooks/* .devflow/scripts/*.sh .devflow/scripts/verify.py 2>/dev/null
git config core.hooksPath .devflow/scripts/hooks && echo "Git hooks enabled: core.hooksPath=.devflow/scripts/hooks"
echo "Note: 'git commit --no-verify' skips the hooks; the Claude Code guard (.claude/settings.json) blocks it."
