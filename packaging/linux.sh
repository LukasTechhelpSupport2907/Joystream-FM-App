#!/bin/sh
# Baut DEB und AppImage aus den fertigen Programmen. Aufruf im Projektordner nach
#   cargo build --release
set -eu
cd "$(dirname "$0")/.."
VERSION=${JSFM_VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)}
OUT="$PWD/out/linux"
rm -rf "$OUT"
for root in "$OUT/deb" "$OUT/AppDir"; do
  install -Dm755 target/release/joystreamfm "$root/usr/bin/joystreamfm"
  install -Dm644 packaging/joystream-fm.desktop "$root/usr/share/applications/joystream-fm.desktop"
  install -Dm644 assets/icon/joystreamfm.png "$root/usr/share/icons/hicolor/512x512/apps/joystreamfm.png"
done

mkdir -p "$OUT/deb/DEBIAN"
cat > "$OUT/deb/DEBIAN/control" <<CONTROL
Package: joystreamfm
Version: $VERSION
Section: sound
Priority: optional
Architecture: amd64
Depends: libc6 (>= 2.35), libasound2 | libasound2t64, libgl1, libegl1, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libx11-6, libxcursor1, libxi6, xdg-utils
Maintainer: JoystreamFM App <noreply@joystream-fm.de>
Description: Joystream FM Radio
 Webradio mit Sendeplan, Erinnerungen, Equalizer und Lautsprecher-Auswahl.
CONTROL
dpkg-deb --build --root-owner-group "$OUT/deb" "$OUT/joystreamfm_${VERSION}_amd64.deb"

cp packaging/joystream-fm.desktop assets/icon/joystreamfm.png "$OUT/AppDir/"
ln -s usr/bin/joystreamfm "$OUT/AppDir/AppRun"
TOOL="${APPIMAGETOOL:-$OUT/appimagetool}"
if [ ! -x "$TOOL" ]; then
  curl -sSL -o "$TOOL" https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x "$TOOL"
fi
ARCH=x86_64 "$TOOL" --appimage-extract-and-run "$OUT/AppDir" "$OUT/JoystreamFM-x86_64.AppImage"
rm -rf "$OUT/deb" "$OUT/AppDir" "$OUT/appimagetool"
ls -l "$OUT"
