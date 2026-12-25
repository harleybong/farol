//! Internacionalização da interface Windows do Farol.
//!
//! Tabela única de chaves com os três idiomas lado a lado,
//! português, inglês e espanhol, para conferir a paridade de
//! olho e por teste. Todo texto visível da interface GPUI sai
//! daqui: telas, bandeja, avisos, estados e erros gerados na
//! interface. Erros conhecidos do núcleo compartilhado, que
//! também serve o Android e por isso não muda aqui, são
//! traduzidos na chegada por `traduzir_erro_nucleo`.
//!
//! Textos com valores usam marcadores posicionais `{0}`,
//! `{1}` e são montados por `formatar`. O teste de paridade
//! garante que os três idiomas de cada chave existem, não
//! estão vazios e usam os mesmos marcadores.

// Fora do Windows o binário é só um aviso e boa parte da
// tabela só entra pelos testes, sem uso na tela.
#![cfg_attr(not(windows), allow(dead_code))]

/// Idioma efetivo da interface.
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Idioma {
    Pt,
    En,
    Es,
}

impl Idioma {
    // Usado pelo teste de paridade.
    #[allow(dead_code)]
    pub const TODOS: [Idioma; 3] = [Idioma::Pt, Idioma::En, Idioma::Es];

    /// Separador decimal dos tamanhos exibidos: vírgula em
    /// português e espanhol, ponto em inglês.
    pub fn separador_decimal(self) -> char {
        match self {
            Idioma::Pt | Idioma::Es => ',',
            Idioma::En => '.',
        }
    }
}

/// Escolha guardada na configuração: seguir o sistema ou um
/// idioma fixo. O padrão é seguir o sistema.
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum PreferenciaIdioma {
    Sistema,
    Pt,
    En,
    Es,
}

impl PreferenciaIdioma {
    /// Valor gravado em `config.json`, na chave `idioma`.
    pub fn para_config(self) -> &'static str {
        match self {
            PreferenciaIdioma::Sistema => "sistema",
            PreferenciaIdioma::Pt => "pt",
            PreferenciaIdioma::En => "en",
            PreferenciaIdioma::Es => "es",
        }
    }

    /// Lê o valor da configuração. Ausente ou desconhecido
    /// volta para seguir o sistema, que é o padrão.
    pub fn de_config(valor: Option<&str>) -> Self {
        match valor {
            Some("pt") => PreferenciaIdioma::Pt,
            Some("en") => PreferenciaIdioma::En,
            Some("es") => PreferenciaIdioma::Es,
            _ => PreferenciaIdioma::Sistema,
        }
    }

    /// Idioma que vale agora para esta preferência.
    pub fn resolver(self) -> Idioma {
        match self {
            PreferenciaIdioma::Sistema => idioma_sistema(),
            PreferenciaIdioma::Pt => Idioma::Pt,
            PreferenciaIdioma::En => Idioma::En,
            PreferenciaIdioma::Es => Idioma::Es,
        }
    }
}

/// Idioma do sistema. No Windows vem da língua de interface
/// do usuário; fora dele, só para o binário de aviso e os
/// testes no Linux, vem das variáveis de ambiente usuais.
pub fn idioma_sistema() -> Idioma {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }
        // SAFETY: chamada simples da API do Windows, sem
        // ponteiros, devolve o LANGID da interface do usuário.
        idioma_de_langid(unsafe { GetUserDefaultUILanguage() })
    }
    #[cfg(not(windows))]
    {
        for nome in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(valor) = std::env::var(nome) {
                if !valor.trim().is_empty() {
                    return idioma_de_codigo(&valor);
                }
            }
        }
        Idioma::En
    }
}

/// LANGID do Windows para idioma suportado. A língua primária
/// fica nos 10 bits baixos: português 0x16, inglês 0x09,
/// espanhol 0x0A. Língua fora dos três cai em inglês, a
/// reserva mais entendida.
pub fn idioma_de_langid(langid: u16) -> Idioma {
    match langid & 0x03ff {
        0x16 => Idioma::Pt,
        0x0a => Idioma::Es,
        _ => Idioma::En,
    }
}

