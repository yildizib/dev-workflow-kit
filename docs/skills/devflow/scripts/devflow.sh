#!/usr/bin/env bash
# devflow helper: init or update the dev-workflow-kit skeleton in a project.
#
# Usage:
#   devflow.sh init   [--project DIR]            copy the skeleton (never overwrites), install hooks
#   devflow.sh update [--project DIR] [--apply]  compare with the installed kit; dry run unless --apply
#   devflow.sh migrate [--project DIR] [--apply] [--scope all|kit] survey a project under way (plan, branches, develop); with --apply
#                                                also add the skeleton, the git hooks only if no branch breaks the rule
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

ITEMS="AGENTS.md CLAUDE.md .devflow .github .claude .gitignore"
# The only files of the kit under docs/: starters and placeholders, the project's own from then on.
DOCS="docs/coding-standards.md docs/project-profile.md docs/logs/.gitkeep docs/logs/qa/.gitkeep docs/plan/epics/.gitkeep"
# Is version $1 older than $2? Versions that are not numbers are never compared.
older() {
  grep -qE '^[0-9]+\.[0-9]+\.[0-9]+ [0-9]+\.[0-9]+\.[0-9]+$' <<< "$1 $2" || return 1
  echo "$1 $2" | awk '{split($1,a,"."); split($2,b,"."); for(i=1;i<=3;i++){if(a[i]+0<b[i]+0)exit 0; if(a[i]+0>b[i]+0)exit 1} exit 1}'
}
# Project-owned: never compared or overwritten after init.
is_project_owned() {
  case "$1" in
    .devflow/qa.conf|docs/*) return 0 ;;
  esac
  return 1
}

die() { echo "Error: $*" >&2; exit 1; }
sha() { if command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | cut -d' ' -f1; else sha256sum "$1" | cut -d' ' -f1; fi; }

CMD="${1:-}"; [ -n "$CMD" ] && shift || true
PROJECT="$PWD"; APPLY=0; SCOPE=all
while [ $# -gt 0 ]; do
  case "$1" in
    --project) PROJECT="${2:?directory required}"; shift 2 ;;
    --apply) APPLY=1; shift ;;
    --scope) [ $# -ge 2 ] || die "--scope needs a value: all or kit"; SCOPE="$2"; shift 2 ;;
    *) die "unknown option: $1" ;;
  esac
done
case "$SCOPE" in all|kit) ;; *) die "invalid --scope '$SCOPE': use all or kit" ;; esac
[ "$SCOPE" = all ] || [ "$CMD" = migrate ] || die "--scope is only for migrate"
[ -d "$PROJECT" ] || die "directory not found: $PROJECT"
PROJECT="$(cd "$PROJECT" && pwd)"

# Kit files: everything under ITEMS except local noise (worktrees, local settings), the project state in .devflow/
# and every README, plus the starters in DOCS. The kit repository's own docs/ (skill, tests, plan, drafts) never ships.
kit_files() {
  (cd "$KIT" && { for i in $ITEMS; do [ -e "$i" ] && find "$i" -type f ! -name .DS_Store ! -name '*.new' ! -name '*.pyc'; done \
      | grep -Ev '^\.claude/|^\.devflow/(version|manifest\.tsv)|(^|/)README\.md$'
     echo .claude/settings.json   # nothing else in .claude/ is the kit's: the rest is local or private
     for k in $DOCS; do if [ -f "$k" ]; then echo "$k"; fi; done; } | LC_ALL=C sort -u) \
    | if [ "$SCOPE" = kit ]; then grep -E '^(\.devflow/|\.claude/settings\.json$)'; else cat; fi
}
# The kit repository has settings of its own; projects get the empty ones.
source_of() { case "$1" in .devflow/qa.conf) echo "$KIT/.devflow/templates/qa.conf" ;; .claude/settings.json) echo "$KIT_SETTINGS" ;; *) echo "$KIT/$1" ;; esac; }
KIT_VERSION="$(cat "$KIT/VERSION" 2>/dev/null || echo unknown)"
MANIFEST="$PROJECT/.devflow/manifest.tsv"
INSTALLED="$(cat "$PROJECT/.devflow/version" 2>/dev/null || echo unknown)"
if older "$KIT_VERSION" "$INSTALLED"; then  # it would remove or turn back what the newer kit brought
  die "this kit ($KIT_VERSION) is older than the one in the project ($INSTALLED); update the skill first (docs/install-skill.sh in the kit repository)"
fi

# Older layouts: up to 0.4.0 the kit was in scripts/, plan/, logs/ and docs/; 0.5.0 had everything under docs/.
# Update moves the kit's files to .devflow/ and the plan and QA reports to docs/. Only files the manifest lists (and
# the plan, the reports and qa.conf) move: other files in those folders are the project's own.
new_path() {
  local f="$1"
  case "$f" in scripts/*|plan/*|logs/*) [ $OLDROOT = 1 ] && f="docs/$f" ;; esac
  case "$f" in
    docs/scripts/qa.conf) f=".devflow/qa.conf" ;;
    docs/scripts/*|docs/workflow/*|docs/qa/*|docs/security/*) f=".devflow/${f#docs/}" ;;
    docs/architecture/decision-records.md) f=".devflow/workflow/decision-records.md" ;;
    docs/architecture/adr/0000-template.md) f=".devflow/templates/adr.md" ;;
    docs/brainstorm/_template.md) f=".devflow/templates/brainstorm.md" ;;
    docs/plan/_templates/*) f=".devflow/templates/${f#docs/plan/_templates/}" ;;
  esac
  echo "$f"
}
LEGACY=0; OLDROOT=0
WORK="$(mktemp -d)"; trap 'rm -rf "$WORK"' EXIT
# In a checkout of the kit, grants.py may have rewritten the working copy of settings.json: take what git has staged or
# committed, so that no project starts with the grants of the kit's developer (E17-C1).
KIT_SETTINGS="$KIT/.claude/settings.json"
if [ ! -d "$SKILL_DIR/kit" ] && git -C "$KIT" show :./.claude/settings.json > "$WORK/kit-settings.json" 2>/dev/null; then KIT_SETTINGS="$WORK/kit-settings.json"; fi
: > "$WORK/manifest"; : > "$WORK/moves"   # the manifest with today's paths; "old<TAB>new" of every file to move
if [ -f "$MANIFEST" ]; then
  if grep -qE "$(printf '\t')(scripts|plan|logs)/" "$MANIFEST"; then OLDROOT=1; fi
  while IFS=$'\t' read -r h f; do
    to="$(new_path "$f")"; printf '%s\t%s\n' "$h" "$to" >> "$WORK/manifest"
    if [ "$to" != "$f" ]; then LEGACY=1; echo "$f" >> "$WORK/old"; fi
  done < "$MANIFEST"
fi
if [ $LEGACY = 1 ]; then
  if [ $OLDROOT = 1 ]; then owned="scripts/qa.conf plan/STATUS.md plan/epics logs/.gitkeep logs/qa"; else owned="docs/scripts/qa.conf"; fi
  (cd "$PROJECT" && for d in $owned; do if [ -e "$d" ]; then find "$d" ! -type d; fi; done) >> "$WORK/old"
  LC_ALL=C sort -u "$WORK/old" | while read -r f; do
    if [ -e "$PROJECT/$f" ] || [ -L "$PROJECT/$f" ]; then printf '%s\t%s\n' "$f" "$(new_path "$f")"; fi
  done > "$WORK/moves"
fi
# Where a kit file is now: in a dry run of the move it is still at its old place.
current() {
  local old=""
  if [ ! -e "$PROJECT/$1" ]; then old="$(awk -F'\t' -v p="$1" '$2==p{print $1; exit}' "$WORK/moves")"; fi
  echo "$PROJECT/${old:-$1}"
}
move_legacy() {
  local f to s old
  while IFS=$'\t' read -r f to; do
    if [ -e "$PROJECT/$to" ]; then echo "KEPT      $f  ($to exists already; merge them by hand)"; continue; fi
    echo "MOVE      $f -> $to"
    if [ $APPLY = 1 ]; then
      mkdir -p "$(dirname "$PROJECT/$to")"; mv "$PROJECT/$f" "$PROJECT/$to"
      (cd "$PROJECT" && rmdir -p "$(dirname "$f")" 2>/dev/null) || true   # only folders that are empty now
    fi
  done < "$WORK/moves"
  # A customised settings.json (e.g. with granted permissions) is not replaced, but must find the moved guards.
  s="$PROJECT/.claude/settings.json"
  if [ $OLDROOT = 1 ]; then old="scripts"; else old="docs/scripts"; fi
  if [ -f "$s" ] && [ "$(sha "$s")" != "$(manifest_hash .claude/settings.json)" ] && grep -q "/$old/hooks/" "$s" && ! grep -q '\.devflow/scripts/hooks/' "$s"; then
    echo "REWRITE   .claude/settings.json  (paths of the guards and cleanup.sh only)"
    if [ $APPLY = 1 ]; then
      sed -E 's#([ "/(])'"$old"'/(hooks/((claude|single-agent)-guard\.py|\*\*)|cleanup\.sh)#\1.devflow/scripts/\2#g' "$s" > "$WORK/settings" && cat "$WORK/settings" > "$s"
    fi
  fi
}
after_move() {
  local names before
  case "$(git -C "$PROJECT" config core.hooksPath 2>/dev/null)" in scripts/hooks|docs/scripts/hooks) (cd "$PROJECT" && .devflow/scripts/install-hooks.sh) ;; esac
  if [ $OLDROOT = 1 ]; then names='(scripts|plan|logs)/'; else names='docs/(scripts|workflow|qa|security)/'; fi
  if grep -qE '(^|[^/[:alnum:]_.-])(\./)?'"$names" < <(sed 's/#.*//' "$PROJECT/.devflow/qa.conf"); then
    echo "ATTENTION: .devflow/qa.conf names a path in a folder the kit moved out of; check whether it moved."
  fi
  # Project files that still name an old place of a kit file. Paths under docs/ are also found after a "/" (../docs/...).
  names="$(cut -f1 "$WORK/moves" | grep -vE '^(docs/)?(plan/(epics/|STATUS)|logs/)' | sed 's/\./\\./g' | paste -sd'|' -)"
  [ -n "$names" ] || return 0
  if [ $OLDROOT = 1 ]; then before='(^|[^/[:alnum:]_.-])(\./)?'; else before='(^|[^[:alnum:]_.-])'; fi
  (cd "$PROJECT" && grep -rIlE --exclude-dir=.git --exclude-dir=node_modules --exclude-dir=worktrees --exclude-dir=plan --exclude-dir=.devflow --exclude='*.new' \
     "$before($names)" . 2>/dev/null || true) \
    | while read -r f; do echo "ATTENTION: ${f#./} still names an old place of the kit; it is in .devflow/ now."; done
}
# GitHub folds the diff of generated files, so kit updates do not crowd a pull request.
mark_generated() {
  local a="$PROJECT/.gitattributes"
  if [ -f "$a" ] && grep -q '^/*\.devflow/' "$a"; then return 0; fi
  if [ -s "$a" ] && [ -n "$(tail -c1 "$a")" ]; then echo >> "$a"; fi
  echo '.devflow/** linguist-generated' >> "$a"; echo "added to .gitattributes: .devflow/** linguist-generated"
}

