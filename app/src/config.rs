//! Kullanıcı ayarları: %APPDATA%\RustKicket\ayarlar.json
//!
//! Gizli bilgiler (Client Secret, token'lar) BURADA SAKLANMAZ; onlar Windows Kimlik Bilgisi
//! Yöneticisi'ndedir (kick/kimlik.rs).

use crate::localization::Dil;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Kayıtlı Kick hesabı (yalnızca kimlik ve görünen ad)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KayitliHesap {
    pub id: u64,
    pub ad: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ayarlar {
    pub dil: Dil,
    pub sol_panel_acik: bool,
    pub sohbet_paneli_acik: bool,
    /// 0.0 – 1.0
    pub ses: f32,
    pub sessiz: bool,
    /// Kullanıcının seçtiği kalite adı (ör. "720p60"). Boş = en yüksek
    pub kalite: String,
    /// Ses modu: görüntü çözülmez/çizilmez, yalnızca ses (düşük işlemci ve bellek). false = video
    pub ses_modu: bool,
    /// Canlı gecikme modu: true = düşük gecikme, false = kararlı. İlk açılışta düşük gecikme (kullanıcı kararı,
    /// 14 Ara); seçim değişince ayarlar.json'a yazılır ve korunur. (5 Ara'da varsayılan kararlıydı: o ölçümde düşük
    /// gecikme 6 sn açılış verdi.) Eski kayıttaki `dusuk_gecikme: true` okunmasın diye ad değişti.
    #[serde(rename = "dusuk_gecikme_v2")]
    pub dusuk_gecikme: bool,
    /// Kullanıcının kendi Kick geliştirici uygulamasının Client ID'si (gizli değildir)
    pub client_id: String,
    pub tema: crate::ui::tema::TemaTuru,
    /// Arayüz boyutu, standarda göre (1.0 = %100 = gerçek %140 yakınlaştırma; 0.7 … 1.3).
    /// Yazılar, düğmeler, kartlar, paneller birlikte büyür. Eski "arayuz_olcegi" alanı okunmaz:
    /// yeni standart herkes için %140'tan başlar.
    pub arayuz_boyutu: f32,
    /// Gözat dil filtresi (BCP 47 kodları; boş = tüm diller)
    pub gozat_diller: Vec<String>,
    /// Son oturum açan Kick hesabının kimliği (açılışta doğru takip listesini hemen göstermek için)
    pub son_hesap: Option<u64>,
    /// Bu bilgisayarda giriş yapılmış Kick hesapları (hesap değiştirme menüsü). Token'lar burada DEĞİL,
    /// Windows Kimlik Bilgisi Yöneticisi'nde hesap başına saklanır.
    pub hesaplar: Vec<KayitliHesap>,
    /// Son izlenen kanallar (adları; en fazla 5)
    pub son_izlenenler: Vec<String>,
    /// Son izlenen kanalların profil resmi adresleri (kanal adı → adres). Çevrimdışı kanalın resmi listelerde
    /// görünmediği için hatırlanır.
    pub son_izlenen_avatarlari: std::collections::HashMap<String, String>,
    /// Sol paneldeki "Önerilen Kanallar" bölümü kapalı mı (hatırlanır)
    pub onerilen_gizli: bool,
    /// Açılışta (günde en çok bir kez) GitHub'da yeni sürüm var mı diye bakılsın (`guncelleme.rs`)
    pub guncelleme_denetle: bool,
    /// Son başarılı otomatik denetim (Unix saniyesi; 0 = hiç)
    pub guncelleme_son_denetim: u64,
    /// Kullanıcının "Bu sürümü atla" dediği sürüm (o sürüm için bildirim kartı çıkmaz)
    pub atlanan_surum: String,
    /// En son çalışan sürüm: değiştiyse açılışta "güncellendi" bildirimi gösterilir
    pub son_calisan_surum: String,
}

impl Default for Ayarlar {
    fn default() -> Self {
        Ayarlar {
            // İlk açılış: İngilizce ve AMOLED Siyah. Kullanıcı değiştirince ayarlar.json'a yazılır ve korunur (dosyada
            // alan varsa varsayılan kullanılmaz; uygulama her açılışta ayarları kaydettiği için eski kurulumlar etkilenmez).
            dil: Dil::English,
            sol_panel_acik: true,
            sohbet_paneli_acik: true,
            ses: 0.8,
            sessiz: false,
            kalite: String::new(),
            ses_modu: false,
            dusuk_gecikme: true,
            client_id: String::new(),
            tema: crate::ui::tema::TemaTuru::Amoled,
            arayuz_boyutu: 1.0,
            gozat_diller: Vec::new(),
            son_hesap: None,
            hesaplar: Vec::new(),
            son_izlenenler: Vec::new(),
            son_izlenen_avatarlari: Default::default(),
            onerilen_gizli: false,
            guncelleme_denetle: true,
            guncelleme_son_denetim: 0,
            atlanan_surum: String::new(),
            son_calisan_surum: String::new(),
        }
    }
}

/// Uygulama veri klasörü: Windows'ta %APPDATA%\RustKicket
pub fn veri_klasoru() -> PathBuf {
    if let Some(a) = std::env::var_os("APPDATA") {
        return PathBuf::from(a).join("RustKicket");
    }
    if let Some(x) = std::env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(x).join("rustkicket");
    }
    std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join(".config").join("rustkicket"))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Uygulamanın eski adı "RustKick" idi: eski veri klasörlerini yeni ada taşır. Yeni klasör zaten varsa dokunmaz.
