# Estado do cliente ZimaOS, versão 0.1

Atualizado em 18/12/2026 à noite, depois que o Harley antecipou o início para hoje. Continuação marcada para sexta, 25/12/2026, por volta das 11h, na conversa Farol Android. Retomar daqui, sem refazer nada.

## Onde fica

- Código: `~/workspace/farol/`
- Prévias e decisões: `~/workspace/goals/farol-para-android/files/`
- Nome do app: ainda em aberto. No código, cliente independente para ZimaOS neutro Farol, pacote Android `app.farol`, biblioteca `farol`. Confirmar com o Harley depois, sem travar o trabalho.

## O que já existe

- Workspace Rust com três partes: `core` compartilhado, `windows` em egui e `android-jni` com a ponte para o Kotlin.
- Núcleo com login pela API, tentativa na rede local e depois no Tailscale, painel, lista de apps, ligar, desligar, reiniciar, logs, listar arquivos, baixar e enviar arquivo, modo com dados de exemplo e comandos JSON pela `Session`, mesmo caminho nos dois lados.
- Endpoints conferidos em fontes de uso real da API em 18/12/2026: login `POST /v1/users/login`, token em `data.token.access_token`, cabeçalho `Authorization` com o token cru, sem Bearer; apps `GET /v2/app_management/compose`; status `PUT /v2/app_management/compose/{id}/status` com `start`, `stop` ou `restart`. Painel usa `/v1/sys/utilization` e `/v1/sys/hardware`, arquivos usam `/v2_1/files/file`, download e uploadV2, tudo com leitura tolerante do JSON.
- Interface Windows com conectar, painel, apps, arquivos com baixar para Downloads e enviar pelo caminho do arquivo, atalhos e ajustes com tema escuro. Sem janela de console no Windows.
- Interface Android em Kotlin com as mesmas telas, barra inferior, baixar para a pasta do app e ajustes. Enviar pelo seletor de arquivos ainda não entrou.
- README, `.gitignore` e CI do GitHub escritos, ainda sem repositório criado e sem release, como combinado.

## Verde local em 18/12/2026

- `cargo fmt --all` aplicado.
- `cargo test --workspace`: 6 testes do núcleo passando, incluindo endereços, candidatos local antes do Tailscale, leitura de apps, painel e arquivos, base64 e sessão de exemplo.
- `cargo clippy --workspace --all-targets`: sem avisos.
- `cargo check` da interface Windows e da ponte JNI: verde.
- Kotlin compilado direto com o compilador Kotlin 2.0.20 contra o `android.jar` da plataforma 34: verde, gerou `MainActivity.class` e `RustCore.class`.
- Build funcional dos dois lados gerada na noite de 18/12/2026, a pedido do Harley, e copiada para os documentos do projeto: `farol-0.1.0-windows.exe`, 4,5 MB, executável gráfico de release compilado com MinGW, e `farol-0.1.0-android-debug.apk`, 1,6 MB, pacote `app.farol` versão 0.1.0 com a biblioteca Rust arm64 dentro e assinatura de depuração verificada. O servidor respondeu HTTP 200 pelo Tailscale nesta noite, sem login.
- YAML do CI validado e busca de travessão no projeto sem resultado.

## Não verificado ainda, com o motivo

- Nada foi testado contra o servidor real do Harley. Login, painel, apps e arquivos podem precisar de ajuste de formato na primeira conexão de verdade.
- O APK foi montado sem Gradle, porque o daemon do Gradle local não completa a conversa neste ambiente: NDK r26d baixado em `.tools`, biblioteca Rust gerada com cargo-ndk, recursos com aapt2, Kotlin com o compilador direto, dex com d8, alinhamento e assinatura de depuração com as ferramentas do SDK 34. Avisos só de metadados do Kotlin mais novo que o d8 antigo. Na sexta, fazer o Gradle funcionar ou usar o CI depois que o repositório existir, e trocar a assinatura de depuração pela definitiva antes de qualquer release.
- Nenhuma das duas builds foi aberta num aparelho real ainda. O próximo teste é o Harley instalar o APK e abrir o executável, primeiro no modo de exemplo e depois entrando no servidor dele.

## Próximos passos, nesta ordem

