#!/bin/sh
# Beschreibung eines Releases. Aufruf: release-notes.sh VERSION APK-NAME [VORHERIGER-TAG]
V=$1; APK=$2; PREV=${3:-}
BASE=https://github.com/LukasTechhelpSupport2907/Joystream-FM-App
D=$BASE/releases/download/v$V
DEB=${DEB:-joystreamfm_amd64.deb}
cat <<TEXT
## 📻 Joystream FM $V

Livestream, Sendeplan mit Erinnerungen, Equalizer und Lautsprecher-Auswahl in einer App.

### ⬇️ Herunterladen

| Gerät | Datei |
|---|---|
| 📱 Android ab 8.0 | [**$APK**]($D/$APK) |
| 📺 Fire TV (ab Fire OS 5, nicht Vega OS) | [**JoystreamFM_FireTV.apk**]($D/JoystreamFM_FireTV.apk) |
| 🪟 Windows 10 / 11 | [**JoystreamFM-Setup.exe**]($D/JoystreamFM-Setup.exe) |
| 🐧 Debian, Ubuntu, Kali | [**$DEB**]($D/$DEB) |
| 🐧 Andere Linux-Systeme | [**JoystreamFM-x86_64.AppImage**]($D/JoystreamFM-x86_64.AppImage) |

### 📝 Änderungen in dieser Version

TEXT
# Aus den Commit-Texten: Zeilen "Behoben: …", "Neu: …" und "Geändert: …"
RANGE=${PREV:+$PREV..HEAD}
LOG=$(git log --format=%B ${RANGE:--1})
found=
for kind in "Behoben:🐛 Behoben" "Neu:✨ Neu" "Geändert:🔧 Geändert"; do
  lines=$(printf '%s\n' "$LOG" | sed -n "s/^${kind%%:*}: /- /p")
  if [ -n "$lines" ]; then printf '**%s**\n\n%s\n\n' "${kind#*:}" "$lines"; found=1; fi
done
[ -n "$found" ] || git log --pretty='- %s' ${RANGE:--1}
cat <<TEXT

<details>
<summary><b>📲 Android warnt „Die App kann schädlich sein“</b></summary>

Die App kommt nicht aus dem Play Store, deshalb kennt Google Play Protect sie nicht.

1. Im Warnfenster auf **Weitere Details** tippen, dann **Trotzdem installieren**.
2. Falls gefragt: dem Browser oder der Datei-App die Installation erlauben.
3. Bei „App nicht installiert“: die alte Joystream-FM-App zuerst deinstallieren.
</details>

<details>
<summary><b>🪟 Windows zeigt „Der Computer wurde durch Windows geschützt“</b></summary>

Die Datei ist nicht signiert: **Weitere Informationen**, dann **Trotzdem ausführen**.
</details>

<details>
<summary><b>🐧 Linux installieren</b></summary>

\`\`\`bash
sudo apt install ./$DEB
# oder
chmod +x JoystreamFM-x86_64.AppImage && ./JoystreamFM-x86_64.AppImage
\`\`\`
</details>

Die Prüfsummen aller Dateien stehen in \`SHA256SUMS\`. Lade die App nur von dieser Seite.
TEXT
