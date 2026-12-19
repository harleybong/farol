//! Núcleo compartilhado do cliente ZimaOS (cliente independente para ZimaOS).
//!
//! Android e Windows usam este mesmo código: conversa com a API do
//! ZimaOS, escolha do endereço (rede local primeiro, Tailscale
//! depois), painel, apps e arquivos básicos. As interfaces só
//! desenham telas e chamam comandos JSON pela `Session`, no mesmo
//! padrão do Recomp Save Sync e do TVRemoteFree.
//!
//! Endpoints conferidos em 18/12/2026 contra a documentação e
//! relatos de uso real da API: login em `POST /v1/users/login` com
//! token devolvido em `data.token.access_token` e enviado cru no
//! cabeçalho `Authorization`, sem prefixo Bearer; apps em
//! `GET /v2/app_management/compose` e ligar, desligar e reiniciar
//! em `PUT /v2/app_management/compose/{id}/status`. Painel e
//! arquivos usam rotas conhecidas da família CasaOS e ZimaOS com
//! leitura tolerante do JSON, porque o formato muda entre versões.
//! Nada disso foi testado ainda contra um servidor real nesta
//! versão 0.1; o modo de exemplo cobre a interface sem servidor.

use std::io::Read;
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Value};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Endereços que o usuário configurou. Vazios são ignorados.
#[derive(Debug, Clone, Default)]
pub struct ServerConfig {
    pub local_addr: String,
    pub tailscale_addr: String,
    pub username: String,
}

impl ServerConfig {
    /// Candidatos em ordem de tentativa: rede local, depois
    /// Tailscale. Sem repetição.
    pub fn candidates(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for raw in [&self.local_addr, &self.tailscale_addr] {
            if let Some(base) = normalize_base(raw) {
                if !out.contains(&base) {
                    out.push(base);
                }
            }
        }
        out
    }
}

/// Aceita "192.168.1.10", "192.168.1.10:80", "servidor.ts.net" ou
/// URL completa e devolve a base sem barra no fim.
pub fn normalize_base(raw: &str) -> Option<String> {
    let s = raw.trim().trim_end_matches('/');
    if s.is_empty() {
        return None;
    }
    if s.starts_with("http://") || s.starts_with("https://") {
        Some(s.to_string())
    } else {
        Some(format!("http://{s}"))
    }
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Dashboard {
    pub server_name: Option<String>,
    pub cpu_percent: Option<f64>,
    pub mem_used_bytes: Option<u64>,
    pub mem_total_bytes: Option<u64>,
    pub temp_celsius: Option<f64>,
    pub net_down_bps: Option<f64>,
    pub net_up_bps: Option<f64>,
    pub disks: Vec<DiskInfo>,
    pub demo: bool,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct DiskInfo {
    pub name: String,
    pub used_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct AppInfo {
    pub id: String,
    pub title: String,
    pub status: String,
    pub running: bool,
    pub web_url: Option<String>,
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct FileInfo {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size_bytes: Option<u64>,
}

pub fn demo_dashboard() -> Dashboard {
    Dashboard {
        server_name: None,
        cpu_percent: Some(23.0),
        mem_used_bytes: Some(5_100_000_000),
        mem_total_bytes: Some(8_000_000_000),
        temp_celsius: Some(52.0),
        net_down_bps: Some(84_000_000.0),
        net_up_bps: Some(12_000_000.0),
        disks: vec![DiskInfo {
            name: "Disco do sistema (exemplo)".into(),
            used_bytes: Some(294_000_000_000),
            total_bytes: Some(500_000_000_000),
        }],
        demo: true,
    }
}

pub fn demo_apps() -> Vec<AppInfo> {
    [
        ("jellyfin", "Jellyfin", true),
        ("qbittorrent", "qBittorrent", true),
        ("domus", "Domus", true),
        ("tailscale", "Tailscale", true),
        ("openclaw", "OpenClaw", false),
    ]
    .into_iter()
    .map(|(id, title, running)| AppInfo {
        id: id.into(),
        title: title.into(),
        status: if running { "running" } else { "stopped" }.into(),
        running,
        web_url: None,
        icon_url: None,
    })
    .collect()
}

pub fn demo_files(path: &str) -> Vec<FileInfo> {
    let base = if path.is_empty() { "/DATA" } else { path };
    [
        ("Filmes", true, None),
        ("Fotos", true, None),
        ("video-exemplo.mp4", false, Some(1_400_000_000)),
        ("documento-exemplo.pdf", false, Some(2_800_000)),
    ]
    .into_iter()
    .map(|(name, is_dir, size)| FileInfo {
        name: name.into(),
        path: format!("{}/{}", base.trim_end_matches('/'), name),
        is_dir,
        size_bytes: size,
    })
    .collect()
}

#[derive(Clone)]
pub struct Client {
    base: String,
    token: String,
    agent: ureq::Agent,
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(4))
        .timeout_read(Duration::from_secs(20))
        .build()
}

fn http_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            let trecho: String = body.chars().take(180).collect();
            if trecho.trim().is_empty() {
                format!("O servidor respondeu com erro {code}.")
            } else {
                format!("O servidor respondeu com erro {code}: {trecho}")
            }
        }
        ureq::Error::Transport(t) => format!("Não deu para falar com o servidor: {t}"),
    }
}

impl Client {
    pub fn base(&self) -> &str {
        &self.base
    }

    pub fn login(base: &str, username: &str, password: &str) -> Result<Client, String> {
        let agent = agent();
        let resp = agent
            .post(&format!("{base}/v1/users/login"))
            .send_json(json!({"username": username, "password": password}))
            .map_err(|e| match e {
                ureq::Error::Status(401 | 403, _) => "Usuário ou senha não conferem.".to_string(),
                other => http_error(other),
            })?;
        let value: Value = resp
            .into_json()
            .map_err(|e| format!("Resposta de login inesperada: {e}"))?;
        let token = value
            .pointer("/data/token/access_token")
            .and_then(Value::as_str)
            .ok_or("O servidor não devolveu o token de acesso.")?
            .to_string();
        Ok(Client {
            base: base.to_string(),
            token,
            agent,
        })
    }

