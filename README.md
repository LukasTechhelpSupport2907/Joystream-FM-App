<p align="center"><img src="assets/icon/joystreamfm.png" width="140" alt="Joystream FM"></p>

# Joystream FM – App für Android, Windows und Linux

Native Radio-App in Rust für [joystream-fm.de](https://www.joystream-fm.de). Keine Web-App.

## Downloads – immer die neueste Version

Die Installationsdateien liegen im Repository unter **Releases**. Diese Links laden immer die aktuelle Fassung:

| Gerät | Direkt herunterladen |
|---|---|
| Android-Handy und -Tablet | [JoystreamFM.apk](https://github.com/LukasTechhelpSupport2907/Joystream-FM-App/releases/latest/download/JoystreamFM.apk) |
| Fire TV (Fire OS, mit Fernbedienung) | [JoystreamFM_FireTV.apk](https://github.com/LukasTechhelpSupport2907/Joystream-FM-App/releases/latest/download/JoystreamFM_FireTV.apk) |
| Windows 10 / 11 | [JoystreamFM-Setup.exe](https://github.com/LukasTechhelpSupport2907/Joystream-FM-App/releases/latest/download/JoystreamFM-Setup.exe) |
| Debian, Ubuntu, Kali | [joystreamfm_amd64.deb](https://github.com/LukasTechhelpSupport2907/Joystream-FM-App/releases/latest/download/joystreamfm_amd64.deb) |
| Andere Linux-Systeme | [JoystreamFM-x86_64.AppImage](https://github.com/LukasTechhelpSupport2907/Joystream-FM-App/releases/latest/download/JoystreamFM-x86_64.AppImage) |

**Fire TV:** Steuerkreuz bewegt die Auswahl, die Mitte-Taste wählt, bei Reglern ändern Links/Rechts (beim Equalizer Hoch/Runter) den Wert. Nicht für neuere Fire TVs mit Vega OS – die führen keine APKs aus.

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
