//! Interface Windows do cliente ZimaOS (cliente independente para ZimaOS), em Rust
//! com egui, no desenho do Recomp Save Sync. Versão 0.1: login,
//! painel, apps ligando e desligando e arquivos básicos. Bandeja,
//! SMB e polimento ficam para a 0.2.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use eframe::egui;
use farol_core::Session;
use serde_json::{json, Value};

#[derive(PartialEq, Clone, Copy)]
enum Tela {
    Conectar,
    Painel,
    Apps,
    Arquivos,
    Atalhos,
    Ajustes,
}

struct App {
    session: Arc<Session>,
    tx: Sender<String>,
    rx: Receiver<String>,
    tela: Tela,
    conectado: bool,
    demo: bool,
    escuro: bool,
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
    // Logo do Farol no topo do menu lateral, o mesmo ícone do
    // executável, da bandeja e do Android.
    logo_farol: Option<egui::TextureHandle>,
    icones: HashMap<String, egui::TextureHandle>,
    icones_pendentes: HashSet<String>,
    icone_tx: Sender<(String, Vec<u8>)>,
    icone_rx: Receiver<(String, Vec<u8>)>,
    // Só lido pelo seletor de arquivos no Windows.
    #[cfg_attr(not(windows), allow(dead_code))]
    escolha_tx: Sender<String>,
    escolha_rx: Receiver<String>,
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
    minimizar_na_abertura: u8,
    fechar_para_bandeja: bool,
    reconectar: bool,
    lembrar_senha: bool,
    confirmar_energia: Option<String>,
    // Atualização achada na checagem: versão e endereço do
    // instalador na release. Vazio quando não há versão nova.
    atualizacao_versao: String,
    atualizacao_url: String,
    baixando_atualizacao: bool,
    aviso_tx: Sender<String>,
    aviso_rx: Receiver<String>,
    #[cfg(windows)]
    tray: Option<tray_icon::TrayIcon>,
    #[cfg(windows)]
    tray_abrir: Option<tray_icon::menu::MenuId>,
    #[cfg(windows)]
    tray_apps: Option<tray_icon::menu::MenuId>,
    #[cfg(windows)]
    tray_sair: Option<tray_icon::menu::MenuId>,
    #[cfg(windows)]
    tray_clicado: Arc<std::sync::atomic::AtomicBool>,
    // Ação pedida pelo menu da bandeja: 0 nenhuma, 1 abrir,
    // 2 apps, 3 sair. Compartilhada com o handler do menu.
    #[cfg(windows)]
    tray_acao: Arc<std::sync::atomic::AtomicU8>,
    // Identificador da janela no Windows, para tirar e devolver
    // o botão da barra de tarefas ao ir e voltar da bandeja.
    #[cfg(windows)]
    hwnd: Arc<std::sync::atomic::AtomicIsize>,
    #[cfg(windows)]
    na_bandeja: bool,
    // Quadros restantes repetindo o pedido de restaurar a
    // janela ao voltar da bandeja, até confirmar visível.
    #[cfg(windows)]
    restaurar_quadros: u8,
    // Só lido pela bandeja no Windows.
    #[cfg_attr(not(windows), allow(dead_code))]
    sair_de_verdade: Arc<std::sync::atomic::AtomicBool>,
}

impl App {
    // O ctx só é usado para criar a bandeja no Windows.
    #[cfg_attr(not(windows), allow(unused_variables))]
    fn new(ctx: &egui::Context) -> Self {
        let (tx, rx) = channel();
        let (aviso_tx, aviso_rx) = channel();
        let (icone_tx, icone_rx) = channel();
        let (escolha_tx, escolha_rx) = channel();
        let mut app = App {
            session: Arc::new(Session::new()),
            tx,
            rx,
            tela: Tela::Conectar,
            conectado: false,
            demo: false,
            escuro: false,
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
            logo_farol: None,
            icones: HashMap::new(),
            icones_pendentes: HashSet::new(),
            icone_tx,
            icone_rx,
            escolha_tx,
            escolha_rx,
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
            minimizar_na_abertura: 0,
            fechar_para_bandeja: true,
            reconectar: true,
            lembrar_senha: true,
            confirmar_energia: None,
            atualizacao_versao: String::new(),
            atualizacao_url: String::new(),
            baixando_atualizacao: false,
            aviso_tx,
            aviso_rx,
            #[cfg(windows)]
            tray: None,
            #[cfg(windows)]
            tray_abrir: None,
            #[cfg(windows)]
            tray_apps: None,
            #[cfg(windows)]
            tray_sair: None,
            #[cfg(windows)]
            tray_clicado: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            #[cfg(windows)]
            tray_acao: Arc::new(std::sync::atomic::AtomicU8::new(0)),
            #[cfg(windows)]
            hwnd: Arc::new(std::sync::atomic::AtomicIsize::new(0)),
            #[cfg(windows)]
            na_bandeja: false,
            #[cfg(windows)]
            restaurar_quadros: 0,
            sair_de_verdade: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        };
        app.carregar_config();
        // Iniciar minimizado: vale o argumento do autostart e a
        // configuração ligada. A janela nasce invisível e o
        // primeiro quadro minimiza de verdade, porque nascer só
        // invisível fazia o eframe mostrar a janela em seguida,
        // sem minimizar, e a bandeja não restaurava janela
        // invisível.
        if std::env::args().any(|a| a == "--minimized") || app.iniciar_com_windows {
            app.minimizar_na_abertura = 20;
            #[cfg(windows)]
            {
                app.na_bandeja = true;
            }
        }
        if app.reconectar
            && !app.password.is_empty()
            && (!app.local_addr.is_empty() || !app.tailscale_addr.is_empty())
            && !app.username.is_empty()
        {
            app.aviso = "Reconectando no último servidor...".into();
            let cmd = json!({
                "cmd": "login",
                "local_addr": app.local_addr,
                "tailscale_addr": app.tailscale_addr,
                "username": app.username,
                "password": app.password,
            });
            app.comando(cmd);
        }
        #[cfg(windows)]
        app.criar_bandeja(ctx);
        app
    }

    // Textura do logo, carregada uma vez do ícone embutido.
    fn logo_farol(&mut self, ctx: &egui::Context) -> Option<egui::TextureId> {
        if self.logo_farol.is_none() {
            let imagem = image::load_from_memory(include_bytes!("../../assets/icon.png"))
                .ok()?
                .resize_exact(96, 96, image::imageops::FilterType::Lanczos3)
                .to_rgba8();
            let (largura, altura) = imagem.dimensions();
            let colorida = egui::ColorImage::from_rgba_unmultiplied(
                [largura as usize, altura as usize],
                imagem.as_raw(),
            );
            self.logo_farol =
                Some(ctx.load_texture("logo_farol", colorida, egui::TextureOptions::LINEAR));
        }
        self.logo_farol.as_ref().map(|textura| textura.id())
    }

    fn caminho_config() -> std::path::PathBuf {
        #[cfg(windows)]
        let base = std::env::var_os("APPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        #[cfg(not(windows))]
        let base = std::env::home_dir()
            .map(|h| h.join(".config"))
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
        self.escuro = v["escuro"].as_bool().unwrap_or(false);
        self.iniciar_com_windows = v["iniciar_com_windows"].as_bool().unwrap_or(false);
        self.fechar_para_bandeja = v["fechar_para_bandeja"].as_bool().unwrap_or(true);
        self.reconectar = v["reconectar"].as_bool().unwrap_or(true);
        #[cfg(windows)]
        if self.lembrar_senha {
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
            "iniciar_com_windows": self.iniciar_com_windows,
            "fechar_para_bandeja": self.fechar_para_bandeja,
            "reconectar": self.reconectar,
        });
        let caminho = Self::caminho_config();
        if let Some(pasta) = caminho.parent() {
            let _ = std::fs::create_dir_all(pasta);
        }
        let _ = std::fs::write(caminho, v.to_string());
    }

