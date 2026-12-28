fn main() {
    // Programmsymbol in die Windows-EXE einbetten
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon/joystreamfm.ico");
        res.set("ProductName", "Joystream FM");
        res.set("FileDescription", "Joystream FM Radio");
        res.compile().expect("Windows-Ressourcen");
    }
}
