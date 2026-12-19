Unicode True
Name "Farol"
OutFile "..\dist\farol-0.2.24-windows-instalador.exe"
InstallDir "$LOCALAPPDATA\Farol"
RequestExecutionLevel user
Icon "..\assets\icon.ico"
UninstallIcon "..\assets\icon.ico"
Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Section "Instalar"
  ; Encerra o Farol antigo antes de copiar, para nao ficarem
  ; dois processos vivos depois de atualizar nem o arquivo
  ; travado pelo processo na bandeja.
  nsExec::ExecToLog 'taskkill /F /IM farol.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-0.2.23-windows.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-0.2.22-windows.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-0.2.21-windows.exe'
  Sleep 500
  SetOutPath "$INSTDIR"
  File /oname=farol.exe "..\dist\farol-0.2.24-windows.exe"
  CreateShortcut "$DESKTOP\Farol.lnk" "$INSTDIR\farol.exe"
  CreateDirectory "$SMPROGRAMS\Farol"
  CreateShortcut "$SMPROGRAMS\Farol\Farol.lnk" "$INSTDIR\farol.exe"
  WriteUninstaller "$INSTDIR\desinstalar.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Farol" "DisplayName" "Farol"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Farol" "UninstallString" "$INSTDIR\desinstalar.exe"
SectionEnd
Section "Uninstall"
  Delete "$DESKTOP\Farol.lnk"
  Delete "$SMPROGRAMS\Farol\Farol.lnk"
  RMDir "$SMPROGRAMS\Farol"
  Delete "$INSTDIR\farol.exe"
  Delete "$INSTDIR\farol-0.2.23-windows.exe"
  Delete "$INSTDIR\desinstalar.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Farol"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Farol"
SectionEnd
