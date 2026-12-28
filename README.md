<p align="center"><img src="assets/icon/joystreamfm.png" width="140" alt="Joystream FM"></p>

# Joystream FM – App für Android, Windows und Linux

Native Radio-App in Rust für [joystream-fm.de](https://www.joystream-fm.de). Keine Web-App.

**[⬇️ Neueste Version herunterladen](https://github.com/LukasTechhelpSupport2907/Joystream-FM-App/releases/latest)**

| Gerät | Datei |
|---|---|
| Android ab 8.0 | `JoystreamFM.apk` (ohne festen Schlüssel: `JoystreamFM-Testschluessel.apk`) |
| Windows 10 / 11 | `JoystreamFM-Setup.exe` |
| Debian, Ubuntu, Kali | `joystreamfm_amd64.deb` |
| Andere Linux-Systeme | `JoystreamFM-x86_64.AppImage` |

![Radio](docs/screenshots/radio.png)

| Sendeplan | Schmales Fenster |
|---|---|
| ![Sendeplan](docs/screenshots/sendeplan.png) | <img src="docs/screenshots/handy.png" width="220" alt="Handy"> |

*Die Bilder zeigen Testdaten.*

## Funktionen

- Livestream mit Equalizer, Lautstärke-Anhebung und Schlaf-Timer
- Lautsprecher- und Kopfhörer-Auswahl unten im Player
- Sendeplan mit Erinnerungen vor Sendungsbeginn
- Trackliste des Senders und eigener Hörverlauf
- Updates werden automatisch geladen (Android und DEB brauchen eine Bestätigung)
- Hell und dunkel, mehrere Akzentfarben

## Selbst bauen

```bash
cargo build --release        # Linux, Windows
sh packaging/linux.sh        # DEB und AppImage
sh android/build.sh          # APK (Android-SDK und NDK nötig)
```
