Target amd64-unicode
!include "MUI2.nsh"
Name "PULSE 3D Control Center"
OutFile "out/PULSE3D-Control-Center-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\PULSE 3D Control Center"
RequestExecutionLevel user
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\PULSE3DControlCenter"
!define MUI_ICON "src-tauri/icons/icon.ico"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\pulse3d-control.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Section
  nsExec::Exec 'taskkill /F /IM pulse3d-control.exe'
  Sleep 500
  SetOutPath "$INSTDIR"
  File "target/x86_64-pc-windows-gnu/release/pulse3d-control.exe"
  File "target/x86_64-pc-windows-gnu/release/WebView2Loader.dll"
  File "README.md"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "Software\Classes\AppUserModelId\local.pulse3d.control" "DisplayName" "PULSE 3D Control Center"
  CreateShortcut "$SMPROGRAMS\PULSE 3D Control Center.lnk" "$INSTDIR\pulse3d-control.exe"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "PULSE 3D Control Center"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "0.2.0"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\pulse3d-control.exe"
SectionEnd
Section "Uninstall"
  MessageBox MB_OKCANCEL "Turn the software mixer off and quit the app from the tray first, so app volumes are restored." /SD IDOK IDOK +2
  Abort
  nsExec::Exec 'taskkill /F /IM pulse3d-control.exe'
  Sleep 500
  Delete "$INSTDIR\pulse3d-control.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\PULSE 3D Control Center.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "PULSE 3D Control Center"
  DeleteRegKey HKCU "${UNKEY}"
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\local.pulse3d.control"
SectionEnd
