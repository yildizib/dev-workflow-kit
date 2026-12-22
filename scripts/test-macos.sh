#!/bin/sh
# Runs every check command of the project (`devflow setup check`) on this machine, in a copy of
# the source and in a tmux session of its own, so that nothing of the developer's own state is
# touched: the copy has its own home, its own git configuration, its own target folder and its
# own tmux server (a socket of its own, no tmux.conf). The session and the copy are gone when
# the script ends, whatever the result.
#
#   scripts/test-macos.sh            exits 0 when every check passed, else 1 and names the checks
#   KEEP=1 scripts/test-macos.sh     keeps the folder with the copy and the output
#   TIMEOUT=900 scripts/test-macos.sh  seconds to wait for the run (default 3600)
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/devflow-macos-XXXXXX")
socket="devflow-test-$$"
timeout=${TIMEOUT:-3600}

cleanup() {
    tmux -L "$socket" kill-server >/dev/null 2>&1 || true
    # tmux leaves the socket file of a server that was killed.
    rm -f "${TMUX_TMPDIR:-/tmp}/tmux-$(id -u)/$socket"
    if [ "${KEEP:-}" = 1 ]; then
        echo "kept: $work"
    else
        rm -rf "$work"
    fi
}
trap cleanup EXIT
trap 'exit 130' INT TERM

mkdir -p "$work/home" "$work/source"
cat >"$work/home/gitconfig" <<'EOF'
[user]
    name = devflow test
    email = devflow-test@example.invalid
[init]
    defaultBranch = develop
EOF

# A copy of what the project holds now: committed and new files, not what git ignores.
git -C "$root" ls-files -z --cached --others --exclude-standard |
    COPYFILE_DISABLE=1 tar -C "$root" --null -T - -cf - | tar -C "$work/source" -xf -

# The toolchain is found where it is; everything else is the copy's own.
cargo_home=${CARGO_HOME:-$HOME/.cargo}
rustup_home=${RUSTUP_HOME:-$HOME/.rustup}
cat >"$work/run.sh" <<EOF
#!/bin/sh
export HOME="$work/home"
export GIT_CONFIG_GLOBAL="$work/home/gitconfig"
export GIT_CONFIG_NOSYSTEM=1
export CARGO_HOME="$cargo_home"
export RUSTUP_HOME="$rustup_home"
export CARGO_TARGET_DIR="$work/target"
export DEVFLOW_HANDOVER=off
cd "$work/source"
git init -q
git add -A
git commit -q -m "A copy of the source"
# The pane shows what the run writes; the exit file appears when the output is complete.
( cargo run -q -- setup check 2>&1; echo \$? >"$work/exit.code" ) | tee "$work/output.log"
mv "$work/exit.code" "$work/exit"
EOF

echo "Running every check in a tmux session of its own, in a copy of the source."
echo "Watch it live from another terminal (leave it with Ctrl-b d):"
echo "    tmux -L $socket attach -r"
tmux -L "$socket" -f /dev/null new-session -d -s run "sh $work/run.sh"

waited=0
while [ ! -f "$work/exit" ]; do
    if [ "$waited" -ge "$timeout" ]; then
        echo "FAILED: the run did not end in $timeout seconds" >&2
        exit 1
    fi
    sleep 1
    waited=$((waited + 1))
done

cat "$work/output.log"
status=$(cat "$work/exit")
if [ "$status" = 0 ]; then
    echo "macOS: every check passed."
    exit 0
fi
failed=$(grep -E '^  [a-z_]+ +(failed|missing|empty)' "$work/output.log" | awk '{print $1}' | paste -sd, -)
echo "FAILED: ${failed:-setup check ended with status $status}" >&2
exit 1
