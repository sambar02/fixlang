fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let mut res = winres::WindowsResource::new();
        res.set("ProductName", "FixLang");
        res.set(
            "FileDescription",
            "FixLang - Smart Keyboard Layout Fixer, Transliterator & Dual Search Engine",
        );
        res.set("OriginalFilename", "FixLang.exe");
        res.set("InternalName", "FixLang");
        res.set("LegalCopyright", "Copyright (c) 2026 FixLang Open Source");

        for candidate in ["icon.ico", "assets/icon.ico"] {
            if std::path::Path::new(candidate).exists() {
                res.set_icon(candidate);
                break;
            }
        }
        let _ = res.compile();
    }
}