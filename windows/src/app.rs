//! Interface Windows do Farol, cliente independente para ZimaOS,
//! em Rust com GPUI e animações completas.
//!
//! Todas as telas do app anterior: conectar, painel, apps,
//! arquivos, atalhos e ajustes, reaproveitando o núcleo
//! farol-core pela mesma fronteira de comandos JSON. Bandeja,
//! SMB, atualização com download e instância única mantêm os
//! comportamentos já provados no PC do Harley.

use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

use farol_core::Session;
use gpui::{
    canvas, div, ease_in_out, ease_out_quint, img, linear_color_stop, linear_gradient, point,
    prelude::*, px, rgb, rgba, size, Animation, AnimationExt, AnyElement, App, Application, Bounds,
    ClipboardItem, Context, Div, ElementId, ElementInputHandler, EntityInputHandler, ExternalPaths,
    FocusHandle, FontWeight, Image, ImageFormat, KeyDownEvent, PathBuilder, Pixels, Point,
    ScrollHandle, SharedString, TitlebarOptions, UTF16Selection, Window, WindowBounds,
    WindowOptions,
};
use serde_json::{json, Value};

use crate::i18n::{
    formatar, texto, traduzir_erro_nucleo, traduzir_log_exemplo, traduzir_nome_exemplo, Chave,
    Idioma, PreferenciaIdioma,
};

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Tela {
    Conectar,
    Painel,
    Apps,
    Arquivos,
    Atalhos,
    Ajustes,
}

impl Tela {
    fn indice(self) -> u64 {
        match self {
            Tela::Conectar => 0,
            Tela::Painel => 1,
            Tela::Apps => 2,
            Tela::Arquivos => 3,
            Tela::Atalhos => 4,
            Tela::Ajustes => 5,
        }
    }
}

/// Dois modos de interface, escolha nos Ajustes e aplicada
/// na hora sem tocar sessão, pasta ou estado: sólido azul
/// noite com brilho âmbar e liquid glass com a mesma
/// estrutura em cartões de vidro translúcido.
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum ModoUi {
    Solido,
    Vidro,
}

impl ModoUi {
    fn para_config(self) -> &'static str {
        match self {
            ModoUi::Solido => "solido",
            ModoUi::Vidro => "vidro",
        }
    }

    fn de_config(valor: Option<&str>) -> Self {
        match valor {
            Some("vidro") => ModoUi::Vidro,
            _ => ModoUi::Solido,
        }
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Campo {
    Local,
    Tailscale,
    Usuario,
    Senha,
    Caminho,
    Upload,
    SmbShare,
    SmbLetra,
    SmbUsuario,
    SmbSenha,
}

#[derive(Clone, Debug)]
enum Acao {
    Navegar(Tela),
    Entrar,
    ProcurarRede,
    Exemplo,
    AtualizarPainel,
    Energia(String),
    ConfirmarEnergia,
    CancelarEnergia,
    AppStatus { id: String, acao: String },
    AppLogs(String),
    AbrirUrl(String),
    Raiz(String),
    VoltarPasta,
    AbrirPasta(String),
    BaixarArquivo(String),
    EscolherArquivo,
    EnviarArquivo,
    SmbFacil,
    Smb(String),
    SmbAvancado,
    AbrirExplorer,
    Tema,
    Alternar(String),
    ProcurarAtualizacao,
    BaixarInstalador,
    SairConta,
    Kofi,
    Idioma(PreferenciaIdioma),
    ModoUi(ModoUi),
    FecharLogs,
}

enum Mensagem {
    Texto(String),
    // Resultado do SMB com o efeito já separado do texto,
    // para a interface não precisar reconhecer frases em
    // português para saber se mapeou ou desmapeou.
    Smb(String, EfeitoSmb),
    // Fim do download do instalador, sucesso ou falha. A
    // falha mantém o botão de tentar de novo nos Ajustes.
    Instalador(String, bool),
    // Progresso do download do instalador, 0 a 100 quando o
    // servidor informa o tamanho total.
    ProgressoInstalador(u8),
    Comando(Value),
    Icone(String, Option<Vec<u8>>),
    EscolhaArquivo(String),
}

enum EfeitoSmb {
    Nenhum,
    Mapeado(String),
    Desmapeado,
}

#[derive(Clone, Copy)]
struct Tema {
    fundo: u32,
    fundo2: u32,
    rail: u32,
    rail2: u32,
    cartao: u32,
    cartao2: u32,
    hover: u32,
    borda: u32,
    borda_hover: u32,
    texto: u32,
    suave: u32,
    campo: u32,
    trilha: u32,
    verde: u32,
    verde_fundo: u32,
    azul: u32,
    azul_claro: u32,
    vermelho: u32,
    amarelo: u32,
    brilho: u32,
    brilho2: u32,
    ambar: u32,
    escuro: bool,
    vidro: bool,
}

fn tema_de(escuro: bool, vidro: bool) -> Tema {
    if escuro {
        Tema {
            fundo: 0x0b1622,
            fundo2: 0x0d1d2e,
            rail: 0x10293f,
            rail2: 0x0a1826,
            cartao: 0x122636,
            cartao2: 0x153046,
            hover: 0x17334a,
            borda: 0x1d3d54,
            borda_hover: 0x2e6b8f,
            texto: 0xe8f1f8,
            suave: 0x8fb3c7,
            campo: 0x0e2233,
            trilha: 0x1d3d54,
            verde: 0x2ee6a8,
            verde_fundo: 0x0d2b26,
            azul: 0x0b7ea4,
            azul_claro: 0x16425e,
            vermelho: 0xff6b6b,
            amarelo: 0xffd166,
            // Brilho âmbar do farol sobre o azul noite.
            brilho: 0x8a5a14,
            brilho2: 0x0d3d33,
            ambar: 0xffb43a,
            escuro: true,
            vidro,
        }
    } else {
        Tema {
            fundo: 0xeef2f5,
            fundo2: 0xe2edf4,
            rail: 0xffffff,
            rail2: 0xe8f1f7,
            cartao: 0xffffff,
            cartao2: 0xf4f8fb,
            hover: 0xeaf3f9,
            borda: 0xd7e3ec,
            borda_hover: 0x0b7ea4,
            texto: 0x14212b,
            suave: 0x5d7180,
            campo: 0xf4f8fa,
            trilha: 0xdbe7ef,
            verde: 0x0aa06e,
            verde_fundo: 0xdcf5e9,
            azul: 0x0b7ea4,
            azul_claro: 0xd8edf6,
            vermelho: 0xd92d20,
            amarelo: 0xf4a261,
            brilho: 0xf6d9a8,
            brilho2: 0xc9f2df,
            ambar: 0xd97706,
            escuro: false,
            vidro,
        }
    }
}

fn degrade(angulo: f32, de: u32, para: u32) -> gpui::Background {
    linear_gradient(
        angulo,
        linear_color_stop(rgb(de), 0.0),
        linear_color_stop(rgb(para), 1.0),
    )
}

/// Cor com transparência, para o vidro do modo liquid glass.
fn cor_alpha(cor: u32, alpha: u8) -> gpui::Rgba {
    rgba((cor << 8) | u32::from(alpha))
}

/// Degradê translúcido: é assim que o fundo desfocado âmbar
/// e azul e os cartões de vidro são feitos no GPUI, que não
/// tem desfoque de fundo nativo nesta cópia.
fn degrade_alpha(
    angulo: f32,
    de: u32,
    alpha_de: u8,
    para: u32,
    alpha_para: u8,
) -> gpui::Background {
    linear_gradient(
        angulo,
        linear_color_stop(cor_alpha(de, alpha_de), 0.0),
        linear_color_stop(cor_alpha(para, alpha_para), 1.0),
    )
}

fn texto_numero(v: &Value, chave: &str) -> Option<f64> {
    v.get(chave)
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite())
}

fn gb(bytes: Option<f64>, idioma: Idioma) -> String {
    let separador = idioma.separador_decimal();
    match bytes {
        Some(b) if b >= 1_000_000_000_000.0 => {
            format!("{:.2} TB", b / 1_000_000_000_000.0).replace('.', &separador.to_string())
        }
        Some(b) => format!("{:.1} GB", b / 1_000_000_000.0).replace('.', &separador.to_string()),
        None => texto(idioma, Chave::SemDados).into(),
    }
}

fn truncar(texto: &str, limite: usize) -> String {
    if texto.chars().count() > limite {
        format!("{}...", texto.chars().take(limite).collect::<String>())
    } else {
        texto.to_string()
    }
}

struct Farol {
    session: Arc<Session>,
    tx: Sender<String>,
    rx: Receiver<String>,
    msg_tx: Sender<Mensagem>,
    msg_rx: Receiver<Mensagem>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    tela: Tela,
    conectado: bool,
    demo: bool,
    escuro: bool,
    modo_ui: ModoUi,
    ocupado: bool,
    aviso: String,
    local_addr: String,
    tailscale_addr: String,
    username: String,
    password: String,
    base: String,
    dashboard: Option<Value>,
    apps: Vec<Value>,
    arquivos: Vec<Value>,
    raizes: Vec<Value>,
    logo: Arc<Image>,
    icones: HashMap<String, Arc<Image>>,
    // Ordem de uso dos ícones para o cache limitado: o menos
    // usado sai quando passa do teto, e falha de download é
    // lembrada para não pedir o mesmo ícone quebrado a cada
    // redesenho.
    icones_ordem: VecDeque<String>,
    icones_falha: HashSet<String>,
    icones_pendentes: HashSet<String>,
    caminho: String,
    upload_path: String,
    logs: String,
    smb_share: String,
    smb_letter: String,
    smb_user: String,
    smb_password: String,
    smb_persistent: bool,
    smb_status: String,
    smb_mapeado: Option<String>,
    smb_avancado: bool,
    iniciar_com_windows: bool,
    fechar_para_bandeja: bool,
    reconectar: bool,
    lembrar_senha: bool,
    idioma_preferencia: PreferenciaIdioma,
    confirmar_energia: Option<String>,
    atualizacao_versao: String,
    atualizacao_url: String,
    baixando_atualizacao: bool,
    progresso_atualizacao: Option<u8>,
    atualizacao_falhou: bool,
    campo_ativo: Option<Campo>,
    cursor: usize,
    marcado: Option<(usize, usize)>,
    fila_comandos: VecDeque<Value>,
    minimizar_pendente: u8,
    pulsos: u32,
    // Compartilhados com a bandeja e com o fechamento da janela.
    bandeja: Option<tray_icon::TrayIcon>,
    tray_acao: Arc<AtomicU8>,
    sair_de_verdade: Arc<AtomicBool>,
    fechar_bandeja_flag: Arc<AtomicBool>,
    hwnd: Arc<AtomicIsize>,
    barra_titulo_escuro: Option<bool>,
    // Visibilidade desejada: escondida para a bandeja, a
    // janela nunca ressuscita sozinha com mudança de tela,
    // sessão ou monitor. Só bandeja, segunda abertura e
    // clique no atalho marcam desejo de aparecer.
    deseja_visivel: Arc<AtomicBool>,
    // Animações em repetição só com a janela visível.
    animar: bool,
}

impl Farol {
    fn novo(cx: &mut Context<Self>, minimizado: bool) -> Self {
        let (tx, rx) = channel();
        let (msg_tx, msg_rx) = channel();
        let mut app = Farol {
            session: Arc::new(Session::new()),
            tx,
            rx,
            msg_tx,
            msg_rx,
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            tela: Tela::Conectar,
            conectado: false,
            demo: false,
            escuro: true,
            modo_ui: ModoUi::Solido,
            ocupado: false,
            aviso: String::new(),
            local_addr: String::new(),
            tailscale_addr: String::new(),
            username: String::new(),
            password: String::new(),
            base: String::new(),
            dashboard: None,
            apps: Vec::new(),
            arquivos: Vec::new(),
            raizes: Vec::new(),
            logo: Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../../assets/logo-ui.png").to_vec(),
            )),
            icones: HashMap::new(),
            icones_ordem: VecDeque::new(),
            icones_falha: HashSet::new(),
            icones_pendentes: HashSet::new(),
            caminho: "/DATA".into(),
            upload_path: String::new(),
            logs: String::new(),
            smb_share: "ZimaOS-HD".into(),
            smb_letter: "Z".into(),
            smb_user: String::new(),
            smb_password: String::new(),
            smb_persistent: true,
            smb_status: String::new(),
            smb_mapeado: None,
            smb_avancado: false,
            iniciar_com_windows: false,
            fechar_para_bandeja: true,
            reconectar: true,
            lembrar_senha: true,
            idioma_preferencia: PreferenciaIdioma::Sistema,
            confirmar_energia: None,
            atualizacao_versao: String::new(),
            atualizacao_url: String::new(),
            baixando_atualizacao: false,
            progresso_atualizacao: None,
            atualizacao_falhou: false,
            campo_ativo: None,
            cursor: 0,
            marcado: None,
            fila_comandos: VecDeque::new(),
            minimizar_pendente: if minimizado { 20 } else { 0 },
            pulsos: 0,
            bandeja: None,
            tray_acao: Arc::new(AtomicU8::new(0)),
            sair_de_verdade: Arc::new(AtomicBool::new(false)),
            fechar_bandeja_flag: Arc::new(AtomicBool::new(true)),
            hwnd: Arc::new(AtomicIsize::new(0)),
            barra_titulo_escuro: None,
            deseja_visivel: Arc::new(AtomicBool::new(!minimizado)),
            animar: !minimizado,
        };
        app.carregar_config();
        app.fechar_bandeja_flag
            .store(app.fechar_para_bandeja, Ordering::SeqCst);
        if app.reconectar
            && !app.password.is_empty()
            && (!app.local_addr.is_empty() || !app.tailscale_addr.is_empty())
            && !app.username.is_empty()
        {
            app.aviso = app.t(Chave::Reconectando).into();
            let cmd = json!({
                "cmd": "login",
                "local_addr": app.local_addr,
                "tailscale_addr": app.tailscale_addr,
                "username": app.username,
                "password": app.password,
            });
            app.comando(cmd);
        }
        app.criar_bandeja();
        app
    }

    /// Idioma que vale agora, resolvendo a preferência
    /// guardada. Seguir o sistema lê a língua do Windows na
    /// hora, então trocar a língua do sistema reflete sem
    /// reabrir o Farol.
    fn idioma(&self) -> Idioma {
        self.idioma_preferencia.resolver()
    }

    fn t(&self, chave: Chave) -> &'static str {
        texto(self.idioma(), chave)
    }

    fn tf(&self, chave: Chave, valores: &[&str]) -> String {
        formatar(self.idioma(), chave, valores)
    }

    fn caminho_config() -> std::path::PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        base.join("farol").join("config.json")
    }

    fn carregar_config(&mut self) {
        let Ok(texto) = std::fs::read_to_string(Self::caminho_config()) else {
            return;
        };
        let Ok(v) = serde_json::from_str::<Value>(&texto) else {
            return;
        };
        self.local_addr = v["local_addr"].as_str().unwrap_or("").into();
        self.tailscale_addr = v["tailscale_addr"].as_str().unwrap_or("").into();
        self.username = v["username"].as_str().unwrap_or("").into();
        self.smb_share = v["smb_share"].as_str().unwrap_or("ZimaOS-HD").into();
        self.smb_letter = v["smb_letter"].as_str().unwrap_or("Z").into();
        self.smb_user = v["smb_user"].as_str().unwrap_or("").into();
        self.escuro = v["escuro"].as_bool().unwrap_or(true);
        self.modo_ui = ModoUi::de_config(v["modo_ui"].as_str());
        self.iniciar_com_windows = v["iniciar_com_windows"].as_bool().unwrap_or(false);
        // O registro manda no estado inicial: instalador ou
        // Gerenciador de Tarefas podem ter mudado o Run fora
        // do app, e a tela não pode nascer mentindo.
        if let Some(ligado) = autostart_no_registro() {
            self.iniciar_com_windows = ligado;
        }
        self.fechar_para_bandeja = v["fechar_para_bandeja"].as_bool().unwrap_or(true);
        self.reconectar = v["reconectar"].as_bool().unwrap_or(true);
        self.lembrar_senha = v["lembrar_senha"].as_bool().unwrap_or(true);
        self.smb_persistent = v["smb_persistent"].as_bool().unwrap_or(true);
        self.idioma_preferencia = PreferenciaIdioma::de_config(v["idioma"].as_str());
        if self.lembrar_senha && !self.username.is_empty() {
            if let Ok(entry) = keyring::Entry::new("farol", &self.username) {
                if let Ok(senha) = entry.get_password() {
                    self.password = senha;
                }
            }
        }
    }

    fn salvar_config(&self) {
        let v = json!({
            "local_addr": self.local_addr,
            "tailscale_addr": self.tailscale_addr,
            "username": self.username,
            "smb_share": self.smb_share,
            "smb_letter": self.smb_letter,
            "smb_user": self.smb_user,
            "escuro": self.escuro,
            "modo_ui": self.modo_ui.para_config(),
            "iniciar_com_windows": self.iniciar_com_windows,
            "fechar_para_bandeja": self.fechar_para_bandeja,
            "reconectar": self.reconectar,
            "lembrar_senha": self.lembrar_senha,
            "smb_persistent": self.smb_persistent,
            "idioma": self.idioma_preferencia.para_config(),
        });
        let caminho = Self::caminho_config();
        if let Some(pasta) = caminho.parent() {
            let _ = std::fs::create_dir_all(pasta);
        }
        let _ = std::fs::write(caminho, v.to_string());
    }

    fn comando(&mut self, cmd: Value) {
        // Um comando por vez no núcleo, mas nenhum pedido some:
        // navegação rápida e vários arquivos arrastados entram
        // na fila e rodam em ordem.
        if self.ocupado {
            self.fila_comandos.push_back(cmd);
            return;
        }
        self.enviar_comando(cmd);
    }

    fn enviar_comando(&mut self, cmd: Value) {
        self.ocupado = true;
        let session = Arc::clone(&self.session);
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let resp = session.handle_command(&cmd.to_string());
            let _ = tx.send(resp);
        });
    }

    fn atualizar_tudo(&mut self) {
        self.comando(json!({"cmd": "dashboard"}));
    }

    fn ir_para(&mut self, tela: Tela) {
        if self.tela != tela {
            self.tela = tela;
            self.campo_ativo = None;
        }
        match tela {
            Tela::Painel => self.atualizar_tudo(),
            Tela::Apps | Tela::Atalhos => self.comando(json!({"cmd": "apps"})),
            Tela::Arquivos => {
                if self.raizes.is_empty() {
                    self.comando(json!({"cmd": "roots"}));
                } else {
                    let caminho = self.caminho.clone();
                    self.comando(json!({"cmd": "files", "path": caminho}));
                }
            }
            _ => {}
        }
    }

    fn receber(&mut self) -> bool {
        let mut mudou = false;
        while let Ok(raw) = self.rx.try_recv() {
            mudou = true;
            self.ocupado = false;
            let resp: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
            if resp["ok"] != true {
                self.aviso = match resp["error"].as_str() {
                    Some(erro) => traduzir_erro_nucleo(self.idioma(), erro),
                    None => self.t(Chave::AlgoErrado).into(),
                };
                continue;
            }
            let data = &resp["data"];
            if let Some(base) = data["base"].as_str() {
                self.base = base.to_string();
                self.aviso.clear();
                self.conectado = true;
                self.demo = false;
                self.tela = Tela::Painel;
                self.atualizar_tudo();
            } else if data["demo"] == true && self.tela == Tela::Conectar {
                self.aviso.clear();
                self.conectado = true;
                self.demo = true;
                self.base = "exemplo".into();
                self.tela = Tela::Painel;
                self.atualizar_tudo();
            } else if data.get("cpu_percent").is_some() || data.get("disks").is_some() {
                self.dashboard = Some(data.clone());
                // Sem subir a geração aqui: dado novo não pode
                // reiniciar as animações de entrada no meio da
                // troca de aba, era isso que tremia a tela.
                self.comando(json!({"cmd": "apps"}));
            } else if data["kind"].as_str() == Some("discover")
                || (data
                    .get("items")
                    .and_then(Value::as_array)
                    .map(|a| !a.is_empty() && a.iter().all(|v| v.is_string()))
                    == Some(true)
                    && self.tela == Tela::Conectar)
            {
                let achados: Vec<String> = data["items"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|v| v.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default();
                if let Some(primeiro) = achados.first() {
                    self.local_addr = primeiro.clone();
                    self.aviso = self.tf(Chave::ServidorEncontrado, &[primeiro]);
                } else {
                    self.aviso = self.t(Chave::NenhumServidor).into();
                }
            } else if let Some(items) = data["items"].as_array() {
                match data["kind"].as_str() {
                    Some("roots") => {
                        self.raizes = items.clone();
                        let caminho = self.caminho.clone();
                        self.comando(json!({"cmd": "files", "path": caminho}));
                    }
                    Some("files") => self.arquivos = items.clone(),
                    Some("apps") => self.apps = items.clone(),
                    _ if self.tela == Tela::Arquivos => self.arquivos = items.clone(),
                    _ => self.apps = items.clone(),
                }
            } else if let Some(encoded) = data["base64"].as_str() {
                let nome = data["filename"].as_str().unwrap_or(self.t(Chave::Arquivo));
                match farol_core::base64_decode(encoded) {
                    Ok(bytes) => {
                        let mut destino = std::env::home_dir()
                            .map(|h| h.join("Downloads").join(nome))
                            .unwrap_or_else(|| std::path::PathBuf::from(nome));
                        if destino.exists() {
                            let tronco = destino
                                .file_stem()
                                .map(|t| t.to_string_lossy().to_string())
                                .unwrap_or_else(|| self.t(Chave::Arquivo).into());
                            let extensao = destino
                                .extension()
                                .map(|e| format!(".{}", e.to_string_lossy()))
                                .unwrap_or_default();
                            for n in 1..1000 {
                                let candidato =
                                    destino.with_file_name(format!("{tronco} ({n}){extensao}"));
                                if !candidato.exists() {
                                    destino = candidato;
                                    break;
                                }
                            }
                        }
                        match std::fs::write(&destino, bytes) {
                            Ok(()) => {
                                self.aviso =
                                    self.tf(Chave::BaixadoPara, &[&destino.display().to_string()])
                            }
                            Err(e) => self.aviso = self.tf(Chave::NaoSalvou, &[&e.to_string()]),
                        }
                    }
                    Err(e) => self.aviso = traduzir_erro_nucleo(self.idioma(), &e),
                }
            } else if let Some(logs) = data["logs"].as_str() {
                self.logs = if self.demo {
                    traduzir_log_exemplo(self.idioma(), logs).unwrap_or_else(|| logs.to_string())
                } else {
                    logs.to_string()
                };
            } else if data.get("power").is_some() {
                self.aviso = self.t(Chave::PedidoEnviado).into();
            } else if data.get("configured").is_some() {
                if let Some(mensagem) = data["message"].as_str() {
                    self.aviso = traduzir_erro_nucleo(self.idioma(), mensagem);
                } else if data["newer"] == true {
                    let versao = data["latest"].as_str().unwrap_or("").to_string();
                    let url = data["windows_url"].as_str().unwrap_or("").to_string();
                    if url.is_empty() {
                        self.atualizacao_versao.clear();
                        self.atualizacao_url.clear();
                        self.aviso = self.tf(Chave::VersaoNovaSemInstalador, &[&versao]);
                    } else {
                        self.atualizacao_versao = versao.clone();
                        self.atualizacao_url = url;
                        self.aviso = self.tf(Chave::VersaoNovaUseBaixar, &[&versao]);
                    }
                } else {
                    self.atualizacao_versao.clear();
                    self.atualizacao_url.clear();
                    self.aviso = self.t(Chave::JaMaisNova).into();
                }
            } else if data.get("filename").is_some() {
                self.aviso = self.t(Chave::ArquivoEnviado).into();
                let caminho = self.caminho.clone();
                self.comando(json!({"cmd": "files", "path": caminho}));
            } else if data.get("action").is_some() {
                self.comando(json!({"cmd": "apps"}));
            } else if data["logged_out"] == true {
                self.conectado = false;
                self.demo = false;
                self.tela = Tela::Conectar;
                self.dashboard = None;
                self.apps.clear();
                self.arquivos.clear();
                self.raizes.clear();
                self.logs.clear();
            }
        }
        while let Ok(msg) = self.msg_rx.try_recv() {
            mudou = true;
            match msg {
                Mensagem::Texto(texto) => {
                    self.aviso = texto;
                }
                Mensagem::Smb(texto, efeito) => {
                    match efeito {
                        EfeitoSmb::Mapeado(letra) => self.smb_mapeado = Some(letra),
                        EfeitoSmb::Desmapeado => self.smb_mapeado = None,
                        EfeitoSmb::Nenhum => {}
                    }
                    self.smb_status = texto.clone();
                    self.aviso = texto;
                }
                Mensagem::Instalador(texto, sucesso) => {
                    self.baixando_atualizacao = false;
                    self.progresso_atualizacao = None;
                    self.atualizacao_falhou = !sucesso;
                    self.aviso = texto;
                }
                Mensagem::ProgressoInstalador(pct) => {
                    if self.progresso_atualizacao != Some(pct) {
                        self.progresso_atualizacao = Some(pct);
                        self.aviso = self.tf(Chave::BaixandoProgresso, &[&pct.to_string()]);
                    }
                }
                Mensagem::Icone(url, bytes) => {
                    self.icones_pendentes.remove(&url);
                    match bytes.and_then(|b| formato_imagem(&b).map(|f| (f, b))) {
                        Some((formato, bytes)) => {
                            const TETO_ICONES: usize = 64;
                            if !self.icones.contains_key(&url) {
                                self.icones_ordem.push_back(url.clone());
                            }
                            self.icones
                                .insert(url, Arc::new(Image::from_bytes(formato, bytes)));
                            while self.icones.len() > TETO_ICONES {
                                match self.icones_ordem.pop_front() {
                                    Some(antiga) => {
                                        self.icones.remove(&antiga);
                                    }
                                    None => break,
                                }
                            }
                        }
                        // Falha lembrada: sem isso cada redesenho
                        // pedia o ícone quebrado de novo.
                        None => {
                            if self.icones_falha.len() < 128 {
                                self.icones_falha.insert(url);
                            }
                        }
                    }
                }
                Mensagem::Comando(cmd) => self.comando(cmd),
                Mensagem::EscolhaArquivo(caminho) => {
                    self.upload_path = caminho;
                }
            }
        }
        if !self.ocupado {
            if let Some(proximo) = self.fila_comandos.pop_front() {
                self.enviar_comando(proximo);
                mudou = true;
            }
        }
        mudou
    }

    fn nome_servidor(&self) -> Option<String> {
        self.dashboard
            .as_ref()
            .and_then(|d| d.get("server_name"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_string)
    }
}

fn formato_imagem(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some(ImageFormat::Png)
    } else if bytes.starts_with(&[0xff, 0xd8]) {
        Some(ImageFormat::Jpeg)
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some(ImageFormat::Webp)
    } else if bytes.starts_with(b"GIF") {
        Some(ImageFormat::Gif)
    } else if bytes.starts_with(b"<svg") || bytes.starts_with(b"<?xml") {
        Some(ImageFormat::Svg)
    } else {
        None
    }
}