    /// Tenta cada candidato em ordem e fica no primeiro que logar.
    pub fn connect(config: &ServerConfig, password: &str) -> Result<Client, String> {
        let candidates = config.candidates();
        if candidates.is_empty() {
            return Err("Informe o endereço do servidor.".into());
        }
        let mut last = String::new();
        for base in &candidates {
            match Client::login(base, &config.username, password) {
                Ok(client) => return Ok(client),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn get_json(&self, path: &str) -> Result<Value, String> {
        self.agent
            .get(&format!("{}{}", self.base, path))
            .set("Authorization", &self.token)
            .call()
            .map_err(http_error)?
            .into_json()
            .map_err(|e| format!("Resposta inesperada do servidor: {e}"))
    }

    pub fn power(&self, action: &str) -> Result<Value, String> {
        // Rota lida no pacote da interface web do próprio ZimaOS:
        // PUT /v1/sys/state/restart e PUT /v1/sys/state/off.
        let estado = match action {
            "restart" => "restart",
            "shutdown" => "off",
            _ => return Err("Ação de energia desconhecida.".into()),
        };
        self.agent
            .put(&format!("{}/v1/sys/state/{}", self.base, estado))
            .set("Authorization", &self.token)
            .send_json(json!({}))
            .map_err(http_error)?;
        Ok(json!({"power": action}))
    }

    pub fn dashboard(&self) -> Result<Dashboard, String> {
        // Fontes separadas por assunto: uso (CPU, memória, rede) de um lado,
        // armazenamento e hardware do outro. Misturar tudo fazia o objeto de
        // memória, que também tem total e livre, virar disco no painel.
        let mut uso = Vec::new();
        for rota in [
            "/v1/sys/utilization",
            "/v1/sys/hardware/usage",
            "/v1/sys/cpu",
            "/v1/sys/mem",
            "/v1/sys/net",
        ] {
            if let Ok(valor) = self.get_json(rota) {
                uso.push(valor);
            }
        }
        let mut hardware = Vec::new();
        for rota in ["/v1/storage?system=true", "/v1/sys/hardware/info"] {
            if let Ok(valor) = self.get_json(rota) {
                hardware.push(valor);
            }
        }
        if uso.is_empty() && hardware.is_empty() {
            return Err("O servidor não devolveu os dados do painel.".into());
        }
        Ok(parse_dashboard(&Value::Array(uso), &Value::Array(hardware)))
    }

    pub fn roots(&self) -> Vec<Value> {
        let mut pastas = vec![
            json!({"name": "Dados", "path": "/DATA", "kind": "folder"}),
            json!({"name": "Mídia", "path": "/Media", "kind": "folder"}),
        ];
        for rota in ["/v1/storage", "/v1/storage?system=true", "/v1/sys/disk"] {
            if let Ok(valor) = self.get_json(rota) {
                fn coletar(valor: &Value, pastas: &mut Vec<Value>) {
                    match valor {
                        Value::Object(mapa) => {
                            let caminho = mapa
                                .get("mount_point")
                                .or_else(|| mapa.get("mountPoint"))
                                .or_else(|| mapa.get("path"))
                                .and_then(Value::as_str);
                            if let Some(caminho) = caminho {
                                if caminho.contains("/media/")
                                    || caminho.starts_with("/mnt/")
                                        && !pastas.iter().any(|p| p["path"] == caminho)
                                {
                                    let nome = caminho
                                        .trim_end_matches('/')
                                        .rsplit('/')
                                        .next()
                                        .unwrap_or(caminho);
                                    let total = mapa
                                        .get("size")
                                        .or_else(|| mapa.get("total"))
                                        .and_then(as_u64);
                                    let livre = mapa
                                        .get("avail")
                                        .or_else(|| mapa.get("available"))
                                        .or_else(|| mapa.get("free"))
                                        .and_then(as_u64);
                                    let usado = match (total, livre) {
                                        (Some(t), Some(l)) => Some(t.saturating_sub(l)),
                                        _ => mapa.get("used").and_then(as_u64),
                                    };
                                    pastas.push(json!({
                                        "name": nome,
                                        "path": caminho,
                                        "kind": "disk",
                                        "used_bytes": usado,
                                        "total_bytes": total
                                    }));
                                }
                            }
                            for v in mapa.values() {
                                coletar(v, pastas);
                            }
                        }
                        Value::Array(itens) => {
                            for v in itens {
                                coletar(v, pastas);
                            }
                        }
                        _ => {}
                    }
                }
                coletar(&valor, &mut pastas);
            }
        }
        if !pastas.iter().any(|p| p["kind"] == "disk") {
            if let Ok(itens) = self.files("/media") {
                for item in itens.into_iter().filter(|i| i.is_dir) {
                    pastas.push(json!({
                        "name": item.name,
                        "path": item.path,
                        "kind": "disk"
                    }));
                }
            }
        }
        pastas
    }

    pub fn apps(&self) -> Result<Vec<AppInfo>, String> {
        let value = self.get_json("/v2/app_management/compose")?;
        Ok(parse_apps(&value, &self.base))
    }

    pub fn set_app_status(&self, id: &str, action: &str) -> Result<(), String> {
        if !matches!(action, "start" | "stop" | "restart") {
            return Err(format!("Ação desconhecida: {action}"));
        }
        self.agent
            .put(&format!(
                "{}/v2/app_management/compose/{}/status",
                self.base,
                url_escape(id)
            ))
            .set("Authorization", &self.token)
            .send_json(json!({"status": action}))
            .map_err(http_error)?;
        Ok(())
    }

    pub fn app_logs(&self, id: &str) -> Result<String, String> {
        let resp = self
            .agent
            .get(&format!(
                "{}/v2/app_management/compose/{}/logs?lines=100",
                self.base,
                url_escape(id)
            ))
            .set("Authorization", &self.token)
            .call()
            .map_err(http_error)?;
        let text = resp
            .into_string()
            .map_err(|e| format!("Não deu para ler os logs: {e}"))?;
        if let Ok(value) = serde_json::from_str::<Value>(&text) {
            if let Some(s) = find_string(&value, &["logs", "log", "data"]) {
                return Ok(s);
            }
        }
        Ok(text)
    }

    pub fn files(&self, path: &str) -> Result<Vec<FileInfo>, String> {
        let path = if path.is_empty() { "/DATA" } else { path };
        let mut ultimo_erro = String::new();
        for rota in ["/v2_1/files/file", "/v3/file", "/v1/file"] {
            match self.get_json(&format!("{rota}?path={}", url_escape(path))) {
                Ok(value) => {
                    let arquivos = parse_files(&value, path);
                    if !arquivos.is_empty() {
                        return Ok(arquivos);
                    }
                }
                Err(e) => ultimo_erro = e,
            }
        }
        if ultimo_erro.is_empty() {
            Ok(Vec::new())
        } else {
            Err(ultimo_erro)
        }
    }

    pub fn download(&self, path: &str) -> Result<Vec<u8>, String> {
        let resp = self
            .agent
            .get(&format!(
                "{}/v2_1/files/file/download?path={}",
                self.base,
                url_escape(path)
            ))
            .set("Authorization", &self.token)
            .call()
            .map_err(http_error)?;
        let mut buf = Vec::new();
        resp.into_reader()
            .take(2_000_000_000)
            .read_to_end(&mut buf)
            .map_err(|e| format!("Falha ao baixar o arquivo: {e}"))?;
        Ok(buf)
    }

    pub fn upload(&self, dir: &str, filename: &str, bytes: &[u8]) -> Result<(), String> {
        // A interface oficial manda o destino como campo path do
        // formulário, antes do arquivo, sem nada na URL. Mandar na
        // URL dava erro 400 de caminho inválido no servidor real.
        let boundary = "farol-fronteira-0-1";
        let mut body = Vec::new();
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"path\"\r\n\r\n{dir}\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(bytes);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        self.agent
            .post(&format!("{}/v2_1/files/file/uploadV2", self.base))
            .set("Authorization", &self.token)
            .set(
                "Content-Type",
                &format!("multipart/form-data; boundary={boundary}"),
            )
            .send_bytes(&body)
            .map_err(http_error)?;
        Ok(())
    }
}

fn url_escape(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn as_f64(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str()?.parse().ok())
}

fn as_u64(v: &Value) -> Option<u64> {
    v.as_u64()
        .or_else(|| v.as_f64().map(|f| f as u64))
        .or_else(|| v.as_str()?.parse().ok())
}

/// Procura uma chave numérica em qualquer profundidade, com os
/// nomes candidatos em ordem de preferência.
fn find_number(value: &Value, keys: &[&str]) -> Option<f64> {
    for key in keys {
        if let Some(found) = find_key(value, key) {
            if let Some(n) = as_f64(found) {
                return Some(n);
            }
        }
    }
    None
}

fn find_key<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Object(map) => {
            if let Some(v) = map.get(key) {
                return Some(v);
            }
            map.values().find_map(|v| find_key(v, key))
        }
        Value::Array(items) => items.iter().find_map(|v| find_key(v, key)),
        _ => None,
    }
}

fn find_string(value: &Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(found) = find_key(value, key) {
            if let Some(s) = found.as_str() {
                if !s.is_empty() {
                    return Some(s.to_string());
                }
            }
        }
    }
    None
}

