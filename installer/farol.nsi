; Instalador do Farol para Windows.
;
; Pergunta o escopo da instalacao, so para o usuario atual ou
; para todos os usuarios do computador, nos tres idiomas do app.
; A escolha vale de verdade para pasta, atalhos, inicio com o
; Windows, registro do desinstalador e desinstalacao:
;
;   Usuario atual:  %LOCALAPPDATA%\Programs\Farol, atalhos do
;                   usuario, chaves em HKCU, sem administrador.
;   Todos:          %ProgramFiles%\Farol (64 bits), atalhos
;                   comuns, chaves em HKLM, com administrador.
;
; O instalador nasce sem elevacao (RequestExecutionLevel user) e
; so pede administrador quando o escopo escolhido e o de todos
; os usuarios. Nesse caso ele relanca a si mesmo elevado com a
; opcao /ALLUSERS, preservando idioma, escolha de inicio com o
; Windows, modo silencioso e pasta /D=. Se a pessoa recusar a
; confirmacao do Windows, nada e instalado.
;
; Opcoes de linha de comando para atualizacao respeitar o escopo:
;   /ALLUSERS      instala para todos os usuarios
;   /CURRENTUSER   instala so para o usuario atual
;   /S             silencioso; sem opcao de escopo, usa o escopo
;                  da instalacao existente, ou o usuario atual
;                  quando ainda nao ha instalacao
; Com opcao de escopo, a pagina de escolha nao aparece.
;
; A versao vem de -DVERSION na chamada do makensis, com 2.0.0
; como padrao. O script scripts/sign-windows.sh passa a versao.

Unicode True

!ifndef VERSION
  !define VERSION "2.0.0"
!endif

!define CHAVE_DESINSTALAR "Software\Microsoft\Windows\CurrentVersion\Uninstall\Farol"
!define CHAVE_RUN "Software\Microsoft\Windows\CurrentVersion\Run"

Name "Farol ${VERSION}"
OutFile "..\dist\farol-${VERSION}-windows-instalador.exe"
InstallDir "$LOCALAPPDATA\Programs\Farol"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "Farol ${VERSION}"

!include MUI2.nsh
!include LogicLib.nsh
!include FileFunc.nsh
!include nsDialogs.nsh

!define MUI_ICON "..\assets\icon.ico"
!define MUI_UNICON "..\assets\icon.ico"
!define MUI_ABORTWARNING

Var Parametros
Var Temporario
Var Escopo             ; CurrentUser ou AllUsers
Var EscopoAplicado     ; escopo que ja definiu pasta e contexto
Var NovoEscopo
Var EscopoFixado       ; 1 quando veio de opcao ou modo silencioso
Var InstDirFixado      ; 1 quando veio /D= na linha de comando
Var IniciarComWindows  ; 1 ou 0
Var AutostartFixado    ; 1 quando veio de opcao de linha de comando
Var TinhaInstalacaoAtual
Var PaginaEscopo
Var RadioAtual
Var RadioTodos
Var CheckAutostart

; Paginas: escopo, pasta, instalacao.
Page custom PaginaEscopoCriar PaginaEscopoSair
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"

LangString SecaoNome ${LANG_PORTUGUESEBR} "Instalar"
LangString SecaoNome ${LANG_ENGLISH} "Install"
LangString SecaoNome ${LANG_SPANISH} "Instalar"

LangString EscopoTitulo ${LANG_PORTUGUESEBR} "Para quem instalar"
LangString EscopoTitulo ${LANG_ENGLISH} "Who to install for"
LangString EscopoTitulo ${LANG_SPANISH} "Para quién instalar"

LangString EscopoSubtitulo ${LANG_PORTUGUESEBR} "Escolha o escopo da instalação do Farol"
LangString EscopoSubtitulo ${LANG_ENGLISH} "Choose the Farol installation scope"
LangString EscopoSubtitulo ${LANG_SPANISH} "Elige el alcance de la instalación de Farol"

LangString EscopoTexto ${LANG_PORTUGUESEBR} "Instalar só para você não pede senha de administrador e fica na sua pasta de usuário. Instalar para todos os usuários pede confirmação de administrador e fica na pasta de programas do computador."
LangString EscopoTexto ${LANG_ENGLISH} "Installing only for you needs no administrator password and stays in your user folder. Installing for all users asks for administrator confirmation and goes to the computer programs folder."
LangString EscopoTexto ${LANG_SPANISH} "Instalar solo para ti no pide contraseña de administrador y queda en tu carpeta de usuario. Instalar para todos los usuarios pide confirmación de administrador y va a la carpeta de programas del equipo."