impl Farol {
    fn valor_campo(&self, campo: Campo) -> &str {
        match campo {
            Campo::Local => &self.local_addr,
            Campo::Tailscale => &self.tailscale_addr,
            Campo::Usuario => &self.username,
            Campo::Senha => &self.password,
            Campo::Caminho => &self.caminho,
            Campo::Upload => &self.upload_path,
            Campo::SmbShare => &self.smb_share,
            Campo::SmbLetra => &self.smb_letter,
            Campo::SmbUsuario => &self.smb_user,
            Campo::SmbSenha => &self.smb_password,
        }
    }

    fn valor_campo_mut(&mut self, campo: Campo) -> &mut String {
        match campo {
            Campo::Local => &mut self.local_addr,
            Campo::Tailscale => &mut self.tailscale_addr,
            Campo::Usuario => &mut self.username,
            Campo::Senha => &mut self.password,
            Campo::Caminho => &mut self.caminho,
            Campo::Upload => &mut self.upload_path,
            Campo::SmbShare => &mut self.smb_share,
            Campo::SmbLetra => &mut self.smb_letter,
            Campo::SmbUsuario => &mut self.smb_user,
            Campo::SmbSenha => &mut self.smb_password,
        }
    }

    fn focar_campo(&mut self, campo: Campo) {
        self.campo_ativo = Some(campo);
        self.marcado = None;
        self.cursor = self.valor_campo(campo).chars().count();
    }

    fn campos_da_tela(&self) -> Vec<Campo> {
        match self.tela {
            Tela::Conectar => vec![Campo::Local, Campo::Tailscale, Campo::Usuario, Campo::Senha],
            Tela::Arquivos => {
                let mut campos = vec![Campo::Caminho, Campo::Upload];
                if self.smb_avancado {
                    campos.extend([
                        Campo::SmbShare,
                        Campo::SmbLetra,
                        Campo::SmbUsuario,
                        Campo::SmbSenha,
                    ]);
                }
                campos
            }
            _ => Vec::new(),
        }
    }