/// Günlük ve ayarlar açılmadan ÖNCE çağrılmalıdır.
pub fn eski_addan_tasi() {
    for degisken in ["APPDATA", "LOCALAPPDATA"] {
        if let Some(taban) = std::env::var_os(degisken) {
            klasor_tasi(&PathBuf::from(taban));
        }
    }
}

fn klasor_tasi(taban: &Path) {
    let (eski, yeni) = (taban.join("RustKick"), taban.join("RustKicket"));
    if !eski.is_dir() || yeni.exists() || std::fs::rename(&eski, &yeni).is_err() {
        return;
    }
    for ek in ["", "-wal", "-shm"] {
        let _ = std::fs::rename(yeni.join(format!("rustkick.db{ek}")), yeni.join(format!("rustkicket.db{ek}")));
    }
}

impl Ayarlar {
    pub fn varsayilan_yol() -> PathBuf {
        veri_klasoru().join("ayarlar.json")
    }

    /// Dosya yoksa veya bozuksa varsayılan ayarlarla açılır (uygulama asla bu yüzden çökmez). Bozuk dosya
    /// `ayarlar.json.bozuk` adıyla kenara alınır: ilk kayıtta varsayılanlar üstüne yazılıp kullanıcının ayarları
    /// iz bırakmadan kaybolmasın (elle kurtarılabilir).
    pub fn yukle(yol: &Path) -> Ayarlar {
        match std::fs::read(yol) {
            Ok(b) => {
                // BOM'lu UTF-8 (ör. elle düzenleyip Not Defteri/PowerShell ile kaydedilmiş) de okunur
                let b = b.strip_prefix(b"\xEF\xBB\xBF".as_slice()).unwrap_or(&b);
                serde_json::from_slice(b).unwrap_or_else(|e| {
                    tracing::warn!("ayarlar dosyası okunamadı ({e}); kenara alındı, varsayılanlar kullanılıyor");
                    let _ = std::fs::rename(yol, yol.with_extension("json.bozuk"));
                    Ayarlar::default()
                })
            }
            Err(_) => Ayarlar::default(),
        }
        .duzelt()
    }

    /// Hemen (bu iş parçacığında) yazar. Geçici dosyaya yazıp diske işler, sonra yeniden adlandırır: yazma ya da
    /// elektrik yarıda kesilirse eski dosya bozulmaz.
    pub fn kaydet(&self, yol: &Path) -> std::io::Result<()> {
        yazici::hemen_yaz(yol, &serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?)
    }

    /// Arka planda yazar (arayüz disk/virüs taraması beklemez). Art arda istekler birleşir: en son hâl yazılır.
    /// Kapanışta `bekleyen_kaydi_yaz` bekleyen son hâli diske işler.
    pub fn arkada_kaydet(&self, yol: &Path) {
        match serde_json::to_vec_pretty(self) {
            Ok(b) => yazici::gonder(yol.to_path_buf(), b),
            Err(e) => tracing::error!("ayarlar kaydedilemedi: {e}"),
        }
    }

