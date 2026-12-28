Unicode true
!define NAME "JoystreamFM"
!define UNINST "Software\Microsoft\Windows\CurrentVersion\Uninstall\JoystreamFM"
!include FileFunc.nsh
Name "${NAME}"
OutFile "..\out\windows\JoystreamFM-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\JoystreamFM"
RequestExecutionLevel user
Icon "..\assets\icon\joystreamfm.ico"
UninstallIcon "..\assets\icon\joystreamfm.ico"
SetCompressor /SOLID lzma

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

LoadLanguageFile "${NSISDIR}\Contrib\Language files\German.nlf"

Section
  ; laufende App beenden, sonst sind die Dateien gesperrt
  nsExec::Exec 'taskkill /IM joystreamfm.exe /F'
  SetOutPath "$INSTDIR"
  File "..\target\release\joystreamfm.exe"
  File "..\assets\icon\joystreamfm.ico"
  File "..\assets\icon\joystreamfm.png"
  WriteUninstaller "$INSTDIR\Deinstallieren.exe"
  CreateShortcut "$SMPROGRAMS\JoystreamFM.lnk" "$INSTDIR\joystreamfm.exe"
  CreateShortcut "$DESKTOP\JoystreamFM.lnk" "$INSTDIR\joystreamfm.exe"
  ; Name und Symbol der Windows-Benachrichtigungen
  WriteRegStr HKCU "Software\Classes\AppUserModelId\de.joystreamfm.app" "DisplayName" "Joystream FM"
  WriteRegStr HKCU "Software\Classes\AppUserModelId\de.joystreamfm.app" "IconUri" "$INSTDIR\joystreamfm.png"
  WriteRegStr HKCU "${UNINST}" "DisplayName" "Joystream FM"
  WriteRegStr HKCU "${UNINST}" "DisplayIcon" "$INSTDIR\joystreamfm.ico"
  WriteRegStr HKCU "${UNINST}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST}" "Publisher" "JoystreamFM App"
  WriteRegStr HKCU "${UNINST}" "UninstallString" '"$INSTDIR\Deinstallieren.exe"'
SectionEnd

; Update aus der App heraus (/S /RUN): danach neu starten
Function .onInstSuccess
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/RUN" $1
  IfErrors +2
  Exec '"$INSTDIR\joystreamfm.exe"'
FunctionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /IM joystreamfm.exe /F'
  Delete "$INSTDIR\joystreamfm.exe"
  Delete "$INSTDIR\joystreamfm.ico"
  Delete "$INSTDIR\joystreamfm.png"
  Delete "$INSTDIR\Deinstallieren.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\JoystreamFM.lnk"
  Delete "$DESKTOP\JoystreamFM.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "JoystreamFM"
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\de.joystreamfm.app"
  DeleteRegKey HKCU "${UNINST}"
SectionEnd
