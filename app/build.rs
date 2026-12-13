//! Windows: exe'ye uygulama simgesini ve sürüm bilgisini (Dosya → Özellikler → Ayrıntılar) gömer.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/simge.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut kaynak = winresource::WindowsResource::new();
        kaynak.set_icon("assets/simge.ico");
        kaynak.set("ProductName", "RustKicket");
        kaynak.set("FileDescription", "RustKicket");
        kaynak.set("OriginalFilename", "rustkicket.exe");
        kaynak.compile().expect("exe simgesi/sürüm bilgisi eklenemedi (Windows SDK rc.exe gerekli)");
    }
}
