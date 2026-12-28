#!/bin/bash
# Makes the packages of a release, from what is committed here, in a container whose C library is
# old enough for them to run on other computers. Needs podman or docker, git and the internet.
#
#   tools/release/build.sh          the packages, into target/packages
#   tools/release/build.sh test     the fast tests, with the same build
#
# CPUS is how many processors it may use: all of them if it is not set.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/../.."

what=${1:-packages}
[[ $what == packages || $what == test ]] || { echo "usage: build.sh [packages|test]" >&2; exit 1; }
cpus=${CPUS:-$(nproc)}
engine=$(command -v podman || command -v docker) || { echo "podman or docker is needed" >&2; exit 1; }
image=localhost/backup-release
work=$PWD/target/release-build

# Only what is committed goes in, so nothing that just lies here can end up in a package.
[ -z "$(git status --porcelain)" ] || echo "warning: what is not committed is left out" >&2
rm -rf "$work/source"
mkdir -p "$work"/{source,cargo,target} target/packages
git archive HEAD | tar -xm -C "$work/source"

"$engine" build -t "$image" -f tools/release/Containerfile tools/release

# Every path in there is the same on any computer, and the program keeps some of them.
"$engine" run --rm --cpus "$cpus" --security-opt label=disable \
    -v "$work/source:/build/backup" \
    -v "$work/cargo:/build/cargo" \
    -v "$work/target:/build/target" \
    -v "$PWD/target/packages:/build/packages" \
    -e CARGO_HOME=/build/cargo -e CARGO_TARGET_DIR=/build/target \
    -e CARGO_BUILD_JOBS="$cpus" -e RUST_TEST_THREADS="$cpus" \
    -e SOURCE_DATE_EPOCH="$(git log -1 --format=%ct)" \
    "$image" nice -n 19 tools/release/inside.sh "$what"