LangString EscopoAtual ${LANG_PORTUGUESEBR} "Só para o usuário atual"
LangString EscopoAtual ${LANG_ENGLISH} "Only for the current user"
LangString EscopoAtual ${LANG_SPANISH} "Solo para el usuario actual"

LangString EscopoTodos ${LANG_PORTUGUESEBR} "Para todos os usuários deste computador"
LangString EscopoTodos ${LANG_ENGLISH} "For all users of this computer"
LangString EscopoTodos ${LANG_SPANISH} "Para todos los usuarios de este equipo"

LangString AutostartTexto ${LANG_PORTUGUESEBR} "Iniciar o Farol com o Windows, direto na bandeja"
LangString AutostartTexto ${LANG_ENGLISH} "Start Farol with Windows, straight to the tray"
LangString AutostartTexto ${LANG_SPANISH} "Iniciar Farol con Windows, directo a la bandeja"

LangString ErroAdmin ${LANG_PORTUGUESEBR} "Instalar para todos os usuários precisa de confirmação de administrador. Nada foi instalado."
LangString ErroAdmin ${LANG_ENGLISH} "Installing for all users needs administrator confirmation. Nothing was installed."
LangString ErroAdmin ${LANG_SPANISH} "Instalar para todos los usuarios necesita confirmación de administrador. No se instaló nada."

LangString ErroAdminDesinstalar ${LANG_PORTUGUESEBR} "Desinstalar o Farol de todos os usuários precisa de confirmação de administrador. Nada foi removido."
LangString ErroAdminDesinstalar ${LANG_ENGLISH} "Uninstalling Farol for all users needs administrator confirmation. Nothing was removed."
LangString ErroAdminDesinstalar ${LANG_SPANISH} "Desinstalar Farol para todos los usuarios necesita confirmación de administrador. No se quitó nada."

LangString DescricaoArquivo ${LANG_PORTUGUESEBR} "Instalador do Farol, cliente independente para ZimaOS"
LangString DescricaoArquivo ${LANG_ENGLISH} "Farol installer, independent client for ZimaOS"
LangString DescricaoArquivo ${LANG_SPANISH} "Instalador de Farol, cliente independiente para ZimaOS"

VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "ProductName" "Farol"
VIAddVersionKey /LANG=${LANG_ENGLISH} "ProductName" "Farol"
VIAddVersionKey /LANG=${LANG_SPANISH} "ProductName" "Farol"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "FileDescription" "$(DescricaoArquivo)"
VIAddVersionKey /LANG=${LANG_ENGLISH} "FileDescription" "$(DescricaoArquivo)"
VIAddVersionKey /LANG=${LANG_SPANISH} "FileDescription" "$(DescricaoArquivo)"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "CompanyName" "Farol"
VIAddVersionKey /LANG=${LANG_ENGLISH} "CompanyName" "Farol"
VIAddVersionKey /LANG=${LANG_SPANISH} "CompanyName" "Farol"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "LegalCopyright" "Copyright (c) 2026 Farol contributors, MIT"
VIAddVersionKey /LANG=${LANG_ENGLISH} "LegalCopyright" "Copyright (c) 2026 Farol contributors, MIT"
VIAddVersionKey /LANG=${LANG_SPANISH} "LegalCopyright" "Copyright (c) 2026 Farol contributors, MIT"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_SPANISH} "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_SPANISH} "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_PORTUGUESEBR} "OriginalFilename" "farol-${VERSION}-windows-instalador.exe"
VIAddVersionKey /LANG=${LANG_ENGLISH} "OriginalFilename" "farol-${VERSION}-windows-instalador.exe"
VIAddVersionKey /LANG=${LANG_SPANISH} "OriginalFilename" "farol-${VERSION}-windows-instalador.exe"