manifest_hash() { awk -F'\t' -v p="$1" '$2==p{print $1; exit}' "$WORK/manifest"; }

# Files that look like an existing plan: PLAN, TODO, ROADMAP, BACKLOG or TASKS in the root or in docs/, and
# anything under docs/plan/ that is not the kit's own (epics/, STATUS.md, README.md).
find_plans() {
  (cd "$PROJECT" && {
    for n in plan todo roadmap backlog tasks; do
      find . docs -maxdepth 1 -type f \( -iname "$n" -o -iname "$n.md" -o -iname "$n.txt" -o -iname "$n.rst" \) 2>/dev/null
    done
    if [ -d docs/plan ]; then find docs/plan -type f ! -path 'docs/plan/epics/*' ! -name STATUS.md ! -name README.md 2>/dev/null; fi
    true
  } | sed 's#^\./##' | LC_ALL=C sort -u)
}

# Is the project the top folder of a git repository?
is_repo_root() {
  git -C "$PROJECT" rev-parse --is-inside-work-tree >/dev/null 2>&1 \
    && [ "$(cd "$PROJECT" && cd "$(git rev-parse --show-toplevel)" && pwd -P)" = "$(cd "$PROJECT" && pwd -P)" ]
}

# Local branches whose names the git hooks would reject (main and develop are protected, not misnamed).
bad_branches() {
  local b
  is_repo_root || return 0
  while read -r b; do
    case "$b" in main|develop|"") continue ;; esac
    grep -Eq '^(feature/[0-9]+/[a-z0-9][a-z0-9-]*|hotfix/[0-9]+/[a-z0-9][a-z0-9-]*|release/[0-9][A-Za-z0-9._-]*)$' <<< "$b" || echo "$b"
  done < <(git -C "$PROJECT" for-each-ref --format='%(refname:short)' refs/heads)
}

