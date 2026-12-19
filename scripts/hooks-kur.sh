#!/usr/bin/env bash
# Git hook'larını bu depoda etkinleştirir (insan veya hangi yapay zekâ aracı olursa olsun hepsi için geçerli).
cd "$(dirname "$0")/.." || exit 1
chmod +x scripts/hooks/* scripts/*.sh scripts/dogrula.py 2>/dev/null
git config core.hooksPath scripts/hooks && echo "Git hook'ları açık: core.hooksPath=scripts/hooks"
echo "Not: 'git commit --no-verify' hook'ları atlar; Claude Code koruması (.claude/settings.json) bunu engeller."
