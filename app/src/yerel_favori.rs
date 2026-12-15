//! Yerel favoriler: Kick hesabına giriş yapmadan kanalları favorilere ekleme.
//!
//! - Dosya: `%APPDATA%\RustKicket\yerel_favoriler.json` (yalnızca bu bilgisayarda; hiçbir yere gönderilmez).
//! - Kick takip listesinden (veritabanındaki hesap kopyası) TAMAMEN AYRIDIR: girişe, çıkışa ve hesap değişimine
//!   bağlı değildir; çıkışta silinmez.
//! - Kanal, Kick kullanıcı kimliğiyle (`kullanici_id`, yayıncının değişmeyen kimliği) tutulur: kanal adı (slug)
//!   değişirse toplu sorgunun yanıtında kimlik eşleşir, kayıtlı ad güncellenir. Kimlik henüz bilinmiyorsa (0)
//!   kanal adıyla eşleşir; kimlik öğrenilince yazılır.
//! - Yazma atomiktir: geçici dosyaya yazılır, diske işlenir (fsync), sonra eskisinin yerine konur. Yazma yarıda
//!   kesilirse eski dosya bozulmaz.
//! - Bozuk/eksik dosya uygulamayı çökertmez: okunabilen kayıtlar alınır; dosya hiç okunamıyorsa üzerine yazılmadan
//!   önce `yerel_favoriler.json.bozuk` adıyla kenara alınır (kullanıcının listesi sessizce kaybolmasın).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Dosya biçiminin sürümü (ileride alan eklenirse eski dosyalar yine okunur: tüm alanlar varsayılanlı)
const SURUM: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YerelFavori {
    /// Yayıncının Kick kullanıcı kimliği (değişmez). 0 = henüz bilinmiyor
    #[serde(default)]
    pub kullanici_id: u64,
    /// Kanal adı (adres; küçük harf). Kick'te ad değişirse toplu sorguda güncellenir
    pub slug: String,
    /// Görünen ad (büyük/küçük harfiyle; boşsa slug gösterilir)
    #[serde(default)]
    pub ad: String,
    /// Son bilinen profil resmi adresi (resmin kendisi disk önbelleğindedir)
    #[serde(default)]
    pub avatar: Option<String>,
    /// Eklenme zamanı (unix saniye; listede eklenme sırası)
    #[serde(default)]
    pub eklendi: i64,
}

impl YerelFavori {
    /// Bu kayıt verilen kanalı mı gösteriyor (kimlik biliniyorsa kimlikle, değilse adla)
    pub fn eslesir(&self, kullanici_id: u64, slug: &str) -> bool {
        if self.kullanici_id > 0 && kullanici_id > 0 {
            return self.kullanici_id == kullanici_id;
        }
        self.slug.eq_ignore_ascii_case(slug)
    }
}

#[derive(Serialize)]
struct Dosya<'a> {
    surum: u32,
    kanallar: &'a [YerelFavori],
}

/// Toplu sorgudan (ya da açılan kanal sayfasından) gelen güncel kanal kimliği bilgisi
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KanalKimligi {
    pub kullanici_id: u64,
    pub slug: String,
    pub ad: String,
    pub avatar: Option<String>,
}

#[derive(Debug, Default)]
pub struct YerelFavoriler {
    yol: PathBuf,
    pub liste: Vec<YerelFavori>,
}

fn simdi() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Kanal adı Kick adlarında geçen karakterlerden mi oluşuyor (dosyadan gelen değer adres yoluna yazılır)
fn gecerli_slug(s: &str) -> bool {
    crate::kick::resmi_olmayan::guvenli_slug(s).is_ok()
}

impl YerelFavoriler {
    pub fn varsayilan_yol() -> PathBuf {
        crate::config::veri_klasoru().join("yerel_favoriler.json")
    }

