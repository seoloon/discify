; SPDX-License-Identifier: GPL-3.0-only
; Per-user installer (no admin rights), so the app can update itself.
; Built by installer\build.ps1, which passes VERSION.
Unicode true
!include "MUI2.nsh"

!ifndef VERSION
  !error "pass /DVERSION=x.y.z (see installer\build.ps1)"
!endif
; Same folder and registry key as the former Tauri installer: installs over it.
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\Discify"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define APPROVED "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"

Name "Discify"
OutFile "..\target\release\Discify-setup.exe"
InstallDir "$LOCALAPPDATA\Discify"
RequestExecutionLevel user
SetCompressor /SOLID lzma

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Discify"
VIAddVersionKey "CompanyName" "Seoloon"
VIAddVersionKey "FileDescription" "Discify setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "GPL-3.0-only"

!define MUI_ICON "..\assets\brand\app-icon.ico"
!define MUI_UNICON "..\assets\brand\app-icon.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "sidebar.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "sidebar.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "header.bmp"
!define MUI_FINISHPAGE_RUN "$INSTDIR\discify.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Discify"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE.md"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; A running exe cannot be opened for writing: ask, then close it.
!macro CloseApp un
Function ${un}CloseApp
  IfFileExists "$INSTDIR\discify.exe" 0 done
  ClearErrors
  FileOpen $0 "$INSTDIR\discify.exe" a
  IfErrors 0 closed
    MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION "Discify is running and will be closed." /SD IDOK IDOK kill
    Abort
  kill:
    nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM discify.exe'
    Pop $0
    Sleep 800
    Goto done
  closed:
    FileClose $0
  done:
FunctionEnd
!macroend
!insertmacro CloseApp ""
!insertmacro CloseApp "un."

Section
  Call CloseApp
  SetOutPath "$INSTDIR"
  File "..\target\release\discify.exe"
  Delete "$INSTDIR\discify.exe.old"
  Delete "$INSTDIR\discify.exe.new"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateDirectory "$SMPROGRAMS\Discify"
  CreateShortcut "$SMPROGRAMS\Discify\Discify.lnk" "$INSTDIR\discify.exe"

  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "Discify"
  ; Kept current by the app after a self-update (src/update.rs).
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "Publisher" "Seoloon"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\discify.exe"
  WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
  SectionGetSize 0 $0
  WriteRegDWORD HKCU "${UNINSTALL}" "EstimatedSize" $0
SectionEnd

; Only files this app creates; settings in %APPDATA% are kept.
Section "Uninstall"
  Call un.CloseApp
  Delete "$INSTDIR\discify.exe"
  Delete "$INSTDIR\discify.exe.old"
  Delete "$INSTDIR\discify.exe.new"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Discify\Discify.lnk"
  RMDir "$SMPROGRAMS\Discify"
  DeleteRegValue HKCU "${RUN}" "Discify"
  DeleteRegValue HKCU "${APPROVED}" "Discify"
  DeleteRegKey HKCU "${UNINSTALL}"
SectionEnd