    fn tecla(&mut self, evento: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let tecla = &evento.keystroke;
        if tecla.key == "escape" {
            self.campo_ativo = None;
            self.confirmar_energia = None;
            cx.notify();
            return;
        }
        let Some(campo) = self.campo_ativo else {
            if tecla.key == "tab" {
                if let Some(primeiro) = self.campos_da_tela().first().copied() {
                    self.focar_campo(primeiro);
                    cx.notify();
                }
            }
            return;
        };
        if tecla.key == "tab" {
            let campos = self.campos_da_tela();
            if let Some(pos) = campos.iter().position(|c| *c == campo) {
                let passo = if tecla.modifiers.shift {
                    campos.len() - 1
                } else {
                    1
                };
                let proximo = campos[(pos + passo) % campos.len()];
                self.focar_campo(proximo);
            }
            cx.notify();
            return;
        }
        if tecla.key == "enter" {
            match campo {
                Campo::Local | Campo::Tailscale | Campo::Usuario | Campo::Senha => {
                    self.executar(Acao::Entrar, cx)
                }
                Campo::Caminho => {
                    let caminho = self.caminho.clone();
                    self.comando(json!({"cmd": "files", "path": caminho}));
                }
                Campo::Upload => self.executar(Acao::EnviarArquivo, cx),
                _ => {}
            }
            cx.notify();
            return;
        }
        let total = self.valor_campo(campo).chars().count();
        self.cursor = self.cursor.min(total);
        if tecla.modifiers.control || tecla.modifiers.platform {
            match tecla.key.as_str() {
                "v" => {
                    if let Some(texto) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        let limpo: String =
                            texto.chars().filter(|c| *c != '\n' && *c != '\r').collect();
                        let inseridos = limpo.chars().count();
                        let pos = byte_pos(self.valor_campo(campo), self.cursor);
                        self.valor_campo_mut(campo).insert_str(pos, &limpo);
                        self.cursor += inseridos;
                    }
                }
                "c" => {
                    if !matches!(campo, Campo::Senha | Campo::SmbSenha) {
                        let texto = self.valor_campo(campo).to_string();
                        cx.write_to_clipboard(ClipboardItem::new_string(texto));
                    }
                }
                "x" => {
                    let texto = std::mem::take(self.valor_campo_mut(campo));
                    if !matches!(campo, Campo::Senha | Campo::SmbSenha) {
                        cx.write_to_clipboard(ClipboardItem::new_string(texto));
                    }
                    self.cursor = 0;
                }
                "a" => self.cursor = total,
                "backspace" => {
                    self.valor_campo_mut(campo).clear();
                    self.cursor = 0;
                }
                _ => {}
            }
            cx.notify();
            return;
        }
        match tecla.key.as_str() {
            "backspace" => {
                if self.cursor > 0 {
                    let pos = byte_pos(self.valor_campo(campo), self.cursor - 1);
                    self.valor_campo_mut(campo).remove(pos);
                    self.cursor -= 1;
                }
            }
            "delete" => {
                if self.cursor < total {
                    let pos = byte_pos(self.valor_campo(campo), self.cursor);
                    self.valor_campo_mut(campo).remove(pos);
                }
            }
            "left" => self.cursor = self.cursor.saturating_sub(1),
            "right" => self.cursor = (self.cursor + 1).min(total),
            "home" => self.cursor = 0,
            "end" => self.cursor = total,
            // Texto digitado, acento de tecla morta, CapsLock e
            // AltGr chegam pelo handler de entrada do sistema,
            // não por aqui.
            _ => {}
        }
        cx.notify();
    }

    fn executar(&mut self, acao: Acao, cx: &mut Context<Self>) {
        match acao {
            Acao::Navegar(tela) => {
                // Menu inteligente: sem conexão só Ajustes
                // abre, o resto espera o servidor.
                if self.conectado || tela == Tela::Ajustes {
                    self.ir_para(tela);
                }
            }
            Acao::ModoUi(modo) => {
                // Troca na hora, sem perder sessão, pasta nem
                // estado: só o desenho muda.
                if modo != self.modo_ui {
                    self.modo_ui = modo;
                    self.salvar_config();
                }
            }
            Acao::FecharLogs => self.logs.clear(),
            Acao::Entrar => {
                let cmd = json!({
                    "cmd": "login",
                    "local_addr": self.local_addr,
                    "tailscale_addr": self.tailscale_addr,
                    "username": self.username,
                    "password": self.password,
                });
                self.salvar_config();
                if self.lembrar_senha && !self.username.is_empty() {
                    if let Ok(entry) = keyring::Entry::new("farol", &self.username) {
                        let _ = entry.set_password(&self.password);
                    }
                }
                self.aviso = self.t(Chave::Conectando).into();
                self.comando(cmd);
            }
            Acao::ProcurarRede => {
                let hint = if self.local_addr.is_empty() {
                    "192.168.1.1".to_string()
                } else {
                    self.local_addr.clone()
                };
                self.aviso = self.t(Chave::ProcurandoRede).into();
                self.comando(json!({"cmd": "discover", "hint": hint}));
            }
            Acao::Exemplo => self.comando(json!({"cmd": "demo"})),
            Acao::AtualizarPainel => self.atualizar_tudo(),
            Acao::Energia(acao) => self.confirmar_energia = Some(acao),
            Acao::ConfirmarEnergia => {
                if let Some(acao) = self.confirmar_energia.take() {
                    self.comando(json!({"cmd": "power", "action": acao}));
                }
            }
            Acao::CancelarEnergia => self.confirmar_energia = None,
            Acao::AppStatus { id, acao } => {
                self.comando(json!({"cmd": "app_status", "id": id, "action": acao}))
            }
            Acao::AppLogs(id) => self.comando(json!({"cmd": "app_logs", "id": id})),
            Acao::AbrirUrl(url) => abrir_url(&url),
            Acao::Raiz(caminho) => {
                self.caminho = caminho.clone();
                self.comando(json!({"cmd": "files", "path": caminho}));
            }
            Acao::VoltarPasta => {
                let pai = self
                    .caminho
                    .trim_end_matches('/')
                    .rsplit_once('/')
                    .map(|(p, _)| {
                        if p.is_empty() {
                            "/".to_string()
                        } else {
                            p.to_string()
                        }
                    })
                    .unwrap_or_else(|| "/".into());
                self.caminho = pai.clone();
                self.comando(json!({"cmd": "files", "path": pai}));
            }
            Acao::AbrirPasta(caminho) => {
                self.caminho = caminho.clone();
                self.comando(json!({"cmd": "files", "path": caminho}));
            }
            Acao::BaixarArquivo(caminho) => {
                self.comando(json!({"cmd": "download", "path": caminho}))
            }
            Acao::EscolherArquivo => {
                let tx = self.msg_tx.clone();
                let titulo = self.t(Chave::EscolherArquivo);
                std::thread::spawn(move || {
                    if let Some(caminho) = rfd::FileDialog::new().set_title(titulo).pick_file() {
                        let _ = tx.send(Mensagem::EscolhaArquivo(
                            caminho.to_string_lossy().to_string(),
                        ));
                    }
                });
            }
            Acao::EnviarArquivo => {
                let caminho = std::path::PathBuf::from(self.upload_path.clone());
                let dir = self.caminho.clone();
                let tx = self.msg_tx.clone();
                let idioma = self.idioma();
                self.aviso = self.t(Chave::LendoArquivoEnviar).into();
                std::thread::spawn(move || match std::fs::read(&caminho) {
                    Ok(bytes) => {
                        let nome = caminho
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| texto(idioma, Chave::Arquivo).into());
                        let _ = tx.send(Mensagem::Comando(json!({"cmd": "upload", "dir": dir,
                            "filename": nome,
                            "base64": farol_core::base64_encode(&bytes)})));
                    }
                    Err(e) => {
                        let _ = tx.send(Mensagem::Texto(formatar(
                            idioma,
                            Chave::NaoLeuArquivo,
                            &[&e.to_string()],
                        )));
                    }
                });
            }
            Acao::SmbFacil => self.tarefa_smb_facil(),
            Acao::Smb(acao) => {
                self.salvar_config();
                self.tarefa_smb(&acao);
            }
            Acao::SmbAvancado => self.smb_avancado = !self.smb_avancado,
            Acao::AbrirExplorer => {
                if let Some(letra) = self.smb_mapeado.clone() {
                    abrir_url(&format!("{letra}\\"));
                }
            }
            Acao::Tema => {
                self.escuro = !self.escuro;
                self.salvar_config();
            }
            Acao::Alternar(nome) => {
                match nome.as_str() {
                    "escuro" => self.escuro = !self.escuro,
                    "bandeja" => {
                        self.fechar_para_bandeja = !self.fechar_para_bandeja;
                        self.fechar_bandeja_flag
                            .store(self.fechar_para_bandeja, Ordering::SeqCst);
                    }
                    "reconectar" => self.reconectar = !self.reconectar,
                    "iniciar" => {
                        self.iniciar_com_windows = !self.iniciar_com_windows;
                        if !definir_autostart(self.iniciar_com_windows) {
                            self.iniciar_com_windows = !self.iniciar_com_windows;
                            self.aviso = self.t(Chave::NaoMudouInicio).into();
                        }
                    }
                    "lembrar" => {
                        self.lembrar_senha = !self.lembrar_senha;
                        if !self.lembrar_senha && !self.username.is_empty() {
                            if let Ok(entry) = keyring::Entry::new("farol", &self.username) {
                                let _ = entry.delete_credential();
                            }
                        }
                    }
                    "smb_persistente" => self.smb_persistent = !self.smb_persistent,
                    _ => {}
                }
                self.salvar_config();
            }
            Acao::ProcurarAtualizacao => {
                self.aviso = self.t(Chave::ProcurandoAtualizacao).into();
                self.comando(json!({"cmd": "check_update", "repo": ""}));
            }
            Acao::BaixarInstalador => {
                if !self.baixando_atualizacao && !self.atualizacao_url.is_empty() {
                    self.baixando_atualizacao = true;
                    self.atualizacao_falhou = false;
                    self.progresso_atualizacao = None;
                    self.aviso = self.t(Chave::BaixandoInstalador).into();
                    baixar_e_abrir_instalador(
                        self.atualizacao_url.clone(),
                        self.msg_tx.clone(),
                        self.idioma(),
                    );
                }
            }
            Acao::Idioma(preferencia) => {
                if preferencia != self.idioma_preferencia {
                    self.idioma_preferencia = preferencia;
                    self.salvar_config();
                    // Avisos antigos ficariam no idioma anterior
                    // misturados com a tela nova. O estado do SMB
                    // e da atualização continua nos cartões.
                    self.aviso.clear();
                    self.smb_status.clear();
                    // O menu da bandeja nasce com os rótulos do
                    // idioma, então ele é recriado na troca.
                    self.criar_bandeja();
                }
            }
            Acao::SairConta => self.comando(json!({"cmd": "logout"})),
            Acao::Kofi => abrir_url("https://ko-fi.com/harleynascimento"),
        }
        cx.notify();
    }

    fn tarefa_smb(&mut self, acao: &str) {
        let unc = farol_core::smb_unc(
            if self.demo {
                "http://192.168.1.10"
            } else {
                &self.base
            },
            &self.smb_share,
        );
        let Some(unc) = unc else {
            self.aviso = self.t(Chave::InformeCompartilhamento).into();
            return;
        };
        let Some(letra) = farol_core::valid_drive_letter(&self.smb_letter) else {
            self.aviso = self.t(Chave::EscolhaLetra).into();
            return;
        };
        let usuario = if self.smb_user.is_empty() {
            self.username.clone()
        } else {
            self.smb_user.clone()
        };
        let senha = self.smb_password.clone();
        let persistente = self.smb_persistent;
        let acao = acao.to_string();
        let tx = self.msg_tx.clone();
        let idioma = self.idioma();
        std::thread::spawn(move || {
            let (resultado, efeito) =
                executar_smb(&acao, &letra, &unc, &usuario, &senha, persistente, idioma);
            let _ = tx.send(Mensagem::Smb(resultado, efeito));
        });
    }

    fn tarefa_smb_facil(&mut self) {
        let letra = ('D'..='Z')
            .rev()
            .find(|c| !std::path::Path::new(&format!("{c}:\\")).exists())
            .unwrap_or('Z');
        self.smb_letter = letra.to_string();
        if let Some(nome) = self.caminho.strip_prefix("/media/") {
            let nome = nome.split('/').next().unwrap_or("").trim();
            if !nome.is_empty() {
                self.smb_share = nome.to_string();
            }
        }
        if self.smb_share.trim().is_empty() {
            self.smb_share = "ZimaOS-HD".into();
        }
        if self.smb_user.is_empty() {
            self.smb_user = self.username.clone();
        }
        if self.smb_password.is_empty() {
            self.smb_password = self.password.clone();
        }
        self.salvar_config();
        self.smb_status = self.tf(
            Chave::Mapeando,
            &[&self.smb_share.clone(), &letra.to_string()],
        );
        self.tarefa_smb("mapear_e_abrir");
    }

    fn criar_bandeja(&mut self) {
        use tray_icon::menu::{Menu, MenuItem};
        let menu = Menu::new();
        let abrir = MenuItem::new(self.t(Chave::Abrir), true, None);
        let apps = MenuItem::new(self.t(Chave::Apps), true, None);
        let sair = MenuItem::new(self.t(Chave::Sair), true, None);
        let _ = menu.append(&abrir);
        let _ = menu.append(&apps);
        let _ = menu.append(&sair);
        // Pixels RGBA 32 por 32 embutidos, gerados do ícone
        // existente: sem a dependência image só para reduzir
        // o ícone da bandeja na abertura.
        let rgba: Vec<u8> = crate::icone_bandeja::ICONE_BANDEJA_RGBA.to_vec();
        // O handler age direto na API do Windows, sem depender da
        // fila da interface. Minimizada na bandeja, a janela pode
        // não rodar quadro nenhum, e era assim que o Abrir ficava
        // preso na versão egui. A ação também fica registrada
        // para a tela de Apps abrir quando o quadro voltar.
        let id_abrir = abrir.id().clone();
        let id_apps = apps.id().clone();
        let id_sair = sair.id().clone();
        let acao = Arc::clone(&self.tray_acao);
        let hwnd_menu = Arc::clone(&self.hwnd);
        let sair_flag = Arc::clone(&self.sair_de_verdade);
        tray_icon::menu::MenuEvent::set_event_handler(Some(
            move |evento: tray_icon::menu::MenuEvent| {
                if evento.id == id_abrir {
                    acao.store(1, Ordering::SeqCst);
                    restaurar_janela(hwnd_menu.load(Ordering::SeqCst));
                } else if evento.id == id_apps {
                    acao.store(2, Ordering::SeqCst);
                    restaurar_janela(hwnd_menu.load(Ordering::SeqCst));
                } else if evento.id == id_sair {
                    acao.store(3, Ordering::SeqCst);
                    sair_flag.store(true, Ordering::SeqCst);
                    fechar_janela(hwnd_menu.load(Ordering::SeqCst));
                }
            },
        ));
        let acao_icone = Arc::clone(&self.tray_acao);
        let hwnd_icone = Arc::clone(&self.hwnd);
        tray_icon::TrayIconEvent::set_event_handler(Some(move |evento| {
            if matches!(
                evento,
                tray_icon::TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Left,
                    button_state: tray_icon::MouseButtonState::Up,
                    ..
                } | tray_icon::TrayIconEvent::DoubleClick {
                    button: tray_icon::MouseButton::Left,
                    ..
                }
            ) {
                acao_icone.store(1, Ordering::SeqCst);
                restaurar_janela(hwnd_icone.load(Ordering::SeqCst));
            }
        }));
        if let Ok(icon) = tray_icon::Icon::from_rgba(rgba, 32, 32) {
            self.bandeja = tray_icon::TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_tooltip("Farol")
                .with_icon(icon)
                .build()
                .ok();
        }
        if self.bandeja.is_none() {
            // Sem ícone na bandeja, fechar para a bandeja
            // prenderia a janela sem volta. Melhor fechar de
            // verdade e avisar.
            self.fechar_para_bandeja = false;
            self.fechar_bandeja_flag.store(false, Ordering::SeqCst);
            self.aviso = self.t(Chave::BandejaFalha).into();
        }
    }

    // Chamado pelo relógio da interface: recebe respostas,
    // ações da bandeja e o minimizar da abertura. Devolve o
    // intervalo até o próximo pulso, ritmo por estado:
    // escondido ou minimizado dorme 1 s sem animar, ocupado
    // ou digitando responde em 50 ms, visível parado confere
    // a cada 250 ms.
    fn pulso(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Duration {
        let mut mudou = self.receber();
        if self.hwnd.load(Ordering::SeqCst) == 0 {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = window.window_handle() {
                if let RawWindowHandle::Win32(win32) = handle.as_raw() {
                    self.hwnd.store(win32.hwnd.get(), Ordering::SeqCst);
                }
            }
        }
        if self.minimizar_pendente > 0 {
            self.minimizar_pendente -= 1;
            if self.minimizar_pendente == 0
                && self.hwnd.load(Ordering::SeqCst) != 0
                && !janela_escondida(self.hwnd.load(Ordering::SeqCst))
            {
                self.minimizar_pendente = 20;
            }
            let hwnd = self.hwnd.load(Ordering::SeqCst);
            if hwnd != 0 {
                // Estilo de ferramenta primeiro, para não nascer
                // botão na barra de tarefas, depois esconder de
                // verdade, sem moldura fantasma.
                ajustar_barra_tarefas(hwnd, false);
                esconder_janela(hwnd);
                if janela_escondida(hwnd) {
                    self.minimizar_pendente = 0;
                }
            }
        }
        let hwnd_atual = self.hwnd.load(Ordering::SeqCst);
        self.pulsos = self.pulsos.saturating_add(1);
        if consumir_sinal_mostrar() {
            self.deseja_visivel.store(true, Ordering::SeqCst);
        }
        if hwnd_atual != 0 {
            // Cliente exatamente no tamanho do layout, sem
            // corte na direita nem faixa transparente, e
            // nenhuma janela auxiliar visível no começo.
            // O tamanho confere em todo pulso visível: troca
            // de monitor ou de escala muda o retângulo a
            // qualquer hora, não só no começo. A função sai
            // cedo quando já está no alvo, então o custo é
            // ler dois retângulos. Auxiliares só no começo,
            // para nunca esconder o menu da bandeja.
            corrigir_tamanho_cliente(hwnd_atual);
            if self.pulsos <= 100 {
                esconder_auxiliares(hwnd_atual);
            }
            // Janela escondida nunca ressuscita com mudança
            // de tela, sessão ou monitor: se apareceu sem
            // pedido da bandeja ou da segunda abertura, some
            // de novo.
            if !self.deseja_visivel.load(Ordering::SeqCst)
                && self.minimizar_pendente == 0
                && !janela_escondida(hwnd_atual)
            {
                ajustar_barra_tarefas(hwnd_atual, false);
                esconder_janela(hwnd_atual);
            }
        }
        if hwnd_atual != 0
            && self.fechar_para_bandeja
            && self.bandeja.is_some()
            && janela_minimizada(hwnd_atual)
            && !janela_escondida(hwnd_atual)
        {
            // Minimizar pelo botão da barra também some de
            // verdade para a bandeja, sem moldura fantasma.
            self.deseja_visivel.store(false, Ordering::SeqCst);
            ajustar_barra_tarefas(hwnd_atual, false);
            esconder_janela(hwnd_atual);
        }
        if hwnd_atual != 0 && self.barra_titulo_escuro != Some(self.escuro) {
            aplicar_tema_barra_titulo(hwnd_atual, self.escuro);
            self.barra_titulo_escuro = Some(self.escuro);
        }
        match self.tray_acao.swap(0, Ordering::SeqCst) {
            1 => {
                self.deseja_visivel.store(true, Ordering::SeqCst);
                mudou = true;
            }
            2 if self.conectado => {
                self.deseja_visivel.store(true, Ordering::SeqCst);
                self.ir_para(Tela::Apps);
                mudou = true;
            }
            3 => {
                self.sair_de_verdade.store(true, Ordering::SeqCst);
                window.remove_window();
            }
            _ => {}
        }
        let escondida =
            hwnd_atual != 0 && (janela_escondida(hwnd_atual) || janela_minimizada(hwnd_atual));
        let animar = !escondida;
        if animar != self.animar {
            self.animar = animar;
            mudou = true;
        }
        if mudou {
            cx.notify();
        }
        if escondida {
            Duration::from_millis(1000)
        } else if self.ocupado
            || self.campo_ativo.is_some()
            || self.baixando_atualizacao
            || self.minimizar_pendente > 0
            || !self.fila_comandos.is_empty()
        {
            Duration::from_millis(50)
        } else {
            Duration::from_millis(250)
        }
    }
}

fn byte_pos(texto: &str, indice_chars: usize) -> usize {
    texto
        .char_indices()
        .nth(indice_chars)
        .map(|(pos, _)| pos)
        .unwrap_or(texto.len())
}

fn abrir_url(url: &str) {
    let _ = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn();
}

// Escopo da instalação atual, para a atualização respeitar
// onde o Farol já está: executável em Program Files é
// instalação para todos os usuários, em LocalAppData é só
// para o usuário atual. A flag passada ao instalador baixado
// é /ALLUSERS ou /CURRENTUSER, contrato com o instalador
// NSIS que pergunta o escopo na instalação nova e obedece a
// flag na atualização, sem trocar de escopo em silêncio nem
// duplicar instalação.
fn ler_valor_registro(chave: &str, valor: &str) -> Option<String> {
    let saida = std::process::Command::new("reg")
        .args(["query", chave, "/v", valor])
        .output()
        .ok()?;
    if !saida.status.success() {
        return None;
    }
    let texto = String::from_utf8_lossy(&saida.stdout);
    for linha in texto.lines() {
        let linha = linha.trim();
        if let Some(resto) = linha.strip_prefix(valor) {
            let resto = resto.trim();
            // Formato: Nome    REG_SZ    valor
            if let Some(pos) = resto.find("REG_") {
                let depois = &resto[pos..];
                if let Some(espaco) = depois.find(char::is_whitespace) {
                    let v = depois[espaco..].trim();
                    if !v.is_empty() {
                        return Some(v.to_string());
                    }
                }
            }
        }
    }
    None
}

/// Escopo pela fonte oficial: o registro de desinstalação.
/// HKLM com InstallLocation contendo este executável é todos
/// os usuários; HKCU é só o atual. Sem registro, vale a
/// heurística da pasta, como reserva.
fn escopo_todos_usuarios() -> bool {
    let exe = std::env::current_exe().unwrap_or_default();
    let caminho = exe.to_string_lossy().to_ascii_lowercase();
    let chave = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Farol";
    if let Some(local) = ler_valor_registro(&format!("HKLM\\{chave}"), "InstallLocation") {
        let local = local.trim_end_matches('\\').to_ascii_lowercase();
        // Fronteira de pasta: Farol2 não casa com Farol.
        if !local.is_empty() && (caminho == local || caminho.starts_with(&format!("{local}\\"))) {
            return true;
        }
    }
    if ler_valor_registro(&format!("HKCU\\{chave}"), "InstallLocation").is_some() {
        return false;
    }
    let program_files = std::env::var_os("ProgramFiles")
        .map(|v| v.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let program_files_x86 = std::env::var_os("ProgramFiles(x86)")
        .map(|v| v.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    (!program_files.is_empty() && caminho.starts_with(&program_files))
        || (!program_files_x86.is_empty() && caminho.starts_with(&program_files_x86))
}

fn flag_escopo_instalacao() -> &'static str {
    if escopo_todos_usuarios() {
        "/ALLUSERS"
    } else {
        "/CURRENTUSER"
    }
}

// Baixa o instalador da release para Downloads, com progresso
// quando o servidor informa o tamanho, confere o tamanho
// baixado e abre ele no mesmo escopo da instalação atual
// para a pessoa confirmar. Nada é instalado em silêncio.
// Falha mantém a url guardada e o botão vira tentar de novo.
fn baixar_e_abrir_instalador(url: String, tx: Sender<Mensagem>, idioma: Idioma) {
    std::thread::spawn(move || {
        let tx_progresso = tx.clone();
        let resultado = (|| -> Result<std::path::PathBuf, String> {
            let nome = url
                .rsplit('/')
                .next()
                .filter(|n| n.ends_with(".exe") && !n.contains(".."))
                .unwrap_or("farol-instalador.exe")
                .to_string();
            let pasta = std::env::home_dir()
                .map(|h| h.join("Downloads"))
                .unwrap_or_else(|| std::path::PathBuf::from("."));
            std::fs::create_dir_all(&pasta)
                .map_err(|e| formatar(idioma, Chave::InstaladorFalha, &[&e.to_string()]))?;
            let destino = pasta.join(nome);
            let agente = ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(10))
                .timeout_read(Duration::from_secs(60))
                .build();
            let resposta = agente
                .get(&url)
                .set("User-Agent", "farol")
                .call()
                .map_err(|e| formatar(idioma, Chave::InstaladorFalha, &[&e.to_string()]))?;
            let total: Option<u64> = resposta
                .header("Content-Length")
                .and_then(|v| v.parse().ok())
                .filter(|t| *t > 0);
            let mut leitor = resposta.into_reader();
            let mut arquivo = std::fs::File::create(&destino)
                .map_err(|e| formatar(idioma, Chave::InstaladorFalha, &[&e.to_string()]))?;
            use std::io::{Read, Write};
            let mut buffer = [0u8; 64 * 1024];
            let mut baixados: u64 = 0;
            let mut ultimo_pct: i16 = -1;
            loop {
                let lidos = leitor
                    .read(&mut buffer)
                    .map_err(|e| formatar(idioma, Chave::InstaladorFalha, &[&e.to_string()]))?;
                if lidos == 0 {
                    break;
                }
                arquivo
                    .write_all(&buffer[..lidos])
                    .map_err(|e| formatar(idioma, Chave::InstaladorFalha, &[&e.to_string()]))?;
                baixados += lidos as u64;
                if let Some(total) = total {
                    let pct = ((baixados.saturating_mul(100)) / total).min(100) as u8;
                    if i16::from(pct) != ultimo_pct {
                        ultimo_pct = i16::from(pct);
                        let _ = tx_progresso.send(Mensagem::ProgressoInstalador(pct));
                    }
                }
            }
            if baixados == 0 {
                return Err(texto(idioma, Chave::InstaladorVazio).into());
            }
            if let Some(total) = total {
                if baixados != total {
                    return Err(formatar(
                        idioma,
                        Chave::InstaladorFalha,
                        &[&format!("{baixados}/{total}")],
                    ));
                }
            }
            Ok(destino)
        })();
        let (mensagem, sucesso) = match resultado {
            Ok(destino) => match std::process::Command::new(&destino)
                .arg(flag_escopo_instalacao())
                .spawn()
            {
                Ok(_) => (
                    formatar(
                        idioma,
                        Chave::InstaladorBaixadoAberto,
                        &[&destino.display().to_string()],
                    ),
                    true,
                ),
                Err(e) => (
                    formatar(
                        idioma,
                        Chave::InstaladorBaixadoNaoAbriu,
                        &[&destino.display().to_string(), &e.to_string()],
                    ),
                    false,
                ),
            },
            Err(e) => (e, false),
        };
        let _ = tx.send(Mensagem::Instalador(mensagem, sucesso));
    });
}

/// Página de código de saída do console, para decodificar a
/// saída do net use sem quebrar acento. GetConsoleOutputCP
/// quando há console, senão a OEMCP do sistema, que é a que
/// o net use usa ao escrever para um cano.
fn pagina_codigo_console() -> u32 {
    extern "system" {
        fn GetConsoleOutputCP() -> u32;
        fn GetOEMCP() -> u32;
    }
    let cp = unsafe { GetConsoleOutputCP() };
    if cp != 0 {
        cp
    } else {
        unsafe { GetOEMCP() }
    }
}

/// Decodifica bytes da página de código do console para
/// texto, pela API do Windows. Sem chute de UTF-8: era isso
/// que quebrava o acento da mensagem do net use na tela.
fn decodificar_console(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    extern "system" {
        fn MultiByteToWideChar(
            pagina: u32,
            flags: u32,
            entrada: *const u8,
            tamanho: i32,
            saida: *mut u16,
            tamanho_saida: i32,
        ) -> i32;
    }
    let pagina = pagina_codigo_console();
    let tamanho = bytes.len() as i32;
    let necessario =
        unsafe { MultiByteToWideChar(pagina, 0, bytes.as_ptr(), tamanho, std::ptr::null_mut(), 0) };
    if necessario <= 0 {
        return String::from_utf8_lossy(bytes).trim().to_string();
    }
    let mut largo = vec![0u16; necessario as usize];
    let escritos = unsafe {
        MultiByteToWideChar(
            pagina,
            0,
            bytes.as_ptr(),
            tamanho,
            largo.as_mut_ptr(),
            necessario,
        )
    };
    if escritos <= 0 {
        return String::from_utf8_lossy(bytes).trim().to_string();
    }
    largo.truncate(escritos as usize);
    String::from_utf16_lossy(&largo).trim().to_string()
}

/// Roda um comando sem janela e sem entrada interativa:
/// stdin nulo garante que nenhum prompt de confirmação trave
/// nem responda sozinho com texto inválido.
fn rodar_sem_prompt(programa: &str, args: &[&str]) -> std::io::Result<std::process::Output> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new(programa)
        .args(args)
        .stdin(std::process::Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
}

