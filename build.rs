fn main() {
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            // Remove any stale resource file left over from earlier builds/caches
            // that might contain a duplicate MANIFEST resource (CVT1100 / LNK1123).
            if let Ok(out_dir) = std::env::var("OUT_DIR") {
                for name in ["main_res.res", "resource.res"] {
                    let path = std::path::Path::new(&out_dir).join(name);
                    let _ = std::fs::remove_file(path);
                }
            }

            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/Logo.ico");
            res.set("ProductName", "optimizerDuck");
            res.set(
                "FileDescription",
                "Free, open-source Windows optimization tool for performance, privacy, and simplicity.",
            );
            res.set("CompanyName", "fatDuck");
            res.set("LegalCopyright", "Copyright fatDuck 2026");
            if let Err(err) = res.compile() {
                println!("cargo:warning=winresource failed: {err}");
            }
        }
    }
    println!("cargo:rerun-if-changed=assets/Logo.ico");
}
