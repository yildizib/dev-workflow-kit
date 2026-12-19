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
SKILL_DIR="$(cd "$(dirname "$SELF")/.." && pwd)"
if [ -d "$SKILL_DIR/kit" ]; then KIT="$SKILL_DIR/kit"; else KIT="$(cd "$SKILL_DIR/../.." && pwd)"; fi
[ -f "$KIT/AGENTS.md" ] || { echo "Error: kit payload not found ($KIT)" >&2; exit 1; }

ITEMS="AGENTS.md CLAUDE.md docs scripts plan logs .github .claude .gitignore"
# Project-owned: never compared or overwritten after init.
is_project_owned() {
  case "$1" in
    scripts/qa.conf|plan/STATUS.md|plan/epics/*|logs/*) return 0 ;;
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
# (worktrees, local settings, QA reports, epic folders); only the .gitkeep placeholders of logs/ and plan/epics/ ship.
kit_files() {
  (cd "$KIT" && for i in $ITEMS; do [ -e "$i" ] && find "$i" -type f ! -name .DS_Store ! -name '*.new'; done \
    | grep -Ev '^\.claude/(worktrees/|settings\.local\.json)|^logs/.+|^plan/epics/.+' | LC_ALL=C sort
   for k in logs/.gitkeep logs/qa/.gitkeep plan/epics/.gitkeep; do [ -f "$k" ] && echo "$k"; done | LC_ALL=C sort -u)
}
KIT_VERSION="$(cat "$KIT/VERSION" 2>/dev/null || echo unknown)"
MANIFEST="$PROJECT/.devflow/manifest.tsv"

manifest_hash() { [ -f "$MANIFEST" ] && awk -F'\t' -v p="$1" '$2==p{print $1}' "$MANIFEST" || true; }

write_manifest() {
  mkdir -p "$PROJECT/.devflow"
  : > "$MANIFEST.tmp"
  kit_files | while read -r f; do
    is_project_owned "$f" && continue
    printf '%s\t%s\n' "$(sha "$KIT/$f")" "$f" >> "$MANIFEST.tmp"
  done
  mv "$MANIFEST.tmp" "$MANIFEST"
  echo "$KIT_VERSION" > "$PROJECT/.devflow/version"
}

case "$CMD" in
  init)
    [ -f "$PROJECT/.devflow/version" ] && echo "Note: this project already has devflow $(cat "$PROJECT/.devflow/version"); use update to refresh it."
    kit_files | while read -r f; do
      if [ -e "$PROJECT/$f" ]; then echo "SKIPPED (exists): $f"; else
        mkdir -p "$(dirname "$PROJECT/$f")"; cp -p "$KIT/$f" "$PROJECT/$f"; echo "copied: $f"
      fi
    done
    # Manifest records the kit hash only for files that are identical to the kit now,
    # so later local edits to them are detected and pre-existing project files are not claimed.
    mkdir -p "$PROJECT/.devflow"; : > "$MANIFEST.tmp"
    kit_files | while read -r f; do
      is_project_owned "$f" && continue
      if [ "$(sha "$KIT/$f")" = "$(sha "$PROJECT/$f")" ]; then printf '%s\t%s\n' "$(sha "$KIT/$f")" "$f" >> "$MANIFEST.tmp"; fi
    done
    mv "$MANIFEST.tmp" "$MANIFEST"; echo "$KIT_VERSION" > "$PROJECT/.devflow/version"
    if [ -d "$PROJECT/.git" ] && [ -x "$PROJECT/scripts/install-hooks.sh" ]; then (cd "$PROJECT" && scripts/install-hooks.sh) || echo "Warning: hook installation failed"; else echo "Not a git repository or no install-hooks.sh: hooks not installed."; fi
    echo "Done (devflow $KIT_VERSION). Next: fill scripts/qa.conf and the Project profile in AGENTS.md."
    ;;
  update)
    [ -f "$MANIFEST" ] || die "not initialised (no .devflow/manifest.tsv); run init first"
    echo "Installed: $(cat "$PROJECT/.devflow/version" 2>/dev/null || echo unknown)  ->  kit: $KIT_VERSION"
    n_new=0; n_upd=0; n_conf=0
    NEWMAN="$MANIFEST.tmp"; : > "$NEWMAN"
    while read -r f; do
      is_project_owned "$f" && continue
      kh="$(sha "$KIT/$f")"; mh="$(manifest_hash "$f")"; dest="$PROJECT/$f"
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
    echo "Summary: $n_new to add, $n_upd to update, $n_conf conflicts."
    if [ $APPLY = 1 ]; then
      mv "$NEWMAN" "$MANIFEST"; echo "$KIT_VERSION" > "$PROJECT/.devflow/version"
      [ $n_conf -gt 0 ] && echo "Merge each *.new file by hand, then delete it."
      echo "Applied."
    else
      rm -f "$NEWMAN"; echo "Dry run: nothing changed. Re-run with --apply to apply."
    fi
    ;;
  *) die "usage: devflow.sh init|update [--project DIR] [--apply]" ;;
esac