; Define contexto de atalhos e pasta padrao a partir do escopo.
; A pasta registrada da instalacao anterior do mesmo escopo tem
; prioridade, para a atualizacao cair no mesmo lugar. Pasta
; passada com /D= nunca e trocada aqui.
Function AplicarEscopo
  ${If} $Escopo == "AllUsers"
    SetShellVarContext all
    ${If} $InstDirFixado != "1"
      ReadRegStr $Temporario HKLM "${CHAVE_DESINSTALAR}" "InstallLocation"
      ${If} $Temporario != ""
        StrCpy $INSTDIR $Temporario
      ${Else}
        StrCpy $INSTDIR "$PROGRAMFILES64\Farol"
      ${EndIf}
    ${EndIf}
  ${Else}
    SetShellVarContext current
    ${If} $InstDirFixado != "1"
      ReadRegStr $Temporario HKCU "${CHAVE_DESINSTALAR}" "InstallLocation"
      ${If} $Temporario != ""
        StrCpy $INSTDIR $Temporario
      ${Else}
        StrCpy $INSTDIR "$LOCALAPPDATA\Programs\Farol"
      ${EndIf}
    ${EndIf}
  ${EndIf}
  StrCpy $EscopoAplicado $Escopo
FunctionEnd

; So o escopo de todos os usuarios precisa de administrador.
; Sem privilegio, relanca o proprio instalador elevado com as
; escolhas ja feitas e encerra esta copia. A opcao
; /FAROL_ELEVATED=1 impede loop se a copia elevada continuar
; sem privilegio.
Function GarantirAdminOuElevar
  UserInfo::GetAccountType
  Pop $Temporario
  ${If} $Temporario == "Admin"
    Return
  ${EndIf}
  ClearErrors
  ${GetOptions} $Parametros "/FAROL_ELEVATED=" $Temporario
  ${IfNot} ${Errors}
    MessageBox MB_OK|MB_ICONSTOP "$(ErroAdmin)"
    SetErrorLevel 740
    Quit
  ${EndIf}
  StrCpy $Temporario "/ALLUSERS /FAROL_ELEVATED=1 /FAROL_LANG=$LANGUAGE /FAROL_AUTOSTART=$IniciarComWindows"
  ${If} ${Silent}
    StrCpy $Temporario "$Temporario /S"
  ${EndIf}
  ${If} $InstDirFixado == "1"
    ; /D= precisa ser a ultima opcao e sem aspas.
    StrCpy $Temporario "$Temporario /D=$INSTDIR"
  ${EndIf}
  ClearErrors
  ExecShell "runas" "$EXEPATH" $Temporario
  ${If} ${Errors}
    MessageBox MB_OK|MB_ICONSTOP "$(ErroAdmin)"
    SetErrorLevel 740
  ${EndIf}
  Quit
FunctionEnd

