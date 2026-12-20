fn main() {
    println!("cargo:rerun-if-changed=assets/omowser.ico");
    println!("cargo:rerun-if-changed=assets/omowser.manifest");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon("assets/omowser.ico")
        .set_manifest_file("assets/omowser.manifest")
        .set("ProductName", "Omowser")
        .set("FileDescription", "Omowser")
        .set("CompanyName", "elpedrito95")
        .set("InternalName", "omowser")
        .set("OriginalFilename", "omowser.exe")
        .set("LegalCopyright", "Copyright (c) elpedrito95");
    resource
        .compile()
        .expect("No se pudieron compilar los recursos de Windows");
}