/// Mapeamento atual da letra, se houver: caminho remoto que
/// o net use mostra para ela, em minúsculas para comparar.
fn mapeamento_atual(letra: &str) -> Option<String> {
    let saida = rodar_sem_prompt("net", &["use", letra]).ok()?;
    if !saida.status.success() {
        return None;
    }
    let texto = decodificar_console(&saida.stdout);
    // A linha do caminho remoto traz o UNC. Sem depender do
    // rótulo, que muda com a língua do Windows: procura o
    // primeiro trecho que começa com duas barras.
    for linha in texto.lines() {
        if let Some(pos) = linha.find("\\\\") {
            let unc = linha[pos..].trim().trim_end_matches('\\');
            if !unc.is_empty() {
                return Some(unc.to_ascii_lowercase());
            }
        }
    }
    None
}

/// Localiza o arke.exe instalado: registro App Paths, pastas
/// de programa e PATH, nessa ordem. Nada além disso é
/// chutado sobre a instalação do Arke.
fn encontrar_arke() -> Option<std::path::PathBuf> {
    for chave in [
        "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\arke.exe",
        "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\arke.exe",
    ] {
        if let Ok(saida) = rodar_sem_prompt("reg", &["query", chave, "/ve"]) {
            if saida.status.success() {
                let texto = decodificar_console(&saida.stdout);
                for linha in texto.lines() {
                    if let Some(pos) = linha.to_ascii_lowercase().find("arke.exe") {
                        let inicio = linha[..pos].rfind([' ', '\t']).map(|i| i + 1).unwrap_or(0);
                        let caminho =
                            std::path::PathBuf::from(linha[inicio..pos + 8].trim_matches('"'));
                        if caminho.is_file() {
                            return Some(caminho);
                        }
                    }
                }
            }
        }
    }
    for variavel in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Some(base) = std::env::var_os(variavel) {
            for resto in ["Arke\\arke.exe", "Programs\\Arke\\arke.exe"] {
                let caminho = std::path::PathBuf::from(&base).join(resto);
                if caminho.is_file() {
                    return Some(caminho);
                }
            }
        }
    }
    if let Some(path) = std::env::var_os("PATH") {
        for pasta in std::env::split_paths(&path) {
            let caminho = pasta.join("arke.exe");
            if caminho.is_file() {
                return Some(caminho);
            }
        }
    }
    None
}

/// Abre o caminho de rede no Arke pela API de integração
/// oficial dele, arke.exe --api com pedido JSON open e path
/// UNC, conforme o desenho registrado no ESTADO. Devolve
/// falso se o Arke não estiver instalado ou não aceitar o
/// pedido, e aí quem chama usa a abertura normal do Windows.
/// O formato exato da resposta do Arke não foi confirmado em
/// aparelho real nesta rodada.
fn abrir_no_arke(unc: &str) -> bool {
    let Some(arke) = encontrar_arke() else {
        return false;
    };
    let pedido = json!({"open": true, "path": unc}).to_string();
    rodar_sem_prompt(&arke.to_string_lossy(), &["--api", &pedido])
        .map(|saida| saida.status.success())
        .unwrap_or(false)
}

/// Abre o compartilhamento: Arke com o UNC direto quando
/// instalado, senão a letra mapeada na abertura normal.
fn abrir_compartilhamento(letra: &str, unc: &str) {
    if !abrir_no_arke(unc) {
        abrir_url(&format!("{letra}\\"));
    }
}

fn executar_smb(
    acao: &str,
    letra: &str,
    unc: &str,
    usuario: &str,
    senha: &str,
    persistente: bool,
    idioma: Idioma,
) -> (String, EfeitoSmb) {
    // Mapear confere antes: letra já apontando para o mesmo
    // caminho é reutilizada, letra ocupada por outro caminho
    // é desmapeada e remapeada sem pergunta. Era a confirmação
    // interativa do net use, sem entrada válida, que falhava
    // com resposta inválida e acento quebrado.
    if matches!(acao, "mapear" | "mapear_e_abrir") {
        if let Some(atual) = mapeamento_atual(letra) {
            if atual == unc.trim_end_matches('\\').to_ascii_lowercase() {
                if acao == "mapear_e_abrir" {
                    abrir_compartilhamento(letra, unc);
                    return (
                        formatar(idioma, Chave::SmbMapeadoAberto, &[letra, unc]),
                        EfeitoSmb::Mapeado(letra.to_string()),
                    );
                }
                return (
                    formatar(idioma, Chave::SmbMapeado, &[letra, unc]),
                    EfeitoSmb::Mapeado(letra.to_string()),
                );
            }
            let _ = rodar_sem_prompt("net", &["use", letra, "/delete", "/y"]);
        }
    }
    let mut args: Vec<String> = vec!["use".into(), letra.into()];
    match acao {
        "mapear" | "mapear_e_abrir" => {
            args.push(unc.into());
            if !usuario.is_empty() {
                args.push(format!("/user:{usuario}"));
                if !senha.is_empty() {
                    args.push(senha.into());
                }
            }
            args.push(
                if persistente {
                    "/persistent:yes"
                } else {
                    "/persistent:no"
                }
                .into(),
            );
        }
        "desmapear" => {
            args.push("/delete".into());
            args.push("/y".into());
        }
        _ => {}
    }
    let referencias: Vec<&str> = args.iter().map(String::as_str).collect();
    match rodar_sem_prompt("net", &referencias) {
        Ok(saida) => {
            let saida_texto = decodificar_console(&saida.stdout);
            let erro = decodificar_console(&saida.stderr);
            if saida.status.success() {
                match acao {
                    "mapear_e_abrir" => {
                        abrir_compartilhamento(letra, unc);
                        (
                            formatar(idioma, Chave::SmbMapeadoAberto, &[letra, unc]),
                            EfeitoSmb::Mapeado(letra.to_string()),
                        )
                    }
                    "mapear" => (
                        formatar(idioma, Chave::SmbMapeado, &[letra, unc]),
                        EfeitoSmb::Mapeado(letra.to_string()),
                    ),
                    "desmapear" => (
                        formatar(idioma, Chave::SmbDesmapeado, &[letra]),
                        EfeitoSmb::Desmapeado,
                    ),
                    _ => {
                        if saida_texto.is_empty() {
                            (
                                formatar(idioma, Chave::SmbSemMapeamento, &[letra]),
                                EfeitoSmb::Nenhum,
                            )
                        } else {
                            // A saída do net use já vem na língua
                            // do Windows da pessoa, decodificada
                            // na página de código do console.
                            (saida_texto, EfeitoSmb::Nenhum)
                        }
                    }
                }
            } else if erro.contains("85") || saida_texto.contains("85") {
                (
                    formatar(idioma, Chave::SmbLetraUso, &[letra]),
                    EfeitoSmb::Nenhum,
                )
            } else if erro.contains("1219") || saida_texto.contains("1219") {
                (
                    texto(idioma, Chave::SmbCredencial).into(),
                    EfeitoSmb::Nenhum,
                )
            } else if erro.contains("1326") || saida_texto.contains("1326") {
                (
                    texto(idioma, Chave::SmbUsuarioSenha).into(),
                    EfeitoSmb::Nenhum,
                )
            } else {
                let detalhe = if erro.is_empty() { saida_texto } else { erro };
                (
                    formatar(idioma, Chave::SmbFalha, &[&detalhe]),
                    EfeitoSmb::Nenhum,
                )
            }
        }
        Err(e) => (
            formatar(idioma, Chave::SmbChamarFalha, &[&e.to_string()]),
            EfeitoSmb::Nenhum,
        ),
    }
}

fn autostart_no_registro() -> Option<bool> {
    let hive = if escopo_todos_usuarios() {
        "HKLM"
    } else {
        "HKCU"
    };
    let chave_run = format!("{hive}\\Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let valor = ler_valor_registro(&chave_run, "Farol").unwrap_or_default();
    let exe = std::env::current_exe().ok()?;
    let esperado = format!("\"{}\" --minimized", exe.display());
    Some(valor.eq_ignore_ascii_case(&esperado))
}

fn definir_autostart(ligar: bool) -> bool {
    // Uma fonte só por escopo: o hive do registro de
    // desinstalação manda. Instalação para todos grava em
    // HKLM, só atual em HKCU, igual ao instalador. Gravar e
    // ler de volta; sem leitura confirmando, devolve falso e
    // o interruptor volta ao estado anterior.
    let hive = if escopo_todos_usuarios() {
        "HKLM"
    } else {
        "HKCU"
    };
    let chave_run = format!("{hive}\\Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    if ligar {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let valor = format!("\"{}\" --minimized", exe.display());
        let gravou = std::process::Command::new("reg")
            .args([
                "add", &chave_run, "/v", "Farol", "/t", "REG_SZ", "/d", &valor, "/f",
            ])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if !gravou {
            return false;
        }
        // Estado desativado do Gerenciador de Tarefas fica em
        // StartupApproved e vence o Run: limpar ao ligar,
        // senão o interruptor diz ligado e o Windows não abre.
        let _ = std::process::Command::new("reg")
            .args([
                "delete",
                "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run",
                "/v",
                "Farol",
                "/f",
            ])
            .output();
        ler_valor_registro(&chave_run, "Farol").as_deref() == Some(valor.as_str())
    } else {
        let _ = std::process::Command::new("reg")
            .args(["delete", &chave_run, "/v", "Farol", "/f"])
            .output();
        // Desligado de verdade: sem valor no Run do escopo.
        // Valor ausente já conta como desligado.
        ler_valor_registro(&chave_run, "Farol").is_none()
    }
}

// Tira ou devolve o botão da barra de tarefas sem esconder a
// janela: minimizada com estilo de janela de ferramenta, ela
// some da barra, mas o loop de mensagens continua vivo e o
// menu da bandeja responde.
fn ajustar_barra_tarefas(hwnd: isize, mostrar: bool) {
    if hwnd == 0 {
        return;
    }
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOOLWINDOW: isize = 0x0000_0080;
    const WS_EX_APPWINDOW: isize = 0x0004_0000;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;
    extern "system" {
        fn GetWindowLongPtrW(hwnd: isize, indice: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: isize, indice: i32, valor: isize) -> isize;
        fn SetWindowPos(
            hwnd: isize,
            depois: isize,
            x: i32,
            y: i32,
            largura: i32,
            altura: i32,
            flags: u32,
        ) -> i32;
    }
    unsafe {
        let atual = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let novo = if mostrar {
            (atual & !WS_EX_TOOLWINDOW) | WS_EX_APPWINDOW
        } else {
            (atual | WS_EX_TOOLWINDOW) & !WS_EX_APPWINDOW
        };
        if novo != atual {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, novo);
            SetWindowPos(
                hwnd,
                0,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

fn mostrar_janela(hwnd: isize, comando: i32) {
    extern "system" {
        fn ShowWindow(hwnd: isize, comando: i32) -> i32;
    }
    unsafe {
        ShowWindow(hwnd, comando);
    }
}

// Esconder de verdade, não minimizar: janela GPUI minimizada
// pode deixar moldura transparente fantasma sobre a área de
// trabalho, capturando clique, que só some encerrando o
// processo. SW_HIDE tira a janela inteira da tela. O menu da
// bandeja age direto na API do Windows e o relógio da
// interface roda fora do quadro da janela, então esconder não
// prende a volta como prendia no egui.
fn politica_moldura_dwm(hwnd: isize, renderizar: bool) {
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            atributo: u32,
            valor: *const std::ffi::c_void,
            tamanho: u32,
        ) -> i32;
    }
    // DWMWA_NCRENDERING_POLICY: 1 desliga a renderização da
    // moldura e da sombra pelo DWM, 0 volta ao estilo da
    // janela. Escondida sem isso, a sombra da moldura pode
    // ficar sobre a área de trabalho mesmo com SW_HIDE.
    let politica: i32 = if renderizar { 0 } else { 1 };
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            2,
            &politica as *const i32 as *const std::ffi::c_void,
            4,
        );
    }
}

fn esconder_janela(hwnd: isize) {
    const SW_HIDE: i32 = 0;
    politica_moldura_dwm(hwnd, false);
    mostrar_janela(hwnd, SW_HIDE);
    // SWP_HIDEWINDOW confirma o sumiço para o DWM redesenhar
    // a área de trabalho sem a sombra antiga.
    extern "system" {
        fn SetWindowPos(
            hwnd: isize,
            depois: isize,
            x: i32,
            y: i32,
            largura: i32,
            altura: i32,
            flags: u32,
        ) -> i32;
    }
    unsafe {
        SetWindowPos(
            hwnd,
            0,
            0,
            0,
            0,
            0,
            0x0080 | 0x0010 | 0x0002 | 0x0001 | 0x0004,
        );
    }
}

fn janela_escondida(hwnd: isize) -> bool {
    extern "system" {
        fn IsWindowVisible(hwnd: isize) -> i32;
    }
    unsafe { IsWindowVisible(hwnd) == 0 }
}

fn janela_minimizada(hwnd: isize) -> bool {
    extern "system" {
        fn IsIconic(hwnd: isize) -> i32;
    }
    unsafe { IsIconic(hwnd) != 0 }
}

static PLACEMENT_PRONTO: AtomicBool = AtomicBool::new(false);

/// Evento nomeado que marca pedido de aparecer vindo de fora
/// do processo, segunda abertura pelo atalho. Sem ele, o
/// vigia de visibilidade desejada desfaria a restauração
/// feita pela segunda instância, e sem o vigia a janela
/// escondida ressuscitaria com mudança de tela.
static EVENTO_MOSTRAR: AtomicIsize = AtomicIsize::new(0);

fn criar_evento_mostrar() {
    extern "system" {
        fn CreateEventW(atributos: isize, manual: i32, inicial: i32, nome: *const u16) -> isize;
    }
    let nome: Vec<u16> = "FarolMostrarJanela\0".encode_utf16().collect();
    let evento = unsafe { CreateEventW(0, 0, 0, nome.as_ptr()) };
    EVENTO_MOSTRAR.store(evento, Ordering::SeqCst);
}

fn sinalizar_mostrar() {
    extern "system" {
        fn OpenEventW(acesso: u32, herda: i32, nome: *const u16) -> isize;
        fn SetEvent(evento: isize) -> i32;
    }
    let mut evento = EVENTO_MOSTRAR.load(Ordering::SeqCst);
    if evento == 0 {
        // Segunda instância: abre o evento da primeira.
        let nome: Vec<u16> = "FarolMostrarJanela\0".encode_utf16().collect();
        const EVENT_MODIFY_STATE: u32 = 0x0002;
        evento = unsafe { OpenEventW(EVENT_MODIFY_STATE, 0, nome.as_ptr()) };
    }
    if evento != 0 {
        unsafe { SetEvent(evento) };
    }
}

fn consumir_sinal_mostrar() -> bool {
    extern "system" {
        fn WaitForSingleObject(evento: isize, espera_ms: u32) -> u32;
    }
    let evento = EVENTO_MOSTRAR.load(Ordering::SeqCst);
    evento != 0 && unsafe { WaitForSingleObject(evento, 0) } == 0
}