# Survey of a project under way. Reads only; the obstacles come first because they decide what is possible.
# E11: add the kit's permission rules and hooks to a settings.json the project has; nothing the project has is removed.
# merge_settings check|list|apply: check stops on invalid JSON, list prints the additions, apply writes them.
merge_settings() {
  local s="$PROJECT/.claude/settings.json"
  [ -f "$s" ] || return 0
  command -v python3 >/dev/null 2>&1 || { [ "$1" != check ] || echo "Note: python3 not found; $s is not merged (merge $KIT/.claude/settings.json by hand)."; return 0; }
  cat > "$WORK/merge.py" <<'PY'
import json, sys
mode, own_path, kit_path = sys.argv[1:4]
def load(p):
    with open(p, encoding='utf-8') as f:
        return json.load(f)
try:
    own = load(own_path)
except ValueError as e:
    print('Error: %s is not valid JSON (%s); fix it first, nothing was changed.' % (own_path, e), file=sys.stderr)
    sys.exit(2)
if not isinstance(own, dict):
    print('Error: %s is not a JSON object; nothing was changed.' % own_path, file=sys.stderr)
    sys.exit(2)
kit = load(kit_path)
added = []
perms = own.setdefault('permissions', {})
if not isinstance(perms, dict):
    print('Error: "permissions" in %s is not an object; nothing was changed.' % own_path, file=sys.stderr)
    sys.exit(2)
for kind in ('ask', 'deny'):
    have = perms.setdefault(kind, [])
    for rule in kit.get('permissions', {}).get(kind, []):
        if rule not in have:
            have.append(rule)
            added.append('%s %s' % (kind, rule))
    if not have:
        del perms[kind]
hooks = own.setdefault('hooks', {})
for event, groups in kit.get('hooks', {}).items():
    mine = hooks.setdefault(event, [])
    known = {h.get('command') for g in mine for h in g.get('hooks', [])}
    for g in groups:
        missing = [h for h in g.get('hooks', []) if h.get('command') not in known]
        if missing:
            mine.append(dict(g, hooks=missing))
            known.update(h.get('command') for h in missing)
            added.extend('hook %s %s' % (event, h.get('command', '')[:90]) for h in missing)
    if not mine:
        del hooks[event]
if not perms:
    del own['permissions']
if not hooks:
    del own['hooks']
if mode == 'list':
    for a in added:
        print('          + ' + a)
elif mode == 'apply' and added:
    with open(own_path, 'w', encoding='utf-8') as f:
        json.dump(own, f, indent=2, ensure_ascii=False)
        f.write('\n')
PY
  python3 -I "$WORK/merge.py" "$1" "$s" "$KIT_SETTINGS" || exit 1
}
survey() {
  local b heads="" prstate=ok pr obstacles=0 dirty f
  echo "Survey of $PROJECT (devflow $KIT_VERSION)"
  echo
  if is_repo_root; then
    while read -r b; do
      if [ $obstacles = 0 ]; then  # only a wrongly named branch needs to know about open PRs
        if command -v gh >/dev/null 2>&1; then
          if heads="$(cd "$PROJECT" && gh pr list --state open --limit 200 --json headRefName --jq '.[].headRefName' 2>/dev/null)"; then :; else prstate=failed; heads=""; fi
        else prstate=nogh; fi
      fi
      if [ $prstate != ok ]; then pr=unknown; elif grep -qxF -- "$b" <<< "$heads"; then pr=yes; else pr=no; fi
      case "$pr" in
        yes) pr="yes; renaming the branch would break the PR, merge or close it first" ;;
        no) pr="no; it can be renamed" ;;
      esac
      echo "OBSTACLE  branch $b breaks the rule feature/<issue-no>/<description>; the git hooks block commits there (open PR: $pr)"
      obstacles=$((obstacles+1))
    done < <(bad_branches)
    if ! git -C "$PROJECT" show-ref --verify --quiet refs/heads/develop && ! git -C "$PROJECT" show-ref --verify --quiet refs/remotes/origin/develop; then
      echo "OBSTACLE  no develop branch; the workflow requires it (.devflow/workflow/git-workflow.md, section 4)"; obstacles=$((obstacles+1))
    fi
    dirty="$(GIT_OPTIONAL_LOCKS=0 git -C "$PROJECT" status --porcelain 2>/dev/null | wc -l | tr -d ' ')"
    if [ "$dirty" != 0 ]; then echo "OBSTACLE  uncommitted changes ($dirty entries); commit or set them aside first"; obstacles=$((obstacles+1)); fi
    case "$prstate" in
      nogh) echo "UNCHECKED open pull requests (gh is not installed)" ;;
      failed) echo "UNCHECKED open pull requests (gh failed: no network, not signed in, or no GitHub remote)" ;;
    esac
  else
    echo "UNCHECKED branches, develop, uncommitted changes and open pull requests (not a git repository, or not its top folder)"
  fi
  [ $obstacles != 0 ] || echo "No obstacles found."
  echo
  if [ "$SCOPE" = all ]; then
    f="$(find_plans)"
    if [ -n "$f" ]; then while read -r b; do echo "PLAN      $b"; done <<< "$f"; else echo "No existing plan files found."; fi
    echo
  else
    echo "Scope kit: the plan and the issues are not looked at."; echo
  fi
  while read -r f; do
    if [ "$f" = .claude/settings.json ] && [ -f "$PROJECT/$f" ] && [ "$CMD" = migrate ]; then
      echo "MERGE     $f  (kept; the kit rules and hooks it lacks are added)"; merge_settings list
    elif [ -e "$PROJECT/$f" ]; then echo "SKIPPED   $f  (exists; the skeleton never overwrites it)"; else echo "ADD       $f"; fi
  done < <(kit_files)
  echo
  if [ "${1:-}" = apply ]; then echo "Adding the skeleton (the survey above is what it found):"; else echo "Survey only: nothing was changed."; fi
}

