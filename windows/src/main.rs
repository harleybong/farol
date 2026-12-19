//! Farol para Windows, cliente independente para ZimaOS.
//!
//! Interface em Rust com GPUI e animações completas, núcleo
//! compartilhado com o Android em farol-core. Fora do Windows
//! este binário é só um aviso, para o CI do Linux continuar
//! compilando o workspace sem as bibliotecas gráficas do GPUI.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod app;

#[cfg(windows)]
fn main() {
    app::executar();
}

#[cfg(not(windows))]
fn main() {
    println!("O Farol de PC é um app Windows. Use o Android ou compile para Windows.");
}
