#!/usr/bin/env bash
# devflow helper: init or update the dev-workflow-kit skeleton in a project.
#
# Usage:
#   devflow.sh init   [--project DIR]            copy the skeleton (never overwrites), install hooks
#   devflow.sh update [--project DIR] [--apply]  compare with the installed kit; dry run unless --apply
#
# The kit payload is <skill-dir>/kit when installed, or the repository root when run from a checkout.
set -euo pipefail

SELF="${BASH_SOURCE[0]}"
while [ -L "$SELF" ]; do
  d="$(cd "$(dirname "$SELF")" && pwd)"; SELF="$(readlink "$SELF")"; case "$SELF" in /*) ;; *) SELF="$d/$SELF" ;; esac
done
SKILL_DIR="$(cd -P "$(dirname "$SELF")/.." && pwd -P)"   # -P: the skill directory itself may be a symlink
if [ -d "$SKILL_DIR/kit" ]; then KIT="$SKILL_DIR/kit"; else KIT="$(cd -P "$SKILL_DIR/../../.." && pwd -P)"; fi
[ -f "$KIT/AGENTS.md" ] || { echo "Error: kit payload not found ($KIT)" >&2; exit 1; }

ITEMS="AGENTS.md CLAUDE.md docs .github .claude .gitignore"
# Project-owned: never compared or overwritten after init.
is_project_owned() {
  case "$1" in
    docs/scripts/qa.conf|docs/project-profile.md|docs/coding-standards.md|docs/plan/STATUS.md|docs/plan/epics/*|docs/logs/*) return 0 ;;
  esac
  return 1
}

die() { echo "Error: $*" >&2; exit 1; }
sha() { if command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | cut -d' ' -f1; else sha256sum "$1" | cut -d' ' -f1; fi; }

CMD="${1:-}"; [ -n "$CMD" ] && shift || true
PROJECT="$PWD"; APPLY=0
while [ $# -gt 0 ]; do
  case "$1" in
    --project) PROJECT="${2:?directory required}"; shift 2 ;;
    --apply) APPLY=1; shift ;;
    *) die "unknown option: $1" ;;
  esac
done
[ -d "$PROJECT" ] || die "directory not found: $PROJECT"
PROJECT="$(cd "$PROJECT" && pwd)"

# Kit files: everything under ITEMS except local noise and the maintainer's own runtime data
# (worktrees, local settings, QA reports, epic folders, brainstorm drafts) and the kit-only files (skill, installer, tests, every README);
# only the .gitkeep placeholders of docs/logs/ and docs/plan/epics/ ship.
kit_files() {
  (cd "$KIT" && for i in $ITEMS; do [ -e "$i" ] && find "$i" -type f ! -name .DS_Store ! -name '*.new' ! -name '*.pyc'; done \
    | grep -Ev '^\.claude/(worktrees/|settings\.local\.json)|^docs/(logs|plan/epics|skills|tests)/|^docs/install-skill\.sh$|(^|/)README\.md$|^docs/brainstorm/[^_]' | LC_ALL=C sort
   for k in docs/logs/.gitkeep docs/logs/qa/.gitkeep docs/plan/epics/.gitkeep; do [ -f "$k" ] && echo "$k"; done | LC_ALL=C sort -u)
}
KIT_VERSION="$(cat "$KIT/VERSION" 2>/dev/null || echo unknown)"
MANIFEST="$PROJECT/.devflow/manifest.tsv"

# Kits before 0.5.0 kept scripts/, plan/ and logs/ in the project root; update moves them under docs/.
# Only the kit's files, the plan and the QA reports move: other files in those folders are the project's own.
LEGACY=0
if [ -f "$MANIFEST" ] && grep -qE "$(printf '\t')(scripts|plan|logs)/" "$MANIFEST"; then LEGACY=1; fi
new_path() { case "$1" in scripts/*|plan/*|logs/*) echo "docs/$1" ;; *) echo "$1" ;; esac; }
legacy_files() {
  (cd "$PROJECT" && { cut -f2 "$MANIFEST" | grep -E '^(scripts|plan|logs)/' || true
     for d in scripts/qa.conf plan/STATUS.md plan/epics logs/.gitkeep logs/qa; do if [ -e "$d" ]; then find "$d" ! -type d; fi; done; } \
   | LC_ALL=C sort -u | while read -r f; do if [ -e "$f" ] || [ -L "$f" ]; then echo "$f"; fi; done)
}
# Where a kit file is now: in a dry run of the move it is still at its old place.
current() {
  if [ $LEGACY = 1 ] && [ ! -e "$PROJECT/$1" ]; then
    case "$1" in docs/scripts/*|docs/plan/*|docs/logs/*) if [ -e "$PROJECT/${1#docs/}" ]; then echo "$PROJECT/${1#docs/}"; return; fi ;; esac
  fi
  echo "$PROJECT/$1"
}
move_legacy() {
  local f to s
  while read -r f; do
    to="$(new_path "$f")"
    if [ -e "$PROJECT/$to" ]; then echo "KEPT      $f  ($to exists already; merge them by hand)"; continue; fi
    echo "MOVE      $f -> $to"
    if [ $APPLY = 1 ]; then
      mkdir -p "$(dirname "$PROJECT/$to")"; mv "$PROJECT/$f" "$PROJECT/$to"
      (cd "$PROJECT" && rmdir -p "$(dirname "$f")" 2>/dev/null) || true   # only folders that are empty now
    fi
  done < <(legacy_files)
  # A customised settings.json (e.g. with granted permissions) is not replaced, but must find the moved guards.
  s="$PROJECT/.claude/settings.json"
  if [ -f "$s" ] && [ "$(sha "$s")" != "$(manifest_hash .claude/settings.json)" ] && grep -q '/scripts/hooks/' "$s" && ! grep -q 'docs/scripts/hooks/' "$s"; then
    echo "REWRITE   .claude/settings.json  (paths of the guards and cleanup.sh only)"
    if [ $APPLY = 1 ]; then
      sed -E 's#([ "/(])scripts/(hooks/(claude|single-agent)-guard\.py|cleanup\.sh)#\1docs/scripts/\2#g' "$s" > "$s.tmp" && cat "$s.tmp" > "$s"; rm -f "$s.tmp"
    fi
  fi
}
after_move() {
  if [ "$(git -C "$PROJECT" config core.hooksPath 2>/dev/null)" = scripts/hooks ]; then (cd "$PROJECT" && docs/scripts/install-hooks.sh); fi
  if sed 's/#.*//' "$PROJECT/docs/scripts/qa.conf" | grep -qE '(^|[^/[:alnum:]_.-])(\./)?(scripts|plan|logs)/'; then
    echo "ATTENTION: docs/scripts/qa.conf names a path in scripts/, plan/ or logs/; check whether it moved."
  fi
  (cd "$PROJECT" && grep -rIlE --exclude-dir=.git --exclude-dir=node_modules --exclude-dir=worktrees --exclude-dir=plan --exclude-dir=.devflow --exclude='*.new' \
     '(^|[^/[:alnum:]_.-])(\./)?scripts/(hooks/|(quick|full_qa|cleanup|install-hooks)\.sh|(verify|grants)\.py)' . 2>/dev/null || true) \
    | while read -r f; do echo "ATTENTION: ${f#./} still names the old scripts/ place; change it to docs/scripts/."; done
  check_active
}

