//! GİZLİLİK BEKÇİSİ — sıfır telemetri, sıfır analitik, sıfır kullanıcı takibi.
//!
//! Bu test `cargo test` her çalıştığında:
//!   1. `Cargo.lock` (app + giris) içinde telemetri / analitik / hata raporlama paketi var mı bakar;
//!   2. kaynak kodda bilinen izleme sunucularının adı geçiyor mu bakar;
//!   3. kaynak koddaki tüm sabit ağ adreslerinin İZİNLİ sunuculara (Kick, Kick'in video sunucusu, yerel
//!      bilgisayar, kanal sosyal bağlantıları) gittiğini doğrular.
//!
//! Yeni bir sunucuya istek eklemek gerekirse önce bunun telemetri/izleme OLMADIĞINDAN emin olun, sonra
//! `IZINLI_SUNUCULAR` listesine gerekçesiyle ekleyin.

use std::path::{Path, PathBuf};

/// Paket adı bunlardan biriyle BAŞLARSA ya da bunlardan birini İÇERİRSE test başarısız olur.
const YASAKLI_PAKETLER: &[&str] = &[
    "sentry",
    "opentelemetry",
    "telemetry",
    "posthog",
    "mixpanel",
    "amplitude",
    "segment-analytics",
    "analytics",
    "datadog",
    "dd-trace",
    "newrelic",
    "bugsnag",
    "rollbar",
    "honeycomb",
    "libhoney",
    "statsig",
    "launchdarkly",
    "firebase",
    "appcenter",
    "app-center",
    "crash-report",
    "crashreport",
    "breakpad",
    "minidump",
    "crashpad",
    "google-analytics",
    "ga4",
    "plausible",
    "matomo",
    "countly",
    "metrics-exporter",
    "aptabase",
    "heap-analytics",
    "tracking",
];

/// Kaynak kodda geçmemesi gereken izleme / analitik / hata raporlama sunucuları.
/// (login-helper/src/main.rs bunları ENGELLEMEK için `~NOTFOUND` satırlarında anar; o satırlar sayılmaz.)
const YASAKLI_SUNUCULAR: &[&str] = &[
    "google-analytics.com",
    "googletagmanager.com",
    "doubleclick.net",
    "sentry.io",
    "datadoghq",
    "segment.io",
    "segment.com",
    "amplitude.com",
    "mixpanel.com",
    "posthog.com",
    "hotjar",
    "clarity.ms",
    "bugsnag.com",
    "rollbar.com",
    "newrelic.com",
    "nr-data.net",
    "app-measurement.com",
    "firebaseio.com",
    "appcenter.ms",
    "connect.facebook.net",
    "analytics.tiktok.com",
    "bat.bing.com",
];

/// Sabit ağ adreslerinin gidebileceği sunucular (alan adı kendisi ya da alt alan adı).
const IZINLI_SUNUCULAR: &[&str] = &[
    "kick.com",       // Kick: resmî API, id, web API, resimler, sohbet
    "live-video.net", // Kick'in video sunucusu (Amazon IVS)
    // Güncelleme denetimi (guncelleme.rs): api.github.com yalnızca son sürümün numarası/notları; github.com sürüm
    // sayfası ve paket indirme (GitHub indirmeyi githubusercontent.com'a yönlendirir). Kişisel veri gönderilmez,
    // otomatik denetim Ayarlar → Hakkında'dan kapatılabilir. Hakkında → Bağlantılar (depo, sürüm notları, sorun
    // bildir) yalnızca kullanıcı TIKLARSA kendi tarayıcısında açılır; uygulama istek atmaz.
    "github.com",
    "localhost", // OAuth geri dönüşü
    "127.0.0.1", // yerel HLS aracısı
    // Yalnızca kullanıcı kanal sayfasındaki bağlantıya TIKLARSA kendi tarayıcısında açılır; uygulama istek atmaz
    "instagram.com",
    "x.com",
    "youtube.com",
    "discord.gg",
    "tiktok.com",
    "facebook.com",
    "test", // test adresleri (*.test)
];