// Restaura direto na API do Windows: devolver o estilo normal,
// desminimizar mostrando, trazer para frente e focar. Na
// primeira restauração depois de nascer escondido, o GPUI
// ainda não aplicou tamanho e posição, então a janela é
// centrada em 880 por 560 na escala da tela aqui.
fn restaurar_janela(hwnd: isize) {
    sinalizar_mostrar();
    let hwnd = if hwnd == 0 { encontrar_janela() } else { hwnd };
    if hwnd == 0 {
        return;
    }
    ajustar_barra_tarefas(hwnd, true);
    politica_moldura_dwm(hwnd, true);
    const SW_RESTORE: i32 = 9;
    const SW_SHOW: i32 = 5;
    extern "system" {
        fn SetForegroundWindow(hwnd: isize) -> i32;
        fn BringWindowToTop(hwnd: isize) -> i32;
        fn SetFocus(hwnd: isize) -> isize;
        fn SetWindowPos(
            hwnd: isize,
            depois: isize,
            x: i32,
            y: i32,
            largura: i32,
            altura: i32,
            flags: u32,
        ) -> i32;
        fn GetSystemMetrics(indice: i32) -> i32;
        fn GetDpiForWindow(hwnd: isize) -> u32;
    }
    if janela_minimizada(hwnd) {
        mostrar_janela(hwnd, SW_RESTORE);
    } else {
        mostrar_janela(hwnd, SW_SHOW);
    }
    unsafe {
        if !PLACEMENT_PRONTO.swap(true, Ordering::SeqCst) {
            let dpi = GetDpiForWindow(hwnd);
            let escala = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
            // 880 por 560 é a área cliente que o GPUI desenha.
            // A janela inteira é isso mais barra de título e
            // bordas, medidas na janela real. Usar 880 por 560
            // como tamanho da janela encolhia o cliente e
            // cortava o conteúdo na direita e embaixo.
            let (moldura_l, moldura_a) = moldura_da_janela(hwnd);
            let largura = (880.0 * escala).round() as i32 + moldura_l;
            let altura = (560.0 * escala).round() as i32 + moldura_a;
            let tela_l = GetSystemMetrics(0);
            let tela_a = GetSystemMetrics(1);
            SetWindowPos(
                hwnd,
                0,
                ((tela_l - largura) / 2).max(0),
                ((tela_a - altura) / 2).max(0),
                largura,
                altura,
                0x0004,
            );
        }
        // Topo temporário contorna a trava de primeiro plano
        // do Windows sem deixar a janela sempre no topo.
        const HWND_TOPMOST: isize = -1;
        const HWND_NOTOPMOST: isize = -2;
        const SWP_NOMOVE: u32 = 0x0002;
        const SWP_NOSIZE: u32 = 0x0001;
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        SetWindowPos(hwnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
        SetFocus(hwnd);
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Retangulo {
    esquerda: i32,
    topo: i32,
    direita: i32,
    baixo: i32,
}

fn retangulos(hwnd: isize) -> Option<(Retangulo, Retangulo)> {
    extern "system" {
        fn GetWindowRect(hwnd: isize, ret: *mut Retangulo) -> i32;
        fn GetClientRect(hwnd: isize, ret: *mut Retangulo) -> i32;
    }
    let mut janela = Retangulo::default();
    let mut cliente = Retangulo::default();
    let ok =
        unsafe { GetWindowRect(hwnd, &mut janela) != 0 && GetClientRect(hwnd, &mut cliente) != 0 };
    ok.then_some((janela, cliente))
}

/// Quanto a janela inteira passa da área cliente, barra de
/// título e bordas somadas, medido na janela real.
fn moldura_da_janela(hwnd: isize) -> (i32, i32) {
    match retangulos(hwnd) {
        Some((janela, cliente)) => (
            ((janela.direita - janela.esquerda) - (cliente.direita - cliente.esquerda)).max(0),
            ((janela.baixo - janela.topo) - (cliente.baixo - cliente.topo)).max(0),
        ),
        None => (0, 0),
    }
}

/// Garante a área cliente em 880 por 560 lógicos na escala da
/// tela. O GPUI monta o layout nesse tamanho: cliente menor
/// corta cartões na direita, cliente maior deixa faixa
/// transparente dentro da janela. A janela não redimensiona
/// pela mão da pessoa, então corrigir aqui é idempotente e
/// cobre nascimento escondido, restauração da bandeja e troca
/// de monitor com outra escala.
fn corrigir_tamanho_cliente(hwnd: isize) {
    if hwnd == 0 || janela_escondida(hwnd) || janela_minimizada(hwnd) {
        return;
    }
    extern "system" {
        fn GetDpiForWindow(hwnd: isize) -> u32;
        fn SetWindowPos(
            hwnd: isize,
            depois: isize,
            x: i32,
            y: i32,
            largura: i32,
            altura: i32,
            flags: u32,
        ) -> i32;
    }
    let Some((janela, cliente)) = retangulos(hwnd) else {
        return;
    };
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let escala = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
    let alvo_l = (880.0 * escala).round() as i32;
    let alvo_a = (560.0 * escala).round() as i32;
    let atual_l = cliente.direita - cliente.esquerda;
    let atual_a = cliente.baixo - cliente.topo;
    let dif_l = alvo_l - atual_l;
    let dif_a = alvo_a - atual_a;
    if dif_l.abs() <= 1 && dif_a.abs() <= 1 {
        return;
    }
    unsafe {
        SetWindowPos(
            hwnd,
            0,
            janela.esquerda - dif_l / 2,
            janela.topo - dif_a / 2,
            (janela.direita - janela.esquerda) + dif_l,
            (janela.baixo - janela.topo) + dif_a,
            // Sem ativar, sem mudar a ordem das janelas.
            0x0004 | 0x0010,
        );
    }
}

/// Esconde janela visível do próprio processo que não seja a
/// principal. Auxiliar do GPUI ou da bandeja visível vira
/// moldura transparente sobre a área de trabalho, como no
/// GearFree. Só roda nos primeiros segundos, para nunca
/// esconder o menu da bandeja aberto depois.
fn esconder_auxiliares(principal: isize) {
    extern "system" {
        fn EnumWindows(cb: extern "system" fn(isize, isize) -> i32, parametro: isize) -> i32;
        fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
        fn GetCurrentProcessId() -> u32;
        fn IsWindowVisible(hwnd: isize) -> i32;
    }
    extern "system" fn conferir(hwnd: isize, principal: isize) -> i32 {
        unsafe {
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid != GetCurrentProcessId() || hwnd == principal {
                return 1;
            }
            if IsWindowVisible(hwnd) == 0 {
                return 1;
            }
            if let Some((janela, _)) = retangulos(hwnd) {
                if janela.direita - janela.esquerda <= 0 || janela.baixo - janela.topo <= 0 {
                    return 1;
                }
            }
            ajustar_barra_tarefas(hwnd, false);
            esconder_janela(hwnd);
        }
        1
    }
    unsafe {
        EnumWindows(conferir, principal);
    }
}

fn fechar_janela(hwnd: isize) {
    let hwnd = if hwnd == 0 { encontrar_janela() } else { hwnd };
    if hwnd == 0 {
        return;
    }
    const WM_CLOSE: u32 = 0x0010;
    extern "system" {
        fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
    }
    unsafe {
        PostMessageW(hwnd, WM_CLOSE, 0, 0);
    }
}

// Barra de título seguindo o tema do app, não o do sistema:
// o GPUI só segue o tema do Windows, então com sistema claro e
// Farol escuro a barra destoava. DWMWA_USE_IMMERSIVE_DARK_MODE
// vale do Windows 10 1903 em diante, com o número antigo 19
// como reserva. Cor da barra e do texto são do Windows 11 e
// simplesmente não pegam onde não existem.
fn aplicar_tema_barra_titulo(hwnd: isize, escuro: bool) {
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            atributo: u32,
            valor: *const std::ffi::c_void,
            tamanho: u32,
        ) -> i32;
    }
    extern "system" {
        fn SetWindowPos(
            hwnd: isize,
            depois_de: isize,
            x: i32,
            y: i32,
            largura: i32,
            altura: i32,
            bandeiras: u32,
        ) -> i32;
    }
    let tema = tema_de(escuro, false);
    let escuro_i32: i32 = if escuro { 1 } else { 0 };
    // COLORREF é BGR, o inverso do RGB usado no resto do app.
    let bgr = |cor: u32| -> u32 { ((cor & 0xff) << 16) | (cor & 0xff00) | ((cor >> 16) & 0xff) };
    let cor_barra = bgr(tema.fundo2);
    let cor_texto = bgr(tema.texto);
    unsafe {
        let r = DwmSetWindowAttribute(
            hwnd,
            20,
            &escuro_i32 as *const i32 as *const std::ffi::c_void,
            4,
        );
        if r != 0 {
            DwmSetWindowAttribute(
                hwnd,
                19,
                &escuro_i32 as *const i32 as *const std::ffi::c_void,
                4,
            );
        }
        DwmSetWindowAttribute(
            hwnd,
            35,
            &cor_barra as *const u32 as *const std::ffi::c_void,
            4,
        );
        DwmSetWindowAttribute(
            hwnd,
            36,
            &cor_texto as *const u32 as *const std::ffi::c_void,
            4,
        );
        // SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER e SWP_FRAMECHANGED
        // para a barra redesenhar na hora.
        SetWindowPos(hwnd, 0, 0, 0, 0, 0, 0x0002 | 0x0001 | 0x0004 | 0x0020);
    }
}

fn encontrar_janela() -> isize {
    extern "system" {
        fn FindWindowW(classe: *const u16, titulo: *const u16) -> isize;
    }
    let titulo: Vec<u16> = "Farol\0".encode_utf16().collect();
    unsafe { FindWindowW(std::ptr::null(), titulo.as_ptr()) }
}

// Instância única: abrir o exe de novo com uma instância na
// bandeja traz a janela de volta em vez de abrir outra.
fn restaurar_instancia_existente() -> bool {
    extern "system" {
        fn CreateMutexW(atributos: isize, dono: i32, nome: *const u16) -> isize;
        fn GetLastError() -> u32;
    }
    let nome_mutex: Vec<u16> = "FarolInstanciaUnica\0".encode_utf16().collect();
    unsafe {
        // O identificador fica aberto de propósito durante a
        // vida do processo, é ele que marca a instância.
        let mutex = CreateMutexW(0, 0, nome_mutex.as_ptr());
        const ERROR_ALREADY_EXISTS: u32 = 183;
        if mutex != 0 && GetLastError() == ERROR_ALREADY_EXISTS {
            // A primeira instância pode ainda estar subindo:
            // espera a janela aparecer antes de desistir.
            for _ in 0..30 {
                if encontrar_janela() != 0 {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            restaurar_janela(0);
            return true;
        }
    }
    false
}

impl Farol {
    fn tema(&self) -> Tema {
        tema_de(self.escuro, self.modo_ui == ModoUi::Vidro)
    }

    fn entrada(
        &self,
        nome: &'static str,
        indice: u64,
        duracao_ms: u64,
        conteudo: Div,
    ) -> AnyElement {
        if !self.animar {
            return conteudo
                .w_full()
                .min_w_0()
                .flex_shrink_0()
                .into_any_element();
        }
        let id = ElementId::NamedInteger(nome.into(), self.tela.indice() * 1_000 + indice);
        // Id estável por tela e só opacidade: selecionar aba não
        // reinicia a entrada nem desloca botão ou conteúdo.
        conteudo
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .with_animation(
                id,
                Animation::new(Duration::from_millis(duracao_ms.min(380)))
                    .with_easing(ease_out_quint()),
                |el, delta| el.opacity(0.25 + 0.75 * delta),
            )
            .into_any_element()
    }

    /// Pulso em repetição só com a janela visível. Escondida
    /// para a bandeja, o elemento nasce parado e nenhuma
    /// animação pede quadro.
    fn pulso_animado(
        &self,
        el: Div,
        nome: &'static str,
        duracao_ms: u64,
        base: f32,
        amplitude: f32,
    ) -> AnyElement {
        if self.animar {
            el.with_animation(
                nome,
                Animation::new(Duration::from_millis(duracao_ms))
                    .repeat()
                    .with_easing(ease_in_out),
                move |el, delta| {
                    let pulso = 1.0 - (2.0 * delta - 1.0).abs();
                    el.opacity(base + amplitude * pulso)
                },
            )
            .into_any_element()
        } else {
            el.opacity(base + amplitude).into_any_element()
        }
    }

    fn botao(
        &self,
        cx: &mut Context<Self>,
        id: SharedString,
        rotulo: impl Into<SharedString>,
        primario: bool,
        acao: Acao,
        desabilitado: bool,
    ) -> AnyElement {
        let tema = self.tema();
        let rotulo = rotulo.into();
        let base = div()
            .id(id)
            .flex_none()
            .rounded(px(13.0))
            .px(px(16.0))
            .py(px(10.0))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(13.0))
            .font_weight(FontWeight::BOLD)
            .child(rotulo);
        let estilizado = if primario {
            base.bg(degrade(90.0, tema.azul, 0x0aa06e))
                .text_color(rgb(0xffffff))
                .shadow_md()
                .relative()
                .hover(|s| s.shadow_lg().opacity(0.94))
                .active(|s| s.opacity(0.85))
        } else if tema.vidro {
            base.bg(degrade_alpha(
                160.0,
                0xffffff,
                if tema.escuro { 0x33 } else { 0xb3 },
                tema.ambar,
                0x26,
            ))
            .border_1()
            .border_color(cor_alpha(0xffffff, if tema.escuro { 0x66 } else { 0xd9 }))
            .text_color(rgb(tema.texto))
            .relative()
            .hover(|s| s.border_color(rgb(tema.ambar)).shadow_md())
            .active(|s| s.opacity(0.85))
        } else {
            base.bg(rgb(tema.cartao2))
                .border_1()
                .border_color(rgb(tema.borda))
                .text_color(rgb(tema.texto))
                .relative()
                .hover(|s| {
                    s.bg(rgb(tema.hover))
                        .border_color(rgb(tema.borda_hover))
                        .shadow_md()
                })
                .active(|s| s.opacity(0.85))
        };
        if desabilitado {
            estilizado.opacity(0.45).into_any_element()
        } else {
            estilizado
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.executar(acao.clone(), cx)))
                .into_any_element()
        }
    }

    fn botao_pequeno(
        &self,
        cx: &mut Context<Self>,
        id: SharedString,
        rotulo: impl Into<SharedString>,
        primario: bool,
        acao: Acao,
    ) -> AnyElement {
        let tema = self.tema();
        let rotulo = rotulo.into();
        let base = div()
            .id(id)
            .flex_none()
            .rounded(px(10.0))
            .px(px(11.0))
            .py(px(6.0))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(12.0))
            .font_weight(FontWeight::BOLD)
            .child(rotulo);
        let estilizado = if primario {
            base.bg(degrade(90.0, tema.azul, 0x0aa06e))
                .text_color(rgb(0xffffff))
                .shadow_md()
                .relative()
                .hover(|s| s.shadow_lg().opacity(0.94))
                .active(|s| s.opacity(0.85))
        } else if tema.vidro {
            base.bg(degrade_alpha(
                160.0,
                0xffffff,
                if tema.escuro { 0x33 } else { 0xb3 },
                tema.ambar,
                0x26,
            ))
            .border_1()
            .border_color(cor_alpha(0xffffff, if tema.escuro { 0x66 } else { 0xd9 }))
            .text_color(rgb(tema.texto))
            .relative()
            .hover(|s| s.border_color(rgb(tema.ambar)).shadow_md())
            .active(|s| s.opacity(0.85))
        } else {
            base.bg(rgb(tema.cartao2))
                .border_1()
                .border_color(rgb(tema.borda))
                .text_color(rgb(tema.texto))
                .relative()
                .hover(|s| {
                    s.bg(rgb(tema.hover))
                        .border_color(rgb(tema.borda_hover))
                        .shadow_md()
                })
                .active(|s| s.opacity(0.85))
        };
        estilizado
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.executar(acao.clone(), cx)))
            .into_any_element()
    }

    fn cartao(&self, filhos: Vec<AnyElement>) -> Div {
        let tema = self.tema();
        // Sólido: degradê azul noite. Vidro: translúcido com
        // borda luminosa e linha de brilho no topo, sobre o
        // fundo desfocado âmbar e azul do render.
        // flex_shrink_0: sem isso o padrao do GPUI (shrink 1)
        // espreme o cartao quando a tela passa da altura da
        // rolagem e os filhos vazam sobre os vizinhos, como
        // nas opcoes avancadas do SMB em Arquivos.
        let base = div()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .overflow_hidden()
            .rounded(px(16.0))
            .shadow_lg()
            .p(px(16.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .relative();
        let base = if tema.vidro {
            base.bg(degrade_alpha(
                160.0,
                0xffffff,
                if tema.escuro { 0x2e } else { 0xa6 },
                tema.ambar,
                if tema.escuro { 0x1f } else { 0x40 },
            ))
            .border_1()
            .border_color(cor_alpha(0xffffff, if tema.escuro { 0x59 } else { 0xcc }))
            .child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(18.0))
                    .right(px(18.0))
                    .h(px(1.0))
                    .bg(cor_alpha(0xffffff, if tema.escuro { 0x99 } else { 0xff })),
            )
        } else {
            base.bg(degrade(160.0, tema.cartao2, tema.cartao))
                .border_1()
                .border_color(rgb(tema.borda))
        };
        base.hover(|s| s.border_color(rgb(tema.borda_hover)).shadow_xl())
            .children(filhos)
    }

    fn texto_suave(&self, texto: impl Into<SharedString>, tamanho: f32) -> AnyElement {
        let tema = self.tema();
        div()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .whitespace_normal()
            .text_size(px(tamanho))
            .text_color(rgb(tema.suave))
            .child(texto.into())
            .into_any_element()
    }

    fn texto_forte(&self, texto: impl Into<SharedString>, tamanho: f32) -> AnyElement {
        let tema = self.tema();
        div()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .whitespace_normal()
            .text_size(px(tamanho))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(tema.texto))
            .child(texto.into())
            .into_any_element()
    }

    fn barra_animada(&self, indice: u64, fracao: f32, altura: f32) -> AnyElement {
        let tema = self.tema();
        let id =
            ElementId::NamedInteger("barra-animada".into(), self.tela.indice() * 1_000 + indice);
        div()
            .w_full()
            .with_animation(
                id,
                Animation::new(Duration::from_millis(900)).with_easing(ease_out_quint()),
                move |el, delta| {
                    el.w_full()
                        .h(px(altura))
                        .rounded_full()
                        .bg(rgb(tema.trilha))
                        .child(
                            div()
                                .w(gpui::relative(fracao.clamp(0.0, 1.0) * delta))
                                .h(px(altura))
                                .rounded_full()
                                .bg(degrade(90.0, tema.azul, tema.verde)),
                        )
                },
            )
            .into_any_element()
    }

    fn campo(
        &self,
        cx: &mut Context<Self>,
        campo: Campo,
        rotulo: &'static str,
        dica: &'static str,
        senha: bool,
    ) -> AnyElement {
        let tema = self.tema();
        let ativo = self.campo_ativo == Some(campo);
        let valor = self.valor_campo(campo);
        let total_chars = valor.chars().count();
        let cursor_pos = if ativo {
            self.cursor.min(total_chars)
        } else {
            total_chars
        };
        // Janela de 46 caracteres ao redor do cursor, para
        // editar texto longo sem ficar às cegas.
        let inicio = cursor_pos
            .saturating_sub(40)
            .min(total_chars.saturating_sub(46));
        let trecho: String = valor.chars().skip(inicio).take(46).collect();
        let exibido = if valor.is_empty() {
            dica.to_string()
        } else if senha {
            "●".repeat(trecho.chars().count())
        } else {
            trecho
        };
        let corte = if valor.is_empty() {
            exibido.chars().count()
        } else {
            cursor_pos - inicio
        };
        let antes: String = exibido.chars().take(corte).collect();
        let depois: String = exibido.chars().skip(corte).collect();
        let entidade = cx.entity();
        let foco = self.focus.clone();
        let cursor: AnyElement = if ativo {
            self.pulso_animado(
                div()
                    .w(px(2.0))
                    .h(px(17.0))
                    .rounded_full()
                    .bg(rgb(tema.ambar)),
                "cursor-campo",
                1060,
                0.15,
                0.85,
            )
        } else {
            div().into_any_element()
        };
        div()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .whitespace_normal()
                    .text_size(px(12.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(tema.suave))
                    .child(rotulo),
            )
            .child(
                div()
                    .id(SharedString::from(format!("campo-{campo:?}")))
                    .w_full()
                    .min_w_0()
                    .flex_shrink_0()
                    .overflow_hidden()
                    .rounded(px(12.0))
                    .border_1()
                    .border_color(rgb(if ativo { tema.ambar } else { tema.borda }))
                    .bg(if tema.vidro {
                        degrade_alpha(
                            160.0,
                            0xffffff,
                            if tema.escuro { 0x26 } else { 0x99 },
                            tema.azul,
                            0x1a,
                        )
                    } else {
                        degrade(160.0, tema.campo, tema.campo)
                    })
                    .px(px(13.0))
                    .py(px(11.0))
                    .text_size(px(14.0))
                    .text_color(rgb(if valor.is_empty() {
                        tema.suave
                    } else {
                        tema.texto
                    }))
                    .shadow_md()
                    .hover(|s| s.border_color(rgb(tema.borda_hover)))
                    .cursor_text()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.focar_campo(campo);
                        window.focus(&this.focus);
                        cx.notify();
                    }))
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(1.0))
                    .child(antes)
                    .child(cursor)
                    .child(depois)
                    .when(ativo, |el| {
                        el.child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, cx| {
                                    window.handle_input(
                                        &foco,
                                        ElementInputHandler::new(bounds, entidade),
                                        cx,
                                    );
                                },
                            )
                            .absolute()
                            .inset_0(),
                        )
                    }),
            )
            .into_any_element()
    }

    fn interruptor(
        &self,
        cx: &mut Context<Self>,
        nome: &'static str,
        rotulo: &'static str,
        ligado: bool,
    ) -> AnyElement {
        let tema = self.tema();
        let acao = Acao::Alternar(nome.to_string());
        div()
            .id(SharedString::from(format!("interruptor-{nome}")))
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_between()
            .rounded(px(12.0))
            .px(px(10.0))
            .py(px(9.0))
            .hover(|s| s.bg(rgb(tema.hover)).shadow_md())
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.executar(acao.clone(), cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .whitespace_normal()
                    .text_size(px(14.0))
                    .text_color(rgb(tema.texto))
                    .child(rotulo),
            )
            .child(
                div()
                    .w(px(46.0))
                    .h(px(26.0))
                    .rounded_full()
                    .bg(if ligado {
                        degrade(90.0, tema.azul, tema.verde)
                    } else {
                        degrade(90.0, tema.trilha, tema.trilha)
                    })
                    .shadow_md()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .relative()
                            .w(px(20.0))
                            .h(px(20.0))
                            .rounded_full()
                            .bg(rgb(0xffffff))
                            .shadow_lg()
                            .with_animation(
                                ElementId::NamedInteger(
                                    SharedString::from(format!("interruptor-bola-{nome}")),
                                    u64::from(ligado),
                                ),
                                Animation::new(Duration::from_millis(240))
                                    .with_easing(ease_out_quint()),
                                move |el, delta| {
                                    let de = if ligado { 3.0 } else { 23.0 };
                                    let para = if ligado { 23.0 } else { 3.0 };
                                    el.left(px(de + (para - de) * delta))
                                },
                            ),
                    ),
            )
            .into_any_element()
    }

    fn icone_app(&mut self, app: &Value, titulo: &str, tamanho: f32) -> AnyElement {
        if let Some(url) = app["icon_url"].as_str() {
            if let Some(imagem) = self.icones.get(url).cloned() {
                // Toque no cache limitado: usado agora sai por
                // último.
                if let Some(pos) = self.icones_ordem.iter().position(|u| u == url) {
                    if let Some(u) = self.icones_ordem.remove(pos) {
                        self.icones_ordem.push_back(u);
                    }
                }
                return img(imagem)
                    .w(px(tamanho))
                    .h(px(tamanho))
                    .rounded(px(12.0))
                    .shadow_md()
                    .into_any_element();
            }
            if !self.icones_falha.contains(url) && self.icones_pendentes.insert(url.to_string()) {
                let url = url.to_string();
                let tx = self.msg_tx.clone();
                std::thread::spawn(move || {
                    // Ícone de app é imagem pequena: teto de
                    // 512 KB e prazo curto, falha vira letra de
                    // reserva lembrada, sem pedir de novo. O
                    // GPUI decodifica png, jpeg, webp, gif e
                    // svg sozinho, sem dependência image.
                    let agente = ureq::AgentBuilder::new()
                        .timeout_connect(Duration::from_secs(3))
                        .timeout_read(Duration::from_secs(5))
                        .build();
                    let bytes = agente.get(&url).call().ok().and_then(|resp| {
                        let mut bytes = Vec::new();
                        use std::io::Read;
                        resp.into_reader()
                            .take(512_001)
                            .read_to_end(&mut bytes)
                            .ok()
                            .filter(|_| bytes.len() <= 512_000)
                            .map(|_| bytes)
                    });
                    let _ = tx.send(Mensagem::Icone(url, bytes));
                });
            }
        }
        let cores = [0x7c3aed, 0x2563eb, 0x0aa06e, 0xd97706, 0x0b7ea4];
        let cor = cores[titulo.len() % cores.len()];
        div()
            .w(px(tamanho))
            .h(px(tamanho))
            .rounded(px(12.0))
            .bg(degrade(140.0, cor, 0x123a52))
            .shadow_md()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(18.0))
            .font_weight(FontWeight::EXTRA_BOLD)
            .text_color(rgb(0xffffff))
            .child(titulo.chars().next().unwrap_or('A').to_string())
            .into_any_element()
    }

    fn ponto_estado(&self, ligado: bool) -> AnyElement {
        let tema = self.tema();
        div()
            .w(px(8.0))
            .h(px(8.0))
            .rounded_full()
            .bg(rgb(if ligado { tema.verde } else { tema.vermelho }))
            .shadow_md()
            .into_any_element()
    }

    fn medidor(
        &self,
        indice: u64,
        rotulo: &'static str,
        valor: Option<f32>,
        sufixo: &'static str,
        detalhe: String,
        fracao: Option<f32>,
    ) -> AnyElement {
        let tema = self.tema();
        let sem_dados = self.t(Chave::SemDados);
        let id = ElementId::NamedInteger("medidor".into(), self.tela.indice() * 1_000 + indice);
        div()
            .flex_1()
            .min_w_0()
            .with_animation(
                id,
                Animation::new(Duration::from_millis(600 + indice * 90))
                    .with_easing(ease_out_quint()),
                move |el, delta| {
                    let numero = match valor {
                        Some(v) => format!("{:.0}{}", v * delta, sufixo),
                        None => sem_dados.to_string(),
                    };
                    el.opacity(0.25 + 0.75 * delta).child(
                        div()
                            .h(px(104.0))
                            .bg(if tema.vidro {
                                degrade_alpha(
                                    160.0,
                                    0xffffff,
                                    if tema.escuro { 0x2e } else { 0xa6 },
                                    tema.ambar,
                                    0x1f,
                                )
                            } else {
                                degrade(160.0, tema.cartao2, tema.cartao)
                            })
                            .border_1()
                            .border_color(if tema.vidro {
                                cor_alpha(0xffffff, if tema.escuro { 0x59 } else { 0xcc })
                            } else {
                                rgb(tema.borda)
                            })
                            .rounded(px(15.0))
                            .shadow_lg()
                            .p(px(13.0))
                            .flex()
                            .flex_col()
                            .gap(px(5.0))
                            .hover(|s| {
                                s.bg(degrade(160.0, tema.hover, tema.cartao))
                                    .border_color(rgb(tema.borda_hover))
                                    .shadow_xl()
                            })
                            .child(
                                div()
                                    .text_size(px(10.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(tema.suave))
                                    .child(rotulo),
                            )
                            .child(
                                div()
                                    .text_size(px(25.0))
                                    .font_weight(FontWeight::EXTRA_BOLD)
                                    .text_color(rgb(tema.texto))
                                    .child(numero),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(rgb(tema.suave))
                                    .child(detalhe.clone()),
                            )
                            .child(
                                div()
                                    .mt(px(3.0))
                                    .w_full()
                                    .h(px(6.0))
                                    .rounded_full()
                                    .bg(rgb(tema.trilha))
                                    .child(
                                        div()
                                            .w(gpui::relative(
                                                fracao.unwrap_or(0.0).clamp(0.0, 1.0) * delta,
                                            ))
                                            .h(px(6.0))
                                            .rounded_full()
                                            .bg(degrade(90.0, tema.azul, tema.verde)),
                                    ),
                            ),
                    )
                },
            )
            .into_any_element()
    }

    /// Anel central grande do armazenamento, âmbar no sólido
    /// e de vidro com brilho no liquid glass. Canvas com arco
    /// em segmentos, centro com percentual e uso.
    fn anel_armazenamento(&self, fracao: f32, percentual: String, detalhe: String) -> AnyElement {
        let tema = self.tema();
        let fracao = fracao.clamp(0.0, 1.0);
        let cor_trilha = cor_alpha(0xffffff, if tema.escuro { 0x33 } else { 0x59 });
        let cor_anel = if tema.vidro {
            cor_alpha(tema.ambar, 0xd9)
        } else {
            rgb(tema.ambar)
        };
        div()
            .relative()
            .w(px(190.0))
            .h(px(190.0))
            .flex_none()
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let centro_x =
                            f32::from(bounds.origin.x) + f32::from(bounds.size.width) / 2.0;
                        let centro_y =
                            f32::from(bounds.origin.y) + f32::from(bounds.size.height) / 2.0;
                        let raio = f32::from(bounds.size.width) / 2.0 - 12.0;
                        let arco = |inicio: f32, fim: f32| {
                            let mut builder = PathBuilder::stroke(px(15.0));
                            let passos = 72;
                            for i in 0..=passos {
                                let t = inicio + (fim - inicio) * i as f32 / passos as f32;
                                let angulo =
                                    -std::f32::consts::FRAC_PI_2 + t * std::f32::consts::TAU;
                                let ponto = point(
                                    px(centro_x + raio * angulo.cos()),
                                    px(centro_y + raio * angulo.sin()),
                                );
                                if i == 0 {
                                    builder.move_to(ponto);
                                } else {
                                    builder.line_to(ponto);
                                }
                            }
                            builder.build()
                        };
                        if let Ok(caminho) = arco(0.0, 1.0) {
                            window.paint_path(caminho, cor_trilha);
                        }
                        if fracao > 0.0 {
                            if let Ok(caminho) = arco(0.0, fracao) {
                                window.paint_path(caminho, cor_anel);
                            }
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(34.0))
                            .font_weight(FontWeight::EXTRA_BOLD)
                            .text_color(rgb(tema.texto))
                            .child(percentual),
                    )
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(rgb(tema.suave))
                            .child(detalhe),
                    ),
            )
            .into_any_element()
    }

    fn tela_conectar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let tema = self.tema();
        let cartao = self.cartao(vec![
            self.texto_forte(self.t(Chave::ConectarTitulo), 19.0),
            self.texto_suave(self.t(Chave::ConectarDescricao), 13.0),
            self.campo(
                cx,
                Campo::Local,
                self.t(Chave::EnderecoLocal),
                "192.168.1.10",
                false,
            ),
            self.campo(
                cx,
                Campo::Tailscale,
                self.t(Chave::EnderecoTailscale),
                self.t(Chave::DicaTailscale),
                false,
            ),
            self.campo(
                cx,
                Campo::Usuario,
                self.t(Chave::Usuario),
                self.t(Chave::DicaUsuario),
                false,
            ),
            self.campo(
                cx,
                Campo::Senha,
                self.t(Chave::Senha),
                self.t(Chave::DicaSenha),
                true,
            ),
            self.interruptor(
                cx,
                "lembrar",
                self.t(Chave::GuardarSenha),
                self.lembrar_senha,
            ),
            div()
                .flex()
                .flex_wrap()
                .gap(px(10.0))
                .child(self.botao(
                    cx,
                    "entrar".into(),
                    self.t(Chave::Entrar),
                    true,
                    Acao::Entrar,
                    self.ocupado,
                ))
                .child(self.botao(
                    cx,
                    "procurar-rede".into(),
                    self.t(Chave::ProcurarRede),
                    false,
                    Acao::ProcurarRede,
                    self.ocupado,
                ))
                .child(self.botao(
                    cx,
                    "exemplo".into(),
                    self.t(Chave::VerExemplo),
                    false,
                    Acao::Exemplo,
                    self.ocupado,
                ))
                .into_any_element(),
        ]);
        let _ = tema;
        div()
            .w_full()
            .flex()
            .justify_center()
            .child(
                div()
                    .w(px(600.0))
                    .child(self.entrada("conectar", 0, 850, cartao)),
            )
            .into_any_element()
    }

    fn tela_painel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let tema = self.tema();
        let Some(dash) = self.dashboard.as_ref() else {
            return self.entrada(
                "painel-carregando",
                0,
                700,
                self.cartao(vec![self.texto_suave(self.t(Chave::CarregandoPainel), 14.0)]),
            );
        };
        let cpu = texto_numero(dash, "cpu_percent").map(|v| v as f32);
        let mem_usado = texto_numero(dash, "mem_used_bytes");
        let mem_total = texto_numero(dash, "mem_total_bytes");
        let mem_pct = match (mem_usado, mem_total) {
            (Some(u), Some(t)) if t > 0.0 => Some((u / t * 100.0) as f32),
            _ => None,
        };
        let temp = texto_numero(dash, "temp_celsius").map(|v| v as f32);
        let down = texto_numero(dash, "net_down_bps").unwrap_or(0.0) / 1_000_000.0;
        let up = texto_numero(dash, "net_up_bps").unwrap_or(0.0) / 1_000_000.0;
        // Anel central grande do armazenamento principal, com
        // a rede embaixo para não perder o dado que o quarto
        // medidor mostrava. Os três cartões são CPU, memória
        // e temperatura, nos dois modos com a mesma estrutura.
        let disks = dash["disks"].as_array().cloned().unwrap_or_default();
        let principal = disks.first();
        let usado_principal = principal.and_then(|d| texto_numero(d, "used_bytes"));
        let total_principal = principal.and_then(|d| texto_numero(d, "total_bytes"));
        let fracao_principal = match (usado_principal, total_principal) {
            (Some(u), Some(t)) if t > 0.0 => (u / t) as f32,
            _ => 0.0,
        };
        let cartao_anel = self.entrada(
            "painel-anel",
            0,
            700,
            self.cartao(vec![div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.0))
                .child(self.texto_forte(self.t(Chave::Armazenamento), 15.0))
                .child(self.anel_armazenamento(
                    fracao_principal,
                    if total_principal.is_some() {
                        format!("{:.0}%", fracao_principal * 100.0)
                    } else {
                        self.t(Chave::SemDados).into()
                    },
                    self.tf(
                        Chave::De,
                        &[
                            &gb(usado_principal, self.idioma()),
                            &gb(total_principal, self.idioma()),
                        ],
                    ),
                ))
                .child(self.texto_suave(
                    format!(
                        "{} {down:.0} Mb/s · {}",
                        self.t(Chave::Rede),
                        self.tf(Chave::Sobe, &[&format!("{up:.0}")])
                    ),
                    12.0,
                ))
                .into_any_element()]),
        );
        let medidores = div()
            .flex()
            .gap(px(11.0))
            .child(self.medidor(
                0,
                self.t(Chave::Cpu),
                cpu,
                "%",
                self.t(Chave::UsoAgora).into(),
                cpu.map(|v| v / 100.0),
            ))
            .child(self.medidor(
                1,
                self.t(Chave::Memoria),
                mem_pct,
                "%",
                self.tf(
                    Chave::De,
                    &[&gb(mem_usado, self.idioma()), &gb(mem_total, self.idioma())],
                ),
                mem_pct.map(|v| v / 100.0),
            ))
            .child(self.medidor(
                2,
                self.t(Chave::Temperatura),
                temp,
                "°C",
                if temp.is_some() {
                    self.t(Chave::Normal).into()
                } else {
                    self.t(Chave::SemSensor).into()
                },
                temp.map(|v| v / 100.0),
            ))
            .into_any_element();

        let rodando: Vec<(String, Option<String>)> = self
            .apps
            .iter()
            .filter(|a| a["running"] == true)
            .take(8)
            .map(|a| {
                (
                    a["title"].as_str().unwrap_or("App").to_string(),
                    a["web_url"].as_str().map(str::to_string),
                )
            })
            .collect();
        // Rodando agora em cápsulas, clicáveis quando o app
        // tem endereço web.
        let mut capsulas: Vec<AnyElement> = Vec::new();
        for (i, (titulo, url)) in rodando.iter().enumerate() {
            let url = url.clone();
            let capsula = div()
                .id(SharedString::from(format!("rodando-{i}")))
                .flex()
                .items_center()
                .gap(px(7.0))
                .rounded_full()
                .border_1()
                .border_color(if tema.vidro {
                    cor_alpha(0xffffff, if tema.escuro { 0x59 } else { 0xcc })
                } else {
                    rgb(tema.borda)
                })
                .bg(if tema.vidro {
                    degrade_alpha(
                        160.0,
                        0xffffff,
                        if tema.escuro { 0x2e } else { 0xa6 },
                        tema.ambar,
                        0x26,
                    )
                } else {
                    degrade(160.0, tema.cartao2, tema.cartao)
                })
                .shadow_md()
                .px(px(12.0))
                .py(px(7.0))
                .child(self.ponto_estado(true))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(tema.texto))
                        .child(truncar(titulo, 24)),
                );
            let capsula = match url {
                Some(url) => capsula
                    .cursor_pointer()
                    .hover(|s| s.border_color(rgb(tema.ambar)).shadow_lg())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.executar(Acao::AbrirUrl(url.clone()), cx)
                    }))
                    .into_any_element(),
                None => capsula.into_any_element(),
            };
            capsulas.push(self.entrada("painel-app", i as u64, 900 + i as u64 * 110, {
                let mut d = div();
                d = d.child(capsula);
                d
            }));
        }
        let mut linhas: Vec<AnyElement> = vec![self.texto_forte(self.t(Chave::RodandoAgora), 15.0)];
        if rodando.is_empty() {
            linhas.push(self.texto_suave(self.t(Chave::NenhumAppRodando), 13.0));
        } else {
            linhas.push(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.0))
                    .children(capsulas)
                    .into_any_element(),
            );
        }
        let cartao_apps = self.entrada(
            "painel-apps",
            0,
            1250,
            div().flex_1().min_w_0().child(self.cartao(linhas)),
        );

        let mut disco_filhos: Vec<AnyElement> = vec![
            self.texto_forte(self.t(Chave::Armazenamento), 15.0),
            self.texto_suave(
                if disks.is_empty() {
                    self.t(Chave::SemDadosDisco).to_string()
                } else {
                    disks
                        .first()
                        .and_then(|d| d["health"].as_str())
                        .map(|h| self.tf(Chave::Saude, &[h]))
                        .unwrap_or_else(|| self.t(Chave::ArmazenamentoServidor).into())
                },
                12.0,
            ),
        ];
        for (indice_disco, disk) in disks.iter().enumerate() {
            let usado = texto_numero(disk, "used_bytes");
            let total = texto_numero(disk, "total_bytes");
            let fracao = match (usado, total) {
                (Some(u), Some(t)) if t > 0.0 => (u / t) as f32,
                _ => 0.0,
            };
            disco_filhos.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(self.texto_forte(
                        self.tf(
                            Chave::DiscoUso,
                            &[
                                &{
                                    let nome =
                                        disk["name"].as_str().unwrap_or(self.t(Chave::Disco));
                                    if self.demo {
                                        traduzir_nome_exemplo(self.idioma(), nome)
                                            .unwrap_or(nome)
                                            .to_string()
                                    } else {
                                        nome.to_string()
                                    }
                                },
                                &gb(usado, self.idioma()),
                                &gb(total, self.idioma()),
                            ],
                        ),
                        13.0,
                    ))
                    .child(self.barra_animada(50 + indice_disco as u64, fracao, 9.0))
                    .into_any_element(),
            );
        }
        let cartao_disco = self.entrada(
            "painel-disco",
            0,
            1400,
            div().flex_1().min_w_0().child(
                div()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .bg(if tema.vidro {
                        degrade_alpha(
                            140.0,
                            0xffffff,
                            if tema.escuro { 0x2e } else { 0xa6 },
                            tema.azul,
                            0x26,
                        )
                    } else {
                        degrade(140.0, tema.azul_claro, tema.cartao)
                    })
                    .border_1()
                    .border_color(if tema.vidro {
                        cor_alpha(0xffffff, if tema.escuro { 0x59 } else { 0xcc })
                    } else {
                        rgb(tema.borda)
                    })
                    .rounded(px(16.0))
                    .shadow_lg()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .relative()
                    .hover(|s| s.border_color(rgb(tema.borda_hover)).shadow_xl())
                    .children(disco_filhos),
            ),
        );

        let mut filhos: Vec<AnyElement> = vec![
            cartao_anel,
            medidores,
            div()
                .flex()
                .gap(px(11.0))
                .child(cartao_apps)
                .child(cartao_disco)
                .into_any_element(),
            div()
                .flex()
                .flex_wrap()
                .gap(px(10.0))
                .child(self.botao(
                    cx,
                    "atualizar-painel".into(),
                    self.t(Chave::Atualizar),
                    true,
                    Acao::AtualizarPainel,
                    self.ocupado,
                ))
                .child(self.botao(
                    cx,
                    "reiniciar-servidor".into(),
                    self.t(Chave::ReiniciarServidor),
                    false,
                    Acao::Energia("restart".into()),
                    false,
                ))
                .child(self.botao(
                    cx,
                    "desligar-servidor".into(),
                    self.t(Chave::DesligarServidor),
                    false,
                    Acao::Energia("shutdown".into()),
                    false,
                ))
                .into_any_element(),
        ];
        if let Some(acao) = self.confirmar_energia.clone() {
            filhos.push(self.entrada(
                "confirmar-energia",
                0,
                600,
                self.cartao(vec![
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(self.texto_forte(
                                    if acao == "restart" {
                                        self.t(Chave::ConfirmarReiniciar)
                                    } else {
                                        self.t(Chave::ConfirmarDesligar)
                                    },
                                    14.0,
                                )),
                        )
                        .child(self.botao_pequeno(
                            cx,
                            "confirmar-energia-fechar".into(),
                            format!("× {}", self.t(Chave::Fechar)),
                            false,
                            Acao::CancelarEnergia,
                        ))
                        .into_any_element(),
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(10.0))
                        .child(self.botao(
                            cx,
                            "confirmar-energia-sim".into(),
                            self.t(Chave::Confirmar),
                            true,
                            Acao::ConfirmarEnergia,
                            false,
                        ))
                        .child(self.botao(
                            cx,
                            "confirmar-energia-nao".into(),
                            self.t(Chave::Cancelar),
                            false,
                            Acao::CancelarEnergia,
                            false,
                        ))
                        .into_any_element(),
                ]),
            ));
        }
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .children(filhos)
            .into_any_element()
    }

    fn tela_apps(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let tema = self.tema();
        let apps = self.apps.clone();
        let mut filhos: Vec<AnyElement> = Vec::new();
        if apps.is_empty() {
            filhos.push(self.entrada(
                "apps-vazio",
                0,
                700,
                self.cartao(vec![
                    self.texto_suave(self.t(Chave::NenhumAppCarregado), 14.0),
                ]),
            ));
        } else {
            let mut linhas: Vec<AnyElement> = Vec::new();
            for (i, app) in apps.iter().enumerate() {
                let id = app["id"].as_str().unwrap_or("").to_string();
                let titulo = app["title"].as_str().unwrap_or(&id).to_string();
                let rodando = app["running"] == true;
                let icone = self.icone_app(app, &titulo, 42.0);
                let mut linha = div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .rounded(px(12.0))
                    .px(px(9.0))
                    .py(px(9.0))
                    .hover(|s| s.bg(rgb(tema.hover)).shadow_md())
                    .child(icone)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .child(self.texto_forte(truncar(&titulo, 34), 15.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.0))
                                    .child(self.ponto_estado(rodando))
                                    .child(self.texto_suave(
                                        if rodando {
                                            self.t(Chave::Ligado)
                                        } else {
                                            self.t(Chave::Desligado)
                                        },
                                        12.0,
                                    )),
                            ),
                    )
                    .child(self.botao_pequeno(
                        cx,
                        SharedString::from(format!("app-ligar-{i}")),
                        if rodando {
                            self.t(Chave::Desligar)
                        } else {
                            self.t(Chave::Ligar)
                        },
                        true,
                        Acao::AppStatus {
                            id: id.clone(),
                            acao: if rodando { "stop" } else { "start" }.into(),
                        },
                    ))
                    .child(self.botao_pequeno(
                        cx,
                        SharedString::from(format!("app-reiniciar-{i}")),
                        self.t(Chave::Reiniciar),
                        false,
                        Acao::AppStatus {
                            id: id.clone(),
                            acao: "restart".into(),
                        },
                    ))
                    .child(self.botao_pequeno(
                        cx,
                        SharedString::from(format!("app-logs-{i}")),
                        self.t(Chave::Logs),
                        false,
                        Acao::AppLogs(id),
                    ));
                if i + 1 < apps.len() {
                    linha = linha.border_b_1().border_color(rgb(tema.borda));
                }
                linhas.push(self.entrada("app-linha", i as u64, 650 + i as u64 * 90, linha));
            }
            filhos.push(self.entrada("apps-cartao", 0, 800, self.cartao(linhas)));
        }
        if !self.logs.is_empty() {
            filhos.push(
                div()
                    .w_full()
                    .flex()
                    .justify_end()
                    .child(self.botao_pequeno(
                        cx,
                        "apps-logs-fechar".into(),
                        format!("× {}", self.t(Chave::Fechar)),
                        false,
                        Acao::FecharLogs,
                    ))
                    .into_any_element(),
            );
            filhos.push(
                self.entrada(
                    "apps-logs",
                    0,
                    700,
                    div()
                        .w_full()
                        .bg(rgb(0x0a1218))
                        .border_1()
                        .border_color(rgb(tema.borda))
                        .rounded(px(14.0))
                        .shadow_lg()
                        .p(px(13.0))
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_normal()
                        .text_size(px(11.0))
                        .text_color(rgb(0xb7e4c7))
                        .child({
                            let total = self.logs.chars().count();
                            if total > 4000 {
                                format!(
                                    "...{}",
                                    self.logs.chars().skip(total - 4000).collect::<String>()
                                )
                            } else {
                                self.logs.clone()
                            }
                        }),
                ),
            );
        }
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .children(filhos)
            .into_any_element()
    }
}

