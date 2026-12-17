//! Kick uç noktaları ve istek başlıkları — TEK YERDE, dışarıdan değiştirilebilir.
//!
//! Kick web sitesinin iç uçları haber verilmeden değişebilir. Bu yüzden resmî olmayan tüm adresler,
//! yollar ve ek başlıklar burada toplanır. Kullanıcı (ya da destek veren kişi) uygulamayı yeniden
//! derlemeden `%APPDATA%\RustKicket\uclar.json` dosyasıyla bunları değiştirebilir. Dosyada yalnızca
//! değişen alanlar yazılır; yazılmayanlar varsayılan kalır. Örnek:
//!
//! ```json
//! { "mesaj_gonder": "/api/v3/messages/send/{oda}", "ek_basliklar": { "x-app-platform": "web" } }
//! ```
//!
//! Yollardaki `{slug}` ve `{oda}` yer tutucuları çağrılırken doldurulur. Bozuk dosya yok sayılır
//! (varsayılanlarla devam edilir, günlüğe uyarı yazılır).

use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(default)]
pub struct Uclar {
    /// kick.com (kanal, takip listesi, kullanıcı, sohbet gönderme)
    pub site: String,
    /// web.kick.com (hesapsız Gözat)
    pub web_api: String,
    /// Oturum anahtarıyla giriş yapan kullanıcının bilgisi (kimlik, ad)
    pub kullanici: String,
    /// Sohbete mesaj gönderme (oturum anahtarıyla). `{oda}` = sohbet odası kimliği
    pub mesaj_gonder: String,
    /// Takip listesi (sırayla denenir; 404 verirse sonraki)
    pub takip: Vec<String>,
    /// Kanal bilgisi (yayın adresi, sohbet odası, hakkında)
    pub kanal: String,
    /// Kanalın canlı yayın kaydı (takip listesinin canlı durumu, hesapsız)
    pub canli: String,
    /// Canlı yayın listesi (hesapsız Gözat)
    pub yayinlar: String,
    /// web.kick.com: kanalın o anki yayın kaydı (yayın uuid'si, başlık, kategori; çevrimdışıysa `data: {}`)
    pub canli_kayit: String,
    /// web.kick.com: yayının izleyici sayısı (Kick kanal sayfasının 60 sn'de bir sorduğu uç). `{id}` = yayın uuid'si
    pub izleyici_sayisi: String,
    /// Kategori listesi (sayfalı; ad, izleyici, etiketler, kapak)
    pub kategoriler: String,
    /// Tek kategori (takipçi sayısı, etiketler). `{slug}` = kategorinin adres adı
    pub kategori: String,
    /// Kick araması (kanallar, kategoriler); `searched_word` parametresiyle
    pub arama: String,
    /// Kanalın sohbet ayarları (takipçi/abone/emote/yavaş mod; hesap gerekmez)
    pub sohbet_ayarlari: String,
    /// Oturum açmış kullanıcının kanalla ilişkisi (takip, abonelik, yasak; oturum anahtarıyla)
    pub kanal_iliskisi: String,
    /// Resmî olmayan isteklere eklenecek ek başlıklar (varsayılan: yok). User-Agent burada
    /// DEĞİŞTİRİLEMEZ: uygulama kendini her zaman dürüstçe "RustKicket" olarak tanıtır.
    pub ek_basliklar: BTreeMap<String, String>,
}

impl Default for Uclar {
    fn default() -> Self {
        Uclar {
            site: std::env::var("RUSTKICKET_TEST_WEB").unwrap_or_else(|_| "https://kick.com".into()),
            web_api: std::env::var("RUSTKICKET_TEST_WEBAPI").unwrap_or_else(|_| "https://web.kick.com".into()),
            kullanici: "/api/v1/user".into(),
            mesaj_gonder: "/api/v2/messages/send/{oda}".into(),
            takip: vec!["/api/v2/channels/followed-page".into(), "/api/v2/channels/followed".into()],
            kanal: "/api/v2/channels/{slug}".into(),
            canli: "/api/v2/channels/{slug}/livestream".into(),
            yayinlar: "/api/v1/livestreams".into(),
            canli_kayit: "/api/v1/channels/{slug}/livestream".into(),
            izleyici_sayisi: "/api/v1/livestreams/{id}/viewer-count".into(),
            kategoriler: "/api/v1/subcategories".into(),
            kategori: "/api/v1/subcategories/{slug}".into(),
            arama: "/api/search".into(),
            sohbet_ayarlari: "/api/v2/channels/{slug}/chatroom".into(),
            kanal_iliskisi: "/api/v2/channels/{slug}/me".into(),
            ek_basliklar: BTreeMap::new(),
        }
    }
}

