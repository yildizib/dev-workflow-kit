#!/usr/bin/env python3
"""Claude Code PreToolUse koruması (Bash komutları).

Çıkış kodu 2 = engelle; stderr Claude'a geri bildirim olarak gider.
Onay gerektiren adımlar (push, PR, issue, tag, release) için .claude/settings.json
içindeki permissions.ask kuralları kullanıcıya sorar; burası yalnızca kesin yasakları engeller.
"""
import json, re, subprocess, sys

try:
    veri = json.load(sys.stdin)
    komut = veri.get("tool_input", {}).get("command", "") or ""
except Exception:
    sys.exit(2)


def engelle(neden):
    print("ENGEL: " + neden, file=sys.stderr)
    sys.exit(2)


if re.search(r"\bgit\b", komut) and re.search(r"--no-verify|\bcommit\b[^|;&]*\s-[a-zA-Z]*n\b", komut):
    engelle("--no-verify (-n) yasak; hook'lar atlanamaz. Hook neyi engellediyse onu düzelt.")
if re.search(r"git\s+push\b[^|;&]*(--force|--force-with-lease|\s-f(\s|$))", komut):
    engelle("zorla push (force) yasak.")
if re.search(r"git\s+push\b[^|;&]*[\s:/](main|develop)(\s|$)", komut):
    engelle("main/develop'a doğrudan push yok; PR kullan.")
if re.search(r"git\s+(commit|merge|rebase|cherry-pick)\b", komut):
    try:
        dal = subprocess.run(["git", "rev-parse", "--abbrev-ref", "HEAD"],
                             capture_output=True, text=True).stdout.strip()
    except OSError:
        dal = ""
    if dal in ("main", "develop"):
        engelle("%s dalındasın; doğrudan commit/birleştirme yok. Issue'dan feature/<issue-no>/... dalı aç." % dal)
if re.search(r"git\s+(checkout\s+-b|switch\s+-c)\s+(?!feature/\d+/|hotfix/\d+/|release/)", komut):
    engelle("dal adı feature/<issue-no>/<kisa-aciklama> olmalı (issue olmadan dal açılmaz).")
sys.exit(0)