impl Farol {
    fn tela_arquivos(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let tema = self.tema();
        let raizes = self.raizes.clone();
        let mut filhos: Vec<AnyElement> = Vec::new();

        if raizes.is_empty() {
            filhos.push(self.entrada(
                "raizes-carregando",
                0,
                700,
                self.cartao(vec![
                    self.texto_suave(self.t(Chave::CarregandoDiscos), 14.0),
                ]),
            ));
        } else {
            let mut fileiras: Vec<AnyElement> = Vec::new();
            for (f, fileira) in raizes.chunks(2).enumerate() {
                let mut cartoes: Vec<AnyElement> = Vec::new();
                for (c, raiz) in fileira.iter().enumerate() {
                    let indice = (f * 2 + c) as u64;
                    let nome_bruto = raiz["name"].as_str().unwrap_or(self.t(Chave::Pasta));
                    let nome = if self.demo {
                        traduzir_nome_exemplo(self.idioma(), nome_bruto)
                            .unwrap_or(nome_bruto)
                            .to_string()
                    } else {
                        nome_bruto.to_string()
                    };
                    let caminho = raiz["path"].as_str().unwrap_or("/DATA").to_string();
                    let disco = raiz["kind"] == "disk";
                    let usado = raiz["used_bytes"].as_f64();
                    let total = raiz["total_bytes"].as_f64();
                    let selecionado = self.caminho.starts_with(&caminho);
                    let detalhe = if disco && usado.is_some() && total.is_some() {
                        self.tf(
                            Chave::De,
                            &[&gb(usado, self.idioma()), &gb(total, self.idioma())],
                        )
                    } else {
                        caminho.clone()
                    };
                    let mut conteudo: Vec<AnyElement> = vec![div()
                        .flex()
                        .items_center()
                        .gap(px(11.0))
                        .child(
                            div()
                                .flex_none()
                                .w(px(42.0))
                                .h(px(42.0))
                                .rounded(px(12.0))
                                .bg(degrade(
                                    140.0,
                                    if disco { tema.azul } else { tema.verde },
                                    0x123a52,
                                ))
                                .shadow_md()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(19.0))
                                .font_weight(FontWeight::EXTRA_BOLD)
                                .text_color(rgb(0xffffff))
                                .child(if disco { "▣" } else { "▤" }),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(self.texto_forte(truncar(&nome, 26), 15.0))
                                .child(self.texto_suave(truncar(&detalhe, 34), 12.0)),
                        )
                        .into_any_element()];
                    if disco {
                        if let (Some(u), Some(t)) = (usado, total) {
                            if t > 0.0 {
                                conteudo.push(self.barra_animada(indice, (u / t) as f32, 7.0));
                            }
                        }
                    }
                    let cartao = div()
                        .id(SharedString::from(format!("raiz-{indice}")))
                        .w_full()
                        .min_w_0()
                        .overflow_hidden()
                        .h(px(80.0))
                        .bg(degrade(160.0, tema.cartao2, tema.cartao))
                        .border_1()
                        .border_color(rgb(if selecionado { tema.azul } else { tema.borda }))
                        .rounded(px(15.0))
                        .shadow_lg()
                        .p(px(14.0))
                        .flex()
                        .flex_col()
                        .gap(px(9.0))
                        .hover(|s| {
                            s.bg(degrade(160.0, tema.hover, tema.cartao))
                                .border_color(rgb(tema.borda_hover))
                                .shadow_xl()
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.executar(Acao::Raiz(caminho.clone()), cx)
                        }))
                        .children(conteudo);
                    cartoes.push(self.entrada(
                        "raiz",
                        indice,
                        650 + indice * 100,
                        div().flex_1().min_w_0().child(cartao),
                    ));
                }
                if cartoes.len() == 1 {
                    cartoes.push(div().flex_1().min_w_0().into_any_element());
                }
                fileiras.push(
                    div()
                        .w_full()
                        .min_w_0()
                        .flex()
                        .gap(px(11.0))
                        .children(cartoes)
                        .into_any_element(),
                );
            }
            filhos.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(11.0))
                    .children(fileiras)
                    .into_any_element(),
            );
        }

        let mut smb: Vec<AnyElement> = vec![
            self.texto_forte(self.t(Chave::DiscoWindowsSmb), 16.0),
            self.texto_suave(self.t(Chave::SmbDescricao), 13.0),
        ];
        match self.smb_mapeado.clone() {
            Some(letra) => {
                smb.push(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .min_w_0()
                                .text_size(px(14.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(tema.verde))
                                .child(
                                    self.tf(Chave::MapeadoComo, &[&letra, &self.smb_share.clone()]),
                                ),
                        )
                        .child(self.botao(
                            cx,
                            "smb-abrir".into(),
                            self.t(Chave::AbrirExplorer),
                            true,
                            Acao::AbrirExplorer,
                            false,
                        ))
                        .child(self.botao(
                            cx,
                            "smb-desmapear".into(),
                            self.t(Chave::Desmapear),
                            false,
                            Acao::Smb("desmapear".into()),
                            false,
                        ))
                        .into_any_element(),
                );
            }
            None => {
                smb.push(
                    div()
                        .flex()
                        .child(self.botao(
                            cx,
                            "smb-facil".into(),
                            self.t(Chave::MapearAbrir),
                            true,
                            Acao::SmbFacil,
                            false,
                        ))
                        .into_any_element(),
                );
            }
        }
        if !self.smb_status.is_empty() {
            smb.push(self.texto_suave(self.smb_status.clone(), 13.0));
        }
        smb.push(
            div()
                .flex()
                .child(self.botao_pequeno(
                    cx,
                    "smb-avancado".into(),
                    if self.smb_avancado {
                        self.t(Chave::EsconderOpcoes)
                    } else {
                        self.t(Chave::OpcoesAvancadas)
                    },
                    false,
                    Acao::SmbAvancado,
                ))
                .into_any_element(),
        );
        if self.smb_avancado {
            smb.push(self.campo(
                cx,
                Campo::SmbShare,
                self.t(Chave::Compartilhamento),
                "ZimaOS-HD",
                false,
            ));
            smb.push(self.campo(cx, Campo::SmbLetra, self.t(Chave::LetraDisco), "Z", false));
            smb.push(self.campo(
                cx,
                Campo::SmbUsuario,
                self.t(Chave::UsuarioSmb),
                self.t(Chave::DicaUsuario),
                false,
            ));
            smb.push(self.campo(
                cx,
                Campo::SmbSenha,
                self.t(Chave::SenhaSmb),
                self.t(Chave::DicaSenha),
                true,
            ));
            smb.push(self.interruptor(
                cx,
                "smb_persistente",
                self.t(Chave::ReconectarWindows),
                self.smb_persistent,
            ));
            smb.push(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(10.0))
                    .child(self.botao(
                        cx,
                        "smb-mapear-opcoes".into(),
                        self.t(Chave::MapearOpcoes),
                        false,
                        Acao::Smb("mapear".into()),
                        false,
                    ))
                    .child(self.botao(
                        cx,
                        "smb-estado".into(),
                        self.t(Chave::VerEstado),
                        false,
                        Acao::Smb("estado".into()),
                        false,
                    ))
                    .into_any_element(),
            );
        }
        filhos.push(self.entrada("arquivos-smb", 0, 950, self.cartao(smb)));

        let arquivos = self.arquivos.clone();
        let mut lista: Vec<AnyElement> = vec![
            div()
                .flex()
                .items_end()
                .gap(px(10.0))
                .child(div().flex_1().min_w_0().child(self.campo(
                    cx,
                    Campo::Caminho,
                    self.t(Chave::Pasta),
                    "/DATA",
                    false,
                )))
                .child(self.botao(
                    cx,
                    "pasta-abrir".into(),
                    self.t(Chave::Abrir),
                    false,
                    Acao::Raiz(self.caminho.clone()),
                    false,
                ))
                .child(self.botao(
                    cx,
                    "pasta-voltar".into(),
                    self.t(Chave::Voltar),
                    false,
                    Acao::VoltarPasta,
                    false,
                ))
                .into_any_element(),
            self.texto_suave(self.t(Chave::BaixarDescricao), 13.0),
            div()
                .flex()
                .items_end()
                .gap(px(10.0))
                .child(div().flex_1().min_w_0().child(self.campo(
                    cx,
                    Campo::Upload,
                    self.t(Chave::EnviarArquivoPc),
                    self.t(Chave::DicaCaminhoArquivo),
                    false,
                )))
                .child(self.botao(
                    cx,
                    "escolher-arquivo".into(),
                    self.t(Chave::EscolherArquivo),
                    false,
                    Acao::EscolherArquivo,
                    false,
                ))
                .child(self.botao(
                    cx,
                    "enviar-arquivo".into(),
                    self.t(Chave::Enviar),
                    true,
                    Acao::EnviarArquivo,
                    self.ocupado,
                ))
                .into_any_element(),
        ];
        if arquivos.is_empty() {
            lista.push(self.texto_suave(self.t(Chave::PastaVazia), 14.0));
        }
        for (i, item) in arquivos.iter().enumerate() {
            let nome_bruto = item["name"].as_str().unwrap_or("");
            let nome = if self.demo {
                traduzir_nome_exemplo(self.idioma(), nome_bruto)
                    .unwrap_or(nome_bruto)
                    .to_string()
            } else {
                nome_bruto.to_string()
            };
            let pasta = item["is_dir"] == true;
            let caminho = item["path"].as_str().unwrap_or("").to_string();
            let mut linha = div()
                .w_full()
                .flex()
                .items_center()
                .gap(px(11.0))
                .rounded(px(11.0))
                .px(px(8.0))
                .py(px(7.0))
                .hover(|s| s.bg(rgb(tema.hover)).shadow_md())
                .child(
                    div()
                        .flex_none()
                        .w(px(36.0))
                        .h(px(36.0))
                        .rounded(px(10.0))
                        .bg(degrade(
                            140.0,
                            if pasta { tema.verde } else { tema.suave },
                            0x123a52,
                        ))
                        .shadow_md()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(16.0))
                        .text_color(rgb(0xffffff))
                        .child(if pasta { "▤" } else { "▦" }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(self.texto_forte(truncar(&nome, 42), 14.0))
                        .child(self.texto_suave(
                            if pasta {
                                self.t(Chave::PastaTipo).to_string()
                            } else {
                                gb(texto_numero(item, "size_bytes"), self.idioma())
                            },
                            12.0,
                        )),
                );
            if pasta {
                linha = linha.child(self.botao_pequeno(
                    cx,
                    SharedString::from(format!("arquivo-abrir-{i}")),
                    self.t(Chave::Abrir),
                    false,
                    Acao::AbrirPasta(caminho),
                ));
            } else {
                linha = linha.child(self.botao_pequeno(
                    cx,
                    SharedString::from(format!("arquivo-baixar-{i}")),
                    self.t(Chave::Baixar),
                    false,
                    Acao::BaixarArquivo(caminho),
                ));
            }
            if i + 1 < arquivos.len() {
                linha = linha.border_b_1().border_color(rgb(tema.borda));
            }
            lista.push(self.entrada("arquivo-linha", i as u64, 700 + i as u64 * 60, linha));
        }
        filhos.push(self.entrada("arquivos-lista", 0, 1100, self.cartao(lista)));

        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .children(filhos)
            .into_any_element()
    }

    fn tela_atalhos(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let tema = self.tema();
        let apps = self.apps.clone();
        let mut linhas: Vec<AnyElement> = Vec::new();
        for (i, (id, nome, detalhe)) in [
            ("jellyfin", "Jellyfin", Chave::FilmesSeries),
            ("qbittorrent", "qBittorrent", Chave::Downloads),
            ("domus", "Domus", Chave::CasaInteligente),
        ]
        .iter()
        .enumerate()
        {
            let app = apps.iter().find(|a| a["id"].as_str() == Some(id));
            let url = app.and_then(|a| a["web_url"].as_str()).map(str::to_string);
            let icone = match app {
                Some(app) => self.icone_app(app, nome, 44.0),
                None => div()
                    .w(px(44.0))
                    .h(px(44.0))
                    .rounded(px(12.0))
                    .bg(degrade(140.0, tema.azul, 0x123a52))
                    .shadow_md()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(19.0))
                    .font_weight(FontWeight::EXTRA_BOLD)
                    .text_color(rgb(0xffffff))
                    .child(nome.chars().next().unwrap_or('A').to_string())
                    .into_any_element(),
            };
            let mut linha = div()
                .w_full()
                .flex()
                .items_center()
                .gap(px(13.0))
                .rounded(px(13.0))
                .px(px(10.0))
                .py(px(11.0))
                .hover(|s| s.bg(rgb(tema.hover)).shadow_md())
                .child(icone)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(self.texto_forte(*nome, 16.0))
                        .child(self.texto_suave(
                            if url.is_some() {
                                self.t(*detalhe).to_string()
                            } else {
                                self.tf(Chave::EnderecoNaoDescoberto, &[self.t(*detalhe)])
                            },
                            13.0,
                        )),
                );
            if let Some(url) = url {
                linha = linha.child(self.botao(
                    cx,
                    SharedString::from(format!("atalho-{id}")),
                    self.t(Chave::Abrir),
                    true,
                    Acao::AbrirUrl(url),
                    false,
                ));
            }
            if i < 2 {
                linha = linha.border_b_1().border_color(rgb(tema.borda));
            }
            linhas.push(self.entrada("atalho-linha", i as u64, 700 + i as u64 * 130, linha));
        }
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(self.entrada("atalhos-cartao", 0, 850, self.cartao(linhas)))
            .child(self.entrada(
                "atalhos-explicacao",
                0,
                1050,
                self.cartao(vec![
                    self.texto_forte(self.t(Chave::PorqueAtalhos), 16.0),
                    self.texto_suave(self.t(Chave::AtalhosDescricao), 13.0),
                ]),
            ))
            .into_any_element()
    }

    fn tela_ajustes(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let tema = self.tema();
        let opcoes_idioma = [
            (PreferenciaIdioma::Sistema, Chave::IdiomaSistema),
            (PreferenciaIdioma::Pt, Chave::IdiomaPortugues),
            (PreferenciaIdioma::En, Chave::IdiomaEnglish),
            (PreferenciaIdioma::Es, Chave::IdiomaEspanol),
        ];
        let mut botoes_idioma: Vec<AnyElement> = Vec::new();
        for (indice, (preferencia, chave)) in opcoes_idioma.into_iter().enumerate() {
            botoes_idioma.push(self.botao_pequeno(
                cx,
                SharedString::from(format!("idioma-{indice}")),
                self.t(chave),
                preferencia == self.idioma_preferencia,
                Acao::Idioma(preferencia),
            ));
        }
        let seletor_idioma = div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .rounded(px(12.0))
            .px(px(10.0))
            .py(px(9.0))
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(rgb(tema.texto))
                    .child(self.t(Chave::IdiomaRotulo)),
            )
            .child(div().flex().gap(px(7.0)).children(botoes_idioma))
            .into_any_element();
        let seletor_modo = div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .rounded(px(12.0))
            .px(px(10.0))
            .py(px(9.0))
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(rgb(tema.texto))
                    .child(self.t(Chave::Aparencia)),
            )
            .child(
                div()
                    .flex()
                    .gap(px(7.0))
                    .child(self.botao_pequeno(
                        cx,
                        "modo-solido".into(),
                        self.t(Chave::ModoSolido),
                        self.modo_ui == ModoUi::Solido,
                        Acao::ModoUi(ModoUi::Solido),
                    ))
                    .child(self.botao_pequeno(
                        cx,
                        "modo-vidro".into(),
                        self.t(Chave::ModoVidro),
                        self.modo_ui == ModoUi::Vidro,
                        Acao::ModoUi(ModoUi::Vidro),
                    )),
            )
            .into_any_element();
        let mut geral: Vec<AnyElement> = vec![
            seletor_idioma,
            seletor_modo,
            self.interruptor(cx, "escuro", self.t(Chave::TemaEscuro), self.escuro),
            self.interruptor(
                cx,
                "bandeja",
                self.t(Chave::FecharBandeja),
                self.fechar_para_bandeja,
            ),
            self.interruptor(
                cx,
                "reconectar",
                self.t(Chave::ReconectarAutomatico),
                self.reconectar,
            ),
            self.interruptor(
                cx,
                "iniciar",
                self.t(Chave::IniciarWindows),
                self.iniciar_com_windows,
            ),
            div()
                .flex()
                .flex_wrap()
                .gap(px(10.0))
                .child(self.botao(
                    cx,
                    "procurar-atualizacao".into(),
                    self.t(Chave::ProcurarAtualizacao),
                    false,
                    Acao::ProcurarAtualizacao,
                    self.ocupado,
                ))
                .child(self.botao(
                    cx,
                    "sair-conta".into(),
                    self.t(Chave::SairConta),
                    false,
                    Acao::SairConta,
                    false,
                ))
                .into_any_element(),
        ];
        if !self.atualizacao_url.is_empty() {
            geral.push(self.texto_forte(
                self.tf(
                    Chave::VersaoNovaDisponivel,
                    &[&self.atualizacao_versao.clone()],
                ),
                14.0,
            ));
            geral.push(
                div()
                    .flex()
                    .child(self.botao(
                        cx,
                        "baixar-instalador".into(),
                        if self.baixando_atualizacao {
                            self.t(Chave::BaixandoInstaladorBotao)
                        } else if self.atualizacao_falhou {
                            self.t(Chave::TentarBaixarDeNovo)
                        } else {
                            self.t(Chave::BaixarInstalador)
                        },
                        true,
                        Acao::BaixarInstalador,
                        self.baixando_atualizacao,
                    ))
                    .into_any_element(),
            );
            if let Some(pct) = self.progresso_atualizacao {
                geral.push(self.barra_animada(90, pct as f32 / 100.0, 8.0));
                geral.push(
                    self.texto_suave(self.tf(Chave::BaixandoProgresso, &[&pct.to_string()]), 12.0),
                );
            }
            geral.push(self.texto_suave(self.t(Chave::InstaladorDescricao), 12.0));
        }
        geral.push(self.texto_suave(self.tf(Chave::VersaoInfo, &[farol_core::VERSION]), 12.0));
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(self.entrada("ajustes-geral", 0, 800, self.cartao(geral)))
            .child(self.entrada(
                "ajustes-kofi",
                0,
                1000,
                self.cartao(vec![
                    self.texto_forte(self.t(Chave::Apoie), 16.0),
                    self.texto_suave(self.t(Chave::ApoieDescricao), 13.0),
                    div()
                        .flex()
                        .child(self.botao(
                            cx,
                            "kofi".into(),
                            self.t(Chave::ApoiarKofi),
                            true,
                            Acao::Kofi,
                            false,
                        ))
                        .into_any_element(),
                ]),
            ))
            .into_any_element()
    }

    fn item_menu(&self, cx: &mut Context<Self>, tela: Tela, rotulo: &'static str) -> AnyElement {
        let tema = self.tema();
        let ativo = self.tela == tela;
        // Cápsula nos dois modos, de vidro no liquid glass.
        let base = div()
            .id(SharedString::from(format!("menu-{}", tela.indice())))
            .w_full()
            .rounded_full()
            .px(px(14.0))
            .py(px(9.0))
            .text_size(px(14.0))
            .child(rotulo);
        let estilizado = if ativo {
            base.bg(if tema.vidro {
                degrade_alpha(90.0, tema.ambar, 0x59, tema.azul, 0x59)
            } else {
                degrade(90.0, tema.azul_claro, tema.cartao)
            })
            .border_1()
            .border_color(if tema.vidro {
                cor_alpha(0xffffff, if tema.escuro { 0x80 } else { 0xd9 })
            } else {
                rgb(tema.borda)
            })
            .shadow_md()
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(tema.texto))
        } else {
            base.text_color(rgb(tema.suave)).hover(|s| {
                s.bg(rgb(tema.hover))
                    .text_color(rgb(tema.texto))
                    .shadow_md()
            })
        };
        if self.conectado || tela == Tela::Ajustes {
            estilizado
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.executar(Acao::Navegar(tela), cx)))
                .into_any_element()
        } else {
            estilizado.opacity(0.45).into_any_element()
        }
    }
}

