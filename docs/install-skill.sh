#!/usr/bin/env bash
# devflow skill installation: for Claude Code, OpenAI Codex and OpenCode.
# The skill bundles the kit skeleton; use it in a project with `/devflow init` and `/devflow update`.
#
# Usage:
#   docs/install-skill.sh                         user level, install for all three tools
#   docs/install-skill.sh -t claude               Claude Code only
#   docs/install-skill.sh -t codex,opencode       multiple targets
#   docs/install-skill.sh -s project -p ~/project   install inside a project
#   docs/install-skill.sh --link                  create a symlink instead of copying
#   docs/install-skill.sh --init ~/project       shortcut for `devflow.sh init` on a project (without an AI tool)
#   docs/install-skill.sh --uninstall             remove the installation
#   docs/install-skill.sh --dry-run               show what would be done, do nothing
#
# Target folders (per the tools' documentation; override with the environment variable if different):
#   Claude Code  user: ~/.claude/skills            project: <project>/.claude/skills      (CLAUDE_SKILLS_DIR)
#   Codex        user: ~/.agents/skills            project: <project>/.agents/skills      (CODEX_SKILLS_DIR)
#   OpenCode     user: ~/.config/opencode/skills   project: <project>/.opencode/skills    (OPENCODE_SKILLS_DIR)
set -euo pipefail

SKILL="devflow"
OLD_SKILL="epic-qa-gate"
KIT_ITEMS="AGENTS.md CLAUDE.md .devflow .github .claude .gitignore VERSION"   # of .claude only settings.json
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SRC="$ROOT/docs/skills/$SKILL"
TARGETS="all"; SCOPE="user"; PROJECT_DIR="$PWD"; MODE="copy"; DRY=0; UNINSTALL=0; INIT_DIR=""

usage() { awk 'NR>1 && !/^#/{exit} NR>1{sub(/^# ?/,""); print}' "${BASH_SOURCE[0]}"; }
die() { echo "Error: $*" >&2; exit 1; }
do_cmd() { if [ "$DRY" = 1 ]; then echo "[dry-run] $*"; else "$@"; fi; }

while [ $# -gt 0 ]; do
  case "$1" in
    -t|--target) TARGETS="${2:?target required}"; shift 2 ;;
    -s|--scope) SCOPE="${2:?scope required (user|project)}"; shift 2 ;;
    -p|--project-dir) PROJECT_DIR="${2:?directory required}"; shift 2 ;;
    --link) MODE="link"; shift ;;
    --init) INIT_DIR="${2:?directory required}"; shift 2 ;;
    --uninstall) UNINSTALL=1; shift ;;
    --dry-run) DRY=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) die "unknown option: $1 (use -h for help)" ;;
  esac
done

[ -f "$SRC/SKILL.md" ] || die "skill not found: $SRC/SKILL.md"
case "$SCOPE" in user|project) ;; *) die "scope must be user or project" ;; esac

dest_for() {
  case "$1:$SCOPE" in
    claude:user)     echo "${CLAUDE_SKILLS_DIR:-$HOME/.claude/skills}" ;;
    claude:project)  echo "${CLAUDE_SKILLS_DIR:-$PROJECT_DIR/.claude/skills}" ;;
    codex:user)      echo "${CODEX_SKILLS_DIR:-$HOME/.agents/skills}" ;;
    codex:project)   echo "${CODEX_SKILLS_DIR:-$PROJECT_DIR/.agents/skills}" ;;
    opencode:user)   echo "${OPENCODE_SKILLS_DIR:-${XDG_CONFIG_HOME:-$HOME/.config}/opencode/skills}" ;;
    opencode:project) echo "${OPENCODE_SKILLS_DIR:-$PROJECT_DIR/.opencode/skills}" ;;
    *) die "unknown target: $1 (claude, codex, opencode)" ;;
  esac
}

# Of .claude/ only settings.json ships, as git has it: grants.py rewrites the working copy, and those grants are the
# developer's own (E17-C1). Outside a git checkout the file itself is copied.
copy_settings() {
  mkdir -p "$1"
  git -C "$ROOT" show :./.claude/settings.json > "$1/settings.json" 2>/dev/null || cp "$ROOT/.claude/settings.json" "$1/settings.json"
}

# --- skeleton copy (no AI tool needed) ---
if [ -n "$INIT_DIR" ]; then
  [ -d "$INIT_DIR" ] || die "directory not found: $INIT_DIR"
  do_cmd "$SRC/scripts/devflow.sh" init --project "$INIT_DIR"
  exit 0
fi

[ "$TARGETS" = "all" ] && TARGETS="claude,codex,opencode"
IFS=',' read -r -a LIST <<< "$TARGETS"

for t in "${LIST[@]}"; do
  base="$(dest_for "$t")"
  target="$base/$SKILL"
  if [ -e "$base/$OLD_SKILL" ] || [ -L "$base/$OLD_SKILL" ]; then do_cmd rm -rf "$base/$OLD_SKILL"; echo "[$t] removed old skill: $base/$OLD_SKILL"; fi
  if [ "$UNINSTALL" = 1 ]; then
    if [ -e "$target" ] || [ -L "$target" ]; then do_cmd rm -rf "$target"; echo "[$t] removed: $target"; else echo "[$t] not installed: $target"; fi
    continue
  fi
  do_cmd mkdir -p "$base"
  if [ -e "$target" ] || [ -L "$target" ]; then
    echo "[$t] replacing existing installation: $target"
    do_cmd rm -rf "$target"
  fi
  if [ "$MODE" = "link" ]; then
    do_cmd ln -s "$SRC" "$target"; echo "[$t] linked: $target -> $SRC"
  else
    do_cmd cp -R "$SRC" "$target"
    do_cmd mkdir -p "$target/kit"
    for item in $KIT_ITEMS; do
      if [ "$item" = .claude ]; then do_cmd copy_settings "$target/kit/.claude"; else do_cmd cp -R "$ROOT/$item" "$target/kit/$item"; fi
    done
    # Local noise stays out; of the kit repository's docs/ only the starters and placeholders ship (DOCS in devflow.sh).
    do_cmd mkdir -p "$target/kit/docs/logs/qa" "$target/kit/docs/plan/epics"
    for item in coding-standards.md project-profile.md; do do_cmd cp "$ROOT/docs/$item" "$target/kit/docs/$item"; done
    do_cmd touch "$target/kit/docs/logs/.gitkeep" "$target/kit/docs/logs/qa/.gitkeep" "$target/kit/docs/plan/epics/.gitkeep"
    do_cmd find "$target/kit" -name .DS_Store -delete
    # Python caches of the kit repository are no part of the skill (the scripts run from the installed copy).
    do_cmd find "$target" -name __pycache__ -type d -prune -exec rm -rf {} +
    do_cmd find "$target" -name '*.pyc' -delete
    echo "[$t] copied: $target (with kit skeleton)"
  fi
done

if [ "$UNINSTALL" = 0 ]; then
  echo
  echo "Done. Restart the tool or open a new session. Skill name: $SKILL"
  echo "Note: Codex and OpenCode read AGENTS.md in the project root; Claude Code reads CLAUDE.md (which contains @AGENTS.md)."
  echo "In a project, run: /devflow init   (later: /devflow update)"
fi
