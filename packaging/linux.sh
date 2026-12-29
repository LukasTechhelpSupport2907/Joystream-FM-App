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
  curl -sSfL -o "$TOOL" https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
  chmod +x "$TOOL"
fi
# Der Starter landet in der ausgelieferten AppImage, deshalb ebenfalls fest
RUNTIME="$OUT/runtime"
curl -sSfL -o "$RUNTIME" https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
# Nur die bekannten Dateien verwenden
sha256sum -c - <<SUMMEN
ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0  $TOOL
2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d  $RUNTIME
SUMMEN
ARCH=x86_64 "$TOOL" --appimage-extract-and-run --runtime-file "$RUNTIME" "$OUT/AppDir" "$OUT/JoystreamFM-x86_64.AppImage"
rm -rf "$OUT/deb" "$OUT/AppDir" "$OUT/appimagetool" "$RUNTIME"
ls -l "$OUT"
