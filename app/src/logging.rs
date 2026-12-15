//! Yerel günlük kaydı: %APPDATA%\RustKicket\gunlukler\rustkicket.YYYY-MM-DD.log
//!
//! Günlükler yalnızca bu bilgisayarda kalır; hiçbir yere gönderilmez.
//! Token, secret ve kullanıcı mesajları günlüğe YAZILMAZ.
//!
//! ÇÖKME KAYDI (8 Aralık): uygulama sürümde konsolsuz ve `panic = "abort"`; bir panik ya da yerel bellek hatası
//! (ör. GStreamer içinde 0xc0000005) süreci HİÇBİR iz bırakmadan kapatıyordu (asenkron günlük yazıcısının
//! kuyruğu da kayboluyordu). Artık:
//! - panik kancası: ileti, konum, iş parçacığı adı ve geri izleme `cokme.log`'a EŞZAMANLI yazılır;
//! - Windows'ta işlenmemiş özel durum süzgeci: kod, adres, modül+uzaklık, iş parçacığı adı `cokme.log`'a yazılır,
//!   sonra Windows'un kendi işleyişi sürer (WER / `%LOCALAPPDATA%\CrashDumps` dökümü yine oluşur);
//! - oturum işareti: temiz kapanmayan önceki oturum açılışta günlüğe "beklenmedik kapanma" olarak yazılır.
//!
//! `cokme.log` yalnızca yereldir, gönderilmez (gizlilik kuralı).

use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};

static KLASOR: OnceLock<PathBuf> = OnceLock::new();

fn klasor() -> PathBuf {
    KLASOR.get_or_init(|| crate::config::veri_klasoru().join("gunlukler")).clone()
}

/// Döndürülen guard, uygulama kapanana kadar tutulmalıdır.
pub fn baslat() -> Option<WorkerGuard> {
    let klasor = klasor();
    std::fs::create_dir_all(&klasor).ok()?;
    // Çökme yakalayıcılar günlük sistemi kurulamasa da kurulsun
    cokme_yakalayicilari_kur();
    let dosya = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("rustkicket")
        .filename_suffix("log")
        .max_log_files(7)
        .build(&klasor)
        .ok()?;
    let (yazici, guard) = tracing_appender::non_blocking(dosya);
    // Geliştirme derlemesinde (cargo run) günlük konsola da yazılır; son kullanıcı sürümünde yalnızca dosyaya
    #[cfg(debug_assertions)]
    let yazici = {
        use tracing_subscriber::fmt::writer::MakeWriterExt;
        yazici.and(std::io::stderr)
    };
    tracing_subscriber::fmt()
        .with_writer(yazici)
        .with_ansi(false)
        .with_target(false)
        .with_max_level(tracing::Level::INFO)
        .try_init()
        .ok()?;
    Some(guard)
}

fn cokme_dosyasi() -> PathBuf {
    klasor().join("cokme.log")
}

fn isaret_dosyasi() -> PathBuf {
    klasor().join("oturum.isaret")
}

/// `cokme.log`'a EŞZAMANLI ekle (asenkron günlük yazıcısı çökmede boşaltılamaz). 1 MB'ı aşarsa baştan başlar.
fn cokme_yaz(metin: &str) {
    let yol = cokme_dosyasi();
    if std::fs::metadata(&yol).is_ok_and(|m| m.len() > 1_000_000) {
        let _ = std::fs::remove_file(&yol);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&yol) {
        let zaman = utc_metin(crate::zaman::simdi());
        let _ = writeln!(f, "==== {zaman} · RustKicket {} ====\n{metin}", env!("CARGO_PKG_VERSION"));
        let _ = f.flush();
    }
}

/// Unix saniyesi → "YYYY-MM-DDTHH:MM:SSZ" (günlük dosyasıyla aynı UTC biçimi; ek bağımlılık yok)
fn utc_metin(t: i64) -> String {
    let (gun, sn) = (t.div_euclid(86_400), t.rem_euclid(86_400));
    // Howard Hinnant, civil_from_days
    let z = gun + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", sn / 3600, sn % 3600 / 60, sn % 60)
}

fn is_parcacigi_adi() -> String {
    std::thread::current().name().map(str::to_string).unwrap_or_else(|| format!("{:?}", std::thread::current().id()))
}

fn cokme_yakalayicilari_kur() {
    static KURULDU: OnceLock<()> = OnceLock::new();
    KURULDU.get_or_init(|| {
        let onceki = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |bilgi| {
            let konum = bilgi.location().map(|k| format!("{}:{}", k.file(), k.line())).unwrap_or_default();
            let ileti = bilgi
                .payload()
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| bilgi.payload().downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "?".into());
            let iz = std::backtrace::Backtrace::force_capture();
            let adi = is_parcacigi_adi();
            tracing::error!("PANİK [{adi}] {konum}: {ileti}");
            cokme_yaz(&format!("PANİK (iş parçacığı '{adi}') {konum}: {ileti}\ngeri izleme:\n{iz}"));
            onceki(bilgi);
        }));
        #[cfg(windows)]
        yerel::kur();
    });
}

