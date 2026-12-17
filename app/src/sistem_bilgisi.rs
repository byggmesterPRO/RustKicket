//! Ayarlar → Hakkında → "Sistem bilgisini kopyala": sorun bildirirken eklenecek tanılama raporu.
//!
//! Rapor yalnızca panoya kopyalanır, hiçbir yere gönderilmez. İçinde: uygulama sürümü, derleme (commit, Rust
//! derleyicisi), kurulum türü, Windows sürümü, mimari, işlemci çekirdeği, uygulamanın bellek kullanımı, ekran,
//! WebView2 ve GStreamer sürümleri, bağlantı durumları (Kick hesabı açık mı, Kick listesi, sohbet, video,
//! güncelleme denetimi) ve birkaç ayar. GİRMEZ: kullanıcı adı, Kick hesap adı, bilgisayar adı, klasör yolları,
//! izlenen kanal, oturum anahtarı. Anahtarlar İngilizcedir (geliştiriciye gider; arayüz metni değildir).
//!
//! Ayrıca: kurulum dosyasıyla kurulduysa "Yüklü uygulamalar"daki sürüm numarası, uygulama içinden güncellenince
//! de doğru kalsın diye açılışta eşitlenir (`kurulum_kaydini_esitle`).

use crate::app::{Liste, Uygulama, VideoDurumu};
use crate::kick::sohbet::SohbetDurumu;

/// Kurulum dosyasının (tools/installer.iss) uygulama kimliği; "Yüklü uygulamalar" kaydının anahtarı bundan oluşur
#[cfg(windows)]
const KALDIRMA_ANAHTARI: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{8F3C2A71-4E5B-4C1D-9A6E-2B7D5C1E9F40}_is1";

/// Raporun bir bölümü: başlık + (ad, değer) satırları
type Bolum = (&'static str, Vec<(&'static str, String)>);

/// Panoya kopyalanacak rapor
pub fn metin(app: &Uygulama, ctx: &eframe::egui::Context) -> String {
    let a = &app.ayarlar;
    let uygulama = vec![
        ("Version", env!("CARGO_PKG_VERSION").to_string()),
        (
            "Build",
            format!("{} · commit {} ({})", if cfg!(debug_assertions) { "debug" } else { "release" }, env!("RUSTKICKET_COMMIT"), env!("RUSTKICKET_TARIH")),
        ),
        ("Compiler", env!("RUSTKICKET_RUSTC").to_string()),
        ("Install type", kurulum_turu().into()),
        ("Self-update", if app.guncelleme.kurulum.is_some() { "available" } else { "not available" }.into()),
        ("Uptime", sure(crate::BASLANGIC.get().map(|b| b.elapsed().as_secs()).unwrap_or(0))),
    ];
    let ekran = ctx.input(|i| (i.viewport().monitor_size, i.pixels_per_point));
    let sistem = vec![
        ("OS", isletim_sistemi()),
        ("Architecture", std::env::consts::ARCH.to_string()),
        ("CPU threads", std::thread::available_parallelism().map(|n| n.get().to_string()).unwrap_or_else(|_| "unknown".into())),
        ("App memory", bellek().map(|mb| format!("{mb} MB")).unwrap_or_else(|| "unknown".into())),
        (
            "Display",
            match ekran.0 {
                Some(b) => format!("{}x{} pt · {:.2}x pixels per point", b.x.round(), b.y.round(), ekran.1),
                None => format!("{:.2}x pixels per point", ekran.1),
            },
        ),
    ];
    let bilesenler = vec![
        ("GStreamer", crate::video::gst_surumu().unwrap_or_else(|| "not loaded yet".into())),
        ("WebView2", webview2_surumu().unwrap_or_else(|| "not found".into())),
        ("UI", "egui 0.38 · OpenGL (glow)".into()),
    ];
    let oturum = match (&app.oturum_kullanici, app.giris_bekleniyor) {
        (Some(_), _) if app.oturum_web => "signed in (web session)",
        (Some(_), _) => "signed in (OAuth)",
        (None, true) => "signing in",
        (None, false) => "signed out",
    };
    let liste = match &app.liste {
        Liste::Bos => "not loaded".to_string(),
        Liste::Yukleniyor => "loading".into(),
        Liste::Hazir(v) => format!("ok ({} live streams)", v.len()),
        Liste::Hata(h) => format!("error: {}", hata(h)),
    };
    let sohbet = match &app.sohbet_durumu {
        None => "not open",
        Some(SohbetDurumu::Baglaniyor) => "connecting",
        Some(SohbetDurumu::Bagli) => "connected",
        Some(SohbetDurumu::Koptu) => "disconnected",
        Some(SohbetDurumu::Engellendi) => "blocked",
    };
    let video = match &app.video_durumu {
        VideoDurumu::Yok => "idle".to_string(),
        VideoDurumu::Hazirlaniyor => "preparing".into(),
        VideoDurumu::Oynuyor => "playing".into(),
        VideoDurumu::Tampon(y) => format!("buffering ({y}%)"),
        VideoDurumu::Duraklatildi => "paused".into(),
        VideoDurumu::Cevrimdisi => "stream offline".into(),
        VideoDurumu::YenidenDeneniyor => "retrying".into(),
        VideoDurumu::Hata(e) => format!("error: {e}"),
    };
    let baglanti = vec![
        ("Kick account", oturum.into()),
        ("Kick stream list", liste),
        ("Chat", sohbet.into()),
        ("Video", video),
        ("Live latency", app.olculen_gecikme.map(|s| format!("{s:.1} s")).unwrap_or_else(|| "-".into())),
        ("Update check", guncelleme_durumu(&app.guncelleme.durum)),
    ];
    let ayarlar = vec![
        ("Language", format!("{:?}", a.dil)),
        ("Theme", format!("{:?}", a.tema)),
        ("Interface scale", format!("{}%", (a.arayuz_boyutu * 100.0).round() as i32)),
        ("Latency mode", if a.dusuk_gecikme { "low latency" } else { "stable" }.into()),
        ("Audio only", if a.ses_modu { "yes" } else { "no" }.into()),
        ("Automatic update check", if a.guncelleme_denetle { "on" } else { "off" }.into()),
    ];
    bicimle(&[("App", uygulama), ("System", sistem), ("Components", bilesenler), ("Connection", baglanti), ("Settings", ayarlar)])
}