    #[cfg(windows)]
    fn criar_bandeja(&mut self, ctx: &egui::Context) {
        use tray_icon::menu::{Menu, MenuItem};
        let menu = Menu::new();
        let abrir = MenuItem::new("Abrir", true, None);
        let apps = MenuItem::new("Apps", true, None);
        let sair = MenuItem::new("Sair", true, None);
        let _ = menu.append(&abrir);
        let _ = menu.append(&apps);
        let _ = menu.append(&sair);
        self.tray_abrir = Some(abrir.id().clone());
        self.tray_apps = Some(apps.id().clone());
        self.tray_sair = Some(sair.id().clone());
        // Ícone novo do farol, o mesmo do executável e do Android.
        let rgba = image::load_from_memory(include_bytes!("../../assets/icon.png"))
            .map(|img| {
                img.resize_exact(32, 32, image::imageops::FilterType::Lanczos3)
                    .to_rgba8()
                    .into_raw()
            })
            .unwrap_or_else(|_| {
                let mut reserva = Vec::with_capacity(32 * 32 * 4);
                for _ in 0..32 * 32 {
                    reserva.extend_from_slice(&[11, 126, 164, 255]);
                }
                reserva
            });
        // O handler substitui a fila de eventos do tray-icon:
        // com handler registrado, o receiver nunca recebe nada.
        // Por isso o handler age direto, na hora do clique, com
        // comandos de viewport pelo contexto, que funcionam mesmo
        // com a janela escondida e o update parado.
        let id_abrir = abrir.id().clone();
        let id_apps = apps.id().clone();
        let id_sair = sair.id().clone();
        let ctx_menu = ctx.clone();
        let acao = Arc::clone(&self.tray_acao);
        let hwnd_menu = Arc::clone(&self.hwnd);
        let sair_flag = Arc::clone(&self.sair_de_verdade);
        tray_icon::menu::MenuEvent::set_event_handler(Some(
            move |evento: tray_icon::menu::MenuEvent| {
                use std::sync::atomic::Ordering::SeqCst;
                if evento.id == id_abrir {
                    acao.store(1, SeqCst);
                    restaurar_janela(hwnd_menu.load(SeqCst));
                    ctx_menu.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx_menu.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx_menu.send_viewport_cmd(egui::ViewportCommand::Focus);
                } else if evento.id == id_apps {
                    acao.store(2, SeqCst);
                    restaurar_janela(hwnd_menu.load(SeqCst));
                    ctx_menu.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx_menu.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx_menu.send_viewport_cmd(egui::ViewportCommand::Focus);
                } else if evento.id == id_sair {
                    acao.store(3, SeqCst);
                    sair_flag.store(true, SeqCst);
                    fechar_janela(hwnd_menu.load(SeqCst));
                    ctx_menu.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ctx_menu.request_repaint();
            },
        ));
        let ctx_icone = ctx.clone();
        let clicado = Arc::clone(&self.tray_clicado);
        let hwnd_icone = Arc::clone(&self.hwnd);
        tray_icon::TrayIconEvent::set_event_handler(Some(move |evento| {
            if matches!(
                evento,
                tray_icon::TrayIconEvent::Click {
                    button: tray_icon::MouseButton::Left,
                    ..
                } | tray_icon::TrayIconEvent::DoubleClick { .. }
            ) {
                clicado.store(true, std::sync::atomic::Ordering::SeqCst);
                restaurar_janela(hwnd_icone.load(std::sync::atomic::Ordering::SeqCst));
                ctx_icone.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx_icone.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx_icone.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            ctx_icone.request_repaint();
        }));
        if let Ok(icon) = tray_icon::Icon::from_rgba(rgba, 32, 32) {
            self.tray = tray_icon::TrayIconBuilder::new()
                .with_menu(Box::new(menu))
                .with_tooltip("Farol")
                .with_icon(icon)
                .build()
                .ok();
        }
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
            self.aviso = "Informe o nome do compartilhamento.".into();
            return;
        };
        let Some(letra) = farol_core::valid_drive_letter(&self.smb_letter) else {
            self.aviso = "Escolha uma letra de disco de D a Z.".into();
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
        let tx = self.aviso_tx.clone();
        std::thread::spawn(move || {
            let resultado = executar_smb(&acao, &letra, &unc, &usuario, &senha, persistente);
            let _ = tx.send(resultado);
        });
    }

    fn tarefa_smb_facil(&mut self) {
        // Letra livre sozinha, de Z para D.
        let letra = ('D'..='Z')
            .rev()
            .find(|c| !std::path::Path::new(&format!("{c}:\\")).exists())
            .unwrap_or('Z');
        self.smb_letter = letra.to_string();
        // Compartilhamento do disco selecionado, ou o padrão.
        if let Some(nome) = self.caminho.strip_prefix("/media/") {
            let nome = nome.split('/').next().unwrap_or("").trim();
            if !nome.is_empty() {
                self.smb_share = nome.to_string();
            }
        }
        if self.smb_share.trim().is_empty() {
            self.smb_share = "ZimaOS-HD".into();
        }
        // Reaproveita usuário e senha da conexão.
        if self.smb_user.is_empty() {
            self.smb_user = self.username.clone();
        }
        if self.smb_password.is_empty() {
            self.smb_password = self.password.clone();
        }
        self.salvar_config();
        self.smb_status = format!(
            "Mapeando {} como {letra}: e abrindo no Explorer...",
            self.smb_share
        );
        self.tarefa_smb("mapear_e_abrir");
    }

    fn comando(&mut self, cmd: Value) {
        if self.ocupado {
            return;
        }
        self.ocupado = true;
        self.aviso.clear();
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

    fn receber(&mut self) {
        while let Ok(raw) = self.rx.try_recv() {
            self.ocupado = false;
            let resp: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
            if resp["ok"] != true {
                self.aviso = resp["error"]
                    .as_str()
                    .unwrap_or("Algo deu errado.")
                    .to_string();
                continue;
            }
            let data = &resp["data"];
            if let Some(base) = data["base"].as_str() {
                self.base = base.to_string();
                self.conectado = true;
                self.demo = false;
                self.tela = Tela::Painel;
                self.atualizar_tudo();
            } else if data["demo"] == true && self.tela == Tela::Conectar {
                self.conectado = true;
                self.demo = true;
                self.base = "exemplo".into();
                self.tela = Tela::Painel;
                self.atualizar_tudo();
            } else if data.get("cpu_percent").is_some() || data.get("disks").is_some() {
                self.dashboard = Some(data.clone());
                self.comando(json!({"cmd": "apps"}));
            } else if let Some(items) = data["items"].as_array() {
                match data["kind"].as_str() {
                    Some("roots") => self.raizes = items.clone(),
                    Some("files") => self.arquivos = items.clone(),
                    Some("apps") => self.apps = items.clone(),
                    _ if self.tela == Tela::Arquivos => self.arquivos = items.clone(),
                    _ => self.apps = items.clone(),
                }
            } else if let Some(encoded) = data["base64"].as_str() {
                let nome = data["filename"].as_str().unwrap_or("arquivo");
                match farol_core::base64_decode(encoded) {
                    Ok(bytes) => {
                        let destino = std::env::home_dir()
                            .map(|h| h.join("Downloads").join(nome))
                            .unwrap_or_else(|| std::path::PathBuf::from(nome));
                        match std::fs::write(&destino, bytes) {
                            Ok(()) => self.aviso = format!("Baixado para {}", destino.display()),
                            Err(e) => self.aviso = format!("Não deu para salvar: {e}"),
                        }
                    }
                    Err(e) => self.aviso = e,
                }
            } else if let Some(logs) = data["logs"].as_str() {
                self.logs = logs.to_string();
            } else if data.get("items").is_some()
                && data["items"]
                    .as_array()
                    .map(|a| !a.is_empty() && a.iter().all(|v| v.is_string()))
                    .unwrap_or(false)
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
                    self.aviso = format!("Servidor encontrado em {primeiro}.");
                } else {
                    self.aviso = "Nenhum servidor encontrado nesta faixa de rede.".into();
                }
            } else if data.get("power").is_some() {
                self.aviso = "Pedido enviado ao servidor.".into();
            } else if data.get("configured").is_some() {
                if let Some(mensagem) = data["message"].as_str() {
                    self.aviso = mensagem.to_string();
                } else if data["newer"] == true {
                    let versao = data["latest"].as_str().unwrap_or("").to_string();
                    let url = data["windows_url"].as_str().unwrap_or("").to_string();
                    if url.is_empty() {
                        self.atualizacao_versao.clear();
                        self.atualizacao_url.clear();
                        self.aviso = format!(
                            "Há uma versão nova: {versao}, mas a release não traz instalador para baixar."
                        );
                    } else {
                        self.atualizacao_versao = versao.clone();
                        self.atualizacao_url = url;
                        self.aviso = format!(
                            "Há uma versão nova: {versao}. Use Baixar instalador nos Ajustes."
                        );
                    }
                } else {
                    self.atualizacao_versao.clear();
                    self.atualizacao_url.clear();
                    self.aviso = "Você já está na versão mais nova.".into();
                }
            } else if data.get("filename").is_some() {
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
            }
        }
    }
}

fn texto_numero(v: &Value, chave: &str) -> Option<f64> {
    v.get(chave).and_then(Value::as_f64)
}

fn gb(bytes: Option<f64>) -> String {
    match bytes {
        Some(b) => format!("{:.1} GB", b / 1_000_000_000.0).replace('.', ","),
        None => "sem dados".into(),
    }
}

// Baixa o instalador da release para a pasta Downloads e abre
// ele para a pessoa confirmar. Nada é instalado em silêncio.
fn baixar_e_abrir_instalador(url: String, tx: Sender<String>, ctx: egui::Context) {
    std::thread::spawn(move || {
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
                .map_err(|e| format!("Não deu para baixar o instalador: {e}"))?;
            let destino = pasta.join(nome);
            let resposta = ureq::get(&url)
                .set("User-Agent", "farol")
                .call()
                .map_err(|e| format!("Não deu para baixar o instalador: {e}"))?;
            let mut leitor = resposta.into_reader();
            let mut arquivo = std::fs::File::create(&destino)
                .map_err(|e| format!("Não deu para baixar o instalador: {e}"))?;
            let baixados = std::io::copy(&mut leitor, &mut arquivo)
                .map_err(|e| format!("Não deu para baixar o instalador: {e}"))?;
            if baixados == 0 {
                return Err("Não deu para baixar o instalador: arquivo vazio.".into());
            }
            Ok(destino)
        })();
        let mensagem = match resultado {
            Ok(destino) => {
                #[cfg(windows)]
                let abertura = std::process::Command::new(&destino).spawn();
                #[cfg(not(windows))]
                let abertura = std::process::Command::new("xdg-open").arg(&destino).spawn();
                match abertura {
                    Ok(_) => format!(
                        "Instalador baixado para {} e aberto. Confirme a instalação na janela dele.",
                        destino.display()
                    ),
                    Err(e) => format!(
                        "Instalador baixado para {}, mas não abriu sozinho: {e}. Abra ele pela pasta Downloads.",
                        destino.display()
                    ),
                }
            }
            Err(e) => e,
        };
        let _ = tx.send(mensagem);
        ctx.request_repaint();
    });
}

