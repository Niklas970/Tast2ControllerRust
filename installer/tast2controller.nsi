; Tast2ControllerRust installer (NSIS). Built by the release workflow:
;   makensis -DVERSION=0.3.0 -DEXE=tast2controller.exe -DOUTFILE=setup.exe installer\tast2controller.nsi
; Per user (no administrator rights, so the in-app updater can replace the EXE),
; English or German after the Windows language. `/S` installs silently.

Unicode true
!include "MUI2.nsh"

!ifndef VERSION
  !error "pass -DVERSION=x.y.z"
!endif
!ifndef EXE
  !error "pass -DEXE=<path to tast2controller.exe>"
!endif
!ifndef OUTFILE
  !define OUTFILE "Tast2ControllerRust_${VERSION}_x64-setup.exe"
!endif

!define APP "Tast2ControllerRust"
!define UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP}"
!define RUNKEY "Software\Microsoft\Windows\CurrentVersion\Run"
; the value the program's "Start with Windows" switch writes
!define RUNVALUE "Tast2Controller"

Name "${APP}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\${APP}"
InstallDirRegKey HKCU "Software\${APP}" "InstallDir"
RequestExecutionLevel user
BrandingText "${APP} ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "FileDescription" "${APP} setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "AGPL-3.0-only"

!define MUI_ICON "..\assets\icon\tast2controller.ico"
!define MUI_UNICON "..\assets\icon\tast2controller.ico"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\tast2controller.exe"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; the first language is the fallback
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "German"

; the program holds its file while it runs (also in the tray)
!macro StopApp
  nsExec::Exec 'taskkill /F /IM tast2controller.exe'
  Pop $0
  Sleep 700
!macroend

Section "${APP}"
  !insertmacro StopApp
  SetOutPath "$INSTDIR"
  File "/oname=tast2controller.exe" "${EXE}"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\tast2controller.exe"

  WriteRegStr HKCU "Software\${APP}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTKEY}" "Publisher" "Niklas970"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayIcon" "$INSTDIR\tast2controller.exe"
  WriteRegStr HKCU "${UNINSTKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTKEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoRepair" 1
SectionEnd

; pairing and profiles (%APPDATA%\tast2controller) stay
Section "Uninstall"
  !insertmacro StopApp
  Delete "$SMPROGRAMS\${APP}.lnk"
  DeleteRegValue HKCU "${RUNKEY}" "${RUNVALUE}"
  DeleteRegKey HKCU "${UNINSTKEY}"
  DeleteRegKey HKCU "Software\${APP}"
  Delete "$INSTDIR\tast2controller.exe"
  Delete "$INSTDIR\tast2controller.exe.old*"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