/// Nome do servidor nas respostas do painel. Primeiro os campos
/// específicos, em qualquer profundidade. O campo genérico name só
/// vale fora de objeto de disco e sem cara de caminho, para não
/// mostrar nome de disco como se fosse o servidor.
fn nome_de_interface(nome: &str) -> bool {
    // Placa de rede não é nome de servidor: eth0, wlan0, enp3s0,
    // wlp2s0, lo, docker0, veth, br, tailscale0 e similares.
    let n = nome.trim().to_ascii_lowercase();
    if n == "lo" {
        return true;
    }
    for prefixo in [
        "eth",
        "wlan",
        "enp",
        "ens",
        "eno",
        "wlp",
        "docker",
        "veth",
        "br-",
        "tailscale",
        "zt",
        "bond",
        "tun",
        "tap",
    ] {
        if let Some(resto) = n.strip_prefix(prefixo) {
            if resto.chars().next().is_some_and(|c| c.is_ascii_digit())
                || resto.starts_with(|c: char| c.is_ascii_digit())
            {
                return true;
            }
        }
    }
    false
}

fn find_server_name(value: &Value) -> Option<String> {
    if let Some(nome) = find_string(
        value,
        &["server_name", "hostname", "host_name", "device_name"],
    ) {
        let nome = nome.trim().to_string();
        if !nome.is_empty() && !nome_de_interface(&nome) {
            return Some(nome);
        }
    }
    fn procurar(valor: &Value) -> Option<String> {
        match valor {
            Value::Object(mapa) => {
                let parece_disco = ["size", "total", "avail", "available", "mount_point"]
                    .iter()
                    .any(|k| mapa.contains_key(*k));
                // Objeto de rede tem contadores e endereço, o name
                // dele é a placa, eth0 e similares, não o servidor.
                let parece_rede = [
                    "rx_bytes",
                    "tx_bytes",
                    "bytes_recv",
                    "bytes_sent",
                    "mac",
                    "mac_address",
                    "ipv4",
                    "ipv6",
                    "ip",
                    "mtu",
                    "speed",
                ]
                .iter()
                .any(|k| mapa.contains_key(*k));
                if !parece_disco && !parece_rede {
                    if let Some(nome) = mapa.get("name").and_then(Value::as_str) {
                        let nome = nome.trim();
                        if !nome.is_empty() && !nome.starts_with('/') && !nome_de_interface(nome) {
                            return Some(nome.to_string());
                        }
                    }
                }
                mapa.values().find_map(procurar)
            }
            Value::Array(itens) => itens.iter().find_map(procurar),
            _ => None,
        }
    }
    procurar(value)
}