impl Render for Farol {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tema = self.tema();
        let (titulo, subtitulo): (String, String) = match self.tela {
            Tela::Conectar => ("Farol".into(), self.t(Chave::ClienteIndependente).into()),
            Tela::Painel => (
                // Título com sentido: nome real do servidor
                // quando informado, Painel quando não.
                // Sem saudação por horário.
                self.nome_servidor()
                    .unwrap_or_else(|| self.t(Chave::Painel).into()),
                if self.demo {
                    self.t(Chave::DadosExemplo).into()
                } else {
                    self.t(Chave::TudoSaudavel).into()
                },
            ),
            Tela::Apps => (
                self.t(Chave::Apps).into(),
                self.t(Chave::AppsSubtitulo).into(),
            ),
            Tela::Arquivos => (
                self.t(Chave::Arquivos).into(),
                self.t(Chave::ArquivosSubtitulo).into(),
            ),
            Tela::Atalhos => (
                self.t(Chave::Atalhos).into(),
                self.t(Chave::AtalhosSubtitulo).into(),
            ),
            Tela::Ajustes => (
                self.t(Chave::Ajustes).into(),
                self.t(Chave::AjustesSubtitulo).into(),
            ),
        };
        let conteudo = match self.tela {
            Tela::Conectar => self.tela_conectar(cx),
            Tela::Painel => self.tela_painel(cx),
            Tela::Apps => self.tela_apps(cx),
            Tela::Arquivos => self.tela_arquivos(cx),
            Tela::Atalhos => self.tela_atalhos(cx),
            Tela::Ajustes => self.tela_ajustes(cx),
        };
        let conteudo_animado = self.entrada(
            "troca-tela",
            0,
            260,
            div().w_full().min_w_0().child(conteudo),
        );

