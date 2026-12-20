fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/app.ico");
        res.set_manifest_file("assets/app.manifest");
        res.set("ProductName", "IXC Ignite");
        res.set("FileDescription", "IXC Ignite - game boost, tuning and cleanup");
        res.set("CompanyName", "InFerNoxC");
        res.set("LegalCopyright", "InFerNoxC");
        res.set("OriginalFilename", "IXC-Ignite.exe");
        if let Err(e) = res.compile() {
            println!("cargo:warning=resources not embedded: {e}");
        }
    }
}
