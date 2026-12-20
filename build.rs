fn main() {
    #[cfg(windows)]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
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

            // Embed UAC requireAdministrator manifest only into the main executable
            // (avoids CVT1100 duplicate MANIFEST resource errors during `cargo test`).
            println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
            println!(
                "cargo:rustc-link-arg-bins=/MANIFESTUAC:level='requireAdministrator' uiAccess='false'"
            );
        }
    }
    println!("cargo:rerun-if-changed=assets/Logo.ico");
    println!("cargo:rerun-if-changed=app.manifest");
}