fn abrir_url(url: &str) {
    #[cfg(windows)]
    let _ = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn();
    #[cfg(not(windows))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

// Tira ou devolve o botão da barra de tarefas sem esconder a
// janela: minimizada com o estilo de janela de ferramenta, ela
// some da barra, mas o loop de mensagens continua vivo e o menu
// da bandeja responde. Esconder a janela matava o loop no PC do
// Harley, por isso o caminho é minimizar mais este estilo.
#[cfg(windows)]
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

// Restaura a janela direto na API do Windows, sem depender da
// fila de comandos do egui. Era esse o defeito: minimizada com
// estilo de janela de ferramenta, a janela não roda o update,
// o comando Minimized(false) ficava na fila e o clique em
// Abrir não fazia nada. Aqui a ordem é: devolver o estilo
// normal, desminimizar mostrando, trazer para frente e focar.
#[cfg(windows)]
fn restaurar_janela(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    ajustar_barra_tarefas(hwnd, true);
    const SW_RESTORE: i32 = 9;
    const SW_SHOW: i32 = 5;
    extern "system" {
        fn ShowWindow(hwnd: isize, comando: i32) -> i32;
        fn SetForegroundWindow(hwnd: isize) -> i32;
        fn BringWindowToTop(hwnd: isize) -> i32;
        fn IsIconic(hwnd: isize) -> i32;
    }
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        } else {
            ShowWindow(hwnd, SW_SHOW);
        }
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
    }
}

// Fecha de verdade direto na API do Windows, pelo mesmo motivo:
// o comando Close do egui pode ficar na fila com a janela
// minimizada na bandeja. A bandeira sair_de_verdade já está
// ligada quando isto é chamado, então o fechamento não é
// interceptado para a bandeja.
#[cfg(windows)]
fn fechar_janela(hwnd: isize) {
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

// Instância única: abrir o exe de novo com uma instância na
// bandeja traz a janela de volta em vez de abrir outra. Devolve
// verdadeiro se já havia uma instância e ela foi restaurada.
#[cfg(windows)]
fn restaurar_instancia_existente() -> bool {
    extern "system" {
        fn CreateMutexW(atributos: isize, dono: i32, nome: *const u16) -> isize;
        fn GetLastError() -> u32;
        fn FindWindowW(classe: *const u16, titulo: *const u16) -> isize;
    }
    let nome_mutex: Vec<u16> = "FarolInstanciaUnica\0".encode_utf16().collect();
    let titulo: Vec<u16> = "Farol\0".encode_utf16().collect();
    unsafe {
        // O identificador fica aberto de propósito durante a
        // vida do processo, é ele que marca a instância.
        let _mutex = CreateMutexW(0, 0, nome_mutex.as_ptr());
        const ERROR_ALREADY_EXISTS: u32 = 183;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let hwnd = FindWindowW(std::ptr::null(), titulo.as_ptr());
            if hwnd != 0 {
                restaurar_janela(hwnd);
            }
            return true;
        }
    }
    false
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        #[cfg(windows)]
        {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = frame.window_handle() {
                if let RawWindowHandle::Win32(win32) = handle.as_raw() {
                    self.hwnd
                        .store(win32.hwnd.get(), std::sync::atomic::Ordering::SeqCst);
                }
            }
            let _ = frame;
        }
        #[cfg(not(windows))]
        let _ = frame;
        if self.minimizar_na_abertura > 0 {
            if ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
                self.minimizar_na_abertura = 0;
            } else {
                self.minimizar_na_abertura -= 1;
                #[cfg(windows)]
                ajustar_barra_tarefas(self.hwnd.load(std::sync::atomic::Ordering::SeqCst), false);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            }
        }
        self.receber();
        while let Ok(caminho) = self.escolha_rx.try_recv() {
            self.upload_path = caminho;
        }
        while let Ok((url, bytes)) = self.icone_rx.try_recv() {
            self.icones_pendentes.remove(&url);
            if let Ok(imagem) = image::load_from_memory(&bytes) {
                let rgba = imagem.to_rgba8();
                let tamanho = [rgba.width() as usize, rgba.height() as usize];
                let textura = ctx.load_texture(
                    url.clone(),
                    egui::ColorImage::from_rgba_unmultiplied(tamanho, rgba.as_raw()),
                    egui::TextureOptions::LINEAR,
                );
                self.icones.insert(url, textura);
            }
        }
        while let Ok(msg) = self.aviso_rx.try_recv() {
            if msg.contains("mapeado para") {
                self.smb_mapeado = msg.split_whitespace().nth(1).map(str::to_string);
            } else if msg.contains("desmapeado") {
                self.smb_mapeado = None;
            }
            if msg.starts_with("Instalador baixado")
                || msg.starts_with("Não deu para baixar o instalador")
            {
                self.baixando_atualizacao = false;
            }
            self.smb_status = msg.clone();
            self.aviso = msg;
        }
        #[cfg(windows)]
        {
            match self.tray_acao.swap(0, std::sync::atomic::Ordering::SeqCst) {
                1 => {
                    self.na_bandeja = false;
                    self.restaurar_quadros = 20;
                    ajustar_barra_tarefas(
                        self.hwnd.load(std::sync::atomic::Ordering::SeqCst),
                        true,
                    );
                }
                2 if self.conectado => {
                    self.na_bandeja = false;
                    self.restaurar_quadros = 20;
                    ajustar_barra_tarefas(
                        self.hwnd.load(std::sync::atomic::Ordering::SeqCst),
                        true,
                    );
                    self.tela = Tela::Apps;
                    self.comando(json!({"cmd": "apps"}));
                }
                _ => {}
            }
            if self
                .tray_clicado
                .swap(false, std::sync::atomic::Ordering::SeqCst)
            {
                self.na_bandeja = false;
                self.restaurar_quadros = 20;
            }
            if self.restaurar_quadros > 0 {
                if ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
                    self.restaurar_quadros -= 1;
                    restaurar_janela(self.hwnd.load(std::sync::atomic::Ordering::SeqCst));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    ctx.request_repaint_after(std::time::Duration::from_millis(50));
                } else {
                    self.restaurar_quadros = 0;
                }
            }
            if self.fechar_para_bandeja
                && !self
                    .sair_de_verdade
                    .load(std::sync::atomic::Ordering::SeqCst)
                && ctx.input(|i| i.viewport().close_requested())
            {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                // Minimizar, não esconder: janela invisível mata o
                // loop de mensagens e o menu da bandeja não
                // responde. Minimizada, o loop continua vivo e
                // Abrir, Apps e Sair funcionam. O estilo de janela
                // de ferramenta tira o botão da barra de tarefas,
                // que era o que faltava: fechar só minimizava e o
                // Farol continuava na barra.
                self.na_bandeja = true;
                ajustar_barra_tarefas(self.hwnd.load(std::sync::atomic::Ordering::SeqCst), false);
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
        }
        let soltos: Vec<std::path::PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if self.conectado && !soltos.is_empty() {
            for caminho in soltos {
                if let Ok(bytes) = std::fs::read(&caminho) {
                    let nome = caminho
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "arquivo".into());
                    let dir = self.caminho.clone();
                    self.tela = Tela::Arquivos;
                    self.comando(json!({"cmd": "upload", "dir": dir,
                        "filename": nome,
                        "base64": farol_core::base64_encode(&bytes)}));
                }
            }
        }
        if self.ocupado {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
        // Minimizado na bandeja, o Windows espaça os quadros e o
        // clique em Abrir, Apps e Sair demorava para agir. Um
        // redesenho curto só enquanto minimizado mantém o loop
        // responsivo sem tremer a tela visível.
        if ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        // Sem redesenho periódico parado: a bandeja age direto no
        // handler do clique. Redesenhar a cada 300 ms fazia a tela
        // tremer e recalcular o layout sem necessidade.
        // Tela cheia e maximizar proibidos a pedido do Harley:
        // se algo tentar, volta para janela normal na hora.
        // A janela é fixa no tamanho da prévia, sem redimensionar;
        // minimizar continua.
        if ctx.input(|i| i.viewport().fullscreen.unwrap_or(false)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
        if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
        }
        ctx.set_visuals(visuals_farol(self.escuro));
        ctx.style_mut(|estilo| {
            estilo.spacing.item_spacing = egui::vec2(12.0, 12.0);
            estilo.spacing.button_padding = egui::vec2(16.0, 12.0);
            estilo
                .text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(15.0));
            estilo
                .text_styles
                .insert(egui::TextStyle::Button, egui::FontId::proportional(15.0));
            estilo
                .text_styles
                .insert(egui::TextStyle::Heading, egui::FontId::proportional(24.0));
        });

        // Menu lateral fixo da prévia aprovada: logo, telas e
        // Tema embaixo, item ativo destacado.
        {
            let logo = self.logo_farol(ctx);
            let pal = self.paleta();
            let fundo_rail = if self.escuro {
                egui::Color32::from_rgb(16, 29, 39)
            } else {
                egui::Color32::WHITE
            };
            egui::SidePanel::left("menu_lateral")
                .exact_width(190.0)
                .resizable(false)
                .frame(
                    egui::Frame::new()
                        .fill(fundo_rail)
                        .inner_margin(egui::Margin::same(12)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        // Logo do farol com feixe de luz, no lugar
                        // da letra genérica de antes.
                        if let Some(logo) = logo {
                            ui.add(
                                egui::Image::new((logo, egui::vec2(38.0, 38.0)))
                                    .corner_radius(11.0),
                            );
                        } else {
                            let (ret, _) = ui
                                .allocate_exact_size(egui::vec2(38.0, 38.0), egui::Sense::hover());
                            ui.painter().rect_filled(
                                ret,
                                11.0,
                                egui::Color32::from_rgb(10, 46, 69),
                            );
                        }
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("Farol")
                                    .size(16.0)
                                    .strong()
                                    .color(pal.texto),
                            );
                            ui.label(egui::RichText::new("ZimaOS").size(11.0).color(pal.suave));
                        });
                    });
                    ui.add_space(16.0);
                    for (tela, rotulo) in [
                        (Tela::Painel, "Painel"),
                        (Tela::Apps, "Apps"),
                        (Tela::Arquivos, "Arquivos"),
                        (Tela::Atalhos, "Atalhos"),
                        (Tela::Ajustes, "Ajustes"),
                    ] {
                        let ativo = self.tela == tela;
                        let botao = ui.add_sized(
                            [ui.available_width(), 42.0],
                            egui::Button::new(
                                egui::RichText::new(rotulo)
                                    .size(14.0)
                                    .strong()
                                    .color(if ativo {
                                        egui::Color32::WHITE
                                    } else {
                                        pal.suave
                                    }),
                            )
                            .fill(if ativo {
                                egui::Color32::from_rgb(23, 56, 74)
                            } else {
                                egui::Color32::TRANSPARENT
                            })
                            .corner_radius(12),
                        );
                        if botao.clicked() && self.conectado {
                            self.tela = tela;
                            match tela {
                                Tela::Painel => self.atualizar_tudo(),
                                Tela::Apps => self.comando(json!({"cmd": "apps"})),
                                Tela::Arquivos => {
                                    let caminho = self.caminho.clone();
                                    self.comando(json!({"cmd": "files", "path": caminho}))
                                }
                                _ => {}
                            }
                        }
                        ui.add_space(4.0);
                    }
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        if ui
                            .add_sized(
                                [ui.available_width(), 42.0],
                                egui::Button::new(
                                    egui::RichText::new("Tema")
                                        .size(14.0)
                                        .strong()
                                        .color(pal.suave),
                                )
                                .fill(egui::Color32::TRANSPARENT)
                                .corner_radius(12),
                            )
                            .clicked()
                        {
                            self.escuro = !self.escuro;
                            self.salvar_config();
                        }
                    });
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::same(16)))
            .show(ctx, |ui| {
                // Cabeçalho igual ao Android: ícone em quadrado
                // arredondado com gradiente, título grande,
                // subtítulo suave e botão Tema no canto.
                let pal = self.paleta();
                let (titulo_tela, subtitulo_tela): (&str, String) = match self.tela {
                    Tela::Conectar => ("Farol", "Cliente independente para ZimaOS".into()),
                    Tela::Painel => (
                        "Painel",
                        if self.demo {
                            "Dados de exemplo".into()
                        } else {
                            self.nome_servidor()
                                .unwrap_or_else(|| "Servidor conectado".into())
                        },
                    ),
                    Tela::Apps => ("Apps", "Ligar, desligar e ver logs".into()),
                    Tela::Arquivos => ("Arquivos", "Pastas e discos do servidor".into()),
                    Tela::Atalhos => ("Atalhos", "Abrir no navegador".into()),
                    Tela::Ajustes => ("Ajustes", "Tema, conexão e apoio".into()),
                };
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(titulo_tela)
                                .size(24.0)
                                .strong()
                                .color(pal.texto),
                        );
                        ui.label(
                            egui::RichText::new(&subtitulo_tela)
                                .size(13.0)
                                .color(pal.suave),
                        );
                    });
                    if self.conectado {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            egui::Frame::new()
                                .fill(if self.escuro {
                                    egui::Color32::from_rgb(18, 53, 40)
                                } else {
                                    egui::Color32::from_rgb(220, 245, 233)
                                })
                                .corner_radius(99)
                                .inner_margin(egui::Margin::symmetric(12, 7))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new("Online")
                                            .size(12.0)
                                            .strong()
                                            .color(egui::Color32::from_rgb(10, 160, 110)),
                                    );
                                });
                        });
                    }
                });
                ui.add_space(14.0);
                if !self.aviso.is_empty() {
                    egui::Frame::new()
                        .fill(if self.escuro {
                            egui::Color32::from_rgb(38, 52, 40)
                        } else {
                            egui::Color32::from_rgb(231, 246, 238)
                        })
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            if self.escuro {
                                egui::Color32::from_rgb(58, 92, 70)
                            } else {
                                egui::Color32::from_rgb(178, 226, 200)
                            },
                        ))
                        .corner_radius(18)
                        .inner_margin(egui::Margin::same(14))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(&self.aviso).size(14.0).color(pal.texto));
                        });
                    ui.add_space(12.0);
                }
                // Altura reservada sempre, para o conteúdo não
                // pular quando o aviso de ocupado aparece no clique.
                ui.allocate_ui(egui::vec2(ui.available_width(), 24.0), |ui| {
                    if self.ocupado {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Falando com o servidor...");
                        });
                    }
                });
                ui.add_space(8.0);
                let altura_nav = 0.0;
                let altura_conteudo = (ui.available_height() - altura_nav).max(120.0);
                ui.allocate_ui(
                    egui::vec2(ui.available_width(), altura_conteudo),
                    |ui| match self.tela {
                        Tela::Conectar => self.tela_conectar(ui),
                        Tela::Painel => self.tela_painel(ui),
                        Tela::Apps => self.tela_apps(ui),
                        Tela::Arquivos => self.tela_arquivos(ui),
                        Tela::Atalhos => self.tela_atalhos(ui),
                        Tela::Ajustes => self.tela_ajustes(ui),
                    },
                );
            });
    }
}

