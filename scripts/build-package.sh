#!/bin/sh
# Builds the program of a release for one target and leaves it as `devflow` at the root of the
# copy it runs in, which is the file `package:` of `.devflow/config.yml` lists.
#
#   sh scripts/build-package.sh macos_arm64   builds here, on a Mac with an Apple processor
#   sh scripts/build-package.sh linux_x64     builds in a Docker container, for Linux on x86-64
set -eu

target=${1:-}
case "$target" in
macos_arm64)
    [ "$(uname -s)-$(uname -m)" = "Darwin-arm64" ] || {
        echo "macos_arm64 is built on a Mac with an Apple processor" >&2
        exit 1
    }
    cargo build --release
    cp target/release/devflow devflow
    ;;
linux_x64)
    version=$(rustc --version | awk '{print $2}')
    docker run --rm --platform linux/amd64 -v "$PWD:/work" -w /work \
        -e CARGO_TARGET_DIR=/tmp/target "rust:$version" \
        sh -c 'cargo build --release && cp /tmp/target/release/devflow devflow'
    ;;
*)
    echo "unknown target: $target" >&2
    exit 1
    ;;
esac
