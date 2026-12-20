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
- Windows: interface em Rust com GPUI, animações completas e sem janela de console.

## O que já faz, versão 0.2.25

- Conectar, painel com CPU, memória, temperatura e rede, apps com
  ligar, desligar, reiniciar e logs, arquivos com listar, baixar e
  enviar, atalhos e ajustes, nos dois lados.
- Procurar o servidor na rede local e reiniciar ou desligar o
  servidor com confirmação, nos dois lados.
- Windows: interface nova em GPUI com animações, discos por SMB com
  mapear, abrir no Explorer e desmapear, bandeja, fechar para a
  bandeja, iniciar com o Windows, senha no cofre do Windows,
  arrastar arquivos para enviar e instalador.
- Android: enviar pelo seletor do sistema, senha cifrada no aparelho,
  tema escuro, desbloqueio por digital opcional e backup de fotos
  manual e automático para a pasta BackupFotos no servidor.
- Modo com dados de exemplo para ver as telas sem servidor.

Testado em aparelho real contra um servidor ZimaOS de verdade, por rede
local e pelo Tailscale. A atualização pelo GitHub já funciona a partir
das releases deste repositório.

## Compilar

Núcleo e testes:

    cargo test --workspace
    cargo clippy --workspace --all-targets

Windows, a partir do Linux com MinGW:

    cargo build -p farol-windows --target x86_64-pc-windows-gnu --release

Android com Gradle, com NDK e cargo-ndk instalados:

    cd android && ./gradlew assembleDebug

Sem Gradle, com SDK 34, JDK 17, NDK e os jars do Kotlin:

    ANDROID_HOME=... JAVA_HOME=... KOTLIN_CACHE=... ./scripts/build-apk-manual.sh 0.2.25 27

O APK das releases é assinado com a chave definitiva do projeto. O
executável e o instalador do Windows são assinados com certificado
próprio autoassinado, que identifica o arquivo e detecta adulteração,
mas não tira o aviso do SmartScreen, porque esse aviso só some com
certificado de autoridade reconhecida.

## Apoio

O Farol é gratuito e feito por uma pessoa só. Se ele te ajuda, considere [pagar um café no Ko-fi](https://ko-fi.com/harleynascimento).

## Licença

MIT.
