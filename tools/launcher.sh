#!/bin/bash
# Builds the launcher for others, into launcher/target/release/backup-launcher. With `test`, it runs the tests
# with the same build. Everything that it goes by is built into it, so all of this has to be set:
#
#   BACKUP_SERVER        the game's server, the same that the game is built with
#   BACKUP_ISSUER        where players sign in, exactly as the provider calls itself
#   BACKUP_CLIENT_ID     what the launcher is called there
#   BACKUP_RELEASE_KEY   the public key that manifests are signed for
#
# It needs what Tauri needs: https://tauri.app/start/prerequisites. Packages of it are made by
# tools/release/build.sh launcher. See docs/LAUNCHER.md.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/../launcher"
for name in BACKUP_SERVER BACKUP_ISSUER BACKUP_CLIENT_ID BACKUP_RELEASE_KEY; do
    [ -n "${!name:-}" ] || { echo "$name is not set" >&2; exit 1; }
    [[ ${!name} != *[[:space:]]* ]] || { echo "$name has a space or a new line in it" >&2; exit 1; }
done
# These two are only for trying things.
[[ $BACKUP_ISSUER == https://* ]] || { echo "BACKUP_ISSUER has to begin with https://" >&2; exit 1; }
unset BACKUP_RELEASES
# Or everybody could read where it was built, and by whom.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~"
if [ "${1:-}" = test ]; then
    exec cargo test --release --locked
fi
cargo build --release --locked
program=${CARGO_TARGET_DIR:-target}/release/backup-launcher
[ -f "$program" ] || program+=.exe
if strings "$program" | grep -F "$HOME"; then
    echo "the launcher has the path of somebody's home in it" >&2
    exit 1
fi
