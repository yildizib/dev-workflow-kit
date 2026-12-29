#!/bin/sh
# Runs `cargo test` with the given arguments and passes its output through. After the result of
# each test it writes a plain line: `passed <test>`, `failed <test>` or `skipped <test>`, which
# is the form that devflow reads. The exit code is the one of `cargo test`.
#
#   sh scripts/test-lines.sh --lib --bins --test functional
set -u

dir=$(mktemp -d) || exit 2
trap 'rm -rf "$dir"' EXIT HUP INT TERM
mkfifo "$dir/output" || exit 2

# The reader runs beside the tests, so that the output is seen while they run and no pipe hides
# the exit code of cargo. A test that prints something between its name and its result is
# remembered by its name until the line with its result comes.
awk '
function say(name, word) {
    print word " " name
    fflush()
}
function word_of(status) {
    if (status == "ok") return "passed"
    if (status == "FAILED") return "failed"
    if (status == "ignored" || index(status, "ignored, ") == 1) return "skipped"
    return ""
}
{
    print
    fflush()
    line = $0
    if (pending != "" && word_of(line) != "") {
        say(pending, word_of(line))
        pending = ""
        next
    }
    if (substr(line, 1, 5) != "test ") next
    rest = substr(line, 6)
    at = index(rest, " ... ")
    if (at == 0) {
        if (substr(rest, length(rest) - 3) == " ...") pending = substr(rest, 1, length(rest) - 4)
        next
    }
    name = substr(rest, 1, at - 1)
    status = substr(rest, at + 5)
    if (word_of(status) != "") say(name, word_of(status))
    else pending = name
}' <"$dir/output" &
reader=$!

cargo test "$@" >"$dir/output"
code=$?
wait "$reader"
exit "$code"
