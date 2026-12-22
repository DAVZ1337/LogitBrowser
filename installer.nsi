; Instalador de Logit Browser (CEF) — NSIS con interfaz moderna MUI2 en
; español, compresión sólida LZMA máxima, solo para el usuario actual
; (sin permisos de administrador).
Unicode True
SetCompressor /SOLID lzma
SetCompressorDictSize 64

!include "MUI2.nsh"

!define APPNAME "Logit Browser"
!define VERSION "2.0.1"
!define PUBLISHER "DAVZ1337"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\LogitBrowser"

Name "${APPNAME}"
OutFile "dist\LogitBrowser-Instalador.exe"
InstallDir "$LOCALAPPDATA\LogitBrowser"
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"
RequestExecutionLevel user
BrandingText "${APPNAME} ${VERSION}"
VIProductVersion "2.0.1.0"
VIAddVersionKey "ProductName" "${APPNAME}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "${PUBLISHER}"
VIAddVersionKey "FileDescription" "Instalador de ${APPNAME}"

!if /FileExists "assets\icon.ico"
  !define MUI_ICON "assets\icon.ico"
  !define MUI_UNICON "assets\icon.ico"
!endif
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\LogitBrowser.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Abrir ${APPNAME} ahora"
!define MUI_FINISHPAGE_LINK "Ver el proyecto en GitHub"
!define MUI_FINISHPAGE_LINK_LOCATION "https://github.com/DAVZ1337/LogitBrowser"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Spanish"

Function .onInit
  ; Accesos directos y registro siempre en el perfil del usuario actual.
  SetShellVarContext current
FunctionEnd

Function un.onInit
  SetShellVarContext current
FunctionEnd

Section "Instalar"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File /r "dist\app\*.*"

  ; Verificación: si el ejecutable o el runtime CEF no quedaron en su
  ; sitio, la instalación no debe darse por buena en silencio.
  IfFileExists "$INSTDIR\LogitBrowser.exe" +2 0
    Abort "No se pudo copiar LogitBrowser.exe a $INSTDIR"
  IfFileExists "$INSTDIR\libcef.dll" +2 0
    Abort "No se pudo copiar el runtime de Chromium (libcef.dll) a $INSTDIR"

  CreateShortcut "$DESKTOP\${APPNAME}.lnk" "$INSTDIR\LogitBrowser.exe" "" "$INSTDIR\LogitBrowser.exe" 0
  CreateDirectory "$SMPROGRAMS\${APPNAME}"
  CreateShortcut "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk" "$INSTDIR\LogitBrowser.exe" "" "$INSTDIR\LogitBrowser.exe" 0
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  CreateShortcut "$SMPROGRAMS\${APPNAME}\Desinstalar ${APPNAME}.lnk" "$INSTDIR\Desinstalar.exe" "" "$INSTDIR\Desinstalar.exe" 0

  IfFileExists "$DESKTOP\${APPNAME}.lnk" +2 0
    Abort "No se pudo crear el acceso directo del escritorio"
  IfFileExists "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk" +2 0
    Abort "No se pudo crear el acceso directo del menú Inicio"

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APPNAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\LogitBrowser.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Desinstalar.exe"'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  ; Tamaño aproximado instalado, en KB (para Configuración > Aplicaciones).
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" 350000
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$DESKTOP\${APPNAME}.lnk"
  RMDir /r "$SMPROGRAMS\${APPNAME}"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  ; No se borra %APPDATA%\LogitBrowser: ahí van config, historial y perfil.
  RMDir /r "$INSTDIR"
SectionEnd