impl Uclar {
    /// kick.com altındaki tam adres; `{slug}` / `{oda}` doldurulur (değerler önceden doğrulanmış olmalı)
    pub fn site_adresi(&self, yol: &str, slug: &str, oda: u64) -> String {
        format!("{}{}", self.site.trim_end_matches('/'), yol.replace("{slug}", slug).replace("{oda}", &oda.to_string()))
    }

    pub fn web_adresi(&self, yol: &str) -> String {
        format!("{}{}", self.web_api.trim_end_matches('/'), yol)
    }

    /// İsteğe ek başlıkları ekle (yalnızca geçerli başlık adları; User-Agent ve Authorization atlanır)
    pub fn basliklar(&self, mut istek: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        for (ad, deger) in &self.ek_basliklar {
            let a = ad.to_ascii_lowercase();
            if a == "user-agent" || a == "authorization" || a == "cookie" {
                continue;
            }
            istek = istek.header(ad.as_str(), deger.as_str());
        }
        istek
    }

    /// GİZLİLİK: dosyadan gelen sunucu adresleri yalnızca Kick'e (kick.com ve alt alan adları, https) ya da
    /// test için verilen ortam değişkeni adresine işaret edebilir. Böylece `uclar.json` istekleri (ve
    /// oturum anahtarını) üçüncü taraf bir sunucuya yönlendiremez.
    fn sunuculari_denetle(mut self) -> Uclar {
        let v = Uclar::default();
        if !izinli_sunucu(&self.site, &v.site) {
            tracing::warn!("uclar.json: 'site' Kick dışı bir adres, yok sayıldı");
            self.site = v.site;
        }
        if !izinli_sunucu(&self.web_api, &v.web_api) {
            tracing::warn!("uclar.json: 'web_api' Kick dışı bir adres, yok sayıldı");
            self.web_api = v.web_api;
        }
        self
    }

    fn dosyadan(yol: &std::path::Path) -> Uclar {
        match std::fs::read_to_string(yol) {
            Ok(s) => match serde_json::from_str::<Uclar>(&s) {
                Ok(u) => {
                    tracing::info!("özel uç noktası dosyası kullanılıyor: {}", yol.display());
                    u.sunuculari_denetle()
                }
                Err(e) => {
                    tracing::warn!("uclar.json okunamadı, varsayılanlar kullanılıyor: {e}");
                    Uclar::default()
                }
            },
            Err(_) => Uclar::default(),
        }
    }
}

/// `adres` https ile kick.com (ya da alt alan adı) mı, veya varsayılanın (test ortam değişkeni) aynısı mı?
fn izinli_sunucu(adres: &str, varsayilan: &str) -> bool {
    if adres.trim_end_matches('/') == varsayilan.trim_end_matches('/') {
        return true;
    }
    let Some(kalan) = adres.strip_prefix("https://") else { return false };
    let sunucu = kalan.split(['/', '?', '#']).next().unwrap_or("");
    // Kullanıcı bilgisi (@) ya da port içeren adresler kabul edilmez
    if sunucu.contains(['@', ':']) {
        return false;
    }
    let s = sunucu.to_ascii_lowercase();
    s == "kick.com" || s.ends_with(".kick.com")
}

static UCLAR: OnceLock<Uclar> = OnceLock::new();

/// Etkin uç noktaları (ilk çağrıda dosyadan okunur, sonra değişmez)
pub fn uclar() -> &'static Uclar {
    UCLAR.get_or_init(|| Uclar::dosyadan(&crate::config::veri_klasoru().join("uclar.json")))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn kismi_dosya_ve_yer_tutucular() {
        let u: Uclar = serde_json::from_str(r#"{"mesaj_gonder": "/api/v9/send/{oda}", "ek_basliklar": {"x-a": "1"}}"#).unwrap();
        assert_eq!(u.kanal, Uclar::default().kanal);
        assert_eq!(u.site_adresi(&u.mesaj_gonder, "", 42), format!("{}/api/v9/send/42", u.site));
        assert_eq!(u.site_adresi(&u.kanal, "abc", 0), format!("{}/api/v2/channels/abc", u.site));
        assert_eq!(u.ek_basliklar.get("x-a").map(String::as_str), Some("1"));
    }

    #[test]
    fn kick_disi_sunucu_reddedilir() {
        let v = Uclar::default();
        assert!(izinli_sunucu("https://kick.com", "x"));
        assert!(izinli_sunucu("https://web.kick.com/", "x"));
        assert!(!izinli_sunucu("https://kick.com.ornek.test", "x"));
        assert!(!izinli_sunucu("https://kick.com@ornek.test", "x"));
        assert!(!izinli_sunucu("http://kick.com", "x"));
        assert!(!izinli_sunucu("https://analytics.ornek.test", "x"));
        let u: Uclar = serde_json::from_str(r#"{"site": "https://izleyici.ornek.test"}"#).unwrap();
        assert_eq!(u.sunuculari_denetle().site, v.site);
    }
}