Function .onInit
  SetRegView 64
  StrCpy $Escopo "CurrentUser"
  StrCpy $EscopoAplicado ""
  StrCpy $EscopoFixado "0"
  StrCpy $InstDirFixado "0"
  StrCpy $IniciarComWindows "0"
  StrCpy $AutostartFixado "0"
  StrCpy $TinhaInstalacaoAtual "0"
  ${GetParameters} $Parametros

  ; Idioma: o da copia elevada vem na linha de comando. Sem ele,
  ; a pessoa escolhe entre portugues, ingles e espanhol, com o
  ; idioma do Windows ja marcado. Silencioso nao pergunta.
  ClearErrors
  ${GetOptions} $Parametros "/FAROL_LANG=" $Temporario
  ${IfNot} ${Errors}
    StrCpy $LANGUAGE $Temporario
  ${ElseIfNot} ${Silent}
    !insertmacro MUI_LANGDLL_DISPLAY
  ${EndIf}

  ClearErrors
  ${GetOptions} $Parametros "/D=" $Temporario
  ${IfNot} ${Errors}
    StrCpy $InstDirFixado "1"
  ${EndIf}

  ClearErrors
  ${GetOptions} $Parametros "/ALLUSERS" $Temporario
  ${IfNot} ${Errors}
    StrCpy $Escopo "AllUsers"
    StrCpy $EscopoFixado "1"
  ${EndIf}
  ClearErrors
  ${GetOptions} $Parametros "/CURRENTUSER" $Temporario
  ${IfNot} ${Errors}
    StrCpy $Escopo "CurrentUser"
    StrCpy $EscopoFixado "1"
  ${EndIf}

  ClearErrors
  ${GetOptions} $Parametros "/FAROL_AUTOSTART=" $Temporario
  ${IfNot} ${Errors}
    StrCpy $IniciarComWindows $Temporario
    StrCpy $AutostartFixado "1"
  ${EndIf}

  ReadRegStr $Temporario HKCU "${CHAVE_DESINSTALAR}" "DisplayName"
  ${If} $Temporario != ""
    StrCpy $TinhaInstalacaoAtual "1"
  ${EndIf}

  ; Sem opcao de escopo, o padrao e o escopo da instalacao
  ; existente, para a atualizacao nao trocar de escopo em
  ; silencio nem duplicar a instalacao. Instalacao antiga, de
  ; antes do escopo, era sempre do usuario atual.
  ${If} $EscopoFixado == "0"
    ReadRegStr $Temporario HKLM "${CHAVE_DESINSTALAR}" "DisplayName"
    ${If} $Temporario != ""
      StrCpy $Escopo "AllUsers"
    ${EndIf}
    ${If} ${Silent}
      StrCpy $EscopoFixado "1"
    ${EndIf}
  ${EndIf}

  ; Inicio com o Windows: o padrao preserva a escolha que ja
  ; existe, no app ou numa instalacao anterior, em qualquer
  ; escopo. A pagina de escopo deixa mudar.
  ${If} $AutostartFixado == "0"
    ReadRegStr $Temporario HKCU "${CHAVE_RUN}" "Farol"
    ${If} $Temporario != ""
      StrCpy $IniciarComWindows "1"
    ${Else}
      ReadRegStr $Temporario HKLM "${CHAVE_RUN}" "Farol"
      ${If} $Temporario != ""
        StrCpy $IniciarComWindows "1"
      ${EndIf}
    ${EndIf}
  ${EndIf}

  Call AplicarEscopo

  ; Escopo de todos ja fixado por opcao ou modo silencioso:
  ; eleva agora, antes de qualquer pagina.
  ${If} $EscopoFixado == "1"
  ${AndIf} $Escopo == "AllUsers"
    Call GarantirAdminOuElevar
  ${EndIf}
FunctionEnd

Function PaginaEscopoCriar
  ${If} $EscopoFixado == "1"
    Abort
  ${EndIf}
  !insertmacro MUI_HEADER_TEXT "$(EscopoTitulo)" "$(EscopoSubtitulo)"
  nsDialogs::Create 1018
  Pop $PaginaEscopo
  ${If} $PaginaEscopo == error
    Abort
  ${EndIf}
  ${NSD_CreateLabel} 0 0 100% 36u "$(EscopoTexto)"
  Pop $Temporario
  ${NSD_CreateRadioButton} 10u 44u -10u 12u "$(EscopoAtual)"
  Pop $RadioAtual
  ${NSD_CreateRadioButton} 10u 62u -10u 12u "$(EscopoTodos)"
  Pop $RadioTodos
  ${NSD_CreateCheckBox} 10u 92u -10u 12u "$(AutostartTexto)"
  Pop $CheckAutostart
  ${If} $Escopo == "AllUsers"
    ${NSD_Check} $RadioTodos
  ${Else}
    ${NSD_Check} $RadioAtual
  ${EndIf}
  ${If} $IniciarComWindows == "1"
    ${NSD_Check} $CheckAutostart
  ${EndIf}
  nsDialogs::Show
FunctionEnd

Function PaginaEscopoSair
  ${NSD_GetState} $RadioTodos $Temporario
  ${If} $Temporario == ${BST_CHECKED}
    StrCpy $NovoEscopo "AllUsers"
  ${Else}
    StrCpy $NovoEscopo "CurrentUser"
  ${EndIf}
  ${NSD_GetState} $CheckAutostart $Temporario
  ${If} $Temporario == ${BST_CHECKED}
    StrCpy $IniciarComWindows "1"
  ${Else}
    StrCpy $IniciarComWindows "0"
  ${EndIf}
  ; Trocar de escopo redefine pasta e contexto. Manter o mesmo
  ; escopo ao voltar da pagina de pasta preserva a pasta que a
  ; pessoa escolheu la.
  ${If} $NovoEscopo != $EscopoAplicado
    StrCpy $Escopo $NovoEscopo
    Call AplicarEscopo
  ${Else}
    StrCpy $Escopo $NovoEscopo
  ${EndIf}
  ${If} $Escopo == "AllUsers"
    Call GarantirAdminOuElevar
  ${EndIf}
