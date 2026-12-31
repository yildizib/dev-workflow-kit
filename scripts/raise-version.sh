#!/bin/sh
# Raises the version of this project in the three places that carry it: Cargo.toml, the package
# of devflow in Cargo.lock, and .devflow/version. It is the command of `raise_version:` in
# .devflow/config.yml. Usage: sh scripts/raise-version.sh <major.minor.patch>
set -eu

version="${1:-}"
case "$version" in
  [0-9]*.[0-9]*.[0-9]*) ;;
  *) echo "raise-version: '$version' is not three numbers like 1.2.3" >&2; exit 1 ;;
esac
case "$version" in
  *[!0-9.]*|*..*|.*|*.) echo "raise-version: '$version' is not three numbers like 1.2.3" >&2; exit 1 ;;
esac
dots=$(printf '%s' "$version" | tr -cd '.' | wc -c | tr -d ' ')
if [ "$dots" != 2 ]; then
  echo "raise-version: '$version' is not three numbers like 1.2.3" >&2
  exit 1
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# The first version line of Cargo.toml.
awk -v v="$version" '!done && /^version = "/ { print "version = \"" v "\""; done = 1; next } { print }' \
  Cargo.toml > "$tmp/Cargo.toml"
# The line after the package devflow in Cargo.lock.
awk -v v="$version" 'after { print "version = \"" v "\""; after = 0; next } { print } $0 == "name = \"devflow\"" { after = 1 }' \
  Cargo.lock > "$tmp/Cargo.lock"
printf '%s\n' "$version" > "$tmp/version"

cat "$tmp/Cargo.toml" > Cargo.toml
cat "$tmp/Cargo.lock" > Cargo.lock
cat "$tmp/version" > .devflow/version
