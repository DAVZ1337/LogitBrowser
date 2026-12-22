; Instalador de Logit Browser (CEF) — NSIS, compresión sólida LZMA máxima.
Unicode True
SetCompressor /SOLID lzma
SetCompressorDictSize 64

!define APPNAME "Logit Browser"
!define VERSION "2.0.0"

Name "${APPNAME}"
OutFile "dist\LogitBrowser-Instalador.exe"
InstallDir "$LOCALAPPDATA\LogitBrowser"
RequestExecutionLevel user
!if /FileExists "assets\icon.ico"
  Icon "assets\icon.ico"
  UninstallIcon "assets\icon.ico"
!endif

Page directory
Page instfiles
UninstPage instfiles

Section "Instalar"
  SetOutPath "$INSTDIR"
  File /r "dist\app\*.*"
  CreateShortcut "$DESKTOP\${APPNAME}.lnk" "$INSTDIR\LogitBrowser.exe" "" "$INSTDIR\LogitBrowser.exe" 0
  CreateDirectory "$SMPROGRAMS\${APPNAME}"
  CreateShortcut "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk" "$INSTDIR\LogitBrowser.exe" "" "$INSTDIR\LogitBrowser.exe" 0
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LogitBrowser" "DisplayName" "${APPNAME}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LogitBrowser" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LogitBrowser" "Publisher" "DAVZ1337"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LogitBrowser" "DisplayIcon" "$INSTDIR\LogitBrowser.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LogitBrowser" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LogitBrowser" "UninstallString" '"$INSTDIR\Desinstalar.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LogitBrowser" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LogitBrowser" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\${APPNAME}.lnk"
  RMDir /r "$SMPROGRAMS\${APPNAME}"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LogitBrowser"
  ; No se borra %APPDATA%\LogitBrowser: ahí van config, historial y perfil.
  RMDir /r "$INSTDIR"
SectionEnd
