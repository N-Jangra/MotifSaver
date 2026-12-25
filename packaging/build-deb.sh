#!/bin/sh
# Builds dist/motifsaver_<version>_<arch>.deb from the release programs.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
arch=$(dpkg --print-architecture)
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"

cargo build --release
for program in motifsaver motifsaverd motifsaver-view motifsaver-auth; do
    install -Dm755 "target/release/$program" "$root/usr/bin/$program"
done
install -Dm644 packaging/motifsaver.svg "$root/usr/share/icons/hicolor/scalable/apps/motifsaver.svg"
for file in extension.js metadata.json LICENSE; do
    install -Dm644 "gnome-extension/motifsaver@local/$file" "$root/usr/share/gnome-shell/extensions/motifsaver@local/$file"
done
mkdir -p "$root/etc/pam.d"
echo '@include common-auth' > "$root/etc/pam.d/motifsaver"
chmod 644 "$root/etc/pam.d/motifsaver"
install -Dm644 LICENSE "$root/usr/share/doc/motifsaver/copyright"
install -Dm644 README.md "$root/usr/share/doc/motifsaver/README.md"

entry() { # file, name, command, extra lines
    mkdir -p "$(dirname "$1")"
    printf '[Desktop Entry]\nType=Application\nName=%s\nExec=%s\n%s\n' "$2" "$3" "$4" > "$1"
    chmod 644 "$1"
}
entry "$root/usr/share/applications/motifsaver.desktop" MotifSaver "motifsaver web --open" \
    'Comment=Screensaver settings
Icon=motifsaver
Categories=Settings;
StartupWMClass=chrome-127.0.0.1__motifsaver-Default'
# Other browsers give the window their own prefix.
for browser in brave msedge; do
    entry "$root/usr/share/applications/$browser-127.0.0.1__motifsaver-Default.desktop" MotifSaver \
        "motifsaver web --open" 'NoDisplay=true
Icon=motifsaver'
done
entry "$root/etc/xdg/autostart/motifsaver.desktop" "MotifSaver service" motifsaverd \
    'NoDisplay=true
OnlyShowIn=GNOME;'

# The newest C library version the programs ask for.
libc=$(objdump -T "$root"/usr/bin/* | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -V | tail -1)
mkdir -p "$root/DEBIAN"
cat > "$root/DEBIAN/control" <<CONTROL
Package: motifsaver
Version: $version
Architecture: $arch
Maintainer: MotifSaver authors <noreply@example.invalid>
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: libc6 (>= $libc), libpam0g, libpam-modules, libxcb1, fontconfig, fonts-dejavu-core, libvulkan1 | libgl1, libglib2.0-bin, procps, xwayland
Recommends: mesa-vulkan-drivers, mpv, ffmpeg, zenity, xdg-utils
Suggests: xscreensaver-data, xscreensaver-data-extra, xscreensaver-gl
Section: x11
Priority: optional
Description: Screensaver for GNOME on Wayland
 Animations, videos and pictures on every screen after a set idle time.
CONTROL
printf '%s\n' /etc/xdg/autostart/motifsaver.desktop /etc/pam.d/motifsaver > "$root/DEBIAN/conffiles"
# Removing the package does not stop what is already running, so do that too.
# An upgrade leaves it running; the new version starts at the next login.
cat > "$root/DEBIAN/prerm" <<'PRERM'
#!/bin/sh
[ "$1" = remove ] || exit 0
pkill -x motifsaverd || true
pkill -x motifsaver-view || true
pkill -f '^(/usr/bin/)?motifsaver web' || true
PRERM
chmod 755 "$root/DEBIAN/prerm"

mkdir -p dist
dpkg-deb --root-owner-group --build "$root" "dist/motifsaver_${version}_$arch.deb"