/// Bölümleri hizalı düz metne çevir (sorun kaydına yapıştırınca okunaklı kalsın)
fn bicimle(bolumler: &[Bolum]) -> String {
    let genislik = bolumler.iter().flat_map(|(_, s)| s.iter().map(|(ad, _)| ad.chars().count())).max().unwrap_or(0) + 2;
    let mut m = String::from("RustKicket system report\n========================\n");
    for (baslik, satirlar) in bolumler {
        m.push('\n');
        m.push_str(baslik);
        m.push('\n');
        for (ad, deger) in satirlar {
            let bosluk = genislik.saturating_sub(ad.chars().count() + 1);
            m.push_str(&format!("  {ad}:{}{deger}\n", " ".repeat(bosluk)));
        }
    }
    m
}

fn sure(sn: u64) -> String {
    match sn {
        0..=59 => format!("{sn} s"),
        60..=3599 => format!("{} min", sn / 60),
        _ => format!("{} h {} min", sn / 3600, (sn % 3600) / 60),
    }
}

/// Kick API hatası (yalnızca tür; ayrıntılı ağ iletisi adres içerebileceği için kısaltılmaz ama yol içermez)
fn hata(h: &crate::kick::resmi::Hata) -> String {
    use crate::kick::resmi::Hata;
    match h {
        Hata::KimlikYok => "no credentials".into(),
        Hata::Yetki(k) => format!("not authorized (HTTP {k})"),
        Hata::Engellendi => "blocked by access control".into(),
        Hata::TooManyRequests => "too many requests (HTTP 429)".into(),
        Hata::Sunucu(k) => format!("server error (HTTP {k})"),
        Hata::Ag(e) => format!("network: {e}"),
        Hata::Bulunamadi => "not found".into(),
        #[allow(unreachable_patterns)]
        _ => "other".into(),
    }
}