impl App {
    fn paleta(&self) -> Paleta {
        paleta_de(self.escuro)
    }

    fn titulo(&self, _ui: &mut egui::Ui, _titulo: &str, _subtitulo: &str) {
        // O cabeçalho no topo já mostra título e subtítulo,
        // igual ao Android. Nada duplicado aqui.
    }

    fn medidor(
        &self,
        ui: &mut egui::Ui,
        largura: f32,
        rotulo: &str,
        valor: String,
        fracao: Option<f32>,
    ) {
        let pal = self.paleta();
        cartao_fixo(paleta_de(self.escuro), ui, largura, |ui| {
            ui.set_min_width(largura);
            ui.set_max_width(largura);
            // Mesma altura em todos os medidores, com ou sem
            // barra, para a grade não ficar torta.
            ui.set_min_height(84.0);
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(rotulo.to_uppercase())
                        .size(11.0)
                        .color(pal.suave),
                );
                ui.label(
                    egui::RichText::new(valor)
                        .size(24.0)
                        .strong()
                        .color(pal.texto),
                );
                if let Some(f) = fracao {
                    let (ret, _) =
                        ui.allocate_exact_size(egui::vec2(largura, 7.0), egui::Sense::hover());
                    ui.painter().rect_filled(ret, 99.0, pal.trilha);
                    let mut cheio = ret;
                    cheio.set_width(ret.width() * f.clamp(0.0, 1.0));
                    ui.painter()
                        .rect_filled(cheio, 99.0, egui::Color32::from_rgb(11, 126, 164));
                } else {
                    // Espaço da barra reservado mesmo sem barra.
                    ui.allocate_exact_size(egui::vec2(largura, 7.0), egui::Sense::hover());
                }
            });
        });
    }

    fn tela_conectar(&mut self, ui: &mut egui::Ui) {
        self.titulo(
            ui,
            "Conectar ao servidor",
            "Em casa pela rede local, fora de casa pelo Tailscale. O app tenta o endereço local primeiro e cai para o Tailscale sozinho.",
        );
        let mut entrar = false;
        let mut procurar = false;
        let mut exemplo = false;
        cartao(paleta_de(self.escuro), ui, |ui| {
            campo(
                paleta_de(self.escuro),
                ui,
                "Endereço na rede local",
                &mut self.local_addr,
                false,
            );
            campo(
                paleta_de(self.escuro),
                ui,
                "Endereço no Tailscale",
                &mut self.tailscale_addr,
                false,
            );
            campo(
                paleta_de(self.escuro),
                ui,
                "Usuário",
                &mut self.username,
                false,
            );
            campo(
                paleta_de(self.escuro),
                ui,
                "Senha",
                &mut self.password,
                true,
            );
            ui.checkbox(
                &mut self.lembrar_senha,
                "Guardar a senha no cofre do Windows",
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                entrar = botao_principal(ui, "Entrar");
                procurar = botao_vazado(paleta_de(self.escuro), ui, "Procurar na rede local");
                exemplo = botao_vazado(paleta_de(self.escuro), ui, "Ver com dados de exemplo");
            });
        });
        if entrar {
            let cmd = json!({
                "cmd": "login",
                "local_addr": self.local_addr,
                "tailscale_addr": self.tailscale_addr,
                "username": self.username,
                "password": self.password,
            });
            self.salvar_config();
            #[cfg(windows)]
            if self.lembrar_senha {
                if let Ok(entry) = keyring::Entry::new("farol", &self.username) {
                    let _ = entry.set_password(&self.password);
                }
            }
            self.comando(cmd);
        }
        if procurar {
            let hint = if self.local_addr.is_empty() {
                "192.168.1.1".to_string()
            } else {
                self.local_addr.clone()
            };
            self.aviso = "Procurando o servidor na rede local...".into();
            self.comando(json!({"cmd": "discover", "hint": hint}));
        }
        if exemplo {
            self.comando(json!({"cmd": "demo"}));
        }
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

    fn tela_painel(&mut self, ui: &mut egui::Ui) {
        self.titulo(
            ui,
            "Painel",
            if self.demo {
                "Dados de exemplo, nenhum servidor conectado."
            } else {
                "Seu servidor agora."
            },
        );
        let Some(dash) = self.dashboard.clone() else {
            ui.label("Carregando...");
            return;
        };
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Largura calculada uma vez: dentro da linha, a
                // largura livre encolhe a cada cartão e os
                // medidores saíam de tamanhos diferentes.
                let largura_medidor = ((ui.available_width() - 36.0) / 4.0 - 32.0).max(110.0);
                ui.horizontal(|ui| {
                    let cpu = texto_numero(&dash, "cpu_percent");
                    self.medidor(
                        ui,
                        largura_medidor,
                        "CPU",
                        cpu.map(|c| format!("{c:.0}%"))
                            .unwrap_or_else(|| "sem dados".into()),
                        cpu.map(|c| (c / 100.0) as f32),
                    );
                    let usado = texto_numero(&dash, "mem_used_bytes");
                    let total = texto_numero(&dash, "mem_total_bytes");
                    self.medidor(
                        ui,
                        largura_medidor,
                        "Memória",
                        format!("{} de {}", gb(usado), gb(total)),
                        match (usado, total) {
                            (Some(u), Some(t)) if t > 0.0 => Some((u / t) as f32),
                            _ => None,
                        },
                    );
                    self.medidor(
                        ui,
                        largura_medidor,
                        "Temperatura",
                        texto_numero(&dash, "temp_celsius")
                            .map(|t| format!("{t:.0} °C"))
                            .unwrap_or_else(|| "sem dados".into()),
                        None,
                    );
                    let down = texto_numero(&dash, "net_down_bps").unwrap_or(0.0) / 1_000_000.0;
                    let up = texto_numero(&dash, "net_up_bps").unwrap_or(0.0) / 1_000_000.0;
                    self.medidor(
                        ui,
                        largura_medidor,
                        "Rede agora, download / upload",
                        format!("{down:.0} / {up:.0} Mb/s"),
                        None,
                    );
                });
                ui.add_space(12.0);
                // Apps rodando e armazenamento lado a lado, como
                // na prévia aprovada.
                {
                    let pal = self.paleta();
                    let largura = ((ui.available_width() - 12.0) / 2.0 - 32.0).max(200.0);
                    let apps = self.apps.clone();
                    let mut abrir: Option<String> = None;
                    ui.horizontal(|ui| {
                        cartao_fixo(paleta_de(self.escuro), ui, largura, |ui| {
                            ui.set_min_width(largura);
                            ui.label(
                                egui::RichText::new("APPS RODANDO")
                                    .size(11.0)
                                    .color(pal.suave),
                            );
                            let rodando: Vec<&Value> =
                                apps.iter().filter(|a| a["running"] == true).collect();
                            if rodando.is_empty() {
                                ui.label(
                                    egui::RichText::new("Nenhum app rodando agora.")
                                        .color(pal.suave),
                                );
                            }
                            for app in rodando.iter().take(5) {
                                // Uma linha por app, largura fechada
                                // na do cartão: ponto, nome truncado
                                // e Abrir à direita, sem sobrepor o
                                // app seguinte.
                                ui.allocate_ui_with_layout(
                                    egui::vec2(largura, 48.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.set_min_width(largura);
                                        ui.set_max_width(largura);
                                        let (ret, _) = ui.allocate_exact_size(
                                            egui::vec2(8.0, 8.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().circle_filled(
                                            ret.center(),
                                            4.0,
                                            egui::Color32::from_rgb(10, 160, 110),
                                        );
                                        let tem_url = app["web_url"].as_str().is_some();
                                        let largura_nome = if tem_url {
                                            largura - 120.0
                                        } else {
                                            largura - 24.0
                                        };
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(largura_nome.max(40.0), 48.0),
                                            egui::Layout::left_to_right(egui::Align::Center),
                                            |ui| {
                                                ui.add(
                                                    egui::Label::new(
                                                        egui::RichText::new(
                                                            app["title"].as_str().unwrap_or("App"),
                                                        )
                                                        .color(pal.texto),
                                                    )
                                                    .truncate(),
                                                );
                                            },
                                        );
                                        if let Some(url) = app["web_url"].as_str() {
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if botao_vazado(
                                                        paleta_de(self.escuro),
                                                        ui,
                                                        "Abrir",
                                                    ) {
                                                        abrir = Some(url.to_string());
                                                    }
                                                },
                                            );
                                        }
                                    },
                                );
                            }
                        });
                        cartao_fixo(paleta_de(self.escuro), ui, largura, |ui| {
                            ui.set_min_width(largura);
                            ui.label(
                                egui::RichText::new("ARMAZENAMENTO")
                                    .size(11.0)
                                    .color(pal.suave),
                            );
                            let disks = dash["disks"].as_array().cloned().unwrap_or_default();
                            if disks.is_empty() {
                                ui.label(
                                    egui::RichText::new("Sem dados de disco.").color(pal.suave),
                                );
                            }
                            for disk in &disks {
                                let usado = texto_numero(disk, "used_bytes");
                                let total = texto_numero(disk, "total_bytes");
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(format!(
                                            "{}: {} de {}",
                                            disk["name"].as_str().unwrap_or("Disco"),
                                            gb(usado),
                                            gb(total)
                                        ))
                                        .strong()
                                        .color(pal.texto),
                                    )
                                    .truncate(),
                                );
                                if let (Some(u), Some(t)) = (usado, total) {
                                    if t > 0.0 {
                                        let (ret, _) = ui.allocate_exact_size(
                                            egui::vec2(largura, 7.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(ret, 99.0, pal.trilha);
                                        let mut cheio = ret;
                                        cheio.set_width(
                                            ret.width() * (u / t).clamp(0.0, 1.0) as f32,
                                        );
                                        ui.painter().rect_filled(
                                            cheio,
                                            99.0,
                                            egui::Color32::from_rgb(10, 160, 110),
                                        );
                                    }
                                }
                                ui.add_space(6.0);
                            }
                        });
                    });
                    if let Some(url) = abrir {
                        abrir_url(&url);
                    }
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if botao_principal(ui, "Atualizar") {
                        self.atualizar_tudo();
                    }
                    if botao_vazado(paleta_de(self.escuro), ui, "Reiniciar servidor") {
                        self.confirmar_energia = Some("restart".into());
                    }
                    if botao_vazado(paleta_de(self.escuro), ui, "Desligar servidor") {
                        self.confirmar_energia = Some("shutdown".into());
                    }
                });
                if let Some(acao) = self.confirmar_energia.clone() {
                    ui.add_space(8.0);
                    ui.label(if acao == "restart" {
                        "Reiniciar o servidor agora? Os apps param por alguns minutos."
                    } else {
                        "Desligar o servidor agora? Ele só volta ligando no aparelho."
                    });
                    ui.horizontal(|ui| {
                        if botao_principal(ui, "Confirmar") {
                            self.confirmar_energia = None;
                            self.comando(json!({"cmd": "power", "action": acao}));
                        }
                        if botao_vazado(paleta_de(self.escuro), ui, "Cancelar") {
                            self.confirmar_energia = None;
                        }
                    });
                }
            });
    }

    fn icone_app(&mut self, ui: &mut egui::Ui, app: &Value, titulo: &str) {
        if let Some(url) = app["icon_url"].as_str() {
            if let Some(textura) = self.icones.get(url) {
                ui.add(
                    egui::Image::new(textura)
                        .fit_to_exact_size(egui::vec2(40.0, 40.0))
                        .corner_radius(12),
                );
                return;
            }
            if self.icones_pendentes.insert(url.to_string()) {
                let url = url.to_string();
                let tx = self.icone_tx.clone();
                std::thread::spawn(move || {
                    if let Ok(resp) = ureq::get(&url).call() {
                        let mut bytes = Vec::new();
                        use std::io::Read;
                        if resp
                            .into_reader()
                            .take(2_000_000)
                            .read_to_end(&mut bytes)
                            .is_ok()
                        {
                            let _ = tx.send((url, bytes));
                        }
                    }
                });
            }
        }
        let cores = [
            egui::Color32::from_rgb(124, 58, 237),
            egui::Color32::from_rgb(37, 99, 235),
            egui::Color32::from_rgb(10, 160, 110),
            egui::Color32::from_rgb(217, 119, 6),
            egui::Color32::from_rgb(11, 126, 164),
        ];
        let cor = cores[titulo.len() % cores.len()];
        let (ret, _) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
        ui.painter().rect_filled(ret, 12.0, cor);
        ui.painter().text(
            ret.center(),
            egui::Align2::CENTER_CENTER,
            titulo.chars().next().unwrap_or('A').to_string(),
            egui::FontId::proportional(18.0),
            egui::Color32::WHITE,
        );
    }

    fn tela_apps(&mut self, ui: &mut egui::Ui) {
        self.titulo(ui, "Apps", "Ligue, desligue e veja os logs.");
        let apps = self.apps.clone();
        if apps.is_empty() {
            ui.label("Nenhum app carregado ainda.");
        }
        let mut acao: Option<Value> = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let pal = self.paleta();
                cartao(paleta_de(self.escuro), ui, |ui| {
                    for (i, app) in apps.iter().enumerate() {
                        if i > 0 {
                            ui.separator();
                        }
                        let id = app["id"].as_str().unwrap_or("").to_string();
                        let titulo = app["title"].as_str().unwrap_or(&id).to_string();
                        let rodando = app["running"] == true;
                        ui.horizontal(|ui| {
                            self.icone_app(ui, app, &titulo);
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new(&titulo).strong().color(pal.texto));
                                ui.horizontal(|ui| {
                                    let (ret, _) = ui.allocate_exact_size(
                                        egui::vec2(8.0, 8.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().circle_filled(
                                        ret.center(),
                                        4.0,
                                        if rodando {
                                            egui::Color32::from_rgb(10, 160, 110)
                                        } else {
                                            egui::Color32::from_rgb(220, 38, 38)
                                        },
                                    );
                                    ui.label(
                                        egui::RichText::new(if rodando {
                                            "ligado"
                                        } else {
                                            "desligado"
                                        })
                                        .size(12.0)
                                        .color(pal.suave),
                                    );
                                });
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if botao_vazado(paleta_de(self.escuro), ui, "Logs") {
                                        acao = Some(json!({"cmd": "app_logs", "id": id}));
                                    }
                                    if botao_vazado(paleta_de(self.escuro), ui, "Reiniciar") {
                                        acao = Some(json!({"cmd": "app_status", "id": id,
                                        "action": "restart"}));
                                    }
                                    if botao_principal(
                                        ui,
                                        if rodando { "Desligar" } else { "Ligar" },
                                    ) {
                                        acao = Some(json!({"cmd": "app_status", "id": id,
                                        "action": if rodando { "stop" } else { "start" }}));
                                    }
                                },
                            );
                        });
                    }
                });
                if !self.logs.is_empty() {
                    ui.add_space(10.0);
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgb(10, 18, 24))
                        .corner_radius(12)
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .max_height(180.0)
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(&self.logs)
                                            .monospace()
                                            .size(11.0)
                                            .color(egui::Color32::from_rgb(183, 228, 199)),
                                    );
                                });
                        });
                }
            });
        if let Some(cmd) = acao {
            self.comando(cmd);
        }
    }

    fn tela_arquivos(&mut self, ui: &mut egui::Ui) {
        self.titulo(ui, "Arquivos", "Escolha o disco ou a pasta.");
        if self.raizes.is_empty() {
            self.comando(json!({"cmd": "roots"}));
        }
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
            let raizes = self.raizes.clone();
            let mut escolhida: Option<String> = None;
            // Grade fixa: mesma largura e altura para todos os
            // cartões, alinhados à esquerda com respiro igual.
            // Antes cada cartão tinha o tamanho do conteúdo e a
            // fileira ficava torta.
            let largura_util = ui.available_width();
            let colunas = (((largura_util + 12.0) / 242.0).floor() as usize).max(1);
            let largura_cartao = (largura_util - (colunas as f32 - 1.0) * 12.0) / colunas as f32;
            for fileira in raizes.chunks(colunas) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for raiz in fileira {
                    let nome_bruto = raiz["name"].as_str().unwrap_or("Pasta");
                    let nome: String = if nome_bruto.chars().count() > 26 {
                        format!("{}...", nome_bruto.chars().take(25).collect::<String>())
                    } else {
                        nome_bruto.to_string()
                    };
                    let caminho = raiz["path"].as_str().unwrap_or("/DATA").to_string();
                    let disco = raiz["kind"] == "disk";
                    let usado = raiz["used_bytes"].as_f64();
                    let total = raiz["total_bytes"].as_f64();
                    let pal = self.paleta();
                    let selecionado = self.caminho.starts_with(&caminho);
                    let resp = egui::Frame::new()
                        .fill(pal.cartao)
                        .stroke(egui::Stroke::new(
                            if selecionado { 2.0_f32 } else { 1.0_f32 },
                            if selecionado {
                                egui::Color32::from_rgb(11, 126, 164)
                            } else {
                                pal.borda
                            },
                        ))
                        .corner_radius(15)
                        .inner_margin(egui::Margin::same(14))
                        .show(ui, |ui| {
                            ui.set_min_width(largura_cartao - 28.0);
                            ui.set_max_width(largura_cartao - 28.0);
                            ui.set_min_height(68.0);
                            ui.set_max_height(68.0);
                            ui.horizontal(|ui| {
                                let (ret, _) = ui.allocate_exact_size(
                                    egui::vec2(40.0, 40.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    ret,
                                    12.0,
                                    if disco {
                                        egui::Color32::from_rgb(11, 126, 164)
                                    } else {
                                        egui::Color32::from_rgb(10, 160, 110)
                                    },
                                );
                                ui.painter().text(
                                    ret.center(),
                                    egui::Align2::CENTER_CENTER,
                                    if disco { "▣" } else { "▤" },
                                    egui::FontId::proportional(20.0),
                                    egui::Color32::WHITE,
                                );
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(&nome)
                                            .strong()
                                            .color(pal.texto),
                                    );
                                    ui.label(
                                        egui::RichText::new(if disco {
                                            if usado.is_some() && total.is_some() {
                                                format!("{} de {}", gb(usado), gb(total))
                                            } else {
                                                caminho.clone()
                                            }
                                        } else {
                                            caminho.clone()
                                        })
                                        .size(12.0)
                                        .color(pal.suave),
                                    );
                                });
                            });
                            if disco {
                                if let (Some(u), Some(t)) = (usado, total) {
                                    if t > 0.0 {
                                        ui.add_space(6.0);
                                        let (ret, _) = ui.allocate_exact_size(
                                            egui::vec2(ui.available_width(), 7.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(ret, 99.0, pal.trilha);
                                        let mut cheio = ret;
                                        cheio.set_width(ret.width() * (u / t) as f32);
                                        ui.painter().rect_filled(
                                            cheio,
                                            99.0,
                                            egui::Color32::from_rgb(11, 126, 164),
                                        );
                                    }
                                }
                            }
                        })
                        .response
                        .interact(egui::Sense::click());
                        if resp.clicked() {
                            escolhida = Some(caminho);
                        }
                    }
                });
                ui.add_space(12.0);
            }
            if let Some(caminho) = escolhida {
                self.caminho = caminho.clone();
                self.comando(json!({"cmd": "files", "path": caminho}));
            }
            ui.add_space(12.0);
            // SMB fácil: um botão resolve letra, compartilhamento e
            // credencial, mapeia e abre no Explorer.
            let pal = self.paleta();
            cartao(paleta_de(self.escuro), ui, |ui| {
                ui.label(
                    egui::RichText::new("Disco no Windows, por SMB")
                        .strong()
                        .size(15.0)
                        .color(pal.texto),
                );
                ui.label(
                    egui::RichText::new(
                        "Um toque mapeia o disco do servidor como letra do Windows e abre no Explorer, igual ao cliente oficial. Usa o endereço da conexão atual, rede local ou Tailscale.",
                    )
                    .size(12.5)
                    .color(pal.suave),
                );
                ui.add_space(8.0);
                match self.smb_mapeado.clone() {
                    Some(letra) => {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Mapeado como {letra} de {}",
                                    self.smb_share
                                ))
                                .strong()
                                .color(egui::Color32::from_rgb(10, 160, 110)),
                            );
                            if botao_principal(ui, "Abrir no Explorer") {
                                abrir_url(&format!("{letra}\\"));
                            }
                            if botao_vazado(paleta_de(self.escuro), ui, "Desmapear") {
                                self.tarefa_smb("desmapear");
                            }
                        });
                    }
                    None => {
                        if botao_principal(ui, "Mapear e abrir") {
                            self.tarefa_smb_facil();
                        }
                    }
                }
                if !self.smb_status.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(&self.smb_status)
                            .size(12.5)
                            .color(pal.suave),
                    );
                }
                ui.add_space(6.0);
                if botao_vazado(
                    paleta_de(self.escuro),
                    ui,
                    if self.smb_avancado {
                        "Esconder opções avançadas"
                    } else {
                        "Opções avançadas"
                    },
                ) {
                    self.smb_avancado = !self.smb_avancado;
                }
                if self.smb_avancado {
                    ui.add_space(8.0);
                    campo(paleta_de(self.escuro), ui, "Compartilhamento", &mut self.smb_share, false);
                    campo(paleta_de(self.escuro), ui, "Letra do disco", &mut self.smb_letter, false);
                    campo(paleta_de(self.escuro), ui, "Usuário do SMB", &mut self.smb_user, false);
                    campo(paleta_de(self.escuro), ui, "Senha do SMB", &mut self.smb_password, true);
                    ui.checkbox(
                        &mut self.smb_persistent,
                        "Reconectar ao entrar no Windows",
                    );
                    ui.horizontal(|ui| {
                        if botao_vazado(paleta_de(self.escuro), ui, "Mapear com estas opções") {
                            self.salvar_config();
                            self.tarefa_smb("mapear");
                        }
                        if botao_vazado(paleta_de(self.escuro), ui, "Ver estado") {
                            self.tarefa_smb("estado");
                        }
                    });
                }
            });
            ui.add_space(12.0);
            cartao(paleta_de(self.escuro), ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Pasta:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.caminho)
                            .desired_width(300.0)
                            .margin(egui::Margin::symmetric(13, 12)),
                    );
                    if botao_vazado(paleta_de(self.escuro), ui, "Abrir") {
                        let caminho = self.caminho.clone();
                        self.comando(json!({"cmd": "files", "path": caminho}));
                    }
                    if botao_vazado(paleta_de(self.escuro), ui, "Voltar") {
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
                });
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(
                        "Baixar salva na pasta Downloads. Também dá para arrastar arquivos para esta janela para enviar.",
                    )
                    .size(12.5)
                    .color(pal.suave),
                );
                ui.horizontal(|ui| {
                    ui.label("Enviar arquivo do PC:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.upload_path)
                            .desired_width(260.0)
                            .margin(egui::Margin::symmetric(13, 12)),
                    );
                    #[cfg(windows)]
                    if botao_vazado(paleta_de(self.escuro), ui, "Escolher arquivo") {
                        // Seletor nativo em outra thread, sem travar
                        // a interface. O caminho escolhido preenche
                        // o campo e o Enviar faz o resto.
                        let tx = self.escolha_tx.clone();
                        std::thread::spawn(move || {
                            if let Some(caminho) =
                                rfd::FileDialog::new().set_title("Escolher arquivo").pick_file()
                            {
                                let _ = tx.send(caminho.to_string_lossy().to_string());
                            }
                        });
                    }
                    if botao_vazado(paleta_de(self.escuro), ui, "Enviar") {
                        match std::fs::read(&self.upload_path) {
                            Ok(bytes) => {
                                let nome = std::path::Path::new(&self.upload_path)
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| "arquivo".into());
                                let dir = self.caminho.clone();
                                self.comando(json!({"cmd": "upload", "dir": dir,
                                    "filename": nome,
                                    "base64": farol_core::base64_encode(&bytes)}));
                            }
                            Err(e) => {
                                self.aviso = format!("Não deu para ler o arquivo: {e}")
                            }
                        }
                    }
                });
                ui.separator();
                let arquivos = self.arquivos.clone();
                let mut abrir: Option<String> = None;
                let mut acao_download: Option<String> = None;
                if arquivos.is_empty() {
                    ui.label(
                        egui::RichText::new("Esta pasta está vazia.").color(pal.suave),
                    );
                }
                for item in &arquivos {
                    let nome = item["name"].as_str().unwrap_or("").to_string();
                    let pasta = item["is_dir"] == true;
                    ui.horizontal(|ui| {
                        let (ret, _) =
                            ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            ret,
                            10.0,
                            if pasta {
                                egui::Color32::from_rgb(10, 160, 110)
                            } else {
                                egui::Color32::from_rgb(93, 113, 128)
                            },
                        );
                        ui.painter().text(
                            ret.center(),
                            egui::Align2::CENTER_CENTER,
                            if pasta { "▤" } else { "▦" },
                            egui::FontId::proportional(16.0),
                            egui::Color32::WHITE,
                        );
                        if pasta {
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(&nome)
                                            .strong()
                                            .color(pal.texto),
                                    )
                                    .frame(false),
                                )
                                .clicked()
                            {
                                abrir = item["path"].as_str().map(str::to_string);
                            }
                        } else {
                            ui.label(egui::RichText::new(&nome).color(pal.texto));
                            ui.label(
                                egui::RichText::new(gb(texto_numero(item, "size_bytes")))
                                    .size(12.0)
                                    .color(pal.suave),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if botao_vazado(paleta_de(self.escuro), ui, "Baixar") {
                                        if let Some(caminho) = item["path"].as_str() {
                                            acao_download = Some(caminho.to_string());
                                        }
                                    }
                                },
                            );
                        }
                    });
                }
                if let Some(caminho) = abrir {
                    self.caminho = caminho.clone();
                    self.comando(json!({"cmd": "files", "path": caminho}));
                }
                if let Some(caminho) = acao_download {
                    self.comando(json!({"cmd": "download", "path": caminho}));
                }
            });
        });
    }

    fn tela_atalhos(&mut self, ui: &mut egui::Ui) {
        self.titulo(ui, "Atalhos", "Seus serviços em um toque.");
        let apps = self.apps.clone();
        let pal = self.paleta();
        cartao(paleta_de(self.escuro), ui, |ui| {
            for (i, (id, nome, detalhe)) in [
                ("jellyfin", "Jellyfin", "Filmes e séries"),
                ("qbittorrent", "qBittorrent", "Downloads"),
                ("domus", "Domus", "Casa inteligente"),
            ]
            .iter()
            .enumerate()
            {
                if i > 0 {
                    ui.separator();
                }
                let app = apps.iter().find(|a| a["id"].as_str() == Some(id));
                let url = app.and_then(|a| a["web_url"].as_str()).map(str::to_string);
                ui.horizontal(|ui| {
                    if let Some(app) = app {
                        self.icone_app(ui, app, nome);
                    }
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(*nome).strong().color(pal.texto));
                        ui.label(
                            egui::RichText::new(if url.is_some() {
                                detalhe.to_string()
                            } else {
                                format!("{detalhe}, endereço ainda não descoberto")
                            })
                            .size(12.0)
                            .color(pal.suave),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(url) = &url {
                            if botao_principal(ui, "Abrir") {
                                abrir_url(url);
                            }
                        }
                    });
                });
            }
        });
        ui.add_space(12.0);
        cartao(paleta_de(self.escuro), ui, |ui| {
            ui.label(
                egui::RichText::new("Por que atalhos?")
                    .strong()
                    .size(15.0)
                    .color(pal.texto),
            );
            ui.label(
                egui::RichText::new(
                    "O endereço muda entre casa e Tailscale. O app sabe qual está valendo e abre cada serviço no endereço certo.",
                )
                .size(12.5)
                .color(pal.suave),
            );
        });
    }

    fn tela_ajustes(&mut self, ui: &mut egui::Ui) {
        self.titulo(ui, "Ajustes", "");
        let pal = self.paleta();
        cartao(paleta_de(self.escuro), ui, |ui| {
            if ui.checkbox(&mut self.escuro, "Tema escuro").changed() {
                self.salvar_config();
            }
            if ui
                .checkbox(
                    &mut self.fechar_para_bandeja,
                    "Fechar esconde para a bandeja",
                )
                .changed()
            {
                self.salvar_config();
            }
            if ui
                .checkbox(
                    &mut self.reconectar,
                    "Reconectar automaticamente no último servidor",
                )
                .changed()
            {
                self.salvar_config();
            }
            if ui
                .checkbox(
                    &mut self.iniciar_com_windows,
                    "Iniciar com o Windows, direto na bandeja",
                )
                .changed()
            {
                definir_autostart(self.iniciar_com_windows);
                self.salvar_config();
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if botao_vazado(paleta_de(self.escuro), ui, "Procurar atualização") {
                    self.comando(json!({"cmd": "check_update", "repo": ""}));
                }
                if botao_vazado(paleta_de(self.escuro), ui, "Sair da conta") {
                    self.comando(json!({"cmd": "logout"}));
                }
            });
            if !self.atualizacao_url.is_empty() {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(format!(
                        "Versão nova disponível: {}",
                        self.atualizacao_versao
                    ))
                    .size(13.0)
                    .color(pal.texto),
                );
                let rotulo = if self.baixando_atualizacao {
                    "Baixando instalador..."
                } else {
                    "Baixar instalador"
                };
                if botao_principal(ui, rotulo) && !self.baixando_atualizacao {
                    self.baixando_atualizacao = true;
                    self.aviso = "Baixando o instalador...".into();
                    baixar_e_abrir_instalador(
                        self.atualizacao_url.clone(),
                        self.aviso_tx.clone(),
                        ui.ctx().clone(),
                    );
                }
                ui.label(
                    egui::RichText::new(
                        "O instalador baixa para a pasta Downloads e abre para você confirmar. Nada é instalado em silêncio.",
                    )
                    .size(12.0)
                    .color(pal.suave),
                );
            }
            ui.label(
                egui::RichText::new(format!(
                    "Versão {} (cliente independente para ZimaOS).",
                    farol_core::VERSION
                ))
                .size(12.0)
                .color(pal.suave),
            );
        });
        ui.add_space(12.0);
        cartao(paleta_de(self.escuro), ui, |ui| {
            ui.label(
                egui::RichText::new("Apoie o Farol")
                    .strong()
                    .size(15.0)
                    .color(pal.texto),
            );
            ui.label(
                egui::RichText::new(
                    "O Farol é gratuito e feito por uma pessoa só. Se ele te ajuda, considere pagar um café.",
                )
                .size(12.5)
                .color(pal.suave),
            );
            ui.add_space(8.0);
            if botao_principal(ui, "Apoiar no Ko-fi") {
                abrir_url("https://ko-fi.com/harleynascimento");
            }
        });
    }
}