1. Confirmar o nome do app com o Harley e trocar o cliente independente para ZimaOS nos dois lados na mesma rodada.
2. Testar contra o servidor real com ele presente: login pela rede local, painel, ligar e desligar um app, listar, baixar e enviar um arquivo pequeno. Ajustar formatos nos dois lados juntos.
3. Colher o teste dele com o APK e o executável já entregues e corrigir o que aparecer nos dois lados juntos.
4. Criar o repositório no GitHub só com aprovação dele, ligar a atualização pelo GitHub nos dois lados e validar o CI.
5. Guardar senha e endereços de forma segura nos dois lados, cofre do Windows e armazenamento seguro do Android, com desbloqueio por digital no Android.
6. Versão 0.2: SMB no Windows com remapeamento entre rede local e Tailscale, bandeja, iniciar com o Windows sem piscar, instalador, backup de fotos no Android e polimento das telas conforme as prévias salvas.

## Regras que valem sempre

Português, sem travessões, sem dados pessoais nem endereços reais no código, senhas só pelo cartão seguro, compilar e testar localmente primeiro, correções sincronizadas entre Android e Windows na mesma rodada e andamento avisado por etapas na conversa do projeto.

## 0.2.4, 18/12/2026 à noite, depois do teste real dele

Ele curtiu a interface da 0.2.3 e achou três erros no servidor real: painel sem dados com memória NaN, arquivos de /DATA vazios e apps sem ícone. Pediu escolher a pasta direto igual ao app original e pediu para falar antes de fazer e explicar os motivos dos erros.

Motivos: o painel lia nomes de campo que o ZimaOS dele não devolveu naquelas rotas e a interface mostrava NaN para campo vazio; os arquivos liam um formato só e a resposta dele veio em outro; os apps só tinham a letra da prévia, sem buscar o ícone real do servidor.

Correção nos dois lados: painel busca várias rotas do sistema e lê vários formatos, campo vazio vira sem dados; arquivos tentam as rotas conhecidas e vários formatos; seletor de pastas iniciais igual ao original, com Dados, Mídia e discos de /media, guardando a última pasta; ícones reais dos apps e atalhos com cache e letra de reserva. Verde local: testes do núcleo, clippy, Kotlin contra a plataforma 34, APK assinado e verificados, executável e instalador Windows. Aguarda o teste dele com a 0.2.4.

## 0.2.6, 18/12/2026 à noite

Ele aprovou a 0.2.4 como melhor e pediu: selecionar o disco rígido com ícone igual à interface web, voltar do celular para a tela anterior em vez de fechar, barra de baixo flutuante, reconectar automaticamente no último servidor e Ko-fi. Tudo entrou nos dois lados na 0.2.6, com disco mostrando usado, total e barra, pilha de navegação no Android, barra flutuante com cápsula, reconexão ligada por padrão respeitando digital e sair da conta, e Ko-fi nos Ajustes e no README. Verde local completo. Aguarda o teste dele.

## 0.2.9 a 0.2.14, 18/12/2026 à noite

Repositório público criado com aprovação dele: harleybong/farol. O conector do GitHub não teve escrita no repositório novo, então o código subiu pelo navegador na conta dele, pasta por pasta, até a 0.2.13 completa com a pasta Android, 39 arquivos. Falta conferir o CI e preparar a primeira release, que liga a atualização automática de verdade. A 0.2.14 ainda não subiu.

Correções da noite, sempre nos dois lados: Windows refeito para espelhar o Android, SMB de um clique com Mapear e abrir, energia do servidor pela rota lida na interface web do ZimaOS dele depois de chutes com 404, ícone novo de farol com fundo escuro escolhido por ele, voltar subindo pasta por pasta, nome do servidor no painel sem aceitar nome de placa de rede, botão Escolher arquivo no Windows, envio de arquivo com caminho como campo do formulário igual ao oficial, alinhamento em grade, barra inferior com os cinco menus sempre visíveis e bandeja minimizando em vez de esconder, porque esconder a janela matava os cliques do menu no PC dele. O ícone do executável Windows e do Recomp entrou corrigindo a condição que olhava a máquina que compila em vez do alvo.

A build 0.2.14 do Windows travou porque o ambiente perdeu MinGW e NSIS e a reinstalação ficou presa na trava do sistema. Destrave em 18/12 à noite: pacotes extraídos do cache local de pacotes para `.tools/mingw`, sem instalar nada, com atalho do gcc para a variante posix. Compilação verde, 8 testes do núcleo passando, executável gráfico sem console com seção de recursos do ícone conferida, instalador gerado com makensis usando NSISDIR apontando para a pasta extraída, e zip com instalador e executável em `dist/` e nos documentos do projeto. Aguarda o teste dele da bandeja, do alinhamento e do envio de arquivo. Mudanças da 0.2.14 ainda sem commit local.

