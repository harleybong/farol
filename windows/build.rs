fn main() {
    // O cfg(windows) aqui seria o da máquina que compila, não o do
    // alvo. Compilando do Linux para o Windows, o ícone nunca entrava
    // no executável. O alvo certo vem do ambiente do Cargo.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/icon.ico");
        res.set("ProductName", "Farol");
        res.set("FileDescription", "Cliente independente para ZimaOS");
        if let Err(e) = res.compile() {
            println!("cargo:warning=ícone do Windows não entrou: {e}");
        }
    }
}
