//! RustKicket — Kick için hafif, reklamsız, telemetrisiz Windows masaüstü istemcisi.

// Sürüm derlemesinde arka planda konsol penceresi açılmasın
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod arkaplan;
mod config;
mod database;
mod guncelleme;
mod kick;
mod localization;
mod logging;
mod onbellek;
mod onizleme;
mod sistem_bilgisi;
mod ui;
mod video;
mod yardimci;
mod yerel_favori;
mod zaman;

use eframe::egui;

/// Pencere/görev çubuğu simgesi (gömülü PNG)
fn simge() -> egui::IconData {
    match image::load_from_memory(include_bytes!("../assets/simge.png")) {
        Ok(img) => {
            let rgba = img.to_rgba8();
            let (width, height) = rgba.dimensions();
            egui::IconData { rgba: rgba.into_raw(), width, height }
        }
        Err(_) => egui::IconData::default(),
    }
}

/// Süreç başlangıcı (açılış süresi ölçümü için)
pub static BASLANGIC: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

fn main() -> eframe::Result {
    BASLANGIC.get_or_init(std::time::Instant::now);
    config::eski_addan_tasi();
    let _gunluk = logging::baslat();
    // TLS için tek kripto sağlayıcısı: ring
    let _ = rustls::crypto::ring::default_provider().install_default();
    // Güncelleme kurucusu olarak açıldıysa (guncelleme.rs): yalnızca dosyaları yenile, uygulamayı aç ve çık
    if let Some(kod) = guncelleme::uygulama_kipi() {
        drop(_gunluk);
        std::process::exit(kod);
    }
    tracing::info!("RustKicket {} başlatılıyor", env!("CARGO_PKG_VERSION"));
    logging::oturum_baslat();
    guncelleme::artiklari_temizle();
    // Kurulum dosyasıyla kurulduysa "Yüklü uygulamalar"daki sürüm numarası bu sürümle aynı olsun
    sistem_bilgisi::kurulum_kaydini_esitle();
    yardimci::eski_tarayici_verisini_tasi();
    // Test kancası: çökme kaydını doğrulamak için bilerek çök (panik | yerel). Yalnızca ortam değişkeniyle.
    if let Ok(tur) = std::env::var("RUSTKICKET_TEST_COKME") {
        let _ = std::thread::Builder::new().name("test-cokme".into()).spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(2));
            if tur == "yerel" {
                // SAFETY: BİLEREK geçersiz adrese yazma (0xc0000005) — 8 Aralık çökmesinin aynısı
                unsafe { std::ptr::write_volatile(0x24 as *mut u32, 1) };
            }
            panic!("test kancası: bilerek panik");
        });
    }

    // Eski sürümlerin diskte bıraktığı geri sarma klasörünü sil (artık diske yazılmıyor)
    video::kalite::eski_disk_onbellegini_sil();
    // Resim önbelleğinin eski/fazla dosyalarını arkada sil (açılışı bekletmez)
    let _ = std::thread::Builder::new().name("onbellek-temizlik".into()).spawn(onbellek::temizle);
    let yol = config::Ayarlar::varsayilan_yol();
    let ayarlar = config::Ayarlar::yukle(&yol);
    let baslik = localization::t(ayarlar.dil, localization::M::UygulamaAdi);

    let secenekler = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(baslik)
            .with_inner_size([1280.0, 760.0])
            .with_min_inner_size([960.0, 600.0])
            // Her açılışta ekranı kaplar (1280×760 yalnızca "önceki boyut"); başlık çubuğu: ui/baslik_cubugu.rs
            .with_maximized(true)
            .with_decorations(false)
            .with_icon(simge()),
        ..Default::default()
    };
    let sonuc = eframe::run_native(baslik, secenekler, Box::new(move |cc| Ok(Box::new(app::Uygulama::new(cc, ayarlar, yol)))));
    if let Err(e) = &sonuc {
        tracing::error!("uygulama hatayla kapandı: {e}");
    }
    // Arka planda yazılmayı bekleyen ayar değişikliği kaybolmasın
    config::bekleyen_kaydi_yaz();
    // Giriş penceresi açıkken uygulama kapatıldıysa onu da kapat (arkada WebView kalmasın)
    yardimci::iptal();
    logging::oturum_bitti();
    // "Yeniden başlat ve güncelle" seçildiyse yeni sürümün kurucusu bu süreç kapanınca dosyaları yeniler
    guncelleme::bekleyeni_baslat();
    tracing::info!("RustKicket kapandı");
    sonuc
}
