fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        if std::path::Path::new("icon.ico").exists() {
            res.set_icon("icon.ico");
        }
        res.set("ProductName", "FixLang");
        res.set(
            "FileDescription",
            "Lightweight Keyboard Layout Fixer & Hybrid Transliterator",
        );
        if let Err(e) = res.compile() {
            println!("cargo:warning=winres compile warning: {e}");
        }
    }
}