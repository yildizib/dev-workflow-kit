#!/bin/sh
# Measures the coverage of all tests with the tools of the Rust toolchain
# (rustup component add llvm-tools), writes it as target/coverage/lcov.info and fails when the
# changed files of src/ are not covered enough. devflow calls it as
#
#   sh scripts/coverage.sh {threshold} {changed_files}
#
# The first argument is the threshold in percent of the lines; the others are the files that the
# work changed. Only the files below src/ count, together: the lines that the tests reach, of
# the lines that count in all of them. A file without a line that counts has nothing to reach.
set -eu

if [ "$#" -lt 1 ]; then
    echo "usage: coverage.sh <threshold in percent> [changed file ...]" >&2
    exit 2
fi
threshold=$1
shift
case $threshold in
    '' | *[!0-9]*)
        echo "coverage: the threshold is a whole number of percent, not '$threshold'" >&2
        exit 2
        ;;
esac

cd "$(dirname "$0")/.."
# The path as the compiler writes it into the report.
root=$(pwd -P)
dir="$root/target/coverage"
tools="$(rustc --print target-libdir)/../bin"

if [ ! -x "$tools/llvm-cov" ]; then
    echo "coverage: llvm-cov is missing. Run: rustup component add llvm-tools" >&2
    exit 2
fi

# Runs every test with counters and writes the lcov report. It has its own arguments.
measure() {
    rm -rf "$dir/profiles"
    mkdir -p "$dir/profiles"
    export CARGO_TARGET_DIR="$dir/build"
    export RUSTFLAGS="-C instrument-coverage"
    export LLVM_PROFILE_FILE="$dir/profiles/%p-%m.profraw"

    cargo test

    # Every test program and devflow itself, as arguments of llvm-cov.
    cargo test --no-run --message-format=json 2>/dev/null |
        sed -n 's/.*"executable":"\([^"]*\)".*/\1/p' >"$dir/programs"
    if [ ! -s "$dir/programs" ]; then
        echo "coverage: no test program found" >&2
        exit 2
    fi
    set --
    while IFS= read -r program; do
        set -- "$@" --object "$program"
    done <"$dir/programs"

    "$tools/llvm-profdata" merge -sparse "$dir"/profiles/*.profraw -o "$dir/all.profdata"
    "$tools/llvm-cov" export --format=lcov --instr-profile="$dir/all.profdata" \
        "$@" --sources "$root/src" >"$dir/lcov.info"
    "$tools/llvm-cov" report --instr-profile="$dir/all.profdata" "$@" --sources "$root/src"
}

# Prints the lines that the tests reach and the lines that count in one file of the report.
lines_of() {
    WANT="$root/$1" awk '
        BEGIN { want = ENVIRON["WANT"] }
        /^SF:/ { on = (substr($0, 4) == want) }
        on && /^LF:/ { counted += substr($0, 4) }
        on && /^LH:/ { reached += substr($0, 4) }
        END { print reached + 0, counted + 0 }' "$dir/lcov.info"
}

measure

# Without the files of src/ in the report nothing was measured, and that is no success.
if ! grep -qF "SF:$root/src/" "$dir/lcov.info"; then
    echo "coverage: the report names no file of $root/src" >&2
    exit 2
fi

reached=0
counted=0
named=
for file in "$@"; do
    file=${file#./}
    case $file in
        src/*) ;;
        *) continue ;;
    esac
    # A file that was deleted has nothing to reach.
    [ -f "$file" ] || continue
    found=$(lines_of "$file")
    here=${found% *}
    of=${found#* }
    echo "coverage: $file: $here of $of lines"
    reached=$((reached + here))
    counted=$((counted + of))
    named="$named
  $file"
done

if [ "$counted" -eq 0 ]; then
    echo "coverage: no changed line of src/ counts, so there is nothing to reach"
    exit 0
fi
if [ $((reached * 100)) -lt $((threshold * counted)) ]; then
    echo "coverage: the tests reach $reached of $counted lines of the changed files of src/," \
        "less than $threshold%:$named" >&2
    exit 1
fi
echo "coverage: the tests reach $reached of $counted lines of the changed files of src/, at least $threshold%"