/// Código como `pt-BR`, `en_US.UTF-8` ou `es` para idioma
/// suportado, com a mesma reserva em inglês. No Windows quem
/// responde é o LANGID, esta via serve fora dele e nos testes.
#[cfg_attr(windows, allow(dead_code))]
pub fn idioma_de_codigo(codigo: &str) -> Idioma {
    let primaria = codigo
        .trim()
        .split(['-', '_', '.', '@'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    match primaria.as_str() {
        "pt" => Idioma::Pt,
        "es" => Idioma::Es,
        _ => Idioma::En,
    }
}

macro_rules! textos {
    ($( $chave:ident => ($pt:expr, $en:expr, $es:expr) ),+ $(,)?) => {
        /// Chave de texto visível da interface. Cada variante
        /// tem os três idiomas na tabela abaixo.
        // Chave ainda sem uso na tela não é erro: a tabela é
        // conferida inteira pelo teste de paridade.
        #[allow(dead_code)]
        #[derive(PartialEq, Eq, Clone, Copy, Debug)]
        pub enum Chave {
            $($chave),+
        }

        impl Chave {
            /// Todas as chaves, para o teste de paridade.
            #[allow(dead_code)]
            pub const TODAS: &'static [Chave] = &[$(Chave::$chave),+];

            pub fn texto(self, idioma: Idioma) -> &'static str {
                match (self, idioma) {
                    $(
                        (Chave::$chave, Idioma::Pt) => $pt,
                        (Chave::$chave, Idioma::En) => $en,
                        (Chave::$chave, Idioma::Es) => $es,
                    )+
                }
            }
        }
    };
}

textos! {
    // Geral, menu lateral, cabeçalho e bandeja.
    ClienteIndependente => ("Cliente independente para ZimaOS", "Independent client for ZimaOS", "Cliente independiente para ZimaOS"),
    Painel => ("Painel", "Dashboard", "Panel"),
    Apps => ("Apps", "Apps", "Apps"),
    Arquivos => ("Arquivos", "Files", "Archivos"),
    Atalhos => ("Atalhos", "Shortcuts", "Atajos"),
    Ajustes => ("Ajustes", "Settings", "Ajustes"),
    DadosExemplo => ("Dados de exemplo", "Sample data", "Datos de ejemplo"),
    TudoSaudavel => ("Tudo saudável por aqui", "All healthy here", "Todo en orden por aquí"),
    AppsSubtitulo => ("Ligar, desligar e ver logs", "Start, stop and view logs", "Encender, apagar y ver registros"),
    ArquivosSubtitulo => ("Pastas e discos do servidor", "Server folders and drives", "Carpetas y discos del servidor"),
    AtalhosSubtitulo => ("Abrir no navegador", "Open in the browser", "Abrir en el navegador"),
    AjustesSubtitulo => ("Tema, idioma, conexão e apoio", "Theme, language, connection and support", "Tema, idioma, conexión y apoyo"),
    Online => ("Online", "Online", "En línea"),
    SeloExemplo => ("● Exemplo", "● Sample", "● Ejemplo"),
    SeloOnline => ("● Online", "● Online", "● En línea"),
    SeloDesconectado => ("○ Desconectado", "○ Disconnected", "○ Desconectado"),
    TemaClaro => ("Tema claro", "Light theme", "Tema claro"),
    TemaEscuro => ("Tema escuro", "Dark theme", "Tema oscuro"),
    Aparencia => ("Aparência", "Appearance", "Apariencia"),
    ModoSolido => ("Sólido", "Solid", "Sólido"),
    ModoVidro => ("Liquid glass", "Liquid glass", "Liquid glass"),
    Fechar => ("Fechar", "Close", "Cerrar"),
    RodandoAgora => ("Rodando agora", "Running now", "En ejecución ahora"),
    BaixandoProgresso => ("Baixando o instalador: {0}%", "Downloading the installer: {0}%", "Descargando el instalador: {0}%"),
    TentarBaixarDeNovo => ("Tentar baixar de novo", "Try downloading again", "Intentar descargar de nuevo"),
    FalandoServidor => ("Falando com o servidor...", "Talking to the server...", "Hablando con el servidor..."),
    Abrir => ("Abrir", "Open", "Abrir"),
    Sair => ("Sair", "Quit", "Salir"),
    ApenasWindows => ("O Farol de PC é um app Windows. Use o Android ou compile para Windows.", "Farol for PC is a Windows app. Use the Android app or build for Windows.", "Farol para PC es una app de Windows. Usa Android o compila para Windows."),

    // Conectar.
    ConectarTitulo => ("Conectar ao servidor", "Connect to the server", "Conectar al servidor"),
    ConectarDescricao => ("Em casa pela rede local, fora de casa pelo Tailscale. O app tenta o endereço local primeiro e cai para o Tailscale sozinho.", "At home over the local network, away from home over Tailscale. The app tries the local address first and falls back to Tailscale on its own.", "En casa por la red local, fuera de casa por Tailscale. La app prueba primero la dirección local y pasa a Tailscale sola."),
    EnderecoLocal => ("Endereço na rede local", "Local network address", "Dirección en la red local"),
    EnderecoTailscale => ("Endereço no Tailscale", "Tailscale address", "Dirección en Tailscale"),
    DicaTailscale => ("servidor.exemplo.ts.net", "server.example.ts.net", "servidor.ejemplo.ts.net"),
    Usuario => ("Usuário", "Username", "Usuario"),
    DicaUsuario => ("usuário", "username", "usuario"),
    Senha => ("Senha", "Password", "Contraseña"),
    DicaSenha => ("senha", "password", "contraseña"),
    GuardarSenha => ("Guardar a senha no cofre do Windows", "Save the password in the Windows vault", "Guardar la contraseña en la bóveda de Windows"),
    Entrar => ("Entrar", "Sign in", "Entrar"),
    ProcurarRede => ("Procurar na rede local", "Search the local network", "Buscar en la red local"),
    VerExemplo => ("Ver com dados de exemplo", "View with sample data", "Ver con datos de ejemplo"),
    Conectando => ("Conectando...", "Connecting...", "Conectando..."),
    ProcurandoRede => ("Procurando o servidor na rede local...", "Searching for the server on the local network...", "Buscando el servidor en la red local..."),
    Reconectando => ("Reconectando no último servidor...", "Reconnecting to the last server...", "Reconectando al último servidor..."),
    ServidorEncontrado => ("Servidor encontrado em {0}.", "Server found at {0}.", "Servidor encontrado en {0}."),
    NenhumServidor => ("Nenhum servidor encontrado nesta faixa de rede.", "No server found in this network range.", "Ningún servidor encontrado en este rango de red."),

    // Painel.
    CarregandoPainel => ("Carregando o painel...", "Loading the dashboard...", "Cargando el panel..."),
    Cpu => ("CPU", "CPU", "CPU"),
    Memoria => ("MEMÓRIA", "MEMORY", "MEMORIA"),
    Temperatura => ("TEMPERATURA", "TEMPERATURE", "TEMPERATURA"),
    Rede => ("REDE Mb/s", "NETWORK Mb/s", "RED Mb/s"),
    UsoAgora => ("uso agora", "in use now", "uso ahora"),
    De => ("{0} de {1}", "{0} of {1}", "{0} de {1}"),
    Normal => ("normal", "normal", "normal"),
    SemSensor => ("sem sensor", "no sensor", "sin sensor"),
    Sobe => ("sobe {0} Mb/s", "up {0} Mb/s", "sube {0} Mb/s"),
    SemDados => ("sem dados", "no data", "sin datos"),
    AppsRodando => ("Apps rodando", "Running apps", "Apps en ejecución"),
    NenhumAppRodando => ("Nenhum app rodando agora.", "No app running right now.", "Ninguna app en ejecución ahora."),
    Armazenamento => ("Armazenamento", "Storage", "Almacenamiento"),
    SemDadosDisco => ("Sem dados de disco.", "No drive data.", "Sin datos de disco."),
    Saude => ("Saúde: {0}", "Health: {0}", "Salud: {0}"),
    ArmazenamentoServidor => ("Armazenamento do servidor", "Server storage", "Almacenamiento del servidor"),
    Disco => ("Disco", "Drive", "Disco"),
    DiscoUso => ("{0}: {1} de {2}", "{0}: {1} of {2}", "{0}: {1} de {2}"),
    Atualizar => ("Atualizar", "Refresh", "Actualizar"),
    ReiniciarServidor => ("Reiniciar servidor", "Restart server", "Reiniciar servidor"),
    DesligarServidor => ("Desligar servidor", "Shut down server", "Apagar servidor"),
    ConfirmarReiniciar => ("Reiniciar o servidor agora? Os apps param por alguns minutos.", "Restart the server now? Apps will stop for a few minutes.", "¿Reiniciar el servidor ahora? Las apps se detienen unos minutos."),
    ConfirmarDesligar => ("Desligar o servidor agora? Ele só volta ligando no aparelho.", "Shut down the server now? It only comes back by turning it on at the device.", "¿Apagar el servidor ahora? Solo vuelve encendiéndolo en el aparato."),
    Confirmar => ("Confirmar", "Confirm", "Confirmar"),
    Cancelar => ("Cancelar", "Cancel", "Cancelar"),
    PedidoEnviado => ("Pedido enviado ao servidor.", "Request sent to the server.", "Pedido enviado al servidor."),

    // Apps.
    NenhumAppCarregado => ("Nenhum app carregado ainda.", "No app loaded yet.", "Ninguna app cargada todavía."),
    Ligado => ("ligado", "running", "encendida"),
    Desligado => ("desligado", "stopped", "apagada"),
    Ligar => ("Ligar", "Start", "Encender"),
    Desligar => ("Desligar", "Stop", "Apagar"),
    Reiniciar => ("Reiniciar", "Restart", "Reiniciar"),
    Logs => ("Logs", "Logs", "Registros"),
    LogExemplo => ("[exemplo] {0} iniciado e respondendo.", "[sample] {0} started and responding.", "[ejemplo] {0} iniciado y respondiendo."),

    // Arquivos e SMB.
    CarregandoDiscos => ("Carregando discos e pastas...", "Loading drives and folders...", "Cargando discos y carpetas..."),
    Pasta => ("Pasta", "Folder", "Carpeta"),
    DiscoWindowsSmb => ("Disco no Windows, por SMB", "Drive in Windows, over SMB", "Disco en Windows, por SMB"),
    SmbDescricao => ("Um toque mapeia o disco como letra do Windows e abre no Explorer, pela conexão atual, rede local ou Tailscale.", "One tap maps the drive as a Windows drive letter and opens it in Explorer, over the current connection, local network or Tailscale.", "Un toque mapea el disco como letra de Windows y lo abre en Explorer, por la conexión actual, red local o Tailscale."),
    MapeadoComo => ("Mapeado como {0} de {1}", "Mapped as {0} from {1}", "Mapeado como {0} de {1}"),
    AbrirExplorer => ("Abrir no Explorer", "Open in Explorer", "Abrir en Explorer"),
    Desmapear => ("Desmapear", "Unmap", "Desmapear"),
    MapearAbrir => ("Mapear e abrir", "Map and open", "Mapear y abrir"),
    OpcoesAvancadas => ("Opções avançadas", "Advanced options", "Opciones avanzadas"),
    EsconderOpcoes => ("Esconder opções avançadas", "Hide advanced options", "Ocultar opciones avanzadas"),
    Compartilhamento => ("Compartilhamento", "Share", "Recurso compartido"),
    LetraDisco => ("Letra do disco", "Drive letter", "Letra del disco"),
    UsuarioSmb => ("Usuário do SMB", "SMB username", "Usuario de SMB"),
    SenhaSmb => ("Senha do SMB", "SMB password", "Contraseña de SMB"),
    ReconectarWindows => ("Reconectar ao entrar no Windows", "Reconnect when signing in to Windows", "Reconectar al entrar en Windows"),
    MapearOpcoes => ("Mapear com estas opções", "Map with these options", "Mapear con estas opciones"),
    VerEstado => ("Ver estado", "Check status", "Ver estado"),
    Voltar => ("Voltar", "Back", "Volver"),
    BaixarDescricao => ("Baixar salva na pasta Downloads. Também dá para arrastar arquivos para esta janela para enviar.", "Downloading saves to the Downloads folder. You can also drag files into this window to upload them.", "Descargar guarda en la carpeta Descargas. También puedes arrastrar archivos a esta ventana para subirlos."),
    EnviarArquivoPc => ("Enviar arquivo do PC", "Upload a file from this PC", "Subir un archivo del PC"),
    DicaCaminhoArquivo => ("caminho do arquivo", "file path", "ruta del archivo"),
    EscolherArquivo => ("Escolher arquivo", "Choose file", "Elegir archivo"),
    Enviar => ("Enviar", "Upload", "Subir"),
    PastaVazia => ("Esta pasta está vazia.", "This folder is empty.", "Esta carpeta está vacía."),
    PastaTipo => ("pasta", "folder", "carpeta"),
    Baixar => ("Baixar", "Download", "Descargar"),
    InformeCompartilhamento => ("Informe o nome do compartilhamento.", "Enter the share name.", "Indica el nombre del recurso compartido."),
    EscolhaLetra => ("Escolha uma letra de disco de D a Z.", "Choose a drive letter from D to Z.", "Elige una letra de disco de D a Z."),
    Mapeando => ("Mapeando {0} como {1}: e abrindo no Explorer...", "Mapping {0} as {1}: and opening in Explorer...", "Mapeando {0} como {1}: y abriendo en Explorer..."),
    SmbMapeadoAberto => ("Disco {0} mapeado para {1} e aberto no Explorer.", "Drive {0} mapped to {1} and opened in Explorer.", "Disco {0} mapeado a {1} y abierto en Explorer."),
    SmbMapeado => ("Disco {0} mapeado para {1}.", "Drive {0} mapped to {1}.", "Disco {0} mapeado a {1}."),
    SmbDesmapeado => ("Disco {0} desmapeado.", "Drive {0} unmapped.", "Disco {0} desmapeado."),
    SmbSemMapeamento => ("Disco {0} sem mapeamento.", "Drive {0} is not mapped.", "Disco {0} sin mapeo."),
    SmbLetraUso => ("A letra {0} já está em uso. Escolha outra letra.", "Letter {0} is already in use. Choose another letter.", "La letra {0} ya está en uso. Elige otra letra."),
    SmbCredencial => ("O Windows já tem outra credencial para este servidor. Desmapeie o disco antigo ou use o mesmo usuário.", "Windows already has another credential for this server. Unmap the old drive or use the same username.", "Windows ya tiene otra credencial para este servidor. Desmapea el disco antiguo o usa el mismo usuario."),
    SmbUsuarioSenha => ("Usuário ou senha do SMB não conferem.", "SMB username or password does not match.", "El usuario o la contraseña de SMB no coinciden."),
    SmbFalha => ("Não deu para concluir o SMB: {0}", "Could not complete the SMB operation: {0}", "No se pudo completar la operación SMB: {0}"),
    SmbChamarFalha => ("Não deu para chamar o Windows para o SMB: {0}", "Could not call Windows for SMB: {0}", "No se pudo llamar a Windows para SMB: {0}"),

    // Enviar, baixar e arrastar arquivos.
    LendoArquivoEnviar => ("Lendo o arquivo para enviar...", "Reading the file to upload...", "Leyendo el archivo para subir..."),
    NaoLeuArquivo => ("Não deu para ler o arquivo: {0}", "Could not read the file: {0}", "No se pudo leer el archivo: {0}"),
    Arquivo => ("arquivo", "file", "archivo"),
    BaixadoPara => ("Baixado para {0}", "Downloaded to {0}", "Descargado a {0}"),
    NaoSalvou => ("Não deu para salvar: {0}", "Could not save: {0}", "No se pudo guardar: {0}"),
    ArquivoEnviado => ("Arquivo enviado.", "File uploaded.", "Archivo subido."),
    PastaArrastada => ("Pasta arrastada não envia. Arraste os arquivos.", "A dragged folder is not uploaded. Drag the files.", "Una carpeta arrastrada no se sube. Arrastra los archivos."),
    NaoLeuArrastado => ("Não deu para ler o arquivo arrastado: {0}", "Could not read the dragged file: {0}", "No se pudo leer el archivo arrastrado: {0}"),

    // Atalhos.
    FilmesSeries => ("Filmes e séries", "Movies and shows", "Películas y series"),
    Downloads => ("Downloads", "Downloads", "Descargas"),
    CasaInteligente => ("Casa inteligente", "Smart home", "Casa inteligente"),
    EnderecoNaoDescoberto => ("{0}, endereço ainda não descoberto", "{0}, address not discovered yet", "{0}, dirección aún no descubierta"),
    PorqueAtalhos => ("Por que atalhos?", "Why shortcuts?", "¿Por qué atajos?"),
    AtalhosDescricao => ("O endereço muda entre casa e Tailscale. O app sabe qual está valendo e abre cada serviço no endereço certo.", "The address changes between home and Tailscale. The app knows which one is current and opens each service at the right address.", "La dirección cambia entre casa y Tailscale. La app sabe cuál vale y abre cada servicio en la dirección correcta."),

    // Ajustes, atualização e apoio.
    IdiomaRotulo => ("Idioma", "Language", "Idioma"),
    IdiomaSistema => ("Sistema", "System", "Sistema"),
    IdiomaPortugues => ("Português", "Português", "Português"),
    IdiomaEnglish => ("English", "English", "English"),
    IdiomaEspanol => ("Español", "Español", "Español"),
    FecharBandeja => ("Fechar esconde para a bandeja", "Closing hides to the tray", "Cerrar oculta en la bandeja"),
    ReconectarAutomatico => ("Reconectar automaticamente no último servidor", "Reconnect automatically to the last server", "Reconectar automáticamente al último servidor"),
    IniciarWindows => ("Iniciar com o Windows, direto na bandeja", "Start with Windows, straight to the tray", "Iniciar con Windows, directo a la bandeja"),
    ProcurarAtualizacao => ("Procurar atualização", "Check for updates", "Buscar actualización"),
    SairConta => ("Sair da conta", "Sign out", "Cerrar sesión"),
    VersaoNovaDisponivel => ("Versão nova disponível: {0}", "New version available: {0}", "Nueva versión disponible: {0}"),
    BaixandoInstaladorBotao => ("Baixando instalador...", "Downloading installer...", "Descargando instalador..."),
    BaixarInstalador => ("Baixar instalador", "Download installer", "Descargar instalador"),
    InstaladorDescricao => ("O instalador baixa para a pasta Downloads e abre para você confirmar. Nada é instalado em silêncio.", "The installer downloads to the Downloads folder and opens for you to confirm. Nothing is installed silently.", "El instalador se descarga en la carpeta Descargas y se abre para que lo confirmes. Nada se instala en silencio."),
    VersaoInfo => ("Versão {0} (cliente independente para ZimaOS).", "Version {0} (independent client for ZimaOS).", "Versión {0} (cliente independiente para ZimaOS)."),
    Apoie => ("Apoie o Farol", "Support Farol", "Apoya Farol"),
    ApoieDescricao => ("O Farol é gratuito e feito por uma pessoa só. Se ele te ajuda, considere pagar um café.", "Farol is free and made by one person. If it helps you, consider buying a coffee.", "Farol es gratuito y está hecho por una sola persona. Si te ayuda, considera pagar un café."),
    ApoiarKofi => ("Apoiar no Ko-fi", "Support on Ko-fi", "Apoyar en Ko-fi"),
    NaoMudouInicio => ("Não deu para mudar o início com o Windows.", "Could not change the start with Windows setting.", "No se pudo cambiar el inicio con Windows."),
    ProcurandoAtualizacao => ("Procurando atualização...", "Checking for updates...", "Buscando actualización..."),
    BaixandoInstalador => ("Baixando o instalador...", "Downloading the installer...", "Descargando el instalador..."),
    VersaoNovaSemInstalador => ("Há uma versão nova: {0}, mas a release não traz instalador para baixar.", "There is a new version: {0}, but the release has no installer to download.", "Hay una versión nueva: {0}, pero la release no trae instalador para descargar."),
    VersaoNovaUseBaixar => ("Há uma versão nova: {0}. Use Baixar instalador nos Ajustes.", "There is a new version: {0}. Use Download installer in Settings.", "Hay una versión nueva: {0}. Usa Descargar instalador en Ajustes."),
    JaMaisNova => ("Você já está na versão mais nova.", "You are already on the newest version.", "Ya estás en la versión más nueva."),
    InstaladorBaixadoAberto => ("Instalador baixado para {0} e aberto. Confirme a instalação na janela dele.", "Installer downloaded to {0} and opened. Confirm the installation in its window.", "Instalador descargado a {0} y abierto. Confirma la instalación en su ventana."),
    InstaladorBaixadoNaoAbriu => ("Instalador baixado para {0}, mas não abriu sozinho: {1}. Abra ele pela pasta Downloads.", "Installer downloaded to {0}, but it did not open on its own: {1}. Open it from the Downloads folder.", "Instalador descargado a {0}, pero no se abrió solo: {1}. Ábrelo desde la carpeta Descargas."),
    InstaladorFalha => ("Não deu para baixar o instalador: {0}", "Could not download the installer: {0}", "No se pudo descargar el instalador: {0}"),
    InstaladorVazio => ("Não deu para baixar o instalador: arquivo vazio.", "Could not download the installer: empty file.", "No se pudo descargar el instalador: archivo vacío."),
    BandejaFalha => ("Não deu para criar o ícone na bandeja. Fechar vai fechar o Farol.", "Could not create the tray icon. Closing will close Farol.", "No se pudo crear el icono en la bandeja. Cerrar cerrará Farol."),
    AlgoErrado => ("Algo deu errado.", "Something went wrong.", "Algo salió mal."),

    // Nomes dos dados de exemplo vindos do núcleo, traduzidos
    // só no modo exemplo para não renomear arquivo de verdade.
    DiscoSistemaExemplo => ("Disco do sistema (exemplo)", "System drive (sample)", "Disco del sistema (ejemplo)"),
    DadosExemploNome => ("Dados", "Data", "Datos"),
    MidiaExemploNome => ("Mídia", "Media", "Multimedia"),
    FilmesExemploNome => ("Filmes", "Movies", "Películas"),
    FotosExemploNome => ("Fotos", "Photos", "Fotos"),
    VideoExemploNome => ("video-exemplo.mp4", "sample-video.mp4", "video-ejemplo.mp4"),
    DocumentoExemploNome => ("documento-exemplo.pdf", "sample-document.pdf", "documento-ejemplo.pdf"),

    // Erros conhecidos do núcleo compartilhado.
    ErroCredenciais => ("Usuário ou senha não conferem.", "Username or password does not match.", "El usuario o la contraseña no coinciden."),
    ErroInformeEndereco => ("Informe o endereço do servidor.", "Enter the server address.", "Indica la dirección del servidor."),
    ErroToken => ("O servidor não devolveu o token de acesso.", "The server did not return the access token.", "El servidor no devolvió el token de acceso."),
    ErroEnergiaDesconhecida => ("Ação de energia desconhecida.", "Unknown power action.", "Acción de energía desconocida."),
    ErroPainelSemDados => ("O servidor não devolveu os dados do painel.", "The server did not return the dashboard data.", "El servidor no devolvió los datos del panel."),
    ErroEntrePrimeiro => ("Entre no servidor primeiro.", "Sign in to the server first.", "Entra primero en el servidor."),
    ErroInformeNomeArquivo => ("Informe o nome do arquivo.", "Enter the file name.", "Indica el nombre del archivo."),
    ErroArquivoCodificado => ("Arquivo codificado inválido.", "Invalid encoded file.", "Archivo codificado no válido."),
    ErroServidorCodigo => ("O servidor respondeu com erro {0}.", "The server responded with error {0}.", "El servidor respondió con error {0}."),
    ErroServidorCodigoDetalhe => ("O servidor respondeu com erro {0}: {1}", "The server responded with error {0}: {1}", "El servidor respondió con error {0}: {1}"),
    ErroFalarServidor => ("Não deu para falar com o servidor: {0}", "Could not talk to the server: {0}", "No se pudo hablar con el servidor: {0}"),
    ErroRespostaLogin => ("Resposta de login inesperada: {0}", "Unexpected sign-in response: {0}", "Respuesta de inicio de sesión inesperada: {0}"),
    ErroRespostaServidor => ("Resposta inesperada do servidor: {0}", "Unexpected server response: {0}", "Respuesta inesperada del servidor: {0}"),
    ErroRespostaGithub => ("Resposta inesperada do GitHub: {0}", "Unexpected GitHub response: {0}", "Respuesta inesperada de GitHub: {0}"),
    ErroFalhaBaixarArquivo => ("Falha ao baixar o arquivo: {0}", "Failed to download the file: {0}", "Error al descargar el archivo: {0}"),
    ErroNaoLeuLogs => ("Não deu para ler os logs: {0}", "Could not read the logs: {0}", "No se pudo leer los registros: {0}"),
    ErroAcaoDesconhecida => ("Ação desconhecida: {0}", "Unknown action: {0}", "Acción desconocida: {0}"),
    ErroComandoInvalido => ("Comando inválido: {0}", "Invalid command: {0}", "Comando no válido: {0}"),
    ErroComandoDesconhecido => ("Comando desconhecido: {0}", "Unknown command: {0}", "Comando desconocido: {0}"),
}

/// Texto da chave no idioma.
pub fn texto(idioma: Idioma, chave: Chave) -> &'static str {
    chave.texto(idioma)
}

