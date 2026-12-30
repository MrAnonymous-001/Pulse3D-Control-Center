Target amd64-unicode
!include "MUI2.nsh"
!define APP "PULSE 3D Control Center"
!define EXE "pulse3d-control-center.exe"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\PULSE3DControlCenter"
!define RUNKEY "Software\Microsoft\Windows\CurrentVersion\Run"

Name "${APP}"
OutFile "dist\PULSE3D-Control-Center-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\${APP}"
RequestExecutionLevel user
!define MUI_ICON "control-surface\assets\icons\icon.ico"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section
  nsExec::Exec 'taskkill /F /IM ${EXE}'
  nsExec::Exec 'taskkill /F /IM pulse3d-control.exe'
  Sleep 500
  SetOutPath "$INSTDIR"
  File /r "dist\pulse3d-control-center\*.*"
  ; Left over from 0.2.
  Delete "$INSTDIR\pulse3d-control.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  IfFileExists "$INSTDIR\vc_redist.x64.exe" 0 +2
  ExecWait '"$INSTDIR\vc_redist.x64.exe" /install /passive /norestart'
  ; Point an existing start-with-Windows entry at the new program.
  ReadRegStr $0 HKCU "${RUNKEY}" "${APP}"
  StrCmp $0 "" +2
  WriteRegStr HKCU "${RUNKEY}" "${APP}" '"$INSTDIR\${EXE}" --hidden'
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "0.3.0"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\${EXE}"
SectionEnd

Section "Uninstall"
  MessageBox MB_OKCANCEL "Turn the software mixer off and quit the app from the tray first, so app volumes are restored." /SD IDOK IDOK +2
  Abort
  nsExec::Exec 'taskkill /F /IM ${EXE}'
  Sleep 500
  !include "dist\uninstall-files.nsh"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APP}.lnk"
  DeleteRegValue HKCU "${RUNKEY}" "${APP}"
  DeleteRegKey HKCU "${UNKEY}"
SectionEnd