FunctionEnd

Section "$(SecaoNome)" SecInstalar
  SetRegView 64
  ${If} $Escopo == "AllUsers"
    SetShellVarContext all
  ${Else}
    SetShellVarContext current
  ${EndIf}

  ; Encerra o Farol antigo antes de copiar, para nao ficarem
  ; dois processos vivos depois de atualizar nem o arquivo
  ; travado pelo processo na bandeja. A lista guarda os nomes
  ; das versoes antigas de proposito.
  nsExec::ExecToLog 'taskkill /F /IM farol.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-${VERSION}-windows.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-0.2.25-windows.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-0.2.23-windows.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-0.2.22-windows.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-0.2.21-windows.exe'
  Sleep 500

  SetOutPath "$INSTDIR"
  File /oname=farol.exe "..\dist\farol-${VERSION}-windows.exe"

  ; Atalhos seguem o contexto do escopo: $DESKTOP e $SMPROGRAMS
  ; sao do usuario atual ou comuns, conforme SetShellVarContext.
  CreateShortcut "$DESKTOP\Farol.lnk" "$INSTDIR\farol.exe"
  CreateDirectory "$SMPROGRAMS\Farol"
  CreateShortcut "$SMPROGRAMS\Farol\Farol.lnk" "$INSTDIR\farol.exe"

  WriteUninstaller "$INSTDIR\desinstalar.exe"

  ; SHCTX e HKCU no escopo do usuario atual e HKLM no escopo de
  ; todos. O desinstalador fica registrado so no hive do escopo.
  WriteRegStr SHCTX "${CHAVE_DESINSTALAR}" "DisplayName" "Farol"
  WriteRegStr SHCTX "${CHAVE_DESINSTALAR}" "DisplayVersion" "${VERSION}"
  WriteRegStr SHCTX "${CHAVE_DESINSTALAR}" "Publisher" "Farol"
  WriteRegStr SHCTX "${CHAVE_DESINSTALAR}" "InstallLocation" "$INSTDIR"
  WriteRegStr SHCTX "${CHAVE_DESINSTALAR}" "DisplayIcon" "$INSTDIR\farol.exe"
  WriteRegStr SHCTX "${CHAVE_DESINSTALAR}" "UninstallString" '"$INSTDIR\desinstalar.exe"'
  WriteRegStr SHCTX "${CHAVE_DESINSTALAR}" "QuietUninstallString" '"$INSTDIR\desinstalar.exe" /S'
  WriteRegStr SHCTX "${CHAVE_DESINSTALAR}" "Language" "$LANGUAGE"
  WriteRegDWORD SHCTX "${CHAVE_DESINSTALAR}" "NoModify" 1
  WriteRegDWORD SHCTX "${CHAVE_DESINSTALAR}" "NoRepair" 1

  ; Inicio com o Windows no hive do escopo, no mesmo formato que
  ; o app grava nos Ajustes dele.
  ${If} $IniciarComWindows == "1"
    WriteRegStr SHCTX "${CHAVE_RUN}" "Farol" '"$INSTDIR\farol.exe" --minimized'
    ${If} $Escopo == "AllUsers"
      ; Se esta pessoa ja tinha inicio com o Windows na conta
      ; dela, aponta para o executavel novo em vez de deixar o
      ; caminho antigo abrindo a copia velha.
      ReadRegStr $Temporario HKCU "${CHAVE_RUN}" "Farol"
      ${If} $Temporario != ""
        WriteRegStr HKCU "${CHAVE_RUN}" "Farol" '"$INSTDIR\farol.exe" --minimized'
      ${EndIf}
    ${EndIf}
  ${Else}
    DeleteRegValue SHCTX "${CHAVE_RUN}" "Farol"
  ${EndIf}

  ; Migracao da instalacao antiga do usuario atual, que ficava
  ; em %LOCALAPPDATA%\Farol: remove so os arquivos dela, e so
  ; quando havia instalacao registrada e a pasta nova e outra.
  ; RMDir sem /r so apaga a pasta se ela ficar vazia.
  ${If} $Escopo == "CurrentUser"
  ${AndIf} $TinhaInstalacaoAtual == "1"
  ${AndIf} $INSTDIR != "$LOCALAPPDATA\Farol"
    Delete "$LOCALAPPDATA\Farol\farol.exe"
    Delete "$LOCALAPPDATA\Farol\desinstalar.exe"
    RMDir "$LOCALAPPDATA\Farol"
  ${EndIf}