## 2026-12-18 noite, 0.2.15 lançada

Release v0.2.15 publicada em https://github.com/harleybong/farol/releases/tag/v0.2.15 com APK e instalador. Código completo no repositório. Bandeja funcionando minimizando, com demora corrigida na 0.2.15, aguardando teste final dele. Falta conferir CI, assinatura definitiva do APK e acabamento para a 1.0.

## 2026-12-18 noite, README corrigido e release assinada

Com aprovação dele, o README público foi corrigido no GitHub, commit 1a55617, sem mais dizer que falta teste real ou que a atualização entra quando o repositório for criado. A pedido dele, o APK ganhou chave definitiva própria em `.tools`, fora do Git, e o executável e o instalador Windows foram assinados com certificado próprio autoassinado, que não tira o aviso do SmartScreen. Os arquivos da release v0.2.15 foram trocados pelos assinados, com aviso de desinstalar a versão de depuração antes por causa da troca de chave. Os scripts de assinatura, `scripts/build-apk-manual.sh` atualizado e `scripts/sign-windows.sh` novo, estão só no commit local ce698f5 e ainda não subiram ao GitHub, conferido na pasta scripts do repositório em 18/12/2026 à noite. Falta subir esses scripts com aprovação dele, conferir o CI, o teste dele instalando as versões assinadas e o acabamento para a 1.0. Se a chave definitiva ou a senha se perderem, não dá para atualizar o app instalado com outra chave.

## 2026-12-18 noite, 0.2.16 entregue

Ele achou a interface de PC muito ruim, pediu prévia nova, preferiu a primeira prévia, menu lateral fixo e cartões em grade, e mandou proibir tela cheia. A 0.2.16 refez o Windows igual a essa prévia em todas as telas, com janela proibida de maximizar e de ficar em tela cheia, mantendo redimensionar e minimizar, e virou padrão para todos os apps dele com versão para PC, com prévia do Recomp pedida na conversa dele. Builds assinadas dos dois lados entregues na conversa Cliente ZimaOS Android, commit local d52a238, e o código da 0.2.16 começou a subir ao GitHub na mesma noite, pela regra nova dele de sempre subir versão nova com release depois do verde local. Scripts de assinatura já estão no GitHub desde o commit e52bf51. Aguarda o teste dele da 0.2.16 no PC. Pendências: conferir e corrigir o CI, que falhou nas execuções da main daquela noite, corrigir o parágrafo de assinatura do README, que ainda diz APK de depuração e Windows sem assinatura, com aprovação dele, e o acabamento para a 1.0.

## 2026-12-19 madrugada, CI verde e 0.2.17 lançada

O CI falhava em todas as execuções nos mesmos dois pontos: variável `ctx` sem uso fora do Windows derrubada pelo clippy com avisos como erro, mais dois campos do mesmo tipo achados ao rodar local, e `gradlew` sem permissão de execução, perdida no envio pelo navegador. Correção verde local nos mesmos passos do CI e subida ao GitHub; a execução nova passou nos três trabalhos, Rust, Windows e Android. O parágrafo de assinatura do README foi corrigido com aprovação dele.

Ele relatou que o app iniciava sem estar minimizado mesmo com a configuração. Causa em duas partes: a janela nascia só invisível e nunca minimizada de verdade, e o eframe volta a mostrar a janela depois do primeiro quadro; e a configuração de iniciar na bandeja só era lida depois que a janela já existia. Correção na 0.2.17: configuração lida antes de criar a janela, janela nasce sem piscar e minimiza de verdade nos primeiros quadros, repetindo o pedido por até 20 quadros curtos até o Windows confirmar, com a bandeja respondendo porque janela minimizada mantém o loop de mensagens vivo. Builds assinadas dos dois lados entregues na conversa e release v0.2.17 publicada em https://github.com/harleybong/farol/releases/tag/v0.2.17 com CI verde nos três trabalhos. Aguarda o teste dele abrindo com a opção ligada e vendo o Farol nascer direto na bandeja. Pendência restante: acabamento para a 1.0, continuação marcada para sexta 2026-12-25 por volta das 11h07.

## 2026-12-19 manhã, 0.2.18 a 0.2.22

