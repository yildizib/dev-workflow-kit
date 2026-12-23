#!/bin/sh
# Installs devflow: one line, `curl -fsSL <address>/install.sh | sh`.
#
# It takes the package of this platform from a GitHub release, checks it against its checksum, and
# only then puts the program into ~/.devflow/bin and a link to it into ~/.local/bin. Nothing is
# changed before the package is checked, and no file of the shell is ever edited.
#
#   DEVFLOW_HOME          where the program goes (default ~/.devflow)
#   DEVFLOW_VERSION       the version to install (default: the newest release that has a package
#                         for this platform)
#   DEVFLOW_RELEASES_URL  the list of releases, newest first, as the API of GitHub gives it
#   DEVFLOW_RELEASE_URL   the folder that holds the package files (default: the release on GitHub)
set -eu

repository="https://github.com/yildizib/dev-workflow-kit"
home_dir=${DEVFLOW_HOME:-$HOME/.devflow}
link_dir=$HOME/.local/bin

fail() {
    echo "devflow install: $*" >&2
    exit 1
}

# The target of this platform, named as the packages are.
system=$(uname -s)
machine=$(uname -m)
case "$system-$machine" in
Darwin-arm64) target=macos_arm64 ;;
Linux-x86_64 | Linux-amd64) target=linux_x64 ;;
*) fail "$system on $machine is not supported. devflow has packages for macOS on Apple processors and for Linux on x86-64." ;;
esac

for tool in curl tar; do
    command -v "$tool" >/dev/null 2>&1 || fail "$tool is needed and was not found."
done

# The version: the newest release that has a package for this platform. A newer release without
# one (a failed build, another platform only) is skipped. When the list cannot be read, the
# release that GitHub names as the latest is meant.
version=${DEVFLOW_VERSION:-}
if [ -z "$version" ]; then
    listing=${DEVFLOW_RELEASES_URL:-https://api.github.com/repos/yildizib/dev-workflow-kit/releases?per_page=30}
    tags=$(curl -fsSL "$listing" 2>/dev/null |
        sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"v\([0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\)".*/\1/p') || tags=
    for candidate in $tags; do
        folder=${DEVFLOW_RELEASE_URL:-$repository/releases/download/v$candidate}
        if curl -fsSL -r 0-0 -o /dev/null "$folder/devflow-$candidate-$target.tar.gz" 2>/dev/null; then
            version=$candidate
            break
        fi
    done
fi
if [ -z "$version" ]; then
    latest=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "$repository/releases/latest") ||
        fail "the latest release could not be found at $repository."
    version=${latest##*/v}
    case "$version" in
    [0-9]*.[0-9]*.[0-9]*) ;;
    *) fail "the latest release at $repository has no version: $latest" ;;
    esac
fi
base=${DEVFLOW_RELEASE_URL:-$repository/releases/download/v$version}
name="devflow-$version-$target.tar.gz"

work=$(mktemp -d "${TMPDIR:-/tmp}/devflow-install-XXXXXX")
trap 'rm -rf "$work"' EXIT
trap 'exit 130' INT TERM

curl -fsSL "$base/$name" -o "$work/$name" || fail "the package $name could not be fetched from $base."
curl -fsSL "$base/$name.sha256" -o "$work/$name.sha256" ||
    fail "the checksum $name.sha256 could not be fetched from $base."

# The checksum, from the tool that this machine has.
expected=$(awk '{print $1}' "$work/$name.sha256")
if command -v shasum >/dev/null 2>&1; then
    actual=$(shasum -a 256 "$work/$name" | awk '{print $1}')
elif command -v sha256sum >/dev/null 2>&1; then
    actual=$(sha256sum "$work/$name" | awk '{print $1}')
else
    fail "neither shasum nor sha256sum was found, so the package cannot be checked."
fi
[ -n "$expected" ] && [ "$expected" = "$actual" ] ||
    fail "the checksum of $name does not match. Nothing was installed."

mkdir "$work/unpacked"
tar -xzf "$work/$name" -C "$work/unpacked" || fail "$name could not be unpacked."
[ -f "$work/unpacked/devflow" ] || fail "$name holds no file devflow. Nothing was installed."

# The link must not take the place of a file that is not a link.
if [ -e "$link_dir/devflow" ] && [ ! -L "$link_dir/devflow" ]; then
    fail "$link_dir/devflow exists and is not a link to devflow. Nothing was changed."
fi

mkdir -p "$home_dir/bin" "$link_dir"
chmod 755 "$work/unpacked/devflow"
mv -f "$work/unpacked/devflow" "$home_dir/bin/devflow"
# A program that came by a browser carries a mark that makes Gatekeeper block it.
if [ "$system" = "Darwin" ]; then
    xattr -d com.apple.quarantine "$home_dir/bin/devflow" 2>/dev/null || true
fi
ln -sf "$home_dir/bin/devflow" "$link_dir/devflow"

echo "devflow $version is installed: $home_dir/bin/devflow, linked from $link_dir/devflow"
case ":$PATH:" in
*":$link_dir:"*) ;;
*)
    echo "$link_dir is not on your PATH. Add this line to the profile of your shell:"
    echo "  export PATH=\"$link_dir:\$PATH\""
    ;;
esac
