#!/bin/bash
# Makes the packages of a release, from what is committed here, in a container whose C library is
# old enough for them to run on other computers. Needs podman or docker, git and the internet.
#
#   tools/release/build.sh          the packages, into target/packages
#   tools/release/build.sh test     the fast tests, with the same build
#   tools/release/build.sh launcher the launcher, tested, into target/packages-launcher
#
# BACKUP_SERVER is the address of the game's server. Without it, the game is played alone. What the launcher
# needs besides is in tools/launcher.sh. They are only named here and never printed.
#
# CPUS is how many processors it may use: all of them if it is not set.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/../.."

what=${1:-packages}
case $what in
    packages | test) at=release out=packages work=release-build inside=tools/release/inside.sh ;;
    launcher) at=release/launcher out=packages-launcher work=launcher-build inside=tools/release/launcher/inside.sh ;;
    *) echo "usage: build.sh [packages|test|launcher]" >&2; exit 1 ;;
esac
# An address that only means this computer is of no use to anybody else.
case ${BACKUP_SERVER:-} in
    "" | https://*) ;;
    *) echo "BACKUP_SERVER has to begin with https://" >&2; exit 1 ;;
esac
cpus=${CPUS:-$(nproc)}
engine=$(command -v podman || command -v docker) || { echo "podman or docker is needed" >&2; exit 1; }
image=localhost/backup-${at//\//-}
work=$PWD/target/$work
out=$PWD/target/$out

# Only what is committed goes in, so nothing that just lies here can end up in a package.
[ -z "$(git status --porcelain)" ] || echo "warning: what is not committed is left out" >&2
rm -rf "$work/source"
mkdir -p "$work"/{source,cargo,target} "$out"
git archive HEAD | tar -xm -C "$work/source"

"$engine" build -t "$image" -f "tools/$at/Containerfile" "tools/$at"

# Every path in there is the same on any computer, and the program keeps some of them.
"$engine" run --rm --cpus "$cpus" --security-opt label=disable \
    -v "$work/source:/build/backup" \
    -v "$work/cargo:/build/cargo" \
    -v "$work/target:/build/target" \
    -v "$out:/build/packages" \
    -e CARGO_HOME=/build/cargo -e CARGO_TARGET_DIR=/build/target \
    -e CARGO_BUILD_JOBS="$cpus" -e RUST_TEST_THREADS="$cpus" \
    -e SOURCE_DATE_EPOCH="$(git log -1 --format=%ct)" \
    -e BACKUP_SERVER -e BACKUP_ISSUER -e BACKUP_CLIENT_ID -e BACKUP_RELEASE_KEY \
    "$image" nice -n 19 "$inside" "$what"