/// Monta o texto trocando `{0}`, `{1}` e assim por diante
/// pelos valores, na ordem.
pub fn formatar(idioma: Idioma, chave: Chave, valores: &[&str]) -> String {
    let mut resultado = chave.texto(idioma).to_string();
    for (indice, valor) in valores.iter().enumerate() {
        resultado = resultado.replace(&format!("{{{indice}}}"), valor);
    }
    resultado
}

/// Traduz um erro conhecido do núcleo compartilhado, que
/// responde em português para os dois lados. O detalhe que
/// vem do sistema ou do servidor é mantido como está. Erro
/// desconhecido passa intacto, melhor mostrar o original do
/// que esconder o motivo.
pub fn traduzir_erro_nucleo(idioma: Idioma, erro: &str) -> String {
    if idioma == Idioma::Pt {
        return erro.to_string();
    }
    let exatos = [
        ("Usuário ou senha não conferem.", Chave::ErroCredenciais),
        (
            "Informe o endereço do servidor.",
            Chave::ErroInformeEndereco,
        ),
        (
            "O servidor não devolveu o token de acesso.",
            Chave::ErroToken,
        ),
        (
            "Ação de energia desconhecida.",
            Chave::ErroEnergiaDesconhecida,
        ),
        (
            "O servidor não devolveu os dados do painel.",
            Chave::ErroPainelSemDados,
        ),
        ("Entre no servidor primeiro.", Chave::ErroEntrePrimeiro),
        ("Informe o nome do arquivo.", Chave::ErroInformeNomeArquivo),
        (
            "Informe o nome do compartilhamento.",
            Chave::InformeCompartilhamento,
        ),
        ("Arquivo codificado inválido.", Chave::ErroArquivoCodificado),
    ];
    for (original, chave) in exatos {
        if erro == original {
            return texto(idioma, chave).to_string();
        }
    }
    if let Some(resto) = erro.strip_prefix("O servidor respondeu com erro ") {
        if let Some((codigo, detalhe)) = resto.split_once(": ") {
            return formatar(idioma, Chave::ErroServidorCodigoDetalhe, &[codigo, detalhe]);
        }
        let codigo = resto.trim_end_matches('.');
        return formatar(idioma, Chave::ErroServidorCodigo, &[codigo]);
    }
    let prefixos = [
        (
            "Não deu para falar com o servidor: ",
            Chave::ErroFalarServidor,
        ),
        ("Resposta de login inesperada: ", Chave::ErroRespostaLogin),
        (
            "Resposta inesperada do servidor: ",
            Chave::ErroRespostaServidor,
        ),
        ("Resposta inesperada do GitHub: ", Chave::ErroRespostaGithub),
        ("Falha ao baixar o arquivo: ", Chave::ErroFalhaBaixarArquivo),
        ("Não deu para ler os logs: ", Chave::ErroNaoLeuLogs),
        ("Ação desconhecida: ", Chave::ErroAcaoDesconhecida),
        ("Comando inválido: ", Chave::ErroComandoInvalido),
        ("Comando desconhecido: ", Chave::ErroComandoDesconhecido),
    ];
    for (prefixo, chave) in prefixos {
        if let Some(detalhe) = erro.strip_prefix(prefixo) {
            return formatar(idioma, chave, &[detalhe]);
        }
    }
    erro.to_string()
}