SectionEnd

; O desinstalador descobre o proprio escopo pela pasta
; registrada em cada hive. Sem registro casando com a pasta,
; vale a existencia de registro em HKLM. Ele remove so o que e
; do escopo dele: atalhos, pasta, registro e inicio com o
; Windows daquele hive.
Function un.onInit
  SetRegView 64
  ${un.GetParameters} $Parametros
  StrCpy $Escopo "CurrentUser"
  ReadRegStr $Temporario HKLM "${CHAVE_DESINSTALAR}" "InstallLocation"
  ${If} $Temporario != ""
  ${AndIf} $Temporario == $INSTDIR
    StrCpy $Escopo "AllUsers"
  ${Else}
    ReadRegStr $Temporario HKCU "${CHAVE_DESINSTALAR}" "InstallLocation"
    ${If} $Temporario != ""
    ${AndIf} $Temporario == $INSTDIR
      StrCpy $Escopo "CurrentUser"
    ${Else}
      ReadRegStr $Temporario HKLM "${CHAVE_DESINSTALAR}" "DisplayName"
      ${If} $Temporario != ""
        StrCpy $Escopo "AllUsers"
      ${EndIf}
    ${EndIf}
  ${EndIf}

  ${If} $Escopo == "AllUsers"
    SetShellVarContext all
    ReadRegStr $Temporario HKLM "${CHAVE_DESINSTALAR}" "Language"
  ${Else}
    SetShellVarContext current
    ReadRegStr $Temporario HKCU "${CHAVE_DESINSTALAR}" "Language"
  ${EndIf}
  ${If} $Temporario != ""
    StrCpy $LANGUAGE $Temporario
  ${EndIf}

  ; Desinstalar do escopo de todos pede administrador do mesmo
  ; jeito: relanca o desinstalador da pasta instalada elevado.
  ; Apontar para a copia da pasta, e nao para a copia temporaria
  ; que ja esta rodando, mantem a limpeza normal do NSIS.
  ${If} $Escopo == "AllUsers"
    UserInfo::GetAccountType
    Pop $Temporario
    ${If} $Temporario != "Admin"
      ClearErrors
      ${un.GetOptions} $Parametros "/FAROL_ELEVATED=" $Temporario
      ${IfNot} ${Errors}
        MessageBox MB_OK|MB_ICONSTOP "$(ErroAdminDesinstalar)"
        SetErrorLevel 740
        Quit
      ${EndIf}
      StrCpy $Temporario "/FAROL_ELEVATED=1"
      ${If} ${Silent}
        StrCpy $Temporario "$Temporario /S"
      ${EndIf}
      ClearErrors
      ExecShell "runas" "$INSTDIR\desinstalar.exe" $Temporario
      ${If} ${Errors}
        MessageBox MB_OK|MB_ICONSTOP "$(ErroAdminDesinstalar)"
        SetErrorLevel 740
      ${EndIf}
      Quit
    ${EndIf}
  ${EndIf}
FunctionEnd

Section "Uninstall"
  SetRegView 64
  ${If} $Escopo == "AllUsers"
    SetShellVarContext all
  ${Else}
    SetShellVarContext current
  ${EndIf}

  nsExec::ExecToLog 'taskkill /F /IM farol.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-${VERSION}-windows.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-0.2.25-windows.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-0.2.23-windows.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-0.2.22-windows.exe'
  nsExec::ExecToLog 'taskkill /F /IM farol-0.2.21-windows.exe'
  Sleep 500

  Delete "$DESKTOP\Farol.lnk"
  Delete "$SMPROGRAMS\Farol\Farol.lnk"
  RMDir "$SMPROGRAMS\Farol"
  Delete "$INSTDIR\farol.exe"
  Delete "$INSTDIR\farol-0.2.23-windows.exe"
  Delete "$INSTDIR\desinstalar.exe"
  RMDir "$INSTDIR"
  DeleteRegKey SHCTX "${CHAVE_DESINSTALAR}"
  DeleteRegValue SHCTX "${CHAVE_RUN}" "Farol"
SectionEnd
