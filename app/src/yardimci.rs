//! Oturum açma yardımcısını (ayrı WebView süreci) çalıştırır ve sonucu okur.
//!
//! Ana uygulama WebView İÇERMEZ. Giriş gerektiğinde bu modül `rustkicket-giris` programını ayrı bir süreç
//! olarak başlatır. Kullanıcı Kick'in gerçek sayfasında giriş yapar; yardımcı oturum anahtarını standart
//! çıktıya yazıp kapanır. Süreç bittiği için WebView ve tüm alt süreçleri sonlanır — giriş sonrası ana
//! uygulamanın belleğine/işlemcisine hiçbir katkı kalmaz.
//!
//! Windows'ta yardımcı bir İş Nesnesi'ne (Job Object, KILL_ON_JOB_CLOSE) konur: yardımcının açtığı tüm alt
//! süreçler (msedgewebview2.exe) de bu nesneye girer. Giriş bitince, iptal edilince ya da ana uygulama
//! kapanınca (çökse bile — işletim sistemi tutamacı kapatır) hepsi birlikte sonlanır; arkada süreç kalamaz.

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

pub enum Sonuc {
    /// Oturum anahtarı alındı (doğrulanmadı; ana uygulama `/api/v1/user` ile doğrular)
    Anahtar(String),
    /// Kullanıcı giriş yapmadan pencereyi kapattı, iptal etti ya da süre doldu
    Iptal,
    /// Yardımcı başlatılamadı (bulunamadı, WebView2 çalışma zamanı yok, vb.)
    Hata(String),
}

/// Çalışan giriş yardımcısı (en fazla bir tane)
struct Calisan {
    cocuk: Child,
    #[cfg(windows)]
    is_nesnesi: Option<is_nesnesi::IsNesnesi>,
}

impl Calisan {
    /// Yardımcıyı ve (Windows'ta) tüm alt süreçlerini sonlandır
    fn sonlandir(&mut self) {
        #[cfg(windows)]
        {
            if let Some(j) = &self.is_nesnesi {
                j.sonlandir();
            }
        }
        let _ = self.cocuk.kill();
    }
}

static CALISAN: Mutex<Option<Calisan>> = Mutex::new(None);

fn kilitle() -> std::sync::MutexGuard<'static, Option<Calisan>> {
    CALISAN.lock().unwrap_or_else(|e| e.into_inner())
}

/// Açık giriş penceresi varsa kapat. Bekleyen `oturum_anahtari_al` çağrısı `Sonuc::Iptal` döner.
/// İptalde, yeni girişte ve uygulama kapanışında çağrılır.
pub fn iptal() {
    if let Some(c) = kilitle().as_mut() {
        c.sonlandir();
    }
}

/// Yardımcı çalıştırılabilir dosyasının yolu: önce RUSTKICKET_GIRIS_EXE (test/özel kurulum), yoksa paketteki
/// `lib\rustkicket-giris.exe` (kullanıcı ana klasörde iki exe görüp şaşırmasın diye orada), o da yoksa ana
/// uygulamanın yanındaki (geliştirme derlemesi, `target\release`).
fn yardimci_yolu() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("RUSTKICKET_GIRIS_EXE") {
        return Some(PathBuf::from(p));
    }
    let ad = format!("rustkicket-giris{}", std::env::consts::EXE_SUFFIX);
    let klasor = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let pakette = klasor.join("lib").join(&ad);
    Some(if pakette.is_file() { pakette } else { klasor.join(ad) })
}

/// Giriş penceresinin tarayıcı verisi (Kick çerezleri, sayfa önbelleği): `%LOCALAPPDATA%\RustKicket\giris-penceresi`.
/// Uygulama klasörüne yazılmaz. Yardımcıya `RUSTKICKET_WEBVIEW_VERI` ile verilir (yardımcının varsayılanı da aynı yer).
fn tarayici_veri_klasoru() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|a| PathBuf::from(a).join("RustKicket").join("giris-penceresi"))
}

/// Eski sürümler tarayıcı verisini yardımcının yanında (`rustkicket-giris.exe.WebView2`) tutuyordu: ilk açılışta yeni
/// yerine taşınır (girişli Kick oturumu ve Cloudflare doğrulaması korunur). Yeni klasör zaten varsa dokunulmaz.
pub fn eski_tarayici_verisini_tasi() {
    let (Some(yeni), Some(kurulu)) = (tarayici_veri_klasoru(), std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from))) else {
        return;
    };
    let eski = kurulu.join(format!("rustkicket-giris{}.WebView2", std::env::consts::EXE_SUFFIX));
    if !eski.is_dir() || yeni.exists() {
        return;
    }
    if let Some(ust) = yeni.parent() {
        let _ = std::fs::create_dir_all(ust);
    }
    match std::fs::rename(&eski, &yeni) {
        Ok(()) => tracing::info!("giriş penceresinin verisi uygulama klasöründen kullanıcı klasörüne taşındı"),
        // Ör. farklı sürücü: yeni klasör boş başlar (Kick'e yeniden girmek gerekebilir); eski klasör yerinde kalır
        Err(e) => tracing::warn!("giriş penceresinin eski verisi taşınamadı: {e}"),
    }
}

