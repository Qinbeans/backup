# Packs what inside.sh has built. It is not meant to be used by itself.
Name:           backup-launcher
Version:        %{number}
Release:        1
Summary:        Installs the game Backup, keeps it up to date and starts it
# The code and the art. Those of what it is built from are in LICENCES.txt.
License:        GPL-3.0-only AND CC-BY-SA-4.0
URL:            https://github.com/Qinbeans/backup
ExclusiveArch:  x86_64

# rpmbuild finds WebKitGTK by itself. This is what the game that it installs opens a window with.
Requires:       libGL.so.1()(64bit)
Requires:       hicolor-icon-theme
# Opens the browser to sign in.
Requires:       xdg-utils

%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none
%global _binary_payload w19.zstdio
# The name of the computer that built it is nobody's business.
%global _buildhost localhost
%global use_source_date_epoch_as_buildtime 1
%global clamp_mtime_to_source_date_epoch 1

%description
A small window with one button. It signs in, installs the game Backup into your home folder,
keeps it up to date and starts it.

%install
install -Dm755 %{built}/backup-launcher %{buildroot}/usr/bin/backup-launcher
install -Dm644 %{here}/backup-launcher.desktop %{buildroot}/usr/share/applications/backup-launcher.desktop
install -Dm644 %{built}/backup-launcher.png %{buildroot}/usr/share/icons/hicolor/256x256/apps/io.github.qinbeans.backup.launcher.png
install -Dm644 %{built}/README.md %{buildroot}/usr/share/doc/backup-launcher/README.md
install -d %{buildroot}/usr/share/licenses/backup-launcher
install -m644 %{built}/LICEN* %{buildroot}/usr/share/licenses/backup-launcher/

%files
/usr/bin/backup-launcher
/usr/share/applications/backup-launcher.desktop
/usr/share/icons/hicolor/256x256/apps/io.github.qinbeans.backup.launcher.png
%doc /usr/share/doc/backup-launcher
%license /usr/share/licenses/backup-launcher
