#!/usr/bin/env bash
# epic-qa-gate skill kurulumu: Claude Code, OpenAI Codex ve OpenCode için.
#
# Kullanım:
#   ./install-skill.sh                         kullanıcı düzeyinde, üç araca da kur
#   ./install-skill.sh -t claude               yalnızca Claude Code
#   ./install-skill.sh -t codex,opencode       birden çok hedef
#   ./install-skill.sh -s project -p ~/proje   bir projenin içine kur
#   ./install-skill.sh --link                  kopyalamak yerine sembolik bağ kur
#   ./install-skill.sh --init ~/proje          yönerge iskeletini (AGENTS.md, docs, scripts, plan, logs) projeye kopyala
#   ./install-skill.sh --uninstall             kurulumu kaldır
#   ./install-skill.sh --dry-run               ne yapılacağını göster, yapma
#
# Hedef klasörler (araç dokümanlarına göre; farklıysa ortam değişkeniyle değiştirin):
#   Claude Code  kullanıcı: ~/.claude/skills            proje: <proje>/.claude/skills      (CLAUDE_SKILLS_DIR)
#   Codex        kullanıcı: ~/.agents/skills            proje: <proje>/.agents/skills      (CODEX_SKILLS_DIR)
#   OpenCode     kullanıcı: ~/.config/opencode/skills   proje: <proje>/.opencode/skills    (OPENCODE_SKILLS_DIR)
set -euo pipefail

SKILL="epic-qa-gate"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC="$HERE/skills/$SKILL"
TARGETS="all"; SCOPE="user"; PROJECT_DIR="$PWD"; MODE="copy"; DRY=0; UNINSTALL=0; INIT_DIR=""

usage() { sed -n '2,19p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; }
die() { echo "Hata: $*" >&2; exit 1; }
do_cmd() { if [ "$DRY" = 1 ]; then echo "[dry-run] $*"; else "$@"; fi; }

while [ $# -gt 0 ]; do
  case "$1" in
    -t|--target) TARGETS="${2:?hedef gerekli}"; shift 2 ;;
    -s|--scope) SCOPE="${2:?kapsam gerekli (user|project)}"; shift 2 ;;
    -p|--project-dir) PROJECT_DIR="${2:?dizin gerekli}"; shift 2 ;;
    --link) MODE="link"; shift ;;
    --init) INIT_DIR="${2:?dizin gerekli}"; shift 2 ;;
    --uninstall) UNINSTALL=1; shift ;;
    --dry-run) DRY=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) die "bilinmeyen seçenek: $1 (yardım için -h)" ;;
  esac
done

[ -f "$SRC/SKILL.md" ] || die "skill bulunamadı: $SRC/SKILL.md"
case "$SCOPE" in user|project) ;; *) die "kapsam user veya project olmalı" ;; esac

dest_for() {
  case "$1:$SCOPE" in
    claude:user)     echo "${CLAUDE_SKILLS_DIR:-$HOME/.claude/skills}" ;;
    claude:project)  echo "${CLAUDE_SKILLS_DIR:-$PROJECT_DIR/.claude/skills}" ;;
    codex:user)      echo "${CODEX_SKILLS_DIR:-$HOME/.agents/skills}" ;;
    codex:project)   echo "${CODEX_SKILLS_DIR:-$PROJECT_DIR/.agents/skills}" ;;
    opencode:user)   echo "${OPENCODE_SKILLS_DIR:-${XDG_CONFIG_HOME:-$HOME/.config}/opencode/skills}" ;;
    opencode:project) echo "${OPENCODE_SKILLS_DIR:-$PROJECT_DIR/.opencode/skills}" ;;
    *) die "bilinmeyen hedef: $1 (claude, codex, opencode)" ;;
  esac
}

# --- iskelet kopyalama ---
if [ -n "$INIT_DIR" ]; then
  [ -d "$INIT_DIR" ] || die "dizin yok: $INIT_DIR"
  for item in AGENTS.md CLAUDE.md docs scripts plan logs .github .claude .gitignore; do
    if [ -e "$INIT_DIR/$item" ]; then
      echo "ATLANDI (zaten var): $INIT_DIR/$item"
    else
      do_cmd cp -R "$HERE/$item" "$INIT_DIR/$item"
      echo "kopyalandı: $INIT_DIR/$item"
    fi
  done
  do_cmd mkdir -p "$INIT_DIR/skills"
  if [ ! -e "$INIT_DIR/skills/$SKILL" ]; then do_cmd cp -R "$SRC" "$INIT_DIR/skills/$SKILL"; echo "kopyalandı: $INIT_DIR/skills/$SKILL"; fi
  echo "Sonraki adım: $INIT_DIR/scripts/qa.conf dosyasını projenize göre doldurun."
  exit 0
fi

[ "$TARGETS" = "all" ] && TARGETS="claude,codex,opencode"
IFS=',' read -r -a LIST <<< "$TARGETS"

for t in "${LIST[@]}"; do
  base="$(dest_for "$t")"
  target="$base/$SKILL"
  if [ "$UNINSTALL" = 1 ]; then
    if [ -e "$target" ] || [ -L "$target" ]; then do_cmd rm -rf "$target"; echo "[$t] kaldırıldı: $target"; else echo "[$t] kurulu değil: $target"; fi
    continue
  fi
  do_cmd mkdir -p "$base"
  if [ -e "$target" ] || [ -L "$target" ]; then
    echo "[$t] mevcut kurulum değiştiriliyor: $target"
    do_cmd rm -rf "$target"
  fi
  if [ "$MODE" = "link" ]; then
    do_cmd ln -s "$SRC" "$target"; echo "[$t] bağ kuruldu: $target -> $SRC"
  else
    do_cmd cp -R "$SRC" "$target"; echo "[$t] kopyalandı: $target"
  fi
done

if [ "$UNINSTALL" = 0 ]; then
  echo
  echo "Bitti. Aracı yeniden başlatın veya yeni oturum açın. Skill adı: $SKILL"
  echo "Not: Codex ve OpenCode proje kökündeki AGENTS.md dosyasını okur; Claude Code CLAUDE.md okur (içinde @AGENTS.md vardır)."
  echo "Yönerge iskeletini bir projeye eklemek için: $0 --init <proje-dizini>"
fi