Ele estava na 0.2.15 e o app dizia que já estava na versão mais nova, embora a 0.2.17 existisse. Causa: o núcleo devolvia a resposta de atualização com nomes de campo diferentes dos que a interface lia, então a versão nova nunca era enxergada. A 0.2.18 corrigiu os dois lados juntos, com teste cobrindo os campos, e foi publicada com CI verde. Quem está em versão anterior continua vendo a mensagem errada até instalar a correção, porque o defeito está na versão instalada.

Na captura dele do PC, apps se sobrepunham no cartão, o armazenamento era cortado, a janela redimensionava e o X só minimizava para a barra de tarefas. A 0.2.19 corrigiu layout, janela fixa em 880 por 560 e fechar para a bandeja, mas ele relatou que o app aberto na bandeja não abria nem fechava e pediu mais eficiência, dizendo que os erros no Farol estavam demais. A publicação da 0.2.19 foi segurada. Causa achada: minimizar com estilo de ferramenta para sumir da barra de tarefas impedia processar a fila onde o Abrir enfileirava o comando. A 0.2.20 fez o clique agir direto no Windows, devolvendo o estilo, desminimizando, trazendo para frente e focando, e abrir o exe de novo traz a janela de volta. Ele precisava encerrar uma vez a instância presa da versão defeituosa pelo Gerenciador de Tarefas.

Depois ele mostrou o armazenamento como 2,3 de 12,4 GB, que era a memória RAM aparecendo como disco, e a interface web mostrando 1,19 de 1,71 TB. Causa: o painel juntava respostas de várias rotas num saco só e aceitava qualquer objeto com total e livre como disco, e o objeto da memória tem esses campos. A 0.2.21 passou a ler disco da rota de disco do ZimaOS, a mesma do cartão da interface web, sem memória virar disco, e foi publicada com CI verde.

Ele perguntou se valeria decompilar o app original para melhor funcionalidade. Resposta dada: não para o que falta, porque rotas e formatos vêm abertos da interface web do servidor dele, de onde saíram energia e upload; decompilar daria código embaralhado, custaria muito tempo e encostaria nos termos, e o único ganho real seria o RemoteID fechado.

Em seguida ele relatou que o app só dizia que há versão nova, sem opção de download, e chamou isso de erro muito infantil que não pode nunca acontecer em nenhum serviço dele. A 0.2.22 corrigiu nos dois lados: versão nova vem com botão Baixar e instalar no Android e Baixar instalador no Windows, sem instalar nada em silêncio. Release v0.2.22 publicada em https://github.com/harleybong/farol/releases/tag/v0.2.22 com CI verde, builds assinadas entregues na conversa. A regra ficou registrada para todos os serviços dele e a auditoria dos outros apps entra na próxima rodada de cada um.

Falta o teste dele da 0.2.22 nos dois lados: checagem enxergando versão nova com botão de download, armazenamento com o tamanho real do disco, fechar para a bandeja e abrir pelo clique, pelo menu e pelo exe, iniciar minimizado sem piscar e interface de PC igual à prévia aprovada. Não afirmar nada disso como provado antes do teste dele. Continuação marcada para sexta 2026-12-25 por volta das 11h07, junto do acabamento para a 1.0.

## 2026-12-19, 0.2.23, ícone próprio do Farol

Ele reclamou que o ícone do canto superior esquerdo do Farol estava genérico e igual ao do MouseFree, uma letra em quadrado colorido. A 0.2.23 troca por um farol estilizado com feixe de luz amarelo, torre branca com faixas vermelhas e ondas, sobre fundo azul noite, gerado pelo script `scripts/gerar_icone.py`. O ícone novo entrou em todos os lugares: logo no topo do menu lateral do Windows, ícone da janela, executável, bandeja, instalador, logo no topo do Android, ícone do lançador em todas as densidades, ícone redondo e ícone adaptativo com frente transparente e fundo azul noite. O CI gera o ícone do script antes de compilar Windows e Android, para o repositório nunca compilar com ícone velho. Nenhum comportamento mudou além do ícone e da versão.

Verde local: 9 testes do núcleo passando, clippy limpo no workspace e no alvo Windows, executável Windows de release compilado com MinGW e seção de recursos do ícone conferida, APK 0.2.23 código 25 assinado com a chave definitiva e verificado, com o ícone adaptativo dentro do pacote, e executável e instalador Windows assinados e verificados. Zip do Windows em `dist/farol-0.2.23-windows.zip`. Falta o teste dele vendo o ícone novo nos dois lados.

## 2026-12-19 tarde, armazenamento sem dados, prévia nova e protótipo Slint

