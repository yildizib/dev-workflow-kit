#!/usr/bin/env bash
# epic-qa-gate skill installation: for Claude Code, OpenAI Codex and OpenCode.
#
# Usage:
#   ./install-skill.sh                         user level, install for all three tools
#   ./install-skill.sh -t claude               Claude Code only
#   ./install-skill.sh -t codex,opencode       multiple targets
#   ./install-skill.sh -s project -p ~/project   install inside a project
#   ./install-skill.sh --link                  create a symlink instead of copying
#   ./install-skill.sh --init ~/project       copy the directive skeleton (AGENTS.md, docs, scripts, plan, logs) into a project
#   ./install-skill.sh --uninstall             remove the installation
#   ./install-skill.sh --dry-run               show what would be done, do nothing
#
# Target folders (per the tools' documentation; override with the environment variable if different):
#   Claude Code  user: ~/.claude/skills            project: <proje>/.claude/skills      (CLAUDE_SKILLS_DIR)
#   Codex        user: ~/.agents/skills            project: <proje>/.agents/skills      (CODEX_SKILLS_DIR)
#   OpenCode     user: ~/.config/opencode/skills   project: <proje>/.opencode/skills    (OPENCODE_SKILLS_DIR)
set -euo pipefail

SKILL="epic-qa-gate"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC="$HERE/skills/$SKILL"
TARGETS="all"; SCOPE="user"; PROJECT_DIR="$PWD"; MODE="copy"; DRY=0; UNINSTALL=0; INIT_DIR=""

usage() { sed -n '2,19p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; }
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

# --- skeleton copy ---
if [ -n "$INIT_DIR" ]; then
  [ -d "$INIT_DIR" ] || die "directory not found: $INIT_DIR"
  for item in AGENTS.md CLAUDE.md docs scripts plan logs .github .claude .gitignore; do
    if [ -e "$INIT_DIR/$item" ]; then
      echo "SKIPPED (already exists): $INIT_DIR/$item"
    else
      do_cmd cp -R "$HERE/$item" "$INIT_DIR/$item"
      echo "copied: $INIT_DIR/$item"
    fi
  done
  do_cmd mkdir -p "$INIT_DIR/skills"
  if [ ! -e "$INIT_DIR/skills/$SKILL" ]; then do_cmd cp -R "$SRC" "$INIT_DIR/skills/$SKILL"; echo "copied: $INIT_DIR/skills/$SKILL"; fi
  echo "Next step: fill in $INIT_DIR/scripts/qa.conf for your project."
  exit 0
fi

[ "$TARGETS" = "all" ] && TARGETS="claude,codex,opencode"
IFS=',' read -r -a LIST <<< "$TARGETS"

for t in "${LIST[@]}"; do
  base="$(dest_for "$t")"
  target="$base/$SKILL"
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
    do_cmd cp -R "$SRC" "$target"; echo "[$t] copied: $target"
  fi
done

if [ "$UNINSTALL" = 0 ]; then
  echo
  echo "Done. Restart the tool or open a new session. Skill name: $SKILL"
  echo "Note: Codex and OpenCode read AGENTS.md in the project root; Claude Code reads CLAUDE.md (which contains @AGENTS.md)."
  echo "To add the directive skeleton to a project: $0 --init <project-dir>"
fi