pub fn parse_dashboard(util: &Value, hardware: &Value) -> Dashboard {
    let mut dash = Dashboard {
        server_name: find_server_name(hardware).or_else(|| find_server_name(util)),
        cpu_percent: find_number(
            util,
            &[
                "cpu_percent",
                "percent",
                "cpu",
                "usage",
                "usedPercent",
                "cpu_usage",
            ],
        ),
        mem_used_bytes: find_number(util, &["mem_used", "used_memory", "memory_used", "used"])
            .map(|n| n as u64),
        mem_total_bytes: find_number(
            util,
            &["mem_total", "total_memory", "memory_total", "total"],
        )
        .map(|n| n as u64),
        temp_celsius: find_number(util, &["cpu_temp", "temperature", "temp"])
            .or_else(|| find_number(hardware, &["cpu_temp", "temperature", "temp"])),
        net_down_bps: find_number(
            util,
            &[
                "net_down",
                "download",
                "rx_speed",
                "recvSpeed",
                "bytes_recv_speed",
            ],
        ),
        net_up_bps: find_number(
            util,
            &[
                "net_up",
                "upload",
                "tx_speed",
                "sentSpeed",
                "bytes_sent_speed",
            ],
        ),
        disks: Vec::new(),
        demo: false,
    };
    fn coletar_discos(valor: &Value, discos: &mut Vec<DiskInfo>) {
        match valor {
            Value::Object(mapa) => {
                // Memória também tem total e livre, então total com livre não
                // basta para ser disco. Disco de verdade tem ponto de
                // montagem ou tamanho com nome, modelo ou aparelho, e nunca
                // carrega campo de memória.
                let eh_memoria = [
                    "mem_total",
                    "total_memory",
                    "memory_total",
                    "mem_used",
                    "used_memory",
                    "memory_used",
                    "swap_total",
                    "swap_used",
                ]
                .iter()
                .any(|k| mapa.contains_key(*k));
                let montagem = mapa
                    .get("mount_point")
                    .or_else(|| mapa.get("mountPoint"))
                    .or_else(|| mapa.get("path"))
                    .and_then(Value::as_str)
                    .filter(|c| c.starts_with('/'));
                let tamanho = mapa.get("size").and_then(as_u64);
                let total =
                    tamanho.or_else(|| montagem.and_then(|_| mapa.get("total").and_then(as_u64)));
                let identidade = mapa
                    .get("name")
                    .or_else(|| mapa.get("label"))
                    .or_else(|| mapa.get("model"))
                    .or_else(|| mapa.get("device"))
                    .and_then(Value::as_str);
                // A rota de disco do sistema devolve o agregado sem nome:
                // size, used, avail e health, que é o cartão Armazenamento
                // da interface web.
                let agregado = tamanho.is_some()
                    && mapa.contains_key("health")
                    && (mapa.contains_key("used") || mapa.contains_key("avail"));
                let parece_disco = !eh_memoria
                    && (montagem.is_some()
                        || agregado
                        || (tamanho.is_some() && identidade.is_some()));
                if parece_disco {
                    if let Some(total) = total.filter(|t| *t > 1_000_000_000) {
                        let livre = mapa
                            .get("avail")
                            .or_else(|| mapa.get("available"))
                            .or_else(|| mapa.get("free"))
                            .and_then(as_u64);
                        let usado = match livre {
                            Some(l) => Some(total.saturating_sub(l)),
                            None => mapa.get("used").and_then(as_u64).filter(|u| *u <= total),
                        };
                        if usado.is_some() {
                            let nome = identidade.or(montagem).unwrap_or("Disco").to_string();
                            if !discos
                                .iter()
                                .any(|d| d.name == nome && d.total_bytes == Some(total))
                            {
                                discos.push(DiskInfo {
                                    name: nome,
                                    used_bytes: usado,
                                    total_bytes: Some(total),
                                });
                            }
                        }
                    }
                }
                for v in mapa.values() {
                    coletar_discos(v, discos);
                }
            }
            Value::Array(itens) => {
                for v in itens {
                    coletar_discos(v, discos);
                }
            }
            _ => {}
        }
    }
    // Rota lida no pacote da interface web do próprio ZimaOS: o cartão
    // Armazenamento lê sys_disk da resposta de GET /v1/sys/utilization,
    // com size, used, avail e health. A extração é explícita nessa chave,
    // sem varrer a resposta de uso, para o objeto de memória da mesma
    // resposta nunca virar disco.
    fn disco_do_sys_disk(valor: &Value) -> Option<DiskInfo> {
        let bruto = find_key(valor, "sys_disk")?;
        let objeto;
        let mapa = match bruto {
            Value::Object(mapa) => mapa,
            // No evento de socket o mesmo campo vem como texto JSON.
            Value::String(texto) => {
                objeto = serde_json::from_str::<Value>(texto).ok()?;
                objeto.as_object()?
            }
            _ => return None,
        };
        let total = mapa
            .get("size")
            .and_then(as_u64)
            .filter(|t| *t > 1_000_000_000)?;
        let usado = mapa
            .get("used")
            .and_then(as_u64)
            .filter(|u| *u <= total)
            .or_else(|| {
                mapa.get("avail")
                    .and_then(as_u64)
                    .map(|livre| total.saturating_sub(livre))
            })?;
        Some(DiskInfo {
            name: "Disco".into(),
            used_bytes: Some(usado),
            total_bytes: Some(total),
        })
    }
    if let Some(disco) = disco_do_sys_disk(util).or_else(|| disco_do_sys_disk(hardware)) {
        dash.disks.push(disco);
    }
    coletar_discos(hardware, &mut dash.disks);
    if let Some(items) = find_key(hardware, "disks").and_then(Value::as_array) {
        for item in items {
            let nome =
                find_string(item, &["name", "model", "path"]).unwrap_or_else(|| "Disco".into());
            let total = find_number(item, &["total", "size", "total_bytes"]).map(|n| n as u64);
            if !dash
                .disks
                .iter()
                .any(|d| d.name == nome && d.total_bytes == total)
            {
                dash.disks.push(DiskInfo {
                    name: nome,
                    used_bytes: find_number(item, &["used", "used_bytes"]).map(|n| n as u64),
                    total_bytes: total,
                });
            }
        }
    }
    dash
}

