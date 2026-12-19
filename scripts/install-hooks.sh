#!/usr/bin/env bash
# Enables the git hooks in this repo (applies to humans and to any AI tool alike).
cd "$(dirname "$0")/.." || exit 1
chmod +x scripts/hooks/* scripts/*.sh scripts/verify.py 2>/dev/null
git config core.hooksPath scripts/hooks && echo "Git hooks enabled: core.hooksPath=scripts/hooks"
echo "Note: 'git commit --no-verify' skips the hooks; the Claude Code guard (.claude/settings.json) blocks it."