fn paleta_de(escuro: bool) -> Paleta {
    if escuro {
        Paleta {
            cartao: egui::Color32::from_rgb(22, 34, 44),
            borda: egui::Color32::from_rgb(42, 61, 75),
            texto: egui::Color32::from_rgb(238, 246, 250),
            suave: egui::Color32::from_rgb(157, 180, 194),
            campo: egui::Color32::from_rgb(28, 43, 55),
            trilha: egui::Color32::from_rgb(30, 48, 62),
        }
    } else {
        Paleta {
            cartao: egui::Color32::WHITE,
            borda: egui::Color32::from_rgb(219, 228, 234),
            texto: egui::Color32::from_rgb(20, 33, 43),
            suave: egui::Color32::from_rgb(93, 113, 128),
            campo: egui::Color32::from_rgb(244, 248, 250),
            trilha: egui::Color32::from_rgb(226, 234, 240),
        }
    }
}

fn cartao(pal: Paleta, ui: &mut egui::Ui, conteudo: impl FnOnce(&mut egui::Ui)) {
    // Largura útil toda, sempre. Sem isso o cartão encolhia até o
    // conteúdo e cada tela ficava com uma largura diferente.
    let largura = (ui.available_width() - 32.0).max(200.0);
    egui::Frame::new()
        .fill(pal.cartao)
        .stroke(egui::Stroke::new(1.0_f32, pal.borda))
        .corner_radius(18)
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(largura);
            ui.set_max_width(largura);
            conteudo(ui);
        });
}

