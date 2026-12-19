Unicode True
Name "Farol"
OutFile "..\dist\farol-0.2.21-windows-instalador.exe"
InstallDir "$LOCALAPPDATA\Farol"
RequestExecutionLevel user
Icon "..\assets\icon.ico"
UninstallIcon "..\assets\icon.ico"
Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Section "Instalar"
  SetOutPath "$INSTDIR"
  File "..\dist\farol-0.2.21-windows.exe"
  CreateShortcut "$DESKTOP\Farol.lnk" "$INSTDIR\farol-0.2.21-windows.exe"
  CreateDirectory "$SMPROGRAMS\Farol"
  CreateShortcut "$SMPROGRAMS\Farol\Farol.lnk" "$INSTDIR\farol-0.2.21-windows.exe"
  WriteUninstaller "$INSTDIR\desinstalar.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Farol" "DisplayName" "Farol"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Farol" "UninstallString" "$INSTDIR\desinstalar.exe"
SectionEnd
Section "Uninstall"
  Delete "$DESKTOP\Farol.lnk"
  Delete "$SMPROGRAMS\Farol\Farol.lnk"
  RMDir "$SMPROGRAMS\Farol"
  Delete "$INSTDIR\farol-0.2.21-windows.exe"
  Delete "$INSTDIR\desinstalar.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Farol"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Farol"
SectionEnd
