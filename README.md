# Farol, cliente independente para ZimaOS

<img src="assets/icon.png" alt="Ícone do Farol, um farol com feixe de luz amarelo sobre fundo azul noite" width="128">

Cliente independente para o ZimaOS, para Android e Windows, feito para
ser melhor que o app oficial no uso diário. Sem código nem marca do
cliente oficial. Conversa com a API oficial do ZimaOS, por rede local
em casa e pelo Tailscale fora de casa, tentando o endereço local
primeiro e caindo para o Tailscale sozinho. O RemoteID do app oficial
é fechado e não é replicado.

## Como é feito

- Núcleo em Rust compartilhado: API, login, escolha de endereço,
  painel, apps, arquivos, energia do servidor, procura na rede local,
  SMB e checagem de atualização. Escrito uma vez, usado pelos dois.
- Android: interface em Kotlin, núcleo via NDK, fronteira em comandos
  JSON.
- Windows: interface em Rust com GPUI, animações completas e sem
  janela de console.

## O que já faz, versão 2.1.0

- Conectar, painel com CPU, memória, temperatura e rede, apps com
  ligar, desligar, reiniciar e logs, arquivos com listar, baixar e
  enviar, atalhos e ajustes, nos dois lados.
- Procurar o servidor na rede local e reiniciar ou desligar o
  servidor com confirmação, nos dois lados.
- Dois modos de interface, o normal e o liquid glass, com a escolha
  nos Ajustes de cada aparelho. O modo normal continua sendo o de
  sempre, o vidro é uma aparência alternativa.
- Português, inglês e espanhol, seguindo o idioma do sistema, com
  opção manual nos Ajustes. Interface de tablet no Android a partir
  de 600dp, com trilho lateral e grade larga.
- Integração com o Arke, para os dois apps conversarem no mesmo
  servidor.
- Otimizações de desempenho por baixo do capô, sem mudar o
  funcionamento: menos código morto e duplicado, menos alocações e
  cópias no caminho quente, menos varreduras repetidas e build
  Android com redução pelo R8 guardando a ponte JNI.
- Windows: discos por SMB com mapear, abrir no Explorer e desmapear,
  bandeja, fechar para a bandeja, iniciar com o Windows, senha no
  cofre do Windows, arrastar arquivos para enviar e instalador.
- Android: enviar pelo seletor do sistema, senha cifrada no aparelho,
  tema escuro, desbloqueio por digital opcional e backup de fotos
  manual e automático para a pasta BackupFotos no servidor.
- Modo com dados de exemplo para ver as telas sem servidor.
- Atalhos do lançador no Android para Painel, Apps, Arquivos e
  Ajustes, última foto do backup mostrada nos Ajustes com aviso de
  atraso, e atualização do Android com progresso, tamanho conferido
  e retomada ao voltar da permissão de instalar.

Testado em aparelho real contra um servidor ZimaOS de verdade, por
rede local e pelo Tailscale. A atualização pelo GitHub já funciona a
partir das releases deste repositório.

## Instalador do Windows

O instalador pergunta o escopo, nos três idiomas, e a escolha vale
de verdade:

- Só para o usuário atual: instala em
  `%LOCALAPPDATA%\Programs\Farol`, com atalhos do usuário e registro
  em HKCU, sem pedir senha de administrador.
- Para todos os usuários: instala em `%ProgramFiles%\Farol`, com
  atalhos comuns e registro em HKLM. Só esse escopo pede confirmação
  de administrador.

Na mesma tela dá para escolher iniciar o Farol com o Windows, direto
na bandeja. O desinstalador remove só o que é do escopo dele.

Para atualização automática respeitar o escopo já instalado, o
instalador aceita as opções `/ALLUSERS` e `/CURRENTUSER`, também com
`/S` para instalar em silêncio. Sem opção de escopo no modo
silencioso, ele usa o escopo da instalação existente.

## Compilar

Núcleo e testes:

    cargo test --workspace
    cargo clippy --workspace --all-targets

Windows, a partir do Linux com MinGW:

    cargo build -p farol-windows --target x86_64-pc-windows-gnu --release

Com o executável em `dist/farol-2.0.0-windows.exe`, o instalador e a
assinatura saem assim, com o zip final em
`dist/farol-2.0.0-windows.zip`:

    ./scripts/sign-windows.sh 2.0.0

Android com Gradle, com NDK e cargo-ndk instalados:

    cd android && ./gradlew assembleDebug

Sem Gradle, com SDK 34, JDK 17, NDK e os jars do Kotlin:

    ANDROID_HOME=... JAVA_HOME=... KOTLIN_CACHE=... ./scripts/build-apk-manual.sh 2.0.0 28

A build manual aceita `FAROL_R8=1` para gerar o dex pelo R8 com
redução e ofuscação, usando as regras de `scripts/farol.pro`. Sem a
variável, ela segue pelo D8, como sempre. O APK sai em `dist` e o zip
final em `dist/farol-2.0.0-android.zip`.

O APK das releases é assinado com a chave definitiva do projeto. O
executável e o instalador do Windows são assinados com certificado
próprio autoassinado, que identifica o arquivo e detecta adulteração,
mas não tira o aviso do SmartScreen, porque esse aviso só some com
certificado de autoridade reconhecida.

## Apoio

O Farol é gratuito e feito por uma pessoa só. Se ele te ajuda, considere [pagar um café no Ko-fi](https://ko-fi.com/harleynascimento).

## Licença

MIT. O texto completo está no arquivo [LICENSE](LICENSE).

## Summary in English

Farol 2.0.0 is an independent ZimaOS client for Android and Windows,
with a shared Rust core. It has two interface modes, normal and liquid
glass, chosen in Settings, three languages (Portuguese, English and
Spanish), tablet layout on Android, Arke integration and performance
optimizations that do not change how it works. The Windows installer
asks whether to install for the current user only or for all users,
in the three languages, and the choice governs folder, shortcuts,
autostart and the uninstaller. Silent updates can pass `/ALLUSERS` or
`/CURRENTUSER`. MIT licensed.

## Resumen en español

Farol 2.0.0 es un cliente independiente de ZimaOS para Android y
Windows, con un núcleo compartido en Rust. Tiene dos modos de
interfaz, normal y liquid glass, con la elección en Ajustes, tres
idiomas (portugués, inglés y español), interfaz de tablet en Android,
integración con Arke y optimizaciones de rendimiento que no cambian
el funcionamiento. El instalador de Windows pregunta si instalar solo
para el usuario actual o para todos los usuarios, en los tres
idiomas, y la elección vale para carpeta, accesos directos, inicio
con Windows y desinstalador. La actualización silenciosa acepta
`/ALLUSERS` y `/CURRENTUSER`. Licencia MIT.