/// Açılışta: önceki oturum temiz kapanmadıysa günlüğe yaz (ve son çökme kaydını ekle), sonra bu oturumu işaretle.
pub fn oturum_baslat() {
    let isaret = isaret_dosyasi();
    if let Ok(eski) = std::fs::metadata(&isaret) {
        let isaret_zamani = eski.modified().ok();
        let son_cokme = std::fs::metadata(cokme_dosyasi())
            .ok()
            .filter(|m| matches!((m.modified().ok(), isaret_zamani), (Some(c), Some(i)) if c >= i))
            .and_then(|_| std::fs::read_to_string(cokme_dosyasi()).ok())
            .and_then(|t| t.rsplit("==== ").next().map(|s| s.lines().take(4).collect::<Vec<_>>().join(" | ")));
        match son_cokme {
            Some(c) => tracing::warn!("önceki oturum beklenmedik şekilde kapandı; çökme kaydı: {c}"),
            None => tracing::warn!("önceki oturum beklenmedik şekilde kapandı (çökme kaydı yok: süreç dışarıdan sonlandırılmış ya da kayıt yazılamamış olabilir)"),
        }
    }
    let _ = std::fs::write(&isaret, std::process::id().to_string());
}

/// Temiz kapanışta: oturum işaretini kaldır
pub fn oturum_bitti() {
    let _ = std::fs::remove_file(isaret_dosyasi());
}

/// Windows: işlenmemiş yerel özel durumlar (erişim ihlali vb.). Rust paniği değildir; C kütüphanelerindeki
/// (GStreamer, GL sürücüsü) hatalar buraya düşer.
#[cfg(windows)]
mod yerel {
    use std::sync::atomic::{AtomicBool, Ordering};
    use windows_sys::Win32::System::Diagnostics::Debug::{SetUnhandledExceptionFilter, EXCEPTION_POINTERS};
    use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT};

    const EXCEPTION_CONTINUE_SEARCH: i32 = 0;
    static ICERIDE: AtomicBool = AtomicBool::new(false);

    pub fn kur() {
        // SAFETY: süzgeç işlevi süreç boyunca yaşar ('static fn)
        unsafe {
            SetUnhandledExceptionFilter(Some(suzgec));
        }
    }

    /// Adresi içeren modülün adı ve modül içi uzaklık (sembolsüz çözümleme için yeterli: modül + uzaklık)
    fn modul_uzaklik(adres: usize) -> String {
        let mut modul: windows_sys::Win32::Foundation::HMODULE = std::ptr::null_mut();
        // SAFETY: FROM_ADDRESS bayrağıyla ikinci parametre modül içi bir adres olarak yorumlanır; tutamaç sayacı değişmez
        let ok = unsafe { GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, adres as *const u16, &mut modul) };
        if ok == 0 || modul.is_null() {
            return format!("0x{adres:x} (modül bilinmiyor)");
        }
        let mut ad = [0u16; 260];
        // SAFETY: tampon boyutu doğru verilir
        let n = unsafe { GetModuleFileNameW(modul, ad.as_mut_ptr(), ad.len() as u32) } as usize;
        let yol = String::from_utf16_lossy(&ad[..n.min(ad.len())]);
        let dosya = yol.rsplit(['\\', '/']).next().unwrap_or(&yol).to_string();
        format!("{dosya}+0x{:x}", adres - modul as usize)
    }

    unsafe extern "system" fn suzgec(bilgi: *const EXCEPTION_POINTERS) -> i32 {
        if ICERIDE.swap(true, Ordering::SeqCst) {
            return EXCEPTION_CONTINUE_SEARCH;
        }
        // SAFETY: Windows geçerli bir EXCEPTION_POINTERS verir; yine de boş işaretçiler denetlenir
        let kayit = unsafe { bilgi.as_ref().and_then(|b| b.ExceptionRecord.as_ref()) };
        if let Some(k) = kayit {
            let kod = k.ExceptionCode as u32;
            let adres = k.ExceptionAddress as usize;
            let mut metin = format!("YEREL ÇÖKME kod=0x{kod:08x} adres={} iş parçacığı='{}'", modul_uzaklik(adres), super::is_parcacigi_adi());
            if kod == 0xC000_0005 && k.NumberParameters >= 2 {
                let tur = match k.ExceptionInformation[0] {
                    0 => "okuma",
                    1 => "yazma",
                    8 => "yürütme",
                    _ => "?",
                };
                metin.push_str(&format!(" erişim={tur} hedef=0x{:x}", k.ExceptionInformation[1]));
            }
            metin.push_str("\n(ayrıntılı döküm: %LOCALAPPDATA%\\CrashDumps, Windows Olay Görüntüleyicisi → Uygulama)");
            super::cokme_yaz(&metin);
        }
        // Windows'un işleyişi sürsün (hata raporu/döküm, süreç sonlanır)
        EXCEPTION_CONTINUE_SEARCH
    }
}