fn cartao_fixo(pal: Paleta, ui: &mut egui::Ui, largura: f32, conteudo: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(pal.cartao)
        .stroke(egui::Stroke::new(1.0_f32, pal.borda))
        .corner_radius(18)
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_min_width(largura);
            ui.set_max_width(largura);
            // Vertical sempre: dentro de uma linha de cartões, o
            // conteúdo herdava o layout horizontal e os itens se
            // sobrepunham um do lado do outro.
            ui.vertical(|ui| {
                ui.set_min_width(largura);
                ui.set_max_width(largura);
                conteudo(ui);
            });
        });
}

fn botao_principal(ui: &mut egui::Ui, rotulo: &str) -> bool {
    ui.add(
        egui::Button::new(
            egui::RichText::new(rotulo)
                .strong()
                .color(egui::Color32::WHITE),
        )
        .fill(egui::Color32::from_rgb(11, 126, 164))
        .corner_radius(15)
        .min_size(egui::vec2(0.0, 50.0)),
    )
    .clicked()
}

fn botao_vazado(pal: Paleta, ui: &mut egui::Ui, rotulo: &str) -> bool {
    ui.add(
        egui::Button::new(egui::RichText::new(rotulo).strong().color(pal.texto))
            .fill(egui::Color32::TRANSPARENT)
            .stroke(egui::Stroke::new(
                1.0_f32,
                egui::Color32::from_rgb(207, 219, 227),
            ))
            .corner_radius(15)
            .min_size(egui::vec2(0.0, 48.0)),
    )
    .clicked()
}