    /// Dosyayı TEK SEFERDE okur. Dosya yoksa boş liste; bozuksa okunabilen kayıtlar (hiçbiri okunamıyorsa dosya
    /// kenara alınır). Hiçbir durumda panik yapmaz.
    pub fn yukle(yol: &Path) -> YerelFavoriler {
        let mut y = YerelFavoriler { yol: yol.to_path_buf(), liste: Vec::new() };
        let metin = match std::fs::read_to_string(yol) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return y,
            Err(e) => {
                tracing::warn!("yerel favoriler okunamadı: {e}");
                return y;
            }
        };
        // Elle düzenlenip BOM'lu UTF-8 kaydedilmiş dosya da okunur (Not Defteri, PowerShell 5.1)
        let metin = metin.trim_start_matches('\u{feff}');
        if metin.trim().is_empty() {
            return y;
        }
        let deger: Value = match serde_json::from_str(metin) {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!("yerel favoriler dosyası bozuk ({e}); kenara alındı, boş listeyle devam ediliyor");
                let _ = std::fs::rename(yol, yol.with_extension("json.bozuk"));
                return y;
            }
        };
        // { "surum": 1, "kanallar": [...] } ya da (elle yazılmış) düz dizi
        let dizi = deger.get("kanallar").and_then(|k| k.as_array()).or_else(|| deger.as_array());
        let mut atlanan = 0usize;
        for oge in dizi.into_iter().flatten() {
            match serde_json::from_value::<YerelFavori>(oge.clone()) {
                Ok(mut f) if gecerli_slug(&f.slug) => {
                    f.slug = f.slug.trim().trim_start_matches('@').to_lowercase();
                    if f.avatar.as_deref().is_some_and(|a| !a.starts_with("https://")) {
                        f.avatar = None;
                    }
                    // Aynı kanal iki kez yazılmışsa ilki kalır
                    if !y.liste.iter().any(|v| v.eslesir(f.kullanici_id, &f.slug) || v.slug == f.slug) {
                        y.liste.push(f);
                    }
                }
                _ => atlanan += 1,
            }
        }
        if atlanan > 0 {
            tracing::warn!("yerel favorilerde {atlanan} okunamayan kayıt atlandı");
        }
        tracing::info!("yerel favoriler yüklendi: {} kanal", y.liste.len());
        y
    }

    /// Atomik yazma: geçici dosya → fsync → yeniden adlandırma (Windows'ta MoveFileEx, var olanın yerine geçer)
    pub fn kaydet(&self) -> std::io::Result<()> {
        use std::io::Write;
        if let Some(k) = self.yol.parent() {
            std::fs::create_dir_all(k)?;
        }
        let veri = serde_json::to_vec_pretty(&Dosya { surum: SURUM, kanallar: &self.liste }).map_err(std::io::Error::other)?;
        let gecici = self.yol.with_extension("json.tmp");
        {
            let mut f = std::fs::File::create(&gecici)?;
            f.write_all(&veri)?;
            f.sync_all()?;
        }
        std::fs::rename(&gecici, &self.yol).inspect_err(|_| {
            let _ = std::fs::remove_file(&gecici);
        })
    }

    pub fn iceriyor(&self, kullanici_id: u64, slug: &str) -> bool {
        self.liste.iter().any(|f| f.eslesir(kullanici_id, slug))
    }

    /// Ekle (zaten varsa eklemez: false)
    pub fn ekle(&mut self, k: KanalKimligi) -> bool {
        let slug = k.slug.trim().trim_start_matches('@').to_lowercase();
        if !gecerli_slug(&slug) || self.iceriyor(k.kullanici_id, &slug) {
            return false;
        }
        self.liste.push(YerelFavori { kullanici_id: k.kullanici_id, slug, ad: k.ad, avatar: k.avatar, eklendi: simdi() });
        true
    }

    /// Çıkar (yoksa false)
    pub fn cikar(&mut self, kullanici_id: u64, slug: &str) -> bool {
        let once = self.liste.len();
        self.liste.retain(|f| !f.eslesir(kullanici_id, slug));
        self.liste.len() != once
    }

    /// Kanalın güncel bilgisini kayda işle (kimlik, ad değişikliği, görünen ad, profil resmi). `eski_slug`: sorguda
    /// kullanılan ad (kimlik bilinmeyen kayıtlar bununla bulunur). Değişiklik olduysa eski slug'ı döndürür
    /// (Some(eski) ve yeni ad farklıysa kanal adı değişmiştir).
    pub fn guncelle(&mut self, eski_slug: &str, k: &KanalKimligi) -> Option<String> {
        let f = self.liste.iter_mut().find(|f| f.eslesir(k.kullanici_id, eski_slug) || (f.kullanici_id == 0 && f.slug == eski_slug))?;
        let onceki = f.clone();
        if f.kullanici_id == 0 && k.kullanici_id > 0 {
            f.kullanici_id = k.kullanici_id;
        }
        let yeni_slug = k.slug.trim().to_lowercase();
        if gecerli_slug(&yeni_slug) {
            f.slug = yeni_slug;
        }
        if !k.ad.trim().is_empty() {
            f.ad = k.ad.trim().to_string();
        }
        if let Some(a) = k.avatar.as_deref().filter(|a| a.starts_with("https://")) {
            f.avatar = Some(a.to_string());
        }
        (*f != onceki).then_some(onceki.slug)
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn gecici(ad: &str) -> PathBuf {
        let k = std::env::temp_dir().join(format!("rustkicket-yerel-{}-{ad}", std::process::id()));
        let _ = std::fs::remove_dir_all(&k);
        k.join("yerel_favoriler.json")
    }

    fn kimlik(id: u64, slug: &str) -> KanalKimligi {
        KanalKimligi { kullanici_id: id, slug: slug.into(), ad: slug.to_uppercase(), avatar: Some(format!("https://files.kick.com/{slug}.webp")) }
    }

    #[test]
    fn ekle_cikar_kaydet_yukle() {
        let yol = gecici("gidis-donus");
        let mut f = YerelFavoriler::yukle(&yol);
        assert!(f.liste.is_empty());
        assert!(f.ekle(kimlik(10, "eray")));
        assert!(f.ekle(kimlik(0, "burhi")));
        // Aynı kanal iki kez eklenmez (kimlikle ya da adla)
        assert!(!f.ekle(kimlik(10, "baska-ad")));
        assert!(!f.ekle(kimlik(0, "ERAY")));
        assert!(!f.ekle(kimlik(0, "../kotu")));
        f.kaydet().unwrap();
        assert!(!yol.with_extension("json.tmp").exists());
        let g = YerelFavoriler::yukle(&yol);
        assert_eq!(g.liste, f.liste);
        // Çıkarınca dosyaya yansır
        let mut g = g;
        assert!(g.cikar(10, "eray"));
        assert!(!g.cikar(10, "eray"));
        g.kaydet().unwrap();
        assert_eq!(YerelFavoriler::yukle(&yol).liste.len(), 1);
    }

    #[test]
    fn ad_degisince_kimlikle_eslesir() {
        let mut f = YerelFavoriler::default();
        f.ekle(kimlik(42, "eskiad"));
        f.ekle(kimlik(0, "kimliksiz"));
        // Toplu sorgu yanıtı: aynı kimlik, yeni ad
        assert_eq!(
            f.guncelle("eskiad", &KanalKimligi { kullanici_id: 42, slug: "yeniad".into(), ad: "YeniAd".into(), avatar: None }).as_deref(),
            Some("eskiad")
        );
        assert_eq!((f.liste[0].slug.as_str(), f.liste[0].ad.as_str()), ("yeniad", "YeniAd"));
        // Profil resmi boş yanıtla silinmez
        assert!(f.liste[0].avatar.is_some());
        // Kimliği bilinmeyen kayda kimlik yazılır
        assert!(f.guncelle("kimliksiz", &KanalKimligi { kullanici_id: 7, slug: "kimliksiz".into(), ..Default::default() }).is_some());
        assert_eq!(f.liste[1].kullanici_id, 7);
        assert!(f.iceriyor(7, "baska"));
        // Değişiklik yoksa None
        assert!(f.guncelle("kimliksiz", &KanalKimligi { kullanici_id: 7, slug: "kimliksiz".into(), ..Default::default() }).is_none());
    }

    #[test]
    fn bozuk_ve_eksik_dosya_cokertmez() {
        let yol = gecici("bozuk");
        std::fs::create_dir_all(yol.parent().unwrap()).unwrap();
        std::fs::write(&yol, "{ bozuk json").unwrap();
        assert!(YerelFavoriler::yukle(&yol).liste.is_empty());
        // Bozuk dosya silinmez, kenara alınır
        assert!(yol.with_extension("json.bozuk").exists());
        // Kısmen bozuk: geçerli kayıtlar alınır, eksik alanlar varsayılan, tekrarlar atlanır
        std::fs::write(
            &yol,
            r#"{"surum":1,"kanallar":[{"slug":"a"},{"kullanici_id":"x"},{"slug":"A"},{"slug":"b/../c"},{"slug":"d","kullanici_id":5,"avatar":"http://kotu"}]}"#,
        )
        .unwrap();
        let f = YerelFavoriler::yukle(&yol);
        assert_eq!(f.liste.iter().map(|f| f.slug.as_str()).collect::<Vec<_>>(), ["a", "d"]);
        assert_eq!(f.liste[1].avatar, None);
        // BOM'lu UTF-8, düz dizi ve boş dosya
        std::fs::write(&yol, "\u{feff}{\"kanallar\":[{\"slug\":\"bom\"}]}").unwrap();
        assert_eq!(YerelFavoriler::yukle(&yol).liste[0].slug, "bom");
        std::fs::write(&yol, r#"[{"slug":"z"}]"#).unwrap();
        assert_eq!(YerelFavoriler::yukle(&yol).liste.len(), 1);
        std::fs::write(&yol, "").unwrap();
        assert!(YerelFavoriler::yukle(&yol).liste.is_empty());
    }
}