fn guncelleme_durumu(d: &crate::guncelleme::Durum) -> String {
    use crate::guncelleme::Durum;
    match d {
        Durum::Bos => "not checked in this session".into(),
        Durum::Denetleniyor => "checking".into(),
        Durum::Guncel => "up to date".into(),
        Durum::Yeni(y) => format!("new version available: {}", y.surum),
        Durum::Indiriliyor { yeni, .. } => format!("downloading {}", yeni.surum),
        Durum::Hazir { yeni, .. } => format!("{} downloaded, waiting for restart", yeni.surum),
        Durum::Hata(h) => format!("error: {h:?}"),
    }
}

/// Kurulum türü: kurulum dosyasıyla (setup), zip'ten (taşınabilir) ya da geliştirme derlemesi
fn kurulum_turu() -> &'static str {
    if crate::guncelleme::kurulum_klasoru().is_none() {
        return "development build";
    }
    #[cfg(windows)]
    if kurulum_kaydi_bu_klasor() {
        return "installer";
    }
    "portable (zip)"
}

/// Kurulum dosyasının kaydı VAR ve bu exe'nin klasörünü gösteriyor mu
#[cfg(windows)]
fn kurulum_kaydi_bu_klasor() -> bool {
    use windows_sys::Win32::System::Registry::HKEY_CURRENT_USER;
    let Some(yer) = kayit_metni(HKEY_CURRENT_USER, KALDIRMA_ANAHTARI, "InstallLocation") else { return false };
    let Some(bu) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) else { return false };
    let normal = |s: &str| s.trim_end_matches(['\\', '/']).to_lowercase();
    normal(&yer) == normal(&bu.to_string_lossy())
}

/// Kurulum dosyasıyla kurulduysa "Yüklü uygulamalar"daki sürüm numarasını bu sürüme eşitle (uygulama içi güncelleme
/// dosyaları değiştirir ama kaydı değiştirmez). Kayıt yoksa ya da başka klasörü gösteriyorsa dokunulmaz.
pub fn kurulum_kaydini_esitle() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Registry::{RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};
        if !kurulum_kaydi_bu_klasor() {
            return;
        }
        let surum = env!("CARGO_PKG_VERSION");
        if kayit_metni(HKEY_CURRENT_USER, KALDIRMA_ANAHTARI, "DisplayVersion").as_deref() == Some(surum) {
            return;
        }
        let (a, d, v) = (genis(KALDIRMA_ANAHTARI), genis("DisplayVersion"), genis(surum));
        // SAFETY: tüm dizgiler sıfırla biten UTF-16; boyut bayt cinsinden, sondaki sıfır dahil
        let r = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, a.as_ptr(), d.as_ptr(), REG_SZ, v.as_ptr().cast(), (v.len() * 2) as u32) };
        if r == 0 {
            tracing::info!("kurulum kaydı sürümü {surum} olarak güncellendi");
        }
    }
}

/// "Windows 11 Pro 24H2 (build 26100.4061)" — kayıt defterinden (GetVersionEx bildirim dosyası olmadan yanlış sürüm verir)
#[cfg(windows)]
fn isletim_sistemi() -> String {
    use windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE;
    let anahtar = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let urun = kayit_metni(HKEY_LOCAL_MACHINE, anahtar, "ProductName").unwrap_or_else(|| "Windows".into());
    let yapi = kayit_metni(HKEY_LOCAL_MACHINE, anahtar, "CurrentBuild").unwrap_or_default();
    let ubr = kayit_sayisi(HKEY_LOCAL_MACHINE, anahtar, "UBR");
    let goruntu = kayit_metni(HKEY_LOCAL_MACHINE, anahtar, "DisplayVersion");
    // Windows 11 kayıt defterinde hâlâ "Windows 10" yazar; 22000 ve üstü yapılar Windows 11'dir
    let urun = match yapi.parse::<u32>() {
        Ok(n) if n >= 22000 => urun.replacen("Windows 10", "Windows 11", 1),
        _ => urun,
    };
    let mut s = urun;
    if let Some(g) = goruntu {
        s.push(' ');
        s.push_str(&g);
    }
    if !yapi.is_empty() {
        match ubr {
            Some(u) => s.push_str(&format!(" (build {yapi}.{u})")),
            None => s.push_str(&format!(" (build {yapi})")),
        }
    }
    s
}

#[cfg(not(windows))]
fn isletim_sistemi() -> String {
    std::env::consts::OS.to_string()
}

