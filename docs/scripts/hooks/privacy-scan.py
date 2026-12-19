#!/usr/bin/env python3
"""Blocks staged lines that carry private data: home folders, personal e-mail addresses, private keys.

Run by pre-commit. Looks only at added lines and never prints the value it found.
Exceptions: PRIVACY_ALLOW in docs/scripts/qa.conf (a regular expression matched against the found text).
"""
import os, re, subprocess, sys

PLACEHOLDERS = r"(?!(?:user|username|name|you|yourname|me|shared)\b)"
PATTERNS = (
    ("a local home path", re.compile(r"(?<![\w.-])/Users/" + PLACEHOLDERS + r"[\w.-]+", re.I)),
    ("a local home path", re.compile(r"(?<![\w.-])/home/" + PLACEHOLDERS + r"[\w.-]+(?=/)")),
    ("a local home path", re.compile(r"\b[A-Za-z]:[\\/]+Users[\\/]+" + PLACEHOLDERS + r"[\w.-]+", re.I)),
    ("a personal e-mail address", re.compile(
        r"[\w.+-]+@(?:gmail|googlemail|outlook|hotmail|live|icloud|yahoo|proton|protonmail)\.[a-z]{2,}", re.I)),
    ("a private key", re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----")),
)


def added_lines():
    """Yields (file, line number, text) for every line the commit adds."""
    diff = subprocess.run(["git", "diff", "--cached", "-U0", "--no-color", "--no-ext-diff", "--diff-filter=d",
                           "--src-prefix=a/", "--dst-prefix=b/"], capture_output=True, check=True).stdout
    name, number, old, new = "", 0, 0, 0
    for line in diff.decode("utf-8", "replace").split("\n"):
        if old or new:  # inside a hunk: "+++ x" is content here, not a header
            if line.startswith("+"):
                yield name, number, line[1:]
                number, new = number + 1, new - 1
            elif line.startswith("-"):
                old -= 1
            continue
        hunk = re.match(r"@@ -\d+(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", line)
        if hunk:
            old, number, new = int(hunk.group(1) or 1), int(hunk.group(2)), int(hunk.group(3) or 1)
        elif line.startswith("+++ "):
            name = line[4:].strip().strip('"')[2:]


def main():
    allow = os.environ.get("PRIVACY_ALLOW", "")
    try:
        allowed = re.compile(allow) if allow else None
    except re.error as e:
        print("BLOCKED: PRIVACY_ALLOW in docs/scripts/qa.conf is not a valid regular expression (%s)." % e, file=sys.stderr)
        return 1
    found = []
    for name, number, text in added_lines():
        for what, pattern in PATTERNS:
            if any(not (allowed and allowed.search(m.group(0))) for m in pattern.finditer(text)):
                found.append("  %s:%d: %s" % (name, number, what))
    if found:
        print("BLOCKED: private data in the commit (the value is not shown):\n" + "\n".join(dict.fromkeys(found)) +
              "\nRemove it or use a placeholder such as <name>. Real exceptions go into PRIVACY_ALLOW in docs/scripts/qa.conf.",
              file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