/// Yardımcının kendi zaman aşımı 5 dk; bu yalnızca son güvenlik sınırı
const EN_UZUN: Duration = Duration::from_secs(330);

/// Yardımcıyı çalıştır ve oturum anahtarını al (süreç bitene kadar bloklar; çağıran ayrı iş parçacığında
/// çağırmalı). Anahtar yalnızca stdout borusundan (bellekte) gelir; diske/argümana/ortama yazılmaz.
pub fn oturum_anahtari_al() -> Sonuc {
    use crate::localization::{sistem_metni, M};
    calistir(&[("RUSTKICKET_GIRIS_BASLIK", sistem_metni(M::GirisPencereBasligi).to_string())])
}

/// Kick'te takip işlemi: uygulama bunu Kick'in API'siyle KENDİSİ YAPMAZ (takip ucu Kasada korumalı); yardımcı
/// Kick'in kanal sayfasını açıp Kick'in KENDİ takip düğmesine bir kez basar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TakipEylemi {
    Takip,
    Birak,
}

impl TakipEylemi {
    /// Yardımcıya verilen ve çıktısının başında dönen ad
    pub fn ad(self) -> &'static str {
        match self {
            TakipEylemi::Takip => "takip",
            TakipEylemi::Birak => "birak",
        }
    }

    /// İşlem başarılıysa kanal takip ediliyor mu olmalı
    pub fn hedef_takipte(self) -> bool {
        self == TakipEylemi::Takip
    }
}

/// Kick'in kanal sayfasını aynı güvenli pencerede aç (takip / abone ol Kick'in kendi düğmeleriyle yapılır).
/// Pencere kapanana kadar bloklar. Bu modda yardımcı çerez okumaz.
/// `eylem` verilirse yardımcı Kick'in kendi takip düğmesine (yalnızca istenenin tersi hâlindeyse) bir kez basar ve
/// "<eylem>-tamam" / "<eylem>-zaten" / "<eylem>-hata" döner (Sonuc::Anahtar içinde; ör. "birak-tamam").
/// Bu yalnızca ipucudur; çağıran `/me` ile doğrular.
pub fn kanal_sayfasi_ac(slug: &str, eylem: Option<TakipEylemi>) -> Sonuc {
    use crate::localization::{sistem_metni, M};
    let mut ortam =
        vec![("RUSTKICKET_SAYFA", slug.to_string()), ("RUSTKICKET_GIRIS_BASLIK", format!("{} — kick.com/{slug}", sistem_metni(M::KanalSayfasiBaslik)))];
    if let Some(e) = eylem {
        ortam.push(("RUSTKICKET_SAYFA_EYLEM", e.ad().to_string()));
    }
    calistir(&ortam)
}

/// Çıkışta: yardımcının WebView profilindeki Kick çerezlerini (oturum dahil) sil. Yardımcı görünmez açılır,
/// yalnızca kick.com çerezlerini siler, silindiğini doğrular ve kapanır; sayfa önbelleğine dokunmaz (giriş sayfası
/// sonraki girişte de hızlı açılır). Açık bir giriş/kanal sayfası penceresi varsa önce kapatılır.
/// Bloklar (genelde 1–2 sn); çağıran ayrı iş parçacığında çağırmalı. Silindiyse true.
pub fn kick_cerezlerini_sil() -> bool {
    match calistir(&[("RUSTKICKET_CEREZ_SIL", "1".to_string())]) {
        Sonuc::Anahtar(m) => m == "cerez-silindi",
        // Yardımcı yoksa silinecek çerez de yoktur (WebView hiç açılmamış)
        Sonuc::Hata(_) => yardimci_yolu().is_some_and(|y| !y.exists()),
        Sonuc::Iptal => false,
    }
}

