#!/bin/sh
# Measures the coverage of all tests with the tools of the Rust toolchain
# (rustup component add llvm-tools) and writes it as LCOV.
set -eu

cd "$(dirname "$0")/.."
dir="$PWD/target/coverage"
tools="$(rustc --print target-libdir)/../bin"

if [ ! -x "$tools/llvm-cov" ]; then
    echo "coverage: llvm-cov is missing. Run: rustup component add llvm-tools" >&2
    exit 2
fi

rm -rf "$dir/profiles"
mkdir -p "$dir/profiles"
export CARGO_TARGET_DIR="$dir/build"
export RUSTFLAGS="-C instrument-coverage"
export LLVM_PROFILE_FILE="$dir/profiles/%p-%m.profraw"

cargo test

# Every test program and devflow itself, as arguments of llvm-cov.
cargo test --no-run --message-format=json 2>/dev/null |
    sed -n 's/.*"executable":"\([^"]*\)".*/\1/p' >"$dir/programs"
set --
while IFS= read -r program; do
    set -- "$@" --object "$program"
done <"$dir/programs"
if [ "$#" -eq 0 ]; then
    echo "coverage: no test program found" >&2
    exit 2
fi

"$tools/llvm-profdata" merge -sparse "$dir"/profiles/*.profraw -o "$dir/all.profdata"
"$tools/llvm-cov" export --format=lcov --instr-profile="$dir/all.profdata" \
    "$@" --sources "$PWD/src" >"$dir/lcov.info"
"$tools/llvm-cov" report --instr-profile="$dir/all.profdata" "$@" --sources "$PWD/src"