pub fn parse_apps(value: &Value, base: &str) -> Vec<AppInfo> {
    let items: Vec<&Value> = match value.pointer("/data") {
        Some(Value::Array(items)) => items.iter().collect(),
        Some(Value::Object(map)) => map.values().collect(),
        _ => match value {
            Value::Array(items) => items.iter().collect(),
            _ => Vec::new(),
        },
    };
    let mut apps: Vec<AppInfo> = items
        .into_iter()
        .filter_map(|item| {
            let id = find_string(item, &["name", "id", "app_id"])?;
            let title = item
                .pointer("/title/en_US")
                .and_then(Value::as_str)
                .map(str::to_string)
                .or_else(|| find_string(item, &["title", "label"]))
                .unwrap_or_else(|| id.clone());
            let status =
                find_string(item, &["status", "state"]).unwrap_or_else(|| "unknown".into());
            let running = status.contains("running");
            let port = find_number(item, &["port_map", "port", "web_port"]);
            let host = base
                .trim_start_matches("http://")
                .trim_start_matches("https://")
                .split(':')
                .next()
                .unwrap_or("");
            let web_url = port.map(|p| format!("http://{host}:{}", p as u64));
            let icon_url = find_string(item, &["icon", "icon_url", "logo"]).map(|icone| {
                if icone.starts_with("http") {
                    icone
                } else {
                    format!(
                        "{}/{}",
                        base.trim_end_matches('/'),
                        icone.trim_start_matches('/')
                    )
                }
            });
            Some(AppInfo {
                id,
                title,
                status,
                running,
                web_url,
                icon_url,
            })
        })
        .collect();
    apps.sort_by_key(|a| a.title.to_lowercase());
    apps
}

pub fn parse_files(value: &Value, dir: &str) -> Vec<FileInfo> {
    let mut items: Vec<&Value> = Vec::new();
    for ponteiro in [
        "/data/content",
        "/data/items",
        "/data/list",
        "/data/files",
        "/content",
        "/items",
        "/data",
    ] {
        if let Some(Value::Array(lista)) = value.pointer(ponteiro) {
            if !lista.is_empty() {
                items = lista.iter().collect();
                break;
            }
        }
    }
    if items.is_empty() {
        if let Value::Array(lista) = value {
            items = lista.iter().collect();
        }
    }
    let mut files: Vec<FileInfo> = items
        .into_iter()
        .filter_map(|item| {
            let name = find_string(item, &["name", "filename"])?;
            let is_dir = item
                .get("is_dir")
                .or_else(|| item.get("isDir"))
                .or_else(|| item.get("dir"))
                .and_then(Value::as_bool)
                .unwrap_or_else(|| {
                    find_string(item, &["type", "kind"])
                        .map(|t| t.contains("dir") || t.contains("folder"))
                        .unwrap_or(false)
                });
            let path = find_string(item, &["path"])
                .unwrap_or_else(|| format!("{}/{}", dir.trim_end_matches('/'), name));
            Some(FileInfo {
                name,
                path,
                is_dir,
                size_bytes: item.get("size").and_then(as_u64),
            })
        })
        .collect();
    files.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    files
}

/// Monta o caminho UNC de um compartilhamento SMB a partir do
/// endereço que estiver valendo, rede local ou Tailscale.
pub fn smb_unc(base: &str, share: &str) -> Option<String> {
    let host = base
        .trim()
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .split([':', '/'])
        .next()?
        .trim();
    let share = share.trim().trim_matches(['\\', '/']);
    if host.is_empty() || share.is_empty() {
        return None;
    }
    Some(format!("\\\\{host}\\{share}"))
}

/// Letra de disco válida para mapear, de D a Z.
pub fn valid_drive_letter(letter: &str) -> Option<String> {
    let c = letter.trim().trim_end_matches(':').chars().next()?;
    if ('D'..='Z').contains(&c.to_ascii_uppercase()) {
        Some(format!("{}:", c.to_ascii_uppercase()))
    } else {
        None
    }
}

/// Compara versões no formato x.y.z. Devolve verdadeiro se a
/// candidata for mais nova que a atual.
pub fn version_is_newer(current: &str, candidate: &str) -> bool {
    fn parts(v: &str) -> Vec<u64> {
        v.trim()
            .trim_start_matches('v')
            .split(['.', '-'])
            .map(|p| p.parse().unwrap_or(0))
            .collect()
    }
    let a = parts(current);
    let b = parts(candidate);
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if y != x {
            return y > x;
        }
    }
    false
}

/// Procura atualização nas releases do GitHub do Farol.
pub fn check_update(repo: &str) -> Result<Value, String> {
    let repo = repo.trim().trim_matches('/');
    let repo = if repo.is_empty() || !repo.contains('/') {
        "harleybong/farol"
    } else {
        repo
    };
    let resp = agent()
        .get(&format!(
            "https://api.github.com/repos/{repo}/releases/latest"
        ))
        .set("User-Agent", "farol")
        .call()
        .map_err(http_error)?;
    let value: Value = resp
        .into_json()
        .map_err(|e| format!("Resposta inesperada do GitHub: {e}"))?;
    let tag = value["tag_name"].as_str().unwrap_or("");
    let mut apk_url = "";
    let mut windows_url = "";
    if let Some(assets) = value["assets"].as_array() {
        for asset in assets {
            let nome = asset["name"].as_str().unwrap_or("");
            let url = asset["browser_download_url"].as_str().unwrap_or("");
            if nome.ends_with(".apk") {
                apk_url = url;
            } else if nome.contains("instalador") && nome.ends_with(".exe") {
                windows_url = url;
            }
        }
    }
    Ok(update_response(
        tag,
        value["html_url"].as_str().unwrap_or(""),
        apk_url,
        windows_url,
    ))
}

/// Monta a resposta da checagem de atualização. Contrato único dos
/// dois lados: latest traz a etiqueta da release e newer diz se ela
/// é mais nova que a versão atual.
pub fn update_response(tag: &str, url: &str, apk_url: &str, windows_url: &str) -> Value {
    json!({
        "configured": true,
        "latest": tag,
        "newer": version_is_newer(VERSION, tag),
        "url": url,
        "apk_url": apk_url,
        "windows_url": windows_url
    })
}