manifest_hash() { [ -f "$MANIFEST" ] && awk -F'\t' -v p="$1" '$2==p||"docs/"$2==p&&$2~/^(scripts|plan|logs)\//{print $1; exit}' "$MANIFEST" || true; }

# Files init must not overwrite, but without which the rules stay inactive.
check_active() {
  grep -q '@AGENTS.md' "$PROJECT/CLAUDE.md" || echo "ATTENTION: CLAUDE.md does not contain @AGENTS.md; Claude Code will not load the rules."
  grep -q 'docs/workflow/' "$PROJECT/AGENTS.md" || echo "ATTENTION: AGENTS.md is the project's own; merge the kit rules into it ($KIT/AGENTS.md)."
  for h in claude-guard.py single-agent-guard.py; do
    grep -q "/$h" "$PROJECT/.claude/settings.json" || echo "ATTENTION: .claude/settings.json does not run $h; this guard is off (merge $KIT/.claude/settings.json)."
  done
  if git -C "$PROJECT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    git -C "$PROJECT" show-ref --verify --quiet refs/heads/develop || git -C "$PROJECT" show-ref --verify --quiet refs/remotes/origin/develop \
      || echo "ATTENTION: no develop branch; the workflow requires it. Create it from main and make it the default branch (docs/workflow/git-workflow.md, section 4)."
  fi
  (cd "$PROJECT" && git check-ignore -q docs/logs/qa/x.md 2>/dev/null) || grep -q '^/*docs/logs/' "$PROJECT/.gitignore" || echo "ATTENTION: .gitignore does not cover docs/logs/qa/; QA reports would be committed (see $KIT/.gitignore)."
}