    fn duzelt(mut self) -> Self {
        self.ses = if self.ses.is_finite() { self.ses.clamp(0.0, 1.0) } else { 0.8 };
        self.client_id = self.client_id.trim().to_string();
        self.arayuz_boyutu = crate::app::olcek_sinirla(self.arayuz_boyutu);
        self
    }
}

/// Atomik yazma: `<ad>.tmp`'ye yaz, diske işle (sync), sonra asıl adla değiştir
fn dosyaya_yaz(yol: &Path, bayt: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(k) = yol.parent() {
        std::fs::create_dir_all(k)?;
    }
    let gecici = yol.with_extension("json.tmp");
    {
        let mut f = std::fs::File::create(&gecici)?;
        f.write_all(bayt)?;
        f.sync_all()?;
    }
    std::fs::rename(&gecici, yol)
}

/// Bekleyen arka plan kaydı varsa şimdi yaz (uygulama kapanırken; süren yazma bitene kadar bekler)
pub fn bekleyen_kaydi_yaz() {
    yazici::bekleyeni_yaz();
}

/// Tek ayar yazıcısı iş parçacığı. `yazma` kilidi, aynı anda iki yazmanın (iş parçacığı + kapanış) aynı geçici
/// dosyaya karışmasını önler; bekleyen kayıt hep bu kilit altında alınır, böylece en yeni hâl en son yazılır.
mod yazici {
    use std::path::PathBuf;
    use std::sync::{Condvar, Mutex, OnceLock};

    struct Durum {
        bekleyen: Mutex<Option<(PathBuf, Vec<u8>)>>,
        sinyal: Condvar,
        yazma: Mutex<()>,
    }