/// Procura servidores ZimaOS na rede local do endereço informado,
/// testando a rota pública de estado em cada endereço da faixa.
/// Devolve os endereços que responderam como ZimaOS.
pub fn discover(base_hint: &str) -> Vec<String> {
    let host = base_hint
        .trim()
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .split([':', '/'])
        .next()
        .unwrap_or("");
    let partes: Vec<&str> = host.split('.').collect();
    if partes.len() != 4 {
        return Vec::new();
    }
    let prefixo = partes[..3].join(".");
    let (tx, rx) = std::sync::mpsc::channel();
    for ultimo in 1..=254u8 {
        let tx = tx.clone();
        let endereco = format!("{prefixo}.{ultimo}");
        std::thread::spawn(move || {
            let agente = ureq::AgentBuilder::new()
                .timeout_connect(std::time::Duration::from_millis(350))
                .timeout_read(std::time::Duration::from_millis(600))
                .build();
            if let Ok(resp) = agente
                .get(&format!("http://{endereco}/v1/users/status"))
                .call()
            {
                if resp.status() == 200 {
                    let _ = tx.send(endereco);
                }
            }
        });
    }
    drop(tx);
    let mut achados: Vec<String> = rx.into_iter().collect();
    achados.sort();
    achados
}

/// Sessão com estado, compartilhada pelas interfaces. Comandos e
/// respostas em JSON, para a fronteira com o Kotlin ser simples e
/// o Windows usar o mesmo caminho.
pub struct Session {
    client: Mutex<Option<Client>>,
    demo: Mutex<bool>,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    pub fn new() -> Self {
        Session {
            client: Mutex::new(None),
            demo: Mutex::new(false),
        }
    }

    pub fn client(&self) -> Option<Client> {
        self.client.lock().ok()?.clone()
    }

    fn is_demo(&self) -> bool {
        self.demo.lock().map(|d| *d).unwrap_or(false)
    }

    pub fn handle_command(&self, raw: &str) -> String {
        let cmd: Value = match serde_json::from_str(raw) {
            Ok(v) => v,
            Err(e) => return err_json(&format!("Comando inválido: {e}")),
        };
        let name = cmd.get("cmd").and_then(Value::as_str).unwrap_or("");
        let result: Result<Value, String> = (|| match name {
            "version" => Ok(json!({"version": VERSION})),
            "demo" => {
                if let Ok(mut demo) = self.demo.lock() {
                    *demo = true;
                }
                Ok(json!({"demo": true}))
            }
            "login" => self.cmd_login(&cmd),
            "logout" => {
                if let Ok(mut client) = self.client.lock() {
                    *client = None;
                }
                if let Ok(mut demo) = self.demo.lock() {
                    *demo = false;
                }
                Ok(json!({"logged_out": true}))
            }
            "dashboard" => {
                if self.is_demo() {
                    to_json(&demo_dashboard())
                } else {
                    self.require_client()?.dashboard().and_then(|d| to_json(&d))
                }
            }
            "apps" => {
                if self.is_demo() {
                    to_json(&json!({"kind": "apps", "items": demo_apps()}))
                } else {
                    self.require_client()?
                        .apps()
                        .and_then(|a| to_json(&json!({"kind": "apps", "items": a})))
                }
            }
            "app_status" => {
                let id = cmd.get("id").and_then(Value::as_str).unwrap_or("");
                let action = cmd.get("action").and_then(Value::as_str).unwrap_or("");
                if self.is_demo() {
                    Ok(json!({"id": id, "action": action, "demo": true}))
                } else {
                    self.require_client()?
                        .set_app_status(id, action)
                        .map(|_| json!({"id": id, "action": action}))
                }
            }
            "app_logs" => {
                let id = cmd.get("id").and_then(Value::as_str).unwrap_or("");
                if self.is_demo() {
                    Ok(json!({"logs": format!("[exemplo] {id} iniciado e respondendo.")}))
                } else {
                    self.require_client()?
                        .app_logs(id)
                        .map(|logs| json!({"logs": logs}))
                }
            }
            "files" => {
                let path = cmd.get("path").and_then(Value::as_str).unwrap_or("/DATA");
                if self.is_demo() {
                    to_json(&json!({"kind": "files", "items": demo_files(path)}))
                } else {
                    self.require_client()?
                        .files(path)
                        .and_then(|f| to_json(&json!({"kind": "files", "items": f})))
                }
            }

            "download" => {
                let path = cmd.get("path").and_then(Value::as_str).unwrap_or("");
                let filename = path.rsplit('/').next().unwrap_or("arquivo").to_string();
                if self.is_demo() {
                    Ok(json!({"filename": filename,
                        "base64": base64_encode(b"arquivo de exemplo\n")}))
                } else {
                    self.require_client()?.download(path).map(|bytes| {
                        json!({"filename": filename,
                            "base64": base64_encode(&bytes)})
                    })
                }
            }
            "upload" => {
                let dir = cmd.get("dir").and_then(Value::as_str).unwrap_or("/DATA");
                let filename = cmd.get("filename").and_then(Value::as_str).unwrap_or("");
                let encoded = cmd.get("base64").and_then(Value::as_str).unwrap_or("");
                if filename.is_empty() {
                    return Err("Informe o nome do arquivo.".into());
                }
                let bytes = base64_decode(encoded)?;
                if self.is_demo() {
                    Ok(json!({"filename": filename, "demo": true}))
                } else {
                    self.require_client()?
                        .upload(dir, filename, &bytes)
                        .map(|_| json!({"filename": filename}))
                }
            }

            "roots" => {
                if self.is_demo() {
                    return Ok(json!({"kind": "roots", "items": [
                        {"name": "Dados", "path": "/DATA", "kind": "folder"},
                        {"name": "Mídia", "path": "/Media", "kind": "folder"},
                        {"name": "ZimaOS-HD", "path": "/media/ZimaOS-HD", "kind": "disk",
                         "used_bytes": 410000000000u64, "total_bytes": 1000000000000u64}
                    ]}));
                }
                Ok(json!({"kind": "roots", "items": self.require_client()?.roots()}))
            }
            "discover" => {
                let hint = cmd.get("hint").and_then(Value::as_str).unwrap_or("");
                Ok(json!({"items": discover(hint)}))
            }
            "power" => {
                if self.is_demo() {
                    return Ok(json!({"power": "demo"}));
                }
                let action = cmd.get("action").and_then(Value::as_str).unwrap_or("");
                self.require_client()?.power(action)
            }
            "check_update" => {
                let repo = cmd.get("repo").and_then(Value::as_str).unwrap_or("");
                check_update(repo)
            }
            "smb_unc" => {
                let share = cmd.get("share").and_then(Value::as_str).unwrap_or("");
                let base = if self.is_demo() {
                    "http://192.168.1.10".to_string()
                } else {
                    self.require_client()?.base().to_string()
                };
                match smb_unc(&base, share) {
                    Some(unc) => Ok(json!({"unc": unc})),
                    None => Err("Informe o nome do compartilhamento.".into()),
                }
            }
            _ => Err(format!("Comando desconhecido: {name}")),
        })();
        match result {
            Ok(data) => json!({"ok": true, "data": data}).to_string(),
            Err(e) => err_json(&e),
        }
    }