/// Nome traduzido de um item dos dados de exemplo do núcleo.
/// Só deve ser usado no modo exemplo, para um arquivo real
/// chamado Filmes continuar se chamando Filmes.
pub fn traduzir_nome_exemplo(idioma: Idioma, nome: &str) -> Option<&'static str> {
    let chave = match nome {
        "Disco do sistema (exemplo)" => Chave::DiscoSistemaExemplo,
        "Dados" => Chave::DadosExemploNome,
        "Mídia" => Chave::MidiaExemploNome,
        "Filmes" => Chave::FilmesExemploNome,
        "Fotos" => Chave::FotosExemploNome,
        "video-exemplo.mp4" => Chave::VideoExemploNome,
        "documento-exemplo.pdf" => Chave::DocumentoExemploNome,
        _ => return None,
    };
    Some(texto(idioma, chave))
}

/// Log de exemplo do núcleo, no formato
/// `[exemplo] {id} iniciado e respondendo.`, traduzido.
/// Log de verdade devolve `None` e é exibido como veio.
pub fn traduzir_log_exemplo(idioma: Idioma, logs: &str) -> Option<String> {
    let id = logs
        .strip_prefix("[exemplo] ")?
        .strip_suffix(" iniciado e respondendo.")?;
    Some(formatar(idioma, Chave::LogExemplo, &[id]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marcadores(texto: &str) -> Vec<String> {
        let mut achados = Vec::new();
        let mut resto = texto;
        while let Some(inicio) = resto.find('{') {
            let depois = &resto[inicio..];
            let Some(fim) = depois.find('}') else {
                break;
            };
            achados.push(depois[..=fim].to_string());
            resto = &depois[fim + 1..];
        }
        achados.sort();
        achados
    }

    #[test]
    fn paridade_dos_tres_idiomas() {
        assert!(!Chave::TODAS.is_empty());
        for chave in Chave::TODAS {
            let portugues = chave.texto(Idioma::Pt);
            for idioma in Idioma::TODOS {
                let valor = chave.texto(idioma);
                assert!(!valor.trim().is_empty(), "{chave:?} vazio em {idioma:?}");
                assert!(
                    !valor.contains('\u{2014}'),
                    "{chave:?} com travessão em {idioma:?}: {valor}"
                );
                assert_eq!(
                    marcadores(portugues),
                    marcadores(valor),
                    "{chave:?} com marcadores diferentes em {idioma:?}"
                );
            }
        }
    }

    #[test]
    fn preferencia_ida_e_volta_na_config() {
        for preferencia in [
            PreferenciaIdioma::Sistema,
            PreferenciaIdioma::Pt,
            PreferenciaIdioma::En,
            PreferenciaIdioma::Es,
        ] {
            assert_eq!(
                PreferenciaIdioma::de_config(Some(preferencia.para_config())),
                preferencia
            );
        }
        assert_eq!(
            PreferenciaIdioma::de_config(None),
            PreferenciaIdioma::Sistema
        );
        assert_eq!(
            PreferenciaIdioma::de_config(Some("fr")),
            PreferenciaIdioma::Sistema
        );
    }

    #[test]
    fn idioma_do_sistema_por_langid_e_codigo() {
        // pt-BR 0x0416, en-US 0x0409, es-ES 0x0C0A, fr-FR 0x040C.
        assert_eq!(idioma_de_langid(0x0416), Idioma::Pt);
        assert_eq!(idioma_de_langid(0x0409), Idioma::En);
        assert_eq!(idioma_de_langid(0x0c0a), Idioma::Es);
        assert_eq!(idioma_de_langid(0x040c), Idioma::En);
        assert_eq!(idioma_de_codigo("pt_BR.UTF-8"), Idioma::Pt);
        assert_eq!(idioma_de_codigo("es-ES"), Idioma::Es);
        assert_eq!(idioma_de_codigo("en"), Idioma::En);
        assert_eq!(idioma_de_codigo("fr_FR"), Idioma::En);
    }

    #[test]
    fn formatar_troca_marcadores() {
        assert_eq!(
            formatar(Idioma::En, Chave::DiscoUso, &["Data", "1 GB", "2 GB"]),
            "Data: 1 GB of 2 GB"
        );
        assert_eq!(
            formatar(Idioma::Es, Chave::ServidorEncontrado, &["192.168.1.10"]),
            "Servidor encontrado en 192.168.1.10."
        );
    }

    #[test]
    fn erro_do_nucleo_traduzido_com_detalhe() {
        assert_eq!(
            traduzir_erro_nucleo(Idioma::En, "Usuário ou senha não conferem."),
            "Username or password does not match."
        );
        assert_eq!(
            traduzir_erro_nucleo(Idioma::Es, "O servidor respondeu com erro 500: falha"),
            "El servidor respondió con error 500: falha"
        );
        assert_eq!(
            traduzir_erro_nucleo(Idioma::En, "O servidor respondeu com erro 404."),
            "The server responded with error 404."
        );
        assert_eq!(
            traduzir_erro_nucleo(Idioma::Pt, "Entre no servidor primeiro."),
            "Entre no servidor primeiro."
        );
        assert_eq!(
            traduzir_erro_nucleo(Idioma::En, "erro novo do núcleo"),
            "erro novo do núcleo"
        );
    }

    #[test]
    fn exemplo_traduzido_so_no_modo_exemplo() {
        assert_eq!(traduzir_nome_exemplo(Idioma::En, "Filmes"), Some("Movies"));
        assert_eq!(traduzir_nome_exemplo(Idioma::En, "ZimaOS-HD"), None);
        assert_eq!(
            traduzir_log_exemplo(Idioma::Es, "[exemplo] jellyfin iniciado e respondendo."),
            Some("[ejemplo] jellyfin iniciado y respondiendo.".to_string())
        );
        assert_eq!(traduzir_log_exemplo(Idioma::En, "log real"), None);
    }
}