        let mut cabecalho = div().flex().items_center().justify_between().child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(24.0))
                        .font_weight(FontWeight::EXTRA_BOLD)
                        .text_color(rgb(tema.texto))
                        .child(titulo),
                )
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(rgb(tema.suave))
                        .child(subtitulo),
                ),
        );
        if self.conectado {
            cabecalho = cabecalho.child(
                div()
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(tema.verde))
                    .bg(rgb(tema.verde_fundo))
                    .shadow_lg()
                    .px(px(12.0))
                    .py(px(6.0))
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .child(
                        self.pulso_animado(
                            div()
                                .w(px(8.0))
                                .h(px(8.0))
                                .rounded_full()
                                .bg(rgb(tema.verde)),
                            "selo-pulso",
                            1600,
                            0.35,
                            0.65,
                        ),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(tema.verde))
                            .child(self.t(Chave::Online)),
                    ),
            );
        }

        let mut principal: Vec<AnyElement> = vec![cabecalho.into_any_element()];
        if !self.aviso.is_empty() {
            principal.push(
                self.entrada(
                    "aviso",
                    0,
                    550,
                    div()
                        .w_full()
                        .min_w_0()
                        .whitespace_normal()
                        .bg(rgb(tema.verde_fundo))
                        .border_1()
                        .border_color(rgb(tema.verde))
                        .rounded(px(14.0))
                        .shadow_md()
                        .px(px(14.0))
                        .py(px(11.0))
                        .text_size(px(13.0))
                        .text_color(rgb(tema.texto))
                        .child(self.aviso.clone()),
                ),
            );
        }
        // Altura reservada sempre: a linha de ocupado aparecendo
        // e sumindo empurrava o conteúdo e tremia a troca de aba.
        {
            principal.push(
                div()
                    .h(px(18.0))
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .when(!self.ocupado, |el| el.opacity(0.0))
                    .child(
                        self.pulso_animado(
                            div()
                                .w(px(10.0))
                                .h(px(10.0))
                                .rounded_full()
                                .bg(rgb(tema.ambar)),
                            "ocupado-pulso",
                            900,
                            0.25,
                            0.75,
                        ),
                    )
                    .child(self.texto_suave(self.t(Chave::FalandoServidor), 12.0))
                    .into_any_element(),
            );
        }
        principal.push(
            div()
                .id("conteudo-rolagem")
                .w_full()
                .min_w_0()
                .flex_1()
                .min_h_0()
                .overflow_x_hidden()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .pr(px(10.0))
                .child(conteudo_animado)
                .into_any_element(),
        );

        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, evento, window, cx| this.tecla(evento, window, cx)))
            .on_drop(cx.listener(|this, caminhos: &ExternalPaths, _, cx| {
                if !this.conectado {
                    return;
                }
                this.tela = Tela::Arquivos;
                let idioma = this.idioma();
                for caminho in caminhos.paths() {
                    let caminho = caminho.clone();
                    let dir = this.caminho.clone();
                    let tx = this.msg_tx.clone();
                    std::thread::spawn(move || {
                        if caminho.is_dir() {
                            let _ = tx
                                .send(Mensagem::Texto(texto(idioma, Chave::PastaArrastada).into()));
                            return;
                        }
                        match std::fs::read(&caminho) {
                            Ok(bytes) => {
                                let nome = caminho
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| texto(idioma, Chave::Arquivo).into());
                                let _ =
                                    tx.send(Mensagem::Comando(json!({"cmd": "upload", "dir": dir,
                                        "filename": nome,
                                        "base64": farol_core::base64_encode(&bytes)})));
                            }
                            Err(e) => {
                                let _ = tx.send(Mensagem::Texto(formatar(
                                    idioma,
                                    Chave::NaoLeuArrastado,
                                    &[&e.to_string()],
                                )));
                            }
                        }
                    });
                }
                cx.notify();
            }))
            .flex()
            .size_full()
            .overflow_hidden()
            .bg(if tema.vidro {
                // Fundo desfocado simulado: degradê âmbar e
                // azul translúcido sobre o azul noite, com os
                // brilhos grandes atrás dos cartões de vidro.
                degrade_alpha(
                    150.0,
                    tema.ambar,
                    if tema.escuro { 0x73 } else { 0x8c },
                    tema.azul,
                    if tema.escuro { 0x99 } else { 0x73 },
                )
            } else {
                degrade(180.0, tema.fundo2, tema.fundo)
            })
            .font_family("Segoe UI")
            .child(
                div()
                    .w(px(176.0))
                    .h_full()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .p(px(16.0))
                    .bg(if tema.vidro {
                        degrade_alpha(
                            180.0,
                            0xffffff,
                            if tema.escuro { 0x26 } else { 0x80 },
                            tema.ambar,
                            0x1a,
                        )
                    } else {
                        degrade(180.0, tema.rail, tema.rail2)
                    })
                    .border_r_1()
                    .border_color(if tema.vidro {
                        cor_alpha(0xffffff, if tema.escuro { 0x40 } else { 0x99 })
                    } else {
                        rgb(tema.borda)
                    })
                    .shadow_xl()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .mb(px(18.0))
                            .child(
                                div()
                                    .p(px(2.0))
                                    .rounded(px(13.0))
                                    .bg(degrade(135.0, tema.amarelo, tema.azul))
                                    .shadow_lg()
                                    .child(
                                        img(self.logo.clone())
                                            .w(px(40.0))
                                            .h(px(40.0))
                                            .rounded(px(11.0)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_size(px(18.0))
                                            .font_weight(FontWeight::EXTRA_BOLD)
                                            .text_color(rgb(tema.texto))
                                            .child("Farol"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(rgb(tema.suave))
                                            .child("ZimaOS"),
                                    ),
                            ),
                    )
                    // Menu inteligente: desconectado só
                    // Ajustes aparece, conectado o menu
                    // inteiro volta.
                    .when(self.conectado, |el| {
                        el.child(self.item_menu(cx, Tela::Painel, self.t(Chave::Painel)))
                            .child(self.item_menu(cx, Tela::Apps, self.t(Chave::Apps)))
                            .child(self.item_menu(cx, Tela::Arquivos, self.t(Chave::Arquivos)))
                            .child(self.item_menu(cx, Tela::Atalhos, self.t(Chave::Atalhos)))
                    })
                    .child(self.item_menu(cx, Tela::Ajustes, self.t(Chave::Ajustes)))
                    .child(div().flex_1())
                    .child(
                        div()
                            .id("menu-tema")
                            .w_full()
                            .rounded(px(11.0))
                            .px(px(12.0))
                            .py(px(10.0))
                            .text_size(px(14.0))
                            .text_color(rgb(tema.suave))
                            .hover(|s| {
                                s.bg(rgb(tema.hover))
                                    .text_color(rgb(tema.texto))
                                    .shadow_md()
                            })
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.executar(Acao::Tema, cx)))
                            .child(if self.escuro {
                                self.t(Chave::TemaClaro)
                            } else {
                                self.t(Chave::TemaEscuro)
                            }),
                    )
                    .child(
                        div()
                            .mt(px(10.0))
                            .text_size(px(11.0))
                            .text_color(rgb(tema.suave))
                            .child(if self.conectado {
                                if self.demo {
                                    self.t(Chave::SeloExemplo)
                                } else {
                                    self.t(Chave::SeloOnline)
                                }
                            } else {
                                self.t(Chave::SeloDesconectado)
                            }),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_hidden()
                    .relative()
                    .child(
                        self.pulso_animado(
                            div()
                                .absolute()
                                .top(px(-150.0))
                                .right(px(-90.0))
                                .w(px(460.0))
                                .h(px(300.0))
                                .rounded_full()
                                .bg(if tema.vidro {
                                    cor_alpha(tema.ambar, 0x99)
                                } else {
                                    rgb(tema.brilho)
                                }),
                            "brilho-topo",
                            3600,
                            0.24,
                            0.30,
                        ),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom(px(-170.0))
                            .left(px(-70.0))
                            .w(px(380.0))
                            .h(px(260.0))
                            .rounded_full()
                            .bg(rgb(tema.brilho2))
                            .opacity(0.30),
                    )
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .p(px(20.0))
                            .children(principal),
                    ),
            )
    }
}

// Entrada de texto pelo sistema: acento de tecla morta,
// CapsLock, AltGr e IME chegam certos por aqui, coisa que o
// key_char sozinho quebrava no teclado ABNT2.
fn utf16_para_chars(texto: &str, pos_utf16: usize) -> usize {
    let mut acumulado = 0;
    for (i, c) in texto.chars().enumerate() {
        if acumulado >= pos_utf16 {
            return i;
        }
        acumulado += c.len_utf16();
    }
    texto.chars().count()
}

fn chars_para_utf16(texto: &str, pos_chars: usize) -> usize {
    texto.chars().take(pos_chars).map(|c| c.len_utf16()).sum()
}

impl Farol {
    fn substituir_no_campo(
        &mut self,
        range_utf16: Option<Range<usize>>,
        texto: &str,
        marcar: bool,
    ) {
        let Some(campo) = self.campo_ativo else {
            return;
        };
        let limpo: String = texto
            .chars()
            .filter(|c| *c != '\n' && *c != '\r' && !c.is_control())
            .collect();
        let (inicio, fim) = match range_utf16 {
            Some(range) => {
                let atual = self.valor_campo(campo).to_string();
                (
                    utf16_para_chars(&atual, range.start),
                    utf16_para_chars(&atual, range.end),
                )
            }
            None => self.marcado.unwrap_or((self.cursor, self.cursor)),
        };
        let total = self.valor_campo(campo).chars().count();
        let inicio = inicio.min(total);
        let fim = fim.min(total).max(inicio);
        let byte_inicio = byte_pos(self.valor_campo(campo), inicio);
        let byte_fim = byte_pos(self.valor_campo(campo), fim);
        self.valor_campo_mut(campo)
            .replace_range(byte_inicio..byte_fim, &limpo);
        let inseridos = limpo.chars().count();
        self.cursor = inicio + inseridos;
        self.marcado = if marcar && inseridos > 0 {
            Some((inicio, inicio + inseridos))
        } else {
            None
        };
    }
}

impl EntityInputHandler for Farol {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        _adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let campo = self.campo_ativo?;
        let atual = self.valor_campo(campo).to_string();
        let inicio = utf16_para_chars(&atual, range.start);
        let fim = utf16_para_chars(&atual, range.end);
        Some(atual.chars().skip(inicio).take(fim - inicio).collect())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let campo = self.campo_ativo?;
        let pos = chars_para_utf16(self.valor_campo(campo), self.cursor);
        Some(UTF16Selection {
            range: pos..pos,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        let campo = self.campo_ativo?;
        let (inicio, fim) = self.marcado?;
        let atual = self.valor_campo(campo);
        Some(chars_para_utf16(atual, inicio)..chars_para_utf16(atual, fim))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marcado = None;
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.substituir_no_campo(range, text, false);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        _new_selected_range: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.substituir_no_campo(range, new_text, true);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(element_bounds)
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

pub fn executar() {
    if restaurar_instancia_existente() {
        return;
    }
    criar_evento_mostrar();
    // Sem DirectComposition: com WS_EX_NOREDIRECTIONBITMAP a
    // superfície do GPUI nasce no tamanho padrão do Windows,
    // maior que a janela, e fica uma moldura transparente com
    // sombra atrás do Farol aberto, cortando o conteúdo na
    // direita. Foi a causa provada no GearFree, chave lida na
    // fonte do GPUI vendorizado em platform/windows. Com a
    // troca normal do HWND a superfície é exatamente a área
    // cliente, sem moldura em nenhum estado.
    std::env::set_var("GPUI_DISABLE_DIRECT_COMPOSITION", "1");
    // A configuração é lida antes de criar a janela para ela já
    // nascer sem aparecer e minimizar direto para a bandeja,
    // sem piscar na tela nem na barra de tarefas.
    // Só o argumento minimiza. Ligar o início com o Windows
    // não pode fazer a abertura manual nascer escondida, e o
    // atalho de inicialização já passa --minimized.
    let minimizado = std::env::args().any(|a| a == "--minimized");
    if !minimizado {
        PLACEMENT_PRONTO.store(true, Ordering::SeqCst);
    }

    Application::new().run(move |cx: &mut App| {
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(880.0), px(560.0)), cx);
        let janela = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Farol".into()),
                    ..Default::default()
                }),
                focus: !minimizado,
                show: !minimizado,
                is_resizable: false,
                is_minimizable: true,
                window_min_size: Some(size(px(880.0), px(560.0))),
                ..Default::default()
            },
            |window, cx| {
                let entidade = cx.new(|cx| Farol::novo(cx, minimizado));
                let (sair, fechar_bandeja, hwnd, deseja_visivel) = {
                    let farol = entidade.read(cx);
                    (
                        Arc::clone(&farol.sair_de_verdade),
                        Arc::clone(&farol.fechar_bandeja_flag),
                        Arc::clone(&farol.hwnd),
                        Arc::clone(&farol.deseja_visivel),
                    )
                };
                // Fechar no X vai para a bandeja de verdade:
                // cancela o fechamento, tira o botão da barra de
                // tarefas com o estilo de ferramenta e minimiza,
                // mantendo o loop de mensagens vivo para o menu
                // da bandeja responder. Sair pelo menu marca a
                // bandeira antes e fecha de verdade.
                window.on_window_should_close(cx, move |_window, _cx| {
                    if sair.load(Ordering::SeqCst) || !fechar_bandeja.load(Ordering::SeqCst) {
                        return true;
                    }
                    let hwnd = {
                        let atual = hwnd.load(Ordering::SeqCst);
                        if atual == 0 {
                            encontrar_janela()
                        } else {
                            atual
                        }
                    };
                    if hwnd == 0 {
                        // Sem janela localizada, melhor fechar do
                        // que deixar o X morto para sempre.
                        return true;
                    }
                    deseja_visivel.store(false, Ordering::SeqCst);
                    ajustar_barra_tarefas(hwnd, false);
                    esconder_janela(hwnd);
                    false
                });
                entidade.update(cx, |farol, _cx| {
                    farol.focus.focus(window);
                });
                entidade
            },
        );
        if let Ok(handle) = janela {
            let _ = handle.update(cx, |farol, window, cx| {
                let _ = farol.pulso(window, cx);
            });
            // Relógio da interface: respostas do núcleo, bandeja
            // e minimizar da abertura. O pulso só pede redesenho
            // quando algo mudou, então parado ele não treme a
            // tela nem gasta quadro à toa.
            cx.spawn(async move |cx| {
                let mut intervalo = Duration::from_millis(50);
                loop {
                    cx.background_executor().timer(intervalo).await;
                    match handle.update(cx, |farol, window, cx| farol.pulso(window, cx)) {
                        Ok(proximo) => intervalo = proximo,
                        Err(_) => break,
                    }
                }
            })
            .detach();
        }
        if !minimizado {
            cx.activate(true);
        }
    });
}
