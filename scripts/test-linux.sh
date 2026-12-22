#!/bin/sh
# Runs every check command of the project (`devflow setup check`) on Linux, in a Docker container
# that gets a copy of the source on its input. Nothing is mounted from this machine and the
# container is removed when it ends, so nothing is left behind: no volume, no file here.
#
#   scripts/test-linux.sh            exits 0 when every check passed, else 1 and names the checks
#   DEVFLOW_LINUX_IMAGE=rust:1.97.1 scripts/test-linux.sh      another image
#   DEVFLOW_LINUX_PLATFORM=linux/amd64 scripts/test-linux.sh   another processor (emulated, slow)
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/devflow-linux-XXXXXX")
name="devflow-linux-test-$$"

cleanup() {
    docker rm -f "$name" >/dev/null 2>&1 || true
    rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 130' INT TERM

# The image of the Rust version of this machine, when there is one.
version=$(rustc --version 2>/dev/null | awk '{print $2}' || true)
image=${DEVFLOW_LINUX_IMAGE:-rust:${version:-1}}

platform=
[ -n "${DEVFLOW_LINUX_PLATFORM:-}" ] && platform="--platform $DEVFLOW_LINUX_PLATFORM"

# What the container does with the copy: its own git, then every check.
inside='set -eu
mkdir /work && tar -xf - -C /work && cd /work
export HOME=/tmp/home DEVFLOW_HANDOVER=off
mkdir -p "$HOME"
git config --global user.name "devflow test"
git config --global user.email "devflow-test@example.invalid"
git config --global init.defaultBranch develop
git init -q && git add -A && git commit -q -m "A copy of the source"
rustup component add rustfmt clippy llvm-tools >/dev/null 2>&1 || true
cargo run -q -- setup check'

echo "Running every check in a container ($image) with a copy of the source."
status=0
# shellcheck disable=SC2086
# COPYFILE_DISABLE: the tar of macOS must not add its ._ files, which are no source.
git -C "$root" ls-files -z --cached --others --exclude-standard |
    COPYFILE_DISABLE=1 tar -C "$root" --null -T - -cf - |
    docker run --rm -i --name "$name" $platform "$image" sh -c "$inside" >"$work/output.log" 2>&1 ||
    status=$?

cat "$work/output.log"
if [ "$status" = 0 ]; then
    echo "Linux: every check passed."
    exit 0
fi
failed=$(grep -E '^  [a-z_]+ +(failed|missing|empty)' "$work/output.log" | awk '{print $1}' | paste -sd, -)
echo "FAILED: ${failed:-the container ended with status $status}" >&2
exit 1