fn calistir(ortam: &[(&str, String)]) -> Sonuc {
    let Some(yol) = yardimci_yolu() else {
        return Sonuc::Hata("giriş yardımcısının yolu belirlenemedi".into());
    };
    if !yol.exists() {
        tracing::warn!("giriş yardımcısı bulunamadı: {}", yol.display());
        return Sonuc::Hata(format!("giriş yardımcısı bulunamadı: {}", yol.display()));
    }
    let mut komut = Command::new(&yol);
    komut.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // Pencere başlığı / mod (gizli bilgi değil; yalnızca görünen metin ve kanal adı)
    for (ad, deger) in ortam {
        komut.env(ad, deger);
    }
    if let Some(k) = tarayici_veri_klasoru() {
        komut.env("RUSTKICKET_WEBVIEW_VERI", k);
    }
    // Windows: yardımcı kendi giriş penceresini açar; konsol penceresi parlamasın
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        komut.creation_flags(CREATE_NO_WINDOW);
    }

    // Önceki pencere hâlâ açıksa (ör. çift tıklama) kapat: aynı anda tek giriş penceresi
    iptal();
    let mut cocuk = match komut.spawn() {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("giriş yardımcısı çalıştırılamadı: {e}");
            return Sonuc::Hata(format!("giriş penceresi açılamadı: {e}"));
        }
    };
    let pid = cocuk.id();
    let cikis = cocuk.stdout.take();
    // Yardımcının hata iletileri (ör. WebView2 yok) kaybolmasın: uygulama günlüğüne yazılır. Yardımcı stderr'e anahtar
    // ya da çerez değeri yazmaz.
    if let Some(h) = cocuk.stderr.take() {
        let _ = std::thread::Builder::new().name("giris-hata".into()).spawn(move || {
            for satir in BufReader::new(h).lines().map_while(Result::ok).take(50) {
                tracing::warn!("giriş yardımcısı: {satir}");
            }
        });
    }
    #[cfg(windows)]
    let is_nesnesi = is_nesnesi::IsNesnesi::olustur_ve_ata(&cocuk);
    *kilitle() = Some(Calisan {
        cocuk,
        #[cfg(windows)]
        is_nesnesi,
    });

    // Çıktı ayrı iş parçacığında okunur; süreç bitişi aşağıda ayrıca izlenir. Böylece borunun ucunu tutan
    // bir alt süreç kalsa bile okumayı beklerken takılıp kalınmaz.
    let (gonder, al) = mpsc::channel::<String>();
    if let Some(c) = cikis {
        let _ = std::thread::Builder::new().name("giris-cikti".into()).spawn(move || {
            let mut satir = String::new();
            if BufReader::new(c).read_line(&mut satir).is_ok() {
                let _ = gonder.send(satir.trim().to_string());
            }
        });
    }

    let baslangic = Instant::now();
    loop {
        {
            let mut kilit = kilitle();
            match kilit.as_mut() {
                Some(c) if c.cocuk.id() == pid => {
                    if !matches!(c.cocuk.try_wait(), Ok(None)) {
                        break; // süreç bitti (giriş tamam, pencere kapandı ya da iptal)
                    }
                    if baslangic.elapsed() > EN_UZUN {
                        c.sonlandir();
                    }
                }
                _ => break, // yerine yeni bir giriş başlatıldı
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    // Süreci topla ve iş nesnesini kapat (kalan alt süreç varsa onlar da sonlanır)
    {
        let mut kilit = kilitle();
        if kilit.as_ref().is_some_and(|c| c.cocuk.id() == pid) {
            if let Some(mut c) = kilit.take() {
                let _ = c.cocuk.wait();
                drop(c);
            }
        }
    }
    match al.recv_timeout(Duration::from_millis(500)) {
        Ok(anahtar) if !anahtar.is_empty() => Sonuc::Anahtar(anahtar),
        _ => Sonuc::Iptal,
    }
}

#[cfg(windows)]
mod is_nesnesi {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    /// KILL_ON_JOB_CLOSE iş nesnesi. Tutamaç kapanınca (Drop ya da uygulama sonlanınca) içindeki tüm
    /// süreçler sonlanır.
    pub struct IsNesnesi(usize);

    impl IsNesnesi {
        pub fn olustur_ve_ata(cocuk: &std::process::Child) -> Option<Self> {
            unsafe {
                let h: HANDLE = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if h.is_null() {
                    tracing::warn!("iş nesnesi oluşturulamadı");
                    return None;
                }
                let j = IsNesnesi(h as usize);
                let mut bilgi = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
                bilgi.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let ok = SetInformationJobObject(
                    h,
                    JobObjectExtendedLimitInformation,
                    &bilgi as *const _ as *const core::ffi::c_void,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                if ok == 0 {
                    tracing::warn!("iş nesnesi ayarlanamadı");
                    return None;
                }
                if AssignProcessToJobObject(h, cocuk.as_raw_handle() as HANDLE) == 0 {
                    tracing::warn!("giriş yardımcısı iş nesnesine atanamadı");
                    return None;
                }
                Some(j)
            }
        }

        pub fn sonlandir(&self) {
            unsafe {
                TerminateJobObject(self.0 as HANDLE, 1);
            }
        }
    }

    impl Drop for IsNesnesi {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.0 as HANDLE);
            }
        }
    }
}