# Files init must not overwrite, but without which the rules stay inactive.
check_active() {
  if [ "$SCOPE" = kit ]; then echo "ATTENTION: scope kit added no AGENTS.md or CLAUDE.md; the rules are not loaded until you add them (run migrate without --scope, or copy them from $KIT)."
  else
    grep -q '@AGENTS.md' "$PROJECT/CLAUDE.md" || echo "ATTENTION: CLAUDE.md does not contain @AGENTS.md; Claude Code will not load the rules."
    grep -q '\.devflow/workflow/' "$PROJECT/AGENTS.md" || echo "ATTENTION: AGENTS.md is the project's own; merge the kit rules into it ($KIT/AGENTS.md)."
  fi
  for h in claude-guard.py single-agent-guard.py; do
    grep -q "/$h" "$PROJECT/.claude/settings.json" || echo "ATTENTION: .claude/settings.json does not run $h; this guard is off (merge $KIT/.claude/settings.json)."
  done
  if git -C "$PROJECT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    git -C "$PROJECT" show-ref --verify --quiet refs/heads/develop || git -C "$PROJECT" show-ref --verify --quiet refs/remotes/origin/develop \
      || echo "ATTENTION: no develop branch; the workflow requires it. Create it from main and make it the default branch (.devflow/workflow/git-workflow.md, section 4)."
  fi
  (cd "$PROJECT" && git check-ignore -q docs/logs/qa/x.md 2>/dev/null) || grep -q '^/*docs/logs/' "$PROJECT/.gitignore" || echo "ATTENTION: .gitignore does not cover docs/logs/qa/; QA reports would be committed (see $KIT/.gitignore)."
}