case "$CMD" in
  init)
    [ $LEGACY = 0 ] || die "this project has the old folder layout (scripts/, plan/ and logs/ in the root); run update first"
    FIRST=1; [ -f "$MANIFEST" ] && FIRST=0
    [ $FIRST = 1 ] || echo "Note: already initialised with devflow $(cat "$PROJECT/.devflow/version" 2>/dev/null || echo unknown); only missing files are added. Use update to refresh."
    mkdir -p "$PROJECT/.devflow"; : > "$MANIFEST.tmp"
    while read -r f; do
      # The manifest records the kit version of a file the project has, so later local edits can be
      # told from kit changes. An existing entry is the baseline and stays; pre-existing project files
      # that differ from the kit are not claimed.
      base="$(manifest_hash "$f")"
      if [ -e "$PROJECT/$f" ]; then echo "SKIPPED (exists): $f"; else
        mkdir -p "$(dirname "$PROJECT/$f")"; cp -p "$KIT/$f" "$PROJECT/$f"; echo "copied: $f"; base=""
      fi
      is_project_owned "$f" && continue
      if [ -z "$base" ] && [ "$(sha "$KIT/$f")" = "$(sha "$PROJECT/$f")" ]; then base="$(sha "$KIT/$f")"; fi
      if [ -n "$base" ]; then printf '%s\t%s\n' "$base" "$f" >> "$MANIFEST.tmp"; fi
    done < <(kit_files)
    if [ $FIRST = 0 ]; then  # keep entries of files the kit no longer has; update removes them
      kit_files > "$MANIFEST.kit"
      while IFS=$'\t' read -r h f; do grep -qxF "$f" "$MANIFEST.kit" || printf '%s\t%s\n' "$h" "$f" >> "$MANIFEST.tmp"; done < "$MANIFEST"
      rm -f "$MANIFEST.kit"
    else
      echo "$KIT_VERSION" > "$PROJECT/.devflow/version"
    fi
    mv "$MANIFEST.tmp" "$MANIFEST"
    if git -C "$PROJECT" rev-parse --is-inside-work-tree >/dev/null 2>&1 && [ "$(cd "$PROJECT" && cd "$(git rev-parse --show-toplevel)" && pwd -P)" = "$(cd "$PROJECT" && pwd -P)" ] && [ -x "$PROJECT/docs/scripts/install-hooks.sh" ]; then (cd "$PROJECT" && docs/scripts/install-hooks.sh) || echo "Warning: hook installation failed"; else echo "Not a git repository or no install-hooks.sh: hooks not installed."; fi
    check_active
    echo "Done (devflow $KIT_VERSION). Next: fill docs/scripts/qa.conf, docs/project-profile.md and docs/coding-standards.md."
    ;;
  update)
    [ -f "$MANIFEST" ] || die "not initialised (no .devflow/manifest.tsv); run init first"
    echo "Installed: $(cat "$PROJECT/.devflow/version" 2>/dev/null || echo unknown)  ->  kit: $KIT_VERSION"
    n_new=0; n_upd=0; n_conf=0; n_rem=0
    if [ $LEGACY = 1 ]; then move_legacy; fi
    NEWMAN="$MANIFEST.tmp"; : > "$NEWMAN"
    while read -r f; do
      if is_project_owned "$f"; then  # never compared or overwritten, but added when the project lacks it
        case "$f" in */.gitkeep) continue ;; esac
        if [ ! -e "$(current "$f")" ]; then
          echo "ADD       $f"; n_new=$((n_new+1))
          [ $APPLY = 1 ] && { mkdir -p "$(dirname "$PROJECT/$f")"; cp -p "$KIT/$f" "$PROJECT/$f"; }
        fi
        continue
      fi
      kh="$(sha "$KIT/$f")"; mh="$(manifest_hash "$f")"; dest="$(current "$f")"
      if [ ! -e "$dest" ]; then
        echo "ADD       $f"; n_new=$((n_new+1))
        [ $APPLY = 1 ] && { mkdir -p "$(dirname "$dest")"; cp -p "$KIT/$f" "$dest"; }
        printf '%s\t%s\n' "$kh" "$f" >> "$NEWMAN"; continue
      fi
      ph="$(sha "$dest")"
      if [ "$ph" = "$kh" ]; then printf '%s\t%s\n' "$kh" "$f" >> "$NEWMAN"; continue; fi   # already current
      if [ -n "$mh" ] && [ "$kh" = "$mh" ]; then printf '%s\t%s\n' "$mh" "$f" >> "$NEWMAN"; continue; fi  # kit unchanged, project customised
      if [ -n "$mh" ] && [ "$ph" = "$mh" ]; then                                           # unmodified by project
        echo "UPDATE    $f"; n_upd=$((n_upd+1))
        [ $APPLY = 1 ] && cp -p "$KIT/$f" "$dest"
        printf '%s\t%s\n' "$kh" "$f" >> "$NEWMAN"
      else                                                                                  # project changed it
        echo "CONFLICT  $f  (project changed it; writes $f.new)"; n_conf=$((n_conf+1))
        [ $APPLY = 1 ] && cp -p "$KIT/$f" "$dest.new"
        printf '%s\t%s\n' "$kh" "$f" >> "$NEWMAN"   # acknowledged once the .new file is written
      fi
    done < <(kit_files)
    kit_files > "$MANIFEST.kit"
    while IFS=$'\t' read -r mh f; do f="$(new_path "$f")"  # files an earlier kit version installed and this one no longer has
      grep -qxF "$f" "$MANIFEST.kit" && continue
      case "$f" in ""|/*|*..*) continue ;; esac
      [ -f "$(current "$f")" ] || continue
      if [ "$(sha "$(current "$f")")" = "$mh" ]; then
        echo "REMOVE    $f"; n_rem=$((n_rem+1))
        if [ $APPLY = 1 ]; then rm -f "$PROJECT/$f"; fi
      else
        echo "KEPT      $f  (no longer in the kit, but the project changed it)"
      fi
    done < "$MANIFEST"
    rm -f "$MANIFEST.kit"
    echo "Summary: $n_new to add, $n_upd to update, $n_rem to remove, $n_conf conflicts."
    if [ $APPLY = 1 ]; then
      mv "$NEWMAN" "$MANIFEST"; echo "$KIT_VERSION" > "$PROJECT/.devflow/version"
      if [ $LEGACY = 1 ]; then after_move; fi
      [ $n_conf -gt 0 ] && echo "Merge each *.new file by hand, then delete it."
      echo "Applied."
    else
      rm -f "$NEWMAN"; echo "Dry run: nothing changed. Re-run with --apply to apply."
    fi
    ;;
  *) die "usage: devflow.sh init|update [--project DIR] [--apply]" ;;
esac
