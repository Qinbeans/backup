#!/bin/bash
# What `build.sh launcher` does in its container: builds the launcher and makes its packages. What it is
# built for comes in variables, see tools/launcher.sh.
set -euo pipefail
cd /build/backup
export CARGO_TERM_COLOR=never

tools/launcher.sh
program=$CARGO_TARGET_DIR/release/backup-launcher
version=$(tools/release/launcher/version.sh)
name=backup-launcher-$version-linux-x86_64
out=/build/packages
rm -rf "${out:?}"/*

newest=$(objdump -T "$program" | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -1)
[ "$(printf '%s\n' GLIBC_2.35 "$newest" | sort -V | tail -1)" = GLIBC_2.35 ] ||
    { echo "the launcher needs $newest, which is too new" >&2; exit 1; }

# What all packages are made of.
here=tools/release/launcher
stage=$(mktemp -d)
built=$stage/$name
mkdir "$built"
strip -o "$built/backup-launcher" "$program"
cp "$here/README.md" LICENSE LICENSE-ART "$built/"
cp launcher/icons/icon.png "$built/backup-launcher.png"
python3 tools/release/licences.py --launcher "$CARGO_TARGET_DIR" "$built"
find "$built" -type f -exec chmod 644 {} +
chmod 755 "$built" "$built/backup-launcher"

# The same commit always gives the same archive.
tar -C "$stage" --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$SOURCE_DATE_EPOCH" \
    -cf - "$name" | zstd -q -19 -T0 -o "$out/$name.tar.zst"

rpmbuild -bb --quiet --define "_topdir $stage/rpm" --define "built $built" --define "here $PWD/$here" \
    --define "number $version" "$here/backup-launcher.spec"
cp "$stage/rpm/RPMS/x86_64/backup-launcher-$version-1.x86_64.rpm" "$out/"

deb=$stage/deb
install -Dm755 "$built/backup-launcher" "$deb/usr/bin/backup-launcher"
install -Dm644 "$here/backup-launcher.desktop" -t "$deb/usr/share/applications"
# Icon themes have one of their own for `backup`, and some take it for anything that begins with that.
install -Dm644 "$built/backup-launcher.png" "$deb/usr/share/icons/hicolor/256x256/apps/io.github.qinbeans.backup.launcher.png"
install -Dm644 "$built"/{README.md,LICEN*} -t "$deb/usr/share/doc/backup-launcher"
mkdir "$deb/DEBIAN"
sed "s/@VERSION@/$version/" "$here/control" >"$deb/DEBIAN/control"
find "$deb" -type d -exec chmod 755 {} +
dpkg-deb --root-owner-group -Zxz --build "$deb" "$out/backup-launcher_${version}_amd64.deb"

ls -l "$out"