# Copy the skeleton (never overwrites), record what came from the kit, install the git hooks unless SKIP_HOOKS is set.
install_skeleton() {
  [ $FIRST = 1 ] || echo "Note: already initialised with devflow $INSTALLED; only missing files are added. Use update to refresh."
  mkdir -p "$PROJECT/.devflow"; : > "$MANIFEST.tmp"
  while read -r f; do
    # The manifest records the kit version of a file the project has, so later local edits can be
    # told from kit changes. An existing entry is the baseline and stays; pre-existing project files
    # that differ from the kit are not claimed.
    base="$(manifest_hash "$f")"
    if [ "$f" = .claude/settings.json ] && [ -f "$PROJECT/$f" ] && [ "$CMD" = migrate ]; then echo "MERGED: $f"; merge_settings apply
    elif [ -e "$PROJECT/$f" ]; then echo "SKIPPED (exists): $f"; else
      mkdir -p "$(dirname "$PROJECT/$f")"; cp -p "$(source_of "$f")" "$PROJECT/$f"; echo "copied: $f"; base=""
    fi
    is_project_owned "$f" && continue
    if [ -z "$base" ] && [ "$(sha "$(source_of "$f")")" = "$(sha "$PROJECT/$f")" ]; then base="$(sha "$(source_of "$f")")"; fi
    if [ -n "$base" ]; then printf '%s\t%s\n' "$base" "$f" >> "$MANIFEST.tmp"; fi
  done < <(kit_files)
  if [ $FIRST = 0 ]; then  # keep entries of files the kit no longer has; update removes them
    kit_files > "$MANIFEST.kit"
    while IFS=$'\t' read -r h f; do grep -qxF "$f" "$MANIFEST.kit" || printf '%s\t%s\n' "$h" "$f" >> "$MANIFEST.tmp"; done < "$MANIFEST"
    rm -f "$MANIFEST.kit"
  else
    echo "$KIT_VERSION" > "$PROJECT/.devflow/version"; [ "$SCOPE" = kit ] || mark_generated
  fi
  mv "$MANIFEST.tmp" "$MANIFEST"
  if [ -n "${SKIP_HOOKS:-}" ]; then echo "Hooks NOT installed: $SKIP_HOOKS Run .devflow/scripts/install-hooks.sh once they are fixed."
  elif git -C "$PROJECT" rev-parse --is-inside-work-tree >/dev/null 2>&1 && [ "$(cd "$PROJECT" && cd "$(git rev-parse --show-toplevel)" && pwd -P)" = "$(cd "$PROJECT" && pwd -P)" ] && [ -x "$PROJECT/.devflow/scripts/install-hooks.sh" ]; then (cd "$PROJECT" && .devflow/scripts/install-hooks.sh) || echo "Warning: hook installation failed"; else echo "Not a git repository or no install-hooks.sh: hooks not installed."; fi
  check_active
  if [ "$SCOPE" = kit ]; then
    echo "Done (devflow $KIT_VERSION, scope kit). Next: fill .devflow/qa.conf."
  else
    echo "Done (devflow $KIT_VERSION). Next: fill .devflow/qa.conf, docs/project-profile.md and docs/coding-standards.md."
  fi
}

