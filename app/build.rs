//! Windows: exe'ye uygulama simgesini ve sürüm bilgisini (Dosya → Özellikler → Ayrıntılar) gömer.
//! Ayrıca Hakkında → "Sistem bilgisini kopyala" raporu için derleyici sürümü, commit ve commit tarihi
//! (`RUSTKICKET_RUSTC`, `RUSTKICKET_COMMIT`, `RUSTKICKET_TARIH`) derleme anında belirlenir. Yol ya da kullanıcı adı girmez.

use std::process::Command;

/// Komutu çalıştırıp ilk satırını döndür (başarısızsa "unknown")
fn cikti(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|c| c.status.success())
        .and_then(|c| String::from_utf8(c.stdout).ok())
        .and_then(|s| s.lines().next().map(|l| l.trim().to_string()))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/simge.ico");
    // Yeni commit'te bilgi tazelensin (dosyalar yoksa cargo yok sayar)
    println!("cargo:rerun-if-changed=../.git/HEAD");
    println!("cargo:rerun-if-changed=../.git/refs/heads");

    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    println!("cargo:rustc-env=RUSTKICKET_RUSTC={}", cikti(&rustc, &["-V"]));
    println!("cargo:rustc-env=RUSTKICKET_COMMIT={}", cikti("git", &["rev-parse", "--short=9", "HEAD"]));
    println!("cargo:rustc-env=RUSTKICKET_TARIH={}", cikti("git", &["log", "-1", "--format=%cs"]));

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut kaynak = winresource::WindowsResource::new();
        kaynak.set_icon("assets/simge.ico");
        kaynak.set("ProductName", "RustKicket");
        kaynak.set("FileDescription", "RustKicket");
        kaynak.set("OriginalFilename", "rustkicket.exe");
        kaynak.compile().expect("exe simgesi/sürüm bilgisi eklenemedi (Windows SDK rc.exe gerekli)");
    }
}
