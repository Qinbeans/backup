#!/bin/bash
# Builds the launcher for others, into launcher/target/release/backup-launcher. Everything that it goes by is
# built into it, so all of this has to be set:
#
#   BACKUP_SERVER        the game's server, the same that the game is built with
#   BACKUP_ISSUER        where players sign in, exactly as the provider calls itself
#   BACKUP_CLIENT_ID     what the launcher is called there
#   BACKUP_RELEASE_KEY   the public key that manifests are signed for
#
# It needs what Tauri needs: https://tauri.app/start/prerequisites. See docs/LAUNCHER.md.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/../launcher"
for name in BACKUP_SERVER BACKUP_ISSUER BACKUP_CLIENT_ID BACKUP_RELEASE_KEY; do
    [ -n "${!name:-}" ] || { echo "$name is not set" >&2; exit 1; }
done
# These two are only for trying things.
[[ $BACKUP_ISSUER == https://* ]] || { echo "BACKUP_ISSUER has to begin with https://" >&2; exit 1; }
unset BACKUP_RELEASES
exec cargo build --release --locked "$@"