case "$CMD" in
  init)
    [ $LEGACY = 0 ] || die "this project has an older folder layout (the kit is in .devflow/ now); run update first"
    FIRST=1; [ -f "$MANIFEST" ] && FIRST=0
    if [ $FIRST = 1 ] && [ -n "$(find_plans)" ]; then  # init is for new projects: a second plan would be the result
      echo "Error: this project has what looks like a plan already:" >&2; find_plans | sed 's/^/  /' >&2
      die "init is for new projects. Run \`devflow.sh migrate --project $PROJECT\` (in the assistant: /devflow migrate); nothing was changed"
    fi
    install_skeleton
    ;;
  update)
    [ -f "$MANIFEST" ] || die "not initialised (no .devflow/manifest.tsv); run init first"
    echo "Installed: $INSTALLED  ->  kit: $KIT_VERSION"
    n_new=0; n_upd=0; n_conf=0; n_rem=0
    if [ $LEGACY = 1 ]; then move_legacy; fi
    NEWMAN="$MANIFEST.tmp"; : > "$NEWMAN"
    while read -r f; do
      if is_project_owned "$f"; then  # never compared or overwritten, but added when the project lacks it
        case "$f" in */.gitkeep) continue ;; esac
        if [ ! -e "$(current "$f")" ]; then
          echo "ADD       $f"; n_new=$((n_new+1))
          [ $APPLY = 1 ] && { mkdir -p "$(dirname "$PROJECT/$f")"; cp -p "$(source_of "$f")" "$PROJECT/$f"; }
        fi
        continue
      fi
      kh="$(sha "$(source_of "$f")")"; mh="$(manifest_hash "$f")"; dest="$(current "$f")"
      if [ ! -e "$dest" ]; then
        echo "ADD       $f"; n_new=$((n_new+1))
        [ $APPLY = 1 ] && { mkdir -p "$(dirname "$dest")"; cp -p "$(source_of "$f")" "$dest"; }
        printf '%s\t%s\n' "$kh" "$f" >> "$NEWMAN"; continue
      fi
      ph="$(sha "$dest")"
      if [ "$ph" = "$kh" ]; then printf '%s\t%s\n' "$kh" "$f" >> "$NEWMAN"; continue; fi   # already current
      if [ -n "$mh" ] && [ "$kh" = "$mh" ]; then printf '%s\t%s\n' "$mh" "$f" >> "$NEWMAN"; continue; fi  # kit unchanged, project customised
      if [ -n "$mh" ] && [ "$ph" = "$mh" ]; then                                           # unmodified by project
        echo "UPDATE    $f"; n_upd=$((n_upd+1))
        [ $APPLY = 1 ] && cp -p "$(source_of "$f")" "$dest"
        printf '%s\t%s\n' "$kh" "$f" >> "$NEWMAN"
      else                                                                                  # project changed it
        echo "CONFLICT  $f  (project changed it; writes $f.new)"; n_conf=$((n_conf+1))
        [ $APPLY = 1 ] && cp -p "$(source_of "$f")" "$dest.new"
        printf '%s\t%s\n' "$kh" "$f" >> "$NEWMAN"   # acknowledged once the .new file is written
      fi
    done < <(kit_files)
    kit_files > "$MANIFEST.kit"
    while IFS=$'\t' read -r mh f; do  # files an earlier kit version installed and this one no longer has
      grep -qxF "$f" "$MANIFEST.kit" && continue
      case "$f" in ""|/*|*..*) continue ;; esac
      [ -f "$(current "$f")" ] || continue
      if [ "$(sha "$(current "$f")")" = "$mh" ]; then
        echo "REMOVE    $f"; n_rem=$((n_rem+1))
        if [ $APPLY = 1 ]; then rm -f "$PROJECT/$f"; fi
      else
        echo "KEPT      $f  (no longer in the kit, but the project changed it)"
      fi
    done < "$WORK/manifest"
    rm -f "$MANIFEST.kit"
    echo "Summary: $n_new to add, $n_upd to update, $n_rem to remove, $n_conf conflicts."
    if [ $APPLY = 1 ]; then
      mv "$NEWMAN" "$MANIFEST"; echo "$KIT_VERSION" > "$PROJECT/.devflow/version"
      if [ $LEGACY = 1 ]; then after_move; mark_generated; check_active; fi
      [ $n_conf -gt 0 ] && echo "Merge each *.new file by hand, then delete it."
      echo "Applied."
    else
      rm -f "$NEWMAN"; echo "Dry run: nothing changed. Re-run with --apply to apply."
    fi
    ;;
  migrate)
    [ ! -f "$MANIFEST" ] || die "this project has the kit already (devflow $INSTALLED); use update to bring it up to date: devflow.sh update --project $PROJECT"
    merge_settings check
    if [ $APPLY = 1 ]; then survey apply; else survey; fi
    if [ $APPLY = 1 ]; then
      FIRST=1; blocked="$(bad_branches | paste -sd' ' -)"
      [ -z "$blocked" ] || SKIP_HOOKS="the branches $blocked break the naming rule and the hooks would block commits there."
      install_skeleton
      if [ "$SCOPE" = kit ]; then echo "Scope kit: only the kit files were added; the plan and the issues were not looked at."
      else echo "Your plan files were not touched. To convert them to the kit's format, run /devflow migrate in the assistant."; fi
    fi
    ;;
  *) die "usage: devflow.sh init|update|migrate [--project DIR] [--apply] [--scope all|kit]" ;;
esac
