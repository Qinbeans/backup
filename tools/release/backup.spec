# Packs what inside.sh has built. It is not meant to be used by itself.
Name:           backup
Version:        %{number}
Release:        1
Summary:        A small first-person extraction shooter, built from voxels
# The code and the art. Those of what it is built from are in LICENCES.txt.
License:        GPL-3.0-only AND CC-BY-SA-4.0
URL:            https://github.com/Qinbeans/backup
ExclusiveArch:  x86_64

# The program finds these by itself when it starts, so rpmbuild cannot see them.
Requires:       libGL.so.1()(64bit)
Requires:       hicolor-icon-theme
# One of the two is enough to open a window, and one of the last two to hear something.
Recommends:     libwayland-client.so.0()(64bit)
Recommends:     libwayland-cursor.so.0()(64bit)
Recommends:     libwayland-egl.so.1()(64bit)
Recommends:     libxkbcommon.so.0()(64bit)
Recommends:     libEGL.so.1()(64bit)
Recommends:     libX11.so.6()(64bit)
Recommends:     libXcursor.so.1()(64bit)
Recommends:     libXi.so.6()(64bit)
Recommends:     libXinerama.so.1()(64bit)
Recommends:     libXrandr.so.2()(64bit)
Recommends:     libpulse.so.0()(64bit)
Recommends:     libasound.so.2()(64bit)

# Both packages have the very same program.
%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none
%global _binary_payload w19.zstdio
# The name of the computer that built it is nobody's business.
%global _buildhost localhost
%global use_source_date_epoch_as_buildtime 1
%global clamp_mtime_to_source_date_epoch 1

%description
You go down into a dead factory, out into the hills or onto the dam with what you chose to
bring, and leave with what you found, or stay for one more. If you die, what you carried is
gone. Played alone, and drawn like a game of the nineties.

%install
home=%{buildroot}/usr/lib/backup
install -d $home %{buildroot}%{_bindir}
cp -a %{built}/backup %{built}/packs $home/
ln -s ../lib/backup/backup %{buildroot}%{_bindir}/backup
install -Dm644 %{here}/backup.desktop %{buildroot}%{_datadir}/applications/backup.desktop
install -Dm644 %{icon} %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/io.github.qinbeans.backup.png
install -d %{buildroot}%{_docdir}/backup
install -Dm644 %{built}/*.md -t %{buildroot}%{_docdir}/backup
install -Dm644 %{built}/LICENSE* %{built}/LICENCES* -t %{buildroot}%{_datadir}/licenses/backup

%files
/usr/lib/backup
%{_bindir}/backup
%{_datadir}/applications/backup.desktop
%{_datadir}/icons/hicolor/256x256/apps/io.github.qinbeans.backup.png
%doc %{_docdir}/backup
%license %{_datadir}/licenses/backup
