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

    /// Dosya yoksa veya bozuksa varsayılan ayarlarla açılır (uygulama asla bu yüzden çökmez).
    pub fn yukle(yol: &Path) -> Ayarlar {
        match std::fs::read_to_string(yol) {
            Ok(s) => serde_json::from_str(&s).unwrap_or_else(|e| {
                tracing::warn!("ayarlar dosyası okunamadı, varsayılanlar kullanılıyor: {e}");
                Ayarlar::default()
            }),
            Err(_) => Ayarlar::default(),
        }
        .duzelt()
    }

    /// Geçici dosyaya yazıp yeniden adlandırır; yazma yarıda kesilirse eski dosya bozulmaz.
    pub fn kaydet(&self, yol: &Path) -> std::io::Result<()> {
        if let Some(k) = yol.parent() {
            std::fs::create_dir_all(k)?;
        }
        let gecici = yol.with_extension("json.tmp");
        std::fs::write(&gecici, serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?)?;
        std::fs::rename(&gecici, yol)
    }

    fn duzelt(mut self) -> Self {
        self.ses = if self.ses.is_finite() { self.ses.clamp(0.0, 1.0) } else { 0.8 };
        self.client_id = self.client_id.trim().to_string();
        self.arayuz_boyutu = crate::app::olcek_sinirla(self.arayuz_boyutu);
        self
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