fn kok() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn rs_dosyalari(klasor: &Path, sonuc: &mut Vec<PathBuf>) {
    let Ok(ic) = std::fs::read_dir(klasor) else { return };
    for g in ic.flatten() {
        let p = g.path();
        if p.is_dir() {
            rs_dosyalari(&p, sonuc);
        } else if p.extension().is_some_and(|e| e == "rs") {
            sonuc.push(p);
        }
    }
}

fn kaynaklar() -> Vec<(PathBuf, String)> {
    let mut v = Vec::new();
    for k in ["app/src", "login-helper/src"] {
        rs_dosyalari(&kok().join(k), &mut v);
    }
    assert!(!v.is_empty(), "kaynak dosyası bulunamadı");
    v.into_iter()
        .map(|p| {
            let s = std::fs::read_to_string(&p).unwrap();
            (p, s)
        })
        .collect()
}

#[test]
fn bagimliliklarda_telemetri_yok() {
    let mut bulunan = Vec::new();
    // Çalışma alanının (app + giris) tek kilit dosyası. Okunamazsa test sessizce geçmemeli
    let metin = std::fs::read_to_string(kok().join("Cargo.lock")).expect("Cargo.lock okunamadı");
    for satir in metin.lines() {
        let Some(ad) = satir.strip_prefix("name = \"").and_then(|s| s.strip_suffix('"')) else { continue };
        let ad = ad.to_ascii_lowercase();
        if YASAKLI_PAKETLER.iter().any(|y| ad.contains(y)) {
            bulunan.push(ad);
        }
    }
    assert!(bulunan.is_empty(), "telemetri/analitik paketi bulundu: {bulunan:?}");
}

#[test]
fn kaynakta_izleme_sunucusu_yok() {
    let mut bulunan = Vec::new();
    for (yol, metin) in kaynaklar() {
        for (i, satir) in metin.lines().enumerate() {
            if satir.contains("~NOTFOUND") || satir.contains("YASAKLI_SUNUCULAR") {
                continue;
            }
            let k = satir.to_ascii_lowercase();
            for y in YASAKLI_SUNUCULAR {
                if k.contains(y) {
                    bulunan.push(format!("{}:{}: {y}", yol.display(), i + 1));
                }
            }
        }
    }
    assert!(bulunan.is_empty(), "izleme sunucusu adı geçiyor: {bulunan:?}");
}

/// "https://HOST/..." → HOST (yer tutucular ve port atılır)
fn sunucular(metin: &str) -> Vec<String> {
    let mut v = Vec::new();
    for sema in ["https://", "http://", "wss://", "ws://"] {
        let mut kalan = metin;
        while let Some(i) = kalan.find(sema) {
            kalan = &kalan[i + sema.len()..];
            if kalan.starts_with('{') {
                continue; // format!("https://{d}") — kanal sosyal bağlantısı, ayrıca denetlenir
            }
            let son = kalan.find(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '-')).unwrap_or(kalan.len());
            v.push(kalan[..son].to_ascii_lowercase());
        }
    }
    v
}

#[test]
fn sabit_adresler_yalnizca_izinli_sunuculara() {
    let mut bulunan = Vec::new();
    for (yol, metin) in kaynaklar() {
        if yol.ends_with("gizlilik.rs") {
            continue;
        }
        for s in sunucular(&metin) {
            // Testlerdeki tek parçalı yer tutucular ("https://x/a.png") ağ adresi değildir
            if !s.contains('.') {
                continue;
            }
            let izinli = IZINLI_SUNUCULAR.iter().any(|i| s == *i || s.ends_with(&format!(".{i}")));
            if !izinli {
                bulunan.push(format!("{}: {s}", yol.display()));
            }
        }
    }
    assert!(bulunan.is_empty(), "izin listesinde olmayan sunucu: {bulunan:?}");
}

#[test]
fn ayristirici_dogru() {
    assert_eq!(sunucular("a \"https://api.kick.com/public\" b http://localhost:53682/x https://{d}"), vec!["api.kick.com", "localhost"]);
}
