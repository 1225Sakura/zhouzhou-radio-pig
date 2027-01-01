Unicode true
!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "0.1.1"
!endif
!ifndef VERSION4
  !define VERSION4 "0.1.1.0"
!endif
!ifndef STAGE
  !error "STAGE is required"
!endif
!ifndef OUTFILE
  !define OUTFILE "zhouzhou-native-windows-x64-setup.exe"
!endif

!define APP_NAME "舟粥电台"
!define APP_PUBLISHER "Ling-OuO"
!define APP_EXE "zhouzhou-radio.exe"
!define APP_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\ZhouzhouRadio"

Name "${APP_NAME} ${VERSION}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\ZhouzhouRadio"
InstallDirRegKey HKCU "Software\ZhouzhouRadio" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ShowInstDetails show
ShowUninstDetails show
BrandingText "舟粥电台 · 本地直播点歌控制台"

VIProductVersion "${VERSION4}"
VIAddVersionKey /LANG=2052 "ProductName" "${APP_NAME}"
VIAddVersionKey /LANG=2052 "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey /LANG=2052 "FileDescription" "舟粥电台原生控制台安装程序"
VIAddVersionKey /LANG=2052 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=2052 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=2052 "LegalCopyright" "MITNC-1.0 及第三方许可，详见 legal 目录"

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "启动舟粥电台"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${STAGE}\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"

Section "舟粥电台（必需）" SecMain
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${STAGE}\${APP_EXE}"
  File "${STAGE}\README.md"
  File "${STAGE}\快速上手.md"
  File "${STAGE}\LICENSE"
  File "${STAGE}\THIRD_PARTY_NOTICES.md"

  SetOutPath "$INSTDIR\assets"
  File /r "${STAGE}\assets\*.*"
  SetOutPath "$INSTDIR\legal"
  File /r "${STAGE}\legal\*.*"
  SetOutPath "$INSTDIR\docs"
  File /r "${STAGE}\docs\*.*"
  SetOutPath "$INSTDIR"

  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateDirectory "$SMPROGRAMS\舟粥电台"
  CreateShortcut "$SMPROGRAMS\舟粥电台\舟粥电台.lnk" "$INSTDIR\${APP_EXE}"
  CreateShortcut "$SMPROGRAMS\舟粥电台\卸载舟粥电台.lnk" "$INSTDIR\uninstall.exe"
  CreateShortcut "$DESKTOP\舟粥电台.lnk" "$INSTDIR\${APP_EXE}"

  WriteRegStr HKCU "Software\ZhouzhouRadio" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${APP_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${APP_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${APP_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${APP_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${APP_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
  WriteRegStr HKCU "${APP_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${APP_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${APP_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${APP_KEY}" "NoRepair" 1
  WriteRegDWORD HKCU "${APP_KEY}" "EstimatedSize" 150000
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$DESKTOP\舟粥电台.lnk"
  RMDir /r "$SMPROGRAMS\舟粥电台"
  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\快速上手.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD_PARTY_NOTICES.md"
  Delete "$INSTDIR\uninstall.exe"
  RMDir /r "$INSTDIR\assets"
  RMDir /r "$INSTDIR\legal"
  RMDir /r "$INSTDIR\docs"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${APP_KEY}"
  DeleteRegKey HKCU "Software\ZhouzhouRadio"
  ; 用户数据保留在 %LOCALAPPDATA%\ZhouzhouRadio（不随卸载删除）
SectionEnd