fn campo(pal: Paleta, ui: &mut egui::Ui, rotulo: &str, valor: &mut String, senha: bool) {
    ui.label(egui::RichText::new(rotulo).size(12.0).color(pal.suave));
    ui.add(
        egui::TextEdit::singleline(valor)
            .password(senha)
            .desired_width((ui.available_width()).max(200.0))
            .margin(egui::Margin::symmetric(13, 12))
            .background_color(pal.campo),
    );
    ui.add_space(4.0);
}

#[derive(Clone, Copy)]
struct Paleta {
    cartao: egui::Color32,
    borda: egui::Color32,
    texto: egui::Color32,
    suave: egui::Color32,
    campo: egui::Color32,
    trilha: egui::Color32,
}

fn visuals_farol(escuro: bool) -> egui::Visuals {
    let destaque = egui::Color32::from_rgb(11, 126, 164);
    let mut v = if escuro {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    if escuro {
        v.panel_fill = egui::Color32::from_rgb(12, 20, 27);
        v.window_fill = egui::Color32::from_rgb(22, 34, 44);
        v.extreme_bg_color = egui::Color32::from_rgb(16, 26, 34);
        v.faint_bg_color = egui::Color32::from_rgb(28, 42, 54);
    } else {
        v.panel_fill = egui::Color32::from_rgb(238, 242, 245);
        v.window_fill = egui::Color32::from_rgb(238, 242, 245);
        v.extreme_bg_color = egui::Color32::WHITE;
        v.faint_bg_color = egui::Color32::WHITE;
    }
    v.override_text_color = Some(if escuro {
        egui::Color32::from_rgb(238, 246, 250)
    } else {
        egui::Color32::from_rgb(20, 33, 43)
    });
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(
        1.0_f32,
        if escuro {
            egui::Color32::from_rgb(42, 61, 75)
        } else {
            egui::Color32::from_rgb(219, 228, 234)
        },
    );
    v.selection.bg_fill = destaque;
    v.selection.stroke = egui::Stroke::new(1.0_f32, egui::Color32::WHITE);
    v.hyperlink_color = destaque;
    for widget in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        widget.corner_radius = egui::CornerRadius::same(13);
    }
    v.widgets.inactive.bg_fill = if escuro {
        egui::Color32::from_rgb(28, 42, 54)
    } else {
        egui::Color32::WHITE
    };
    v.widgets.hovered.bg_fill = destaque.gamma_multiply(0.25);
    v.widgets.active.bg_fill = destaque;
    v
}