/// Kurulu WebView2 çalışma zamanının sürümü (giriş penceresi bunu kullanır)
#[cfg(windows)]
fn webview2_surumu() -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    const ISTEMCI: &str = r"Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
    [
        (HKEY_LOCAL_MACHINE, format!(r"SOFTWARE\WOW6432Node\{ISTEMCI}")),
        (HKEY_LOCAL_MACHINE, format!(r"SOFTWARE\{ISTEMCI}")),
        (HKEY_CURRENT_USER, format!(r"Software\{ISTEMCI}")),
    ]
    .into_iter()
    .find_map(|(kok, yol)| kayit_metni(kok, &yol, "pv").filter(|v| v != "0.0.0.0"))
}

#[cfg(not(windows))]
fn webview2_surumu() -> Option<String> {
    None
}

/// Uygulamanın o anki bellek kullanımı (çalışma kümesi), MB
#[cfg(windows)]
fn bellek() -> Option<u64> {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    // SAFETY: yapı sıfırla başlatılır, boyutu doğru verilir; GetCurrentProcess sahte tutamaç döndürür (kapatılmaz)
    unsafe {
        let mut s: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        s.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        (K32GetProcessMemoryInfo(GetCurrentProcess(), &mut s, s.cb) != 0).then_some(s.WorkingSetSize as u64 / (1024 * 1024))
    }
}

#[cfg(not(windows))]
fn bellek() -> Option<u64> {
    None
}

#[cfg(windows)]
fn genis(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn kayit_metni(kok: windows_sys::Win32::System::Registry::HKEY, anahtar: &str, deger: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, RRF_RT_REG_SZ};
    let (a, d) = (genis(anahtar), genis(deger));
    let mut tampon = [0u16; 512];
    let mut boyut = (tampon.len() * 2) as u32;
    // SAFETY: tampon ve boyut geçerli; RegGetValueW en çok `boyut` bayt yazar ve metni sıfırla bitirir
    let r = unsafe { RegGetValueW(kok, a.as_ptr(), d.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), tampon.as_mut_ptr().cast(), &mut boyut) };
    if r != 0 {
        return None;
    }
    let n = tampon.iter().position(|&c| c == 0).unwrap_or(tampon.len());
    let s = String::from_utf16_lossy(&tampon[..n]).trim().to_string();
    (!s.is_empty()).then_some(s)
}

#[cfg(windows)]
fn kayit_sayisi(kok: windows_sys::Win32::System::Registry::HKEY, anahtar: &str, deger: &str) -> Option<u32> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, RRF_RT_REG_DWORD};
    let (a, d) = (genis(anahtar), genis(deger));
    let mut sayi = 0u32;
    let mut boyut = 4u32;
    // SAFETY: 4 baytlık hedef ve boyutu geçerli
    let r = unsafe { RegGetValueW(kok, a.as_ptr(), d.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&mut sayi as *mut u32).cast(), &mut boyut) };
    (r == 0).then_some(sayi)
}

#[cfg(test)]
mod testler {
    #[test]
    fn rapor_hizali_ve_kisisel_bilgi_yok() {
        let m = super::bicimle(&[
            ("App", vec![("Version", "1.2.3".into()), ("Install type", "portable (zip)".into())]),
            ("System", vec![("OS", super::isletim_sistemi()), ("WebView2", super::webview2_surumu().unwrap_or_default())]),
        ]);
        assert!(m.starts_with("RustKicket system report"));
        // Değerler aynı sütundan başlar
        let sutun = |ad: &str| {
            let l = m.lines().find(|l| l.trim_start().starts_with(ad)).unwrap();
            let i = l.find(':').unwrap() + 1;
            i + (l[i..].len() - l[i..].trim_start().len())
        };
        assert_eq!(sutun("Version"), sutun("Install type"));
        for ad in ["USERNAME", "COMPUTERNAME"] {
            if let Ok(v) = std::env::var(ad) {
                if v.len() > 2 {
                    assert!(!m.contains(&v), "{ad} rapora girmemeli");
                }
            }
        }
        assert!(!env!("RUSTKICKET_RUSTC").is_empty());
    }

    #[test]
    fn sure_bicimi() {
        assert_eq!(super::sure(42), "42 s");
        assert_eq!(super::sure(125), "2 min");
        assert_eq!(super::sure(3720), "1 h 2 min");
    }
}
