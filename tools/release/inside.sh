#!/bin/bash
# What build.sh does in its container: `test`, or `packages`.
set -euo pipefail
cd /build/backup

export CARGO_TERM_COLOR=never

if [ "$1" = test ]; then
    # Tests never talk to the real one.
    BACKUP_SERVER='' exec cargo test --workspace --release --locked
fi

# Without an address, or with an empty one, it is played alone.
[ -n "${BACKUP_SERVER:-}" ] || echo "warning: BACKUP_SERVER is not set, so this game is only played alone" >&2
export BACKUP_SERVER=${BACKUP_SERVER:-}
cargo build --release --locked --bin backup
program=$CARGO_TARGET_DIR/release/backup
version=$(tools/release/version.sh)
name=backup-$version-linux-x86_64
out=/build/packages
rm -rf "${out:?}"/*

# Its number, and its name if it has one.
title=$("$program" --version)
title=${title#backup }
[[ $title == "$version"* ]] || { echo "the program is $title, not $version" >&2; exit 1; }
echo "${title/  / }" >"$out/title"

newest=$(objdump -T "$program" | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -1)
[ "$(printf '%s\n' GLIBC_2.35 "$newest" | sort -V | tail -1)" = GLIBC_2.35 ] ||
    { echo "the program needs $newest, which is too new" >&2; exit 1; }
if strings "$program" | grep -E '/home/|/Users/'; then
    echo "the program has the path of somebody's home in it" >&2
    exit 1
fi

# What both packages are made of.
stage=$(mktemp -d)
mkdir -p "$stage/$name/packs"
cp "$program" "$stage/$name/"
cp -r packs/core "$stage/$name/packs/"
cp tools/release/README.md LICENSE LICENSE-ART "$stage/$name/"
notes=docs/releases/$version.md
if [ -f "$notes" ]; then
    cp "$notes" "$stage/$name/NOTES.md"
else
    echo "warning: there are no notes in $notes" >&2
fi
python3 tools/release/licences.py "$CARGO_TARGET_DIR" "$stage/$name"
find "$stage/$name" -type d -exec chmod 755 {} + -o -type f -exec chmod 644 {} +
chmod 755 "$stage/$name/backup"

# The same commit always gives the same archive.
tar -C "$stage" --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$SOURCE_DATE_EPOCH" \
    -cf - "$name" | zstd -q -19 -T0 -o "$out/$name.tar.zst"

rpmbuild -bb --quiet --define "_topdir $stage/rpm" --define "built $stage/$name" \
    --define "here $PWD/tools/release" --define "icon $PWD/art/icon/backup.png" \
    --define "number ${version/-/\~}" tools/release/backup.spec
# In there a candidate is 0.6.0~rc1, which comes before 0.6.0.
cp "$stage"/rpm/RPMS/x86_64/backup-"${version/-/\~}"-1.x86_64.rpm "$out/backup-$version-1.x86_64.rpm"

cd "$out"
sha256sum -- *.tar.zst *.rpm >SHA256SUMS
ls -l
