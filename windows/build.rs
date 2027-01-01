fn main() {
    println!("cargo:rerun-if-changed=../assets/icon.ico");
    println!("cargo:rerun-if-changed=manifest.xml");
    // O cfg(windows) aqui seria o da máquina que compila, não o do
    // alvo. Compilando do Linux para o Windows, o ícone nunca entrava
    // no executável. O alvo certo vem do ambiente do Cargo.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/icon.ico");
        // TaskDialogIndirect, usado pelo GPUI, só existe no
        // comctl32 versão 6. Sem este manifesto embutido, o
        // Windows carrega a versão 5 e o programa nem abre.
        res.set_manifest_file("manifest.xml");
        res.set("ProductName", "Farol");
        // Versão do pacote no recurso do executável, da mesma
        // fonte do núcleo, para nunca divergir da tela Sobre.
        let versao = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
        res.set("FileVersion", &versao);
        res.set("ProductVersion", &versao);
        res.set("FileDescription", "Cliente independente para ZimaOS");
        if let Err(e) = res.compile() {
            // Sem ícone ou sem manifesto o app não abre no PC do
            // Harley, então falhar aqui é melhor que entregar
            // um executável quebrado com verde local.
            panic!("recurso do Windows não entrou: {e}");
        }
    }
}