Na 0.2.22 o armazenamento passou a mostrar sem dados. Lendo a fonte, o cartão da interface web do ZimaOS lê o disco do campo `sys_disk` dentro da mesma resposta que traz CPU e memória; a separação de fontes da 0.2.21 tinha deixado esse campo fora. A 0.2.23 passou a ler `sys_disk` direto pelo nome, sem varredura genérica, e foi publicada com builds assinadas entregues na conversa. O CI Android da 0.2.23 quebrou por ícone adaptativo referenciando um desenho que não subiu; os binários assinados da release funcionam e a correção ficou para entrar junto da interface nova. Não afirmar o armazenamento real como provado antes do teste dele.

Ele pediu prévia de interface nova bonita de verdade, dizendo que as interfaces estavam muito básicas, aprovou a prévia azul noite com brilho do farol e mandou aplicar igual nos dois lados. Logo depois mandou refazer com a nova ferramenta que ele tinha acabado de aprovar, o Slint, então a aplicação em egui foi parada. O protótipo Slint do Painel, igual à prévia aprovada, janela fixa e dados de exemplo do núcleo, fechou verde local e foi entregue em zip na conversa em 2026-12-19 por volta das 13h17. Executável de 12,3 MB contra 2,9 MB do instalador atual, custo do Slint dito a ele.

Na sequência ele comparou Slint, Tauri e GPUI, o do Discord Phoenix no PC, e mandou fazer protótipo da mesma tela em GPUI. O protótipo GPUI fechou verde local e foi entregue em zip na conversa em 2026-12-19 por volta das 17h11, janela fixa de 880 por 560, dados de exemplo, executável de 10,7 MB e zip de 4,3 MB, em `gpui-prototipo/dist/farol-gpui-prototipo-windows.zip`. Custo honesto dito a ele: compilar GPUI para Windows daqui exigiu cópia ajustada da biblioteca em `gpui-prototipo/vendor/gpui`, porque a compilação normal espera ferramenta do Windows. Os dois protótipos são só a tela do Painel, sem navegação, bandeja, atualização ou ações reais. O GPUI nem abriu no PC dele: ponto de entrada TaskDialogIndirect não encontrado, ligação errada com o comctl32 versão 6 compilando com MinGW. Ele mandou corrigir isso para apps futuros que possam usar GPUI e a regra ficou em `~/AGENTS.md`: manifesto de controles comuns versão 6 embutido ou ligação provada, e importações do executável final conferidas antes de entregar, porque verde local não é prova de abertura. Correção do protótipo em andamento na conversa. Falta o zip corrigido abrir no PC dele para comparar com o Slint e com a prévia e decidir Slint ou GPUI para o Windows do Farol; nada de aplicar a interface nova em egui nem de expandir protótipo antes dessa decisão. A interface nova no Android, aprovada para os dois lados, também segue pendente dessa rodada. O desenho do ícone adaptativo existe local em `android/app/src/main/res/drawable-nodpi/ic_launcher_foreground.png`; o que faltou foi subir esse arquivo ao GitHub, e é isso que quebra o CI Android da 0.2.23.

## 2026-12-19 noite, Farol Windows inteiro em GPUI

Ele aprovou o protótipo GPUI vivo, pediu animações completas em tudo e mandou lançar a próxima versão totalmente em GPUI, com capricho visual alto em todas as telas. A interface Windows foi migrada inteira: conectar, painel, apps, arquivos, atalhos e ajustes em `windows/src/app.rs`, reaproveitando o núcleo e a fronteira JSON. Entrada escalonada, números contando, barras animando inclusive a de disco, hover com elevação, clique respondendo, troca de tela suave, selo pulsando, brilhos respirando, cursor piscando na posição real, interruptor deslizando e ícones reais dos apps. Janela fixa de 880 por 560, sem redimensionar, maximizar nem tela cheia. Tema escuro azul noite igual à prévia aprovada e tema claro no mesmo padrão. Campos de texto pelo handler de entrada do sistema, para acento de tecla morta, CapsLock e AltGr entrarem certos no teclado ABNT2. Bandeja com HWND real da janela, fechar sumindo da barra de tarefas, abrir por clique e menu, iniciar minimizado só pelo argumento `--minimized`, instância única com espera, atualização com botão Baixar instalador e Ko-fi. GPUI vendorizado em `windows/vendor/gpui` com patch no workspace, recursos padrão desligados para não compilar Wayland e X11 no alvo Windows, manifesto de controles comuns 6.0.0.0 embutido junto do ícone e shaders com o include de `alpha_correction.hlsl` embutido.