fn executar_smb(
    acao: &str,
    letra: &str,
    unc: &str,
    usuario: &str,
    senha: &str,
    persistente: bool,
) -> String {
    #[cfg(not(windows))]
    {
        let _ = (acao, letra, unc, usuario, senha, persistente);
        "O mapeamento SMB só existe na versão Windows.".into()
    }
    #[cfg(windows)]
    {
        let mut cmd = std::process::Command::new("net");
        match acao {
            "mapear" | "mapear_e_abrir" => {
                cmd.arg("use").arg(letra).arg(unc);
                if !usuario.is_empty() {
                    cmd.arg(format!("/user:{usuario}"));
                    if !senha.is_empty() {
                        cmd.arg(senha);
                    }
                }
                cmd.arg(if persistente {
                    "/persistent:yes"
                } else {
                    "/persistent:no"
                });
            }
            "desmapear" => {
                cmd.arg("use").arg(letra).arg("/delete").arg("/y");
            }
            _ => {
                cmd.arg("use").arg(letra);
            }
        }
        match cmd.output() {
            Ok(saida) => {
                let texto = String::from_utf8_lossy(&saida.stdout).trim().to_string();
                let erro = String::from_utf8_lossy(&saida.stderr).trim().to_string();
                if saida.status.success() {
                    match acao {
                        "mapear_e_abrir" => {
                            abrir_url(&format!("{letra}\\"));
                            format!("Disco {letra} mapeado para {unc} e aberto no Explorer.")
                        }
                        "mapear" => format!("Disco {letra} mapeado para {unc}."),
                        "desmapear" => format!("Disco {letra} desmapeado."),
                        _ => {
                            if texto.is_empty() {
                                format!("Disco {letra} sem mapeamento.")
                            } else {
                                texto
                            }
                        }
                    }
                } else if erro.contains("85") || texto.contains("85") {
                    format!("A letra {letra} já está em uso. Escolha outra letra.")
                } else if erro.contains("1219") || texto.contains("1219") {
                    "O Windows já tem outra credencial para este servidor. Desmapeie o disco antigo ou use o mesmo usuário.".into()
                } else if erro.contains("1326") || texto.contains("1326") {
                    "Usuário ou senha do SMB não conferem.".into()
                } else {
                    let detalhe = if erro.is_empty() { texto } else { erro };
                    format!("Não deu para concluir o SMB: {detalhe}")
                }
            }
            Err(e) => format!("Não deu para chamar o Windows para o SMB: {e}"),
        }
    }
}

fn definir_autostart(ligar: bool) {
    #[cfg(windows)]
    {
        if ligar {
            if let Ok(exe) = std::env::current_exe() {
                let valor = format!("\"{}\" --minimized", exe.display());
                let _ = std::process::Command::new("reg")
                    .args([
                        "add",
                        "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
                        "/v",
                        "Farol",
                        "/t",
                        "REG_SZ",
                        "/d",
                        &valor,
                        "/f",
                    ])
                    .output();
            }
        } else {
            let _ = std::process::Command::new("reg")
                .args([
                    "delete",
                    "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
                    "/v",
                    "Farol",
                    "/f",
                ])
                .output();
        }
    }
    #[cfg(not(windows))]
    let _ = ligar;
}

fn main() -> eframe::Result {
    #[cfg(windows)]
    if restaurar_instancia_existente() {
        return Ok(());
    }
    // A configuração é lida antes de criar a janela para ela já
    // nascer invisível e minimizar no primeiro quadro, sem
    // piscar. Antes só o argumento contava e a janela nascia
    // visível mesmo com a opção ligada.
    let config_minimizado = std::fs::read_to_string(App::caminho_config())
        .ok()
        .and_then(|texto| serde_json::from_str::<Value>(&texto).ok())
        .and_then(|v| v["iniciar_com_windows"].as_bool())
        .unwrap_or(false);
    let minimizado = std::env::args().any(|a| a == "--minimized") || config_minimizado;
    // Ícone da janela, o mesmo do executável e da bandeja, para a
    // barra de título e a barra de tarefas mostrarem o farol.
    let icone_janela = image::load_from_memory(include_bytes!("../../assets/icon.png"))
        .ok()
        .map(|img| {
            let rgba = img
                .resize_exact(64, 64, image::imageops::FilterType::Lanczos3)
                .to_rgba8();
            let (largura, altura) = rgba.dimensions();
            std::sync::Arc::new(egui::IconData {
                rgba: rgba.into_raw(),
                width: largura,
                height: altura,
            })
        });
    let mut viewport = egui::ViewportBuilder::default();
    if let Some(icone) = icone_janela {
        viewport = viewport.with_icon(icone);
    }
    let options = eframe::NativeOptions {
        viewport: viewport
            .with_inner_size([880.0, 560.0])
            .with_min_inner_size([880.0, 560.0])
            .with_max_inner_size([880.0, 560.0])
            .with_visible(!minimizado)
            .with_maximized(false)
            .with_fullscreen(false)
            .with_maximize_button(false)
            .with_minimize_button(true)
            .with_resizable(false)
            .with_title("Farol"),
        ..Default::default()
    };
    eframe::run_native(
        "Farol",
        options,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))),
    )
}
