//! Farol para Windows, cliente independente para ZimaOS.
//!
//! Interface em Rust com GPUI e animações completas, núcleo
//! compartilhado com o Android em farol-core. Fora do Windows
//! este binário é só um aviso, para o CI do Linux continuar
//! compilando o workspace sem as bibliotecas gráficas do GPUI.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod i18n;

#[cfg(windows)]
mod icone_bandeja;

#[cfg(windows)]
mod app;

#[cfg(windows)]
fn main() {
    app::executar();
}

#[cfg(not(windows))]
fn main() {
    println!(
        "{}",
        i18n::texto(i18n::idioma_sistema(), i18n::Chave::ApenasWindows)
    );
}