Verde local: formatação conferida, clippy limpo no alvo Windows e no workspace do Linux, 9 testes do núcleo passando e release Windows compilada. Importações conferidas no executável final: só bibliotecas do próprio Windows, com `comctl32.dll` trazendo `TaskDialogIndirect`, `dwrite.dll`, `d3d11.dll` e `d3dcompiler_47.dll`, manifesto dentro do binário e seção de recursos do ícone presente. Executável de 16,7 MB, bem maior que o egui, custo do GPUI. Zip de teste em `dist/farol-gpui-windows.zip`, também em `~/workspace/goals/cliente-zimaos-para-android/files/`. A versão no código continua 0.2.23 e nada foi publicado: falta o teste real dele abrindo, comparando com a prévia, conectando, bandeja, iniciar minimizado, instância única, SMB, atualização e temas. Depois da aprovação dele, bump de versão, instalador assinado, README, commit e release, corrigindo junto o desenho do ícone adaptativo que quebra o CI Android da 0.2.23. Android intocado nesta rodada, espelha o visual depois, já com interface de tablet a partir de 600dp pela regra nova dele.

## 2026-12-19, 0.2.24, Windows em GPUI lançado para teste e correções

Ele testou o Farol GPUI, aprovou o visual e relatou animações tremulentas ao trocar de aba, aviso de reconectando aparecendo já conectado e barra de título destoando do tema. Causas: a chegada dos dados do painel subia a geração das animações e reiniciava tudo no meio da troca de aba, a linha de ocupado aparecia e sumia empurrando o conteúdo, o aviso nunca era limpo ao conectar e o GPUI só segue o tema do sistema na barra de título. Correções na 0.2.24: dado novo não reinicia animação, altura da linha de ocupado reservada, aviso limpo ao conectar, barra de título seguindo o tema do app pela API do Windows com cor da barra e do texto, título do painel com o nome real do servidor ou Painel sem saudação por horário, e fechar ou minimizar escondendo a janela de verdade para a bandeja sem moldura fantasma, com o instalador encerrando o processo antigo e instalando como farol.exe. Ícone adaptativo do Android conferido local, o arquivo existe em drawable-nodpi e precisa subir ao GitHub para o CI voltar a passar. Verde local, instalador e APK assinados. Falta o teste dele do ciclo abrir, fechar para a bandeja com área de trabalho limpa e reabrir, e a publicação da release.

Correção seguinte, ainda sem publicar: ele testou a 0.2.24 e a tela Arquivos estava bagunçada, cartão SMB cortado na direita pelo texto longo sem limite de largura, e a transição de aba dava uma puxada nos botões porque a entrada deslocava o conteúdo 10px e reiniciava a cada seleção. Correção local: largura limitada e texto quebrando em cartões e textos, rolagem só vertical sem estouro horizontal, Arquivos compacto com cartões de disco de 80px, entrada só com opacidade e id estável por tela sem reiniciar ao selecionar, hover e clique sem deslocamento. Na mesma rodada, o CI Windows da 0.2.24 quebrou com CVT1100, manifesto duplicado no link MSVC: a feature windows-manifest do GPUI embutia um segundo manifesto além do nosso. Feature desligada e as configurações de DPI do manifesto do GPUI juntadas no nosso manifest.xml, manifesto único com Common-Controls 6.0.0.0 nos dois alvos, MinGW e MSVC, conferido uma só ocorrência no binário. Verde local, instalador assinado, zip novo. Falta o teste dele em Arquivos e na troca de aba, e subir os arquivos mudados antes de publicar, podendo virar 0.2.25.

## 2026-12-19, 0.2.25, três idiomas e moldura fantasma
Português, inglês e espanhol nos dois lados, seguindo o sistema com opção manual nos Ajustes. Android com 215 chaves por idioma em recursos e script de paridade, Windows com módulo i18n e teste de paridade. Correções do Harley na mesma versão: moldura transparente fantasma atrás da janela aberta e Arquivos cortado na direita tinham a mesma raiz, DirectComposition com superfície maior que a janela. Correção com GPUI_DISABLE_DIRECT_COMPOSITION=1 antes da aplicação, janela auxiliar escondida, DWMWA_NCRENDERING_POLICY ao esconder para a bandeja e área cliente conferida. Lição registrada em AGENTS.md. Verde local, APK e instalador assinados, zip pronto. Falta teste real dele e publicação pelo pai.
