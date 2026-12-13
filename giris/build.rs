//! Windows: exe'ye uygulama simgesini ve sürüm bilgisini gömer.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../app/assets/simge.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut kaynak = winresource::WindowsResource::new();
        kaynak.set_icon("../app/assets/simge.ico");
        kaynak.set("ProductName", "RustKicket");
        kaynak.set("FileDescription", "RustKicket giriş penceresi");
        kaynak.set("OriginalFilename", "rustkicket-giris.exe");
        kaynak.compile().expect("exe simgesi/sürüm bilgisi eklenemedi (Windows SDK rc.exe gerekli)");
    }
}