    fn cmd_login(&self, cmd: &Value) -> Result<Value, String> {
        let config = ServerConfig {
            local_addr: cmd
                .get("local_addr")
                .and_then(Value::as_str)
                .unwrap_or("")
                .into(),
            tailscale_addr: cmd
                .get("tailscale_addr")
                .and_then(Value::as_str)
                .unwrap_or("")
                .into(),
            username: cmd
                .get("username")
                .and_then(Value::as_str)
                .unwrap_or("")
                .into(),
        };
        let password = cmd.get("password").and_then(Value::as_str).unwrap_or("");
        let client = Client::connect(&config, password)?;
        let base = client.base().to_string();
        if let Ok(mut slot) = self.client.lock() {
            *slot = Some(client);
        }
        if let Ok(mut demo) = self.demo.lock() {
            *demo = false;
        }
        Ok(json!({"base": base}))
    }

    fn require_client(&self) -> Result<Client, String> {
        self.client()
            .ok_or_else(|| "Entre no servidor primeiro.".to_string())
    }
}

fn to_json<T: Serialize>(value: &T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}

const BASE64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(data: &[u8]) -> String {
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(BASE64[(n >> 18) as usize & 63] as char);
        out.push(BASE64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            BASE64[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            BASE64[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

pub fn base64_decode(text: &str) -> Result<Vec<u8>, String> {
    let mut vals: Vec<u32> = Vec::new();
    for c in text.bytes() {
        if c == b'=' || c.is_ascii_whitespace() {
            continue;
        }
        let v = BASE64
            .iter()
            .position(|&x| x == c)
            .ok_or("Arquivo codificado inválido.")? as u32;
        vals.push(v);
    }
    let mut out = Vec::new();
    for chunk in vals.chunks(4) {
        let mut n: u32 = 0;
        for i in 0..4 {
            n = (n << 6) | chunk.get(i).copied().unwrap_or(0);
        }
        out.push((n >> 16) as u8);
        if chunk.len() > 2 {
            out.push((n >> 8) as u8);
        }
        if chunk.len() > 3 {
            out.push(n as u8);
        }
    }
    Ok(out)
}

fn err_json(message: &str) -> String {
    json!({"ok": false, "error": message}).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normaliza_enderecos() {
        assert_eq!(
            normalize_base("192.168.1.10").as_deref(),
            Some("http://192.168.1.10")
        );
        assert_eq!(
            normalize_base(" servidor.exemplo.ts.net/ ").as_deref(),
            Some("http://servidor.exemplo.ts.net")
        );
        assert_eq!(
            normalize_base("https://exemplo.local:8443/").as_deref(),
            Some("https://exemplo.local:8443")
        );
        assert_eq!(normalize_base("  "), None);
    }

    #[test]
    fn candidatos_local_antes_do_tailscale_sem_repetir() {
        let config = ServerConfig {
            local_addr: "192.168.1.10".into(),
            tailscale_addr: "http://192.168.1.10".into(),
            username: "exemplo".into(),
        };
        assert_eq!(config.candidates(), vec!["http://192.168.1.10"]);
        let config = ServerConfig {
            local_addr: "192.168.1.10".into(),
            tailscale_addr: "servidor.exemplo.ts.net".into(),
            username: "exemplo".into(),
        };
        assert_eq!(
            config.candidates(),
            vec!["http://192.168.1.10", "http://servidor.exemplo.ts.net"]
        );
    }

    #[test]
    fn le_apps_do_formato_conhecido() {
        let value = json!({"data": [
            {"name": "jellyfin", "title": {"en_US": "Jellyfin"}, "status": "running", "port_map": 8096},
            {"name": "openclaw", "status": "stopped"}
        ]});
        let apps = parse_apps(&value, "http://192.168.1.10");
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].title, "Jellyfin");
        assert!(apps[0].running);
        assert_eq!(apps[0].web_url.as_deref(), Some("http://192.168.1.10:8096"));
        assert!(!apps[1].running);
    }

    #[test]
    fn le_painel_e_arquivos_com_formatos_variados() {
        let util = json!({"data": {"cpu": 23.5, "mem_used": 5100000000u64,
            "mem_total": 8000000000u64, "temperature": 52}});
        let dash = parse_dashboard(&util, &Value::Null);
        assert_eq!(dash.cpu_percent, Some(23.5));
        assert_eq!(dash.mem_total_bytes, Some(8_000_000_000));
        let files = parse_files(
            &json!({"data": {"content": [
                {"name": "video.mp4", "is_dir": false, "size": 10},
                {"name": "Filmes", "is_dir": true}
            ]}}),
            "/DATA",
        );
        assert_eq!(files[0].name, "Filmes");
        assert_eq!(files[1].path, "/DATA/video.mp4");
    }

    #[test]
    fn le_nome_do_servidor_no_painel() {
        let hardware = json!({"data": {"hostname": "servidor-exemplo",
            "disks": [{"name": "ZimaOS-HD", "size": 1000000000000u64,
                       "avail": 500000000000u64}]}});
        let dash = parse_dashboard(&Value::Null, &hardware);
        assert_eq!(dash.server_name.as_deref(), Some("servidor-exemplo"));
        let aninhado = json!({"data": {"hardware": {"device_name": "caixa-exemplo"}}});
        assert_eq!(
            parse_dashboard(&aninhado, &Value::Null)
                .server_name
                .as_deref(),
            Some("caixa-exemplo")
        );
        let so_disco = json!({"data": {"disks": [{"name": "ZimaOS-HD",
            "size": 1000000000000u64, "avail": 1u64}]}});
        assert_eq!(parse_dashboard(&so_disco, &so_disco).server_name, None);
        // Placa de rede não vira nome do servidor.
        let rede = json!({"data": {"net": [{"name": "eth0", "bytes_recv": 10}]}});
        assert_eq!(parse_dashboard(&rede, &rede).server_name, None);
        let rede2 = json!({"data": {"name": "wlan0"}});
        assert_eq!(parse_dashboard(&rede2, &rede2).server_name, None);
    }

    #[test]
    fn memoria_nao_vira_disco_no_painel() {
        // Memória e disco com valores bem diferentes: cada um no seu campo.
        let uso = json!({"data": {"cpu": 23.5,
            "mem": {"total": 8000000000u64, "used": 5100000000u64,
                    "free": 2900000000u64, "avail": 2900000000u64},
            "mem_used": 5100000000u64, "mem_total": 8000000000u64}});
        let hardware = json!({"data": {
            "memory": {"total": 8000000000u64, "free": 2900000000u64},
            "storage": [{"name": "DiscoExemplo", "mount_point": "/media/DiscoExemplo",
                         "size": 1000000000000u64, "avail": 600000000000u64}]}});
        let dash = parse_dashboard(&uso, &hardware);
        assert_eq!(dash.mem_used_bytes, Some(5_100_000_000));
        assert_eq!(dash.mem_total_bytes, Some(8_000_000_000));
        assert_eq!(dash.disks.len(), 1);
        assert_eq!(dash.disks[0].name, "DiscoExemplo");
        assert_eq!(dash.disks[0].used_bytes, Some(400_000_000_000));
        assert_eq!(dash.disks[0].total_bytes, Some(1_000_000_000_000));
        // Sem rota de armazenamento confiável, disco fica sem dados em vez
        // de reusar o número da memória.
        let agregado = parse_dashboard(
            &uso,
            &json!({"data": {"size": 2000000000000u64, "used": 1200000000000u64,
                             "avail": 800000000000u64, "health": true}}),
        );
        assert_eq!(agregado.disks.len(), 1);
        assert_eq!(agregado.disks[0].used_bytes, Some(1_200_000_000_000));
        assert_eq!(agregado.disks[0].total_bytes, Some(2_000_000_000_000));
        let sem_disco = parse_dashboard(
            &uso,
            &json!({"data": {
            "memory": {"total": 8000000000u64, "free": 2900000000u64}}}),
        );
        assert!(sem_disco.disks.is_empty());
        // Formato real lido no pacote da interface web: o cartão
        // Armazenamento lê sys_disk da resposta de /v1/sys/utilization,
        // na mesma resposta em que vem o objeto de memória.
        let utilizacao = json!({"data": {
            "cpu": {"percent": 23.5},
            "mem": {"available": 2900000000u64, "free": 2900000000u64,
                    "total": 8000000000u64, "used": 5100000000u64,
                    "usedPercent": 63.75},
            "sys_disk": {"avail": 800000000000u64, "health": "true",
                         "size": 2000000000000u64, "used": 1200000000000u64},
            "sys_usb": []}});
        let dash = parse_dashboard(&utilizacao, &Value::Null);
        assert_eq!(dash.mem_total_bytes, Some(8_000_000_000));
        assert_eq!(dash.disks.len(), 1);
        assert_eq!(dash.disks[0].used_bytes, Some(1_200_000_000_000));
        assert_eq!(dash.disks[0].total_bytes, Some(2_000_000_000_000));
    }

    #[test]
    fn smb_e_versoes() {
        assert_eq!(
            smb_unc("http://192.168.1.10", "ZimaOS-HD").as_deref(),
            Some("\\\\192.168.1.10\\ZimaOS-HD")
        );
        assert_eq!(
            smb_unc("http://exemplo.ts.net:80", "/Filmes/").as_deref(),
            Some("\\\\exemplo.ts.net\\Filmes")
        );
        assert_eq!(valid_drive_letter("z").as_deref(), Some("Z:"));
        assert_eq!(valid_drive_letter("C:"), None);
        assert!(version_is_newer("0.1.0", "v0.2.0"));
        assert!(!version_is_newer("0.2.0", "0.1.9"));
        assert!(!version_is_newer("0.1.0", "0.1.0"));
        let resposta = update_response("v99.0.0", "u", "a", "w");
        assert_eq!(resposta["latest"], "v99.0.0");
        assert_eq!(resposta["newer"], true);
        assert_eq!(resposta["apk_url"], "a");
        assert_eq!(resposta["windows_url"], "w");
        let atual = update_response(VERSION, "", "", "");
        assert_eq!(atual["newer"], false);
    }

    #[test]
    fn base64_ida_e_volta() {
        for original in [&b""[..], b"a", b"ab", b"abc", b"arquivo de exemplo\n"] {
            assert_eq!(base64_decode(&base64_encode(original)).unwrap(), original);
        }
    }

    #[test]
    fn sessao_de_exemplo_responde_comandos() {
        let session = Session::new();
        let resp: Value =
            serde_json::from_str(&session.handle_command(r#"{"cmd":"demo"}"#)).unwrap();
        assert_eq!(resp["ok"], true);
        let resp: Value =
            serde_json::from_str(&session.handle_command(r#"{"cmd":"apps"}"#)).unwrap();
        assert_eq!(resp["data"]["items"].as_array().unwrap().len(), 5);
        let resp: Value =
            serde_json::from_str(&session.handle_command(r#"{"cmd":"nada"}"#)).unwrap();
        assert_eq!(resp["ok"], false);
    }
}