    fn durum() -> &'static Durum {
        static D: OnceLock<Durum> = OnceLock::new();
        D.get_or_init(|| {
            let calisti = std::thread::Builder::new().name("ayar-yazici".into()).spawn(dongu);
            if let Err(e) = calisti {
                tracing::warn!("ayar yazıcısı başlatılamadı ({e}); ayarlar kapanışta yazılacak");
            }
            Durum { bekleyen: Mutex::new(None), sinyal: Condvar::new(), yazma: Mutex::new(()) }
        })
    }

    pub fn gonder(yol: PathBuf, bayt: Vec<u8>) {
        let d = durum();
        *d.bekleyen.lock().unwrap_or_else(|e| e.into_inner()) = Some((yol, bayt));
        d.sinyal.notify_one();
    }

    fn yaz_kilit_altinda(d: &Durum) {
        let _y = d.yazma.lock().unwrap_or_else(|e| e.into_inner());
        let is = d.bekleyen.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some((yol, bayt)) = is {
            if let Err(e) = super::dosyaya_yaz(&yol, &bayt) {
                tracing::error!("ayarlar kaydedilemedi: {e}");
            }
        }
    }

    fn dongu() {
        let d = durum();
        loop {
            {
                let mut b = d.bekleyen.lock().unwrap_or_else(|e| e.into_inner());
                while b.is_none() {
                    b = d.sinyal.wait(b).unwrap_or_else(|e| e.into_inner());
                }
            }
            yaz_kilit_altinda(d);
        }
    }

    pub fn bekleyeni_yaz() {
        yaz_kilit_altinda(durum());
    }

    /// Hemen yaz (arka plan yazmasıyla aynı kilit altında). Aynı dosya için bekleyen eski kayıt artık geçersiz: atılır.
    pub fn hemen_yaz(yol: &std::path::Path, bayt: &[u8]) -> std::io::Result<()> {
        let d = durum();
        let _y = d.yazma.lock().unwrap_or_else(|e| e.into_inner());
        let mut b = d.bekleyen.lock().unwrap_or_else(|e| e.into_inner());
        if b.as_ref().is_some_and(|(p, _)| p == yol) {
            *b = None;
        }
        drop(b);
        super::dosyaya_yaz(yol, bayt)
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn gecici_yol(ad: &str) -> PathBuf {
        let k = std::env::temp_dir().join(format!("rustkicket-test-{}-{ad}", std::process::id()));
        let _ = std::fs::remove_dir_all(&k);
        k.join("ayarlar.json")
    }

    #[test]
    fn eski_klasor_tasinir() {
        let taban = std::env::temp_dir().join(format!("rustkicket-tasima-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&taban);
        std::fs::create_dir_all(taban.join("RustKick")).unwrap();
        std::fs::write(taban.join("RustKick/rustkick.db"), "eski").unwrap();
        klasor_tasi(&taban);
        assert_eq!(std::fs::read_to_string(taban.join("RustKicket/rustkicket.db")).unwrap(), "eski");
        assert!(!taban.join("RustKick").exists());
        // Yeni klasör varken eskisi üzerine yazmaz
        std::fs::create_dir_all(taban.join("RustKick")).unwrap();
        std::fs::write(taban.join("RustKick/rustkick.db"), "baska").unwrap();
        klasor_tasi(&taban);
        assert_eq!(std::fs::read_to_string(taban.join("RustKicket/rustkicket.db")).unwrap(), "eski");
        let _ = std::fs::remove_dir_all(&taban);
    }

    #[test]
    fn kaydet_ve_yukle() {
        let yol = gecici_yol("gidis-donus");
        let a = Ayarlar { ses: 0.3, sohbet_paneli_acik: false, client_id: "abc".into(), ..Default::default() };
        a.kaydet(&yol).unwrap();
        assert_eq!(Ayarlar::yukle(&yol), a);
    }

    #[test]
    fn ilk_acilis_ingilizce_amoled_secim_korunur() {
        // Dosya yok: İngilizce + AMOLED Siyah
        let yol = gecici_yol("ilk");
        let a = Ayarlar::yukle(&yol);
        assert_eq!((a.dil, a.tema, a.dusuk_gecikme), (Dil::English, crate::ui::tema::TemaTuru::Amoled, true));
        // Kullanıcının seçimi kaydedilir ve sonraki açılışta korunur
        let secim = Ayarlar { dil: Dil::Turkce, tema: crate::ui::tema::TemaTuru::Beyaz, dusuk_gecikme: false, ..a };
        secim.kaydet(&yol).unwrap();
        let b = Ayarlar::yukle(&yol);
        assert_eq!((b.dil, b.tema, b.dusuk_gecikme), (Dil::Turkce, crate::ui::tema::TemaTuru::Beyaz, false));
    }

    #[test]
    fn bozuk_dosya_varsayilana_doner() {
        let yol = gecici_yol("bozuk");
        std::fs::create_dir_all(yol.parent().unwrap()).unwrap();
        std::fs::write(&yol, "{ bozuk json").unwrap();
        assert_eq!(Ayarlar::yukle(&yol), Ayarlar::default());
        // Bozuk dosya silinmez, kenara alınır
        assert_eq!(std::fs::read_to_string(yol.with_extension("json.bozuk")).unwrap(), "{ bozuk json");
        // BOM'lu UTF-8 okunur
        std::fs::write(&yol, b"\xEF\xBB\xBF{\"ses\": 0.25}").unwrap();
        assert_eq!(Ayarlar::yukle(&yol).ses, 0.25);
    }

    #[test]
    fn arka_planda_kayit_kapanista_yazilir() {
        let yol = gecici_yol("arkada");
        let a = Ayarlar { ses: 0.1, ..Default::default() };
        a.arkada_kaydet(&yol);
        let b = Ayarlar { ses: 0.6, ..Default::default() };
        b.arkada_kaydet(&yol);
        // Kapanış: bekleyen (en yeni) hâl yazılmış olmalı; süren yazma varsa biter
        bekleyen_kaydi_yaz();
        assert_eq!(Ayarlar::yukle(&yol).ses, 0.6);
        assert!(!yol.with_extension("json.tmp").exists());
    }

    #[test]
    fn eksik_alanlar_ve_sinir_disi_degerler() {
        let yol = gecici_yol("eksik");
        std::fs::create_dir_all(yol.parent().unwrap()).unwrap();
        std::fs::write(&yol, r#"{"ses": 7.5, "client_id": "  x  "}"#).unwrap();
        let a = Ayarlar::yukle(&yol);
        assert_eq!(a.ses, 1.0);
        assert_eq!(a.client_id, "x");
        assert!(a.sol_panel_acik);
    }
}
