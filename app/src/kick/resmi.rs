//! Resmî Kick API istemcisi (api.kick.com/public, id.kick.com).
//!
//! App Access Token, kullanıcının KENDİ Kick geliştirici uygulamasının Client ID + Secret'ı ile
//! alınır (Seçenek A). Token yalnızca bellekte tutulur.

use serde_json::Value;
use std::time::{Duration, Instant};

pub const HTTP_KIMLIGI: &str = concat!("RustKicket/", env!("CARGO_PKG_VERSION"), " (Windows masaustu istemcisi)");

fn api_taban() -> String {
    std::env::var("RUSTKICKET_TEST_API").unwrap_or_else(|_| "https://api.kick.com/public".into())
}
fn id_taban() -> String {
    std::env::var("RUSTKICKET_TEST_ID").unwrap_or_else(|_| "https://id.kick.com".into())
}

#[derive(Debug, Clone, PartialEq)]
pub enum Hata {
    /// Client ID veya Secret girilmemiş
    KimlikYok,
    /// 401/403: bilgiler hatalı veya izin yok
    Yetki(u16),
    /// Cloudflare / erişim kontrolü — aşılmaz
    Engellendi,
    TooManyRequests,
    Sunucu(u16),
    Ag(String),
    Bulunamadi,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Yayin {
    pub yayinci_id: u64,
    pub slug: String,
    /// Görünen ad (v2'de kullanıcı adı, yoksa slug)
    pub ad: String,
    pub kategori_id: u64,
    pub kategori_resmi: Option<String>,
    pub baslik: String,
    pub izleyici: u64,
    pub kategori: String,
    pub kucuk_resim: Option<String>,
    pub dil: String,
    pub avatar: Option<String>,
    /// ISO 8601 başlangıç zamanı (yayın süresi için)
    pub baslangic: Option<i64>,
}

/// Gözat → Kategoriler: o an canlı yayınlardan hesaplanan kategori özeti
#[derive(Debug, Clone, PartialEq)]
pub struct KategoriOzet {
    pub id: u64,
    pub ad: String,
    pub resim: Option<String>,
    pub izleyici: u64,
    pub yayin_sayisi: u32,
    /// Dil filtresi açıkken Kick'in kendi (tüm dillerdeki) izleyici sayısı; filtresizken `izleyici` zaten odur
    pub kick_toplam: Option<u64>,
}

/// Gözat sıralaması (Kick'in sunduğu ve yerelde yapılabilen sıralamalar)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Siralama {
    /// İzleyici sayısı (çoktan aza)
    #[default]
    Populer,
    /// İzleyici sayısı (azdan çoğa)
    AzIzlenen,
    /// En son başlayan
    Yeni,
}

/// Canlı yayın sorgusu
#[derive(Debug, Clone, PartialEq, Default)]
pub struct YayinSorgusu {
    /// BCP 47 dil kodları (boş = tüm diller)
    pub diller: Vec<String>,
    pub kategori: Option<u64>,
    pub siralama: Siralama,
}

/// Listeyi seçilen sıralamaya göre düzenle
pub fn sirala(liste: &mut [Yayin], s: Siralama) {
    match s {
        Siralama::Populer => liste.sort_by_key(|y| std::cmp::Reverse(y.izleyici)),
        Siralama::AzIzlenen => liste.sort_by_key(|y| y.izleyici),
        Siralama::Yeni => liste.sort_by_key(|y| std::cmp::Reverse(y.baslangic.unwrap_or(0))),
    }
}

/// Canlı yayınlardan kategori özetleri (izleyiciye göre azalan)
pub fn kategori_ozetleri(liste: &[Yayin]) -> Vec<KategoriOzet> {
    let mut harita: std::collections::HashMap<u64, KategoriOzet> = std::collections::HashMap::new();
    let mut gorulen = std::collections::HashSet::new();
    for y in liste.iter().filter(|y| y.kategori_id != 0 && gorulen.insert(y.slug.clone())) {
        let k = harita.entry(y.kategori_id).or_insert_with(|| KategoriOzet {
            id: y.kategori_id,
            ad: y.kategori.clone(),
            resim: y.kategori_resmi.clone(),
            izleyici: 0,
            yayin_sayisi: 0,
            kick_toplam: None,
        });
        k.izleyici += y.izleyici;
        k.yayin_sayisi += 1;
        if k.resim.is_none() {
            k.resim = y.kategori_resmi.clone();
        }
    }
    let mut v: Vec<KategoriOzet> = harita.into_values().collect();
    v.sort_by(|a, b| b.izleyici.cmp(&a.izleyici).then_with(|| a.ad.cmp(&b.ad)));
    v
}

#[derive(Debug, Clone, PartialEq)]
pub struct Kanal {
    pub yayinci_id: u64,
    pub slug: String,
    pub baslik: String,
    pub kategori: String,
    pub canli: bool,
    pub izleyici: u64,
}

/// Yerel favorinin toplu sorgudan gelen güncel durumu. `sorgu_slug`: sorguda kullanılan (kayıtlı) ad: kimliği
/// bilinmeyen kayıtlar bununla eşleşir; `kimlik.slug` ise Kick'teki GÜNCEL addır (değişmiş olabilir).
#[derive(Debug, Clone, PartialEq)]
pub struct KanalDurumu {
    pub sorgu_slug: String,
    pub kimlik: crate::yerel_favori::KanalKimligi,
    /// Canlıysa yayın bilgisi (izleyici, başlık, kategori, küçük resim)
    pub yayin: Option<Yayin>,
}

/// Resmî `/v1/channels` öğesi → kanal durumu (canlıysa yayın kaydı da)
fn kanal_durumu_ayristir(k: &Value) -> Option<KanalDurumu> {
    let slug = metin(k, &["/slug"]).to_lowercase();
    if slug.is_empty() {
        return None;
    }
    let id = sayi(k, &["/broadcaster_user_id"]);
    let canli = k.pointer("/stream/is_live").and_then(|x| x.as_bool()).unwrap_or(false);
    let yayin = canli.then(|| {
        let resim = crate::arkaplan::resim_adresi(&metin(k, &["/stream/thumbnail"])).unwrap_or_default();
        let kat_resmi = crate::arkaplan::resim_adresi(&metin(k, &["/category/thumbnail"])).unwrap_or_default();
        Yayin {
            yayinci_id: id,
            slug: slug.clone(),
            ad: slug.clone(),
            kategori_id: sayi(k, &["/category/id"]),
            kategori_resmi: (!kat_resmi.is_empty()).then_some(kat_resmi),
            baslik: crate::localization::rtl::duzelt(metin(k, &["/stream_title"]).trim().to_string()),
            izleyici: sayi(k, &["/stream/viewer_count"]),
            kategori: metin(k, &["/category/name"]),
            kucuk_resim: (!resim.is_empty()).then_some(resim),
            dil: metin(k, &["/stream/language"]),
            avatar: None,
            baslangic: crate::zaman::iso_unix(&metin(k, &["/stream/start_time"])),
        }
    });
    Some(KanalDurumu { sorgu_slug: slug.clone(), kimlik: crate::yerel_favori::KanalKimligi { kullanici_id: id, slug, ad: String::new(), avatar: None }, yayin })
}

/// Kopyalanabilir istemci: kopyalar aynı HTTP havuzunu ve aynı token önbelleğini paylaşır, böylece
/// istekler birbirini beklemeden paralel yürür; token tek kez alınır.
#[derive(Clone)]
pub struct Istemci {
    http: reqwest::Client,
    client_id: String,
    secret: String,
    token: std::sync::Arc<tokio::sync::Mutex<Option<(String, Instant)>>>,
}

fn metin(v: &Value, yollar: &[&str]) -> String {
    yollar.iter().find_map(|y| v.pointer(y).and_then(|x| x.as_str())).unwrap_or_default().to_string()
}
fn sayi(v: &Value, yollar: &[&str]) -> u64 {
    yollar.iter().find_map(|y| v.pointer(y).and_then(|x| x.as_u64())).unwrap_or(0)
}

/// v1 ve v2 yanıt biçimlerini birlikte okuyabilen esnek ayrıştırıcı.
pub fn yayin_ayristir(v: &Value) -> Option<Yayin> {
    let slug = metin(v, &["/slug", "/channel/slug"]);
    if slug.is_empty() {
        return None;
    }
    // Bazı yanıtlarda adres "srcset" biçiminde ya da iç içe nesnede gelir
    let resim = metin(v, &["/thumbnail", "/thumbnail/url", "/thumbnail/src", "/thumbnail/srcset", "/thumbnail/responsive"]);
    let resim = crate::arkaplan::resim_adresi(&resim).unwrap_or_default();
    let avatar = metin(v, &["/profile_picture", "/broadcaster_user/profile_picture"]);
    let avatar = crate::arkaplan::resim_adresi(&avatar).unwrap_or_default();
    let ad = metin(v, &["/broadcaster_user/username", "/username"]);
    let kat_resmi = crate::arkaplan::resim_adresi(&metin(v, &["/category/thumbnail"])).unwrap_or_default();
    Some(Yayin {
        yayinci_id: sayi(v, &["/broadcaster_user_id", "/broadcaster_user/id"]),
        ad: if ad.is_empty() { slug.clone() } else { ad },
        kategori_id: sayi(v, &["/category/id"]),
        kategori_resmi: (!kat_resmi.is_empty()).then_some(kat_resmi),
        slug,
        baslik: crate::localization::rtl::duzelt(metin(v, &["/stream_title", "/title"]).trim().to_string()),
        izleyici: sayi(v, &["/viewer_count"]),
        kategori: metin(v, &["/category/name"]),
        kucuk_resim: (!resim.is_empty()).then_some(resim),
        dil: metin(v, &["/language", "/language_code"]),
        avatar: (!avatar.is_empty()).then_some(avatar),
        baslangic: crate::zaman::iso_unix(&metin(v, &["/started_at"])),
    })
}

fn kanal_ayristir(k: &Value) -> Option<Kanal> {
    let slug = metin(k, &["/slug"]);
    if slug.is_empty() {
        return None;
    }
    Some(Kanal {
        yayinci_id: sayi(k, &["/broadcaster_user_id"]),
        slug,
        baslik: metin(k, &["/stream_title"]),
        kategori: metin(k, &["/category/name"]),
        canli: k.pointer("/stream/is_live").and_then(|x| x.as_bool()).unwrap_or(false),
        izleyici: sayi(k, &["/stream/viewer_count"]),
    })
}

fn durum_hatasi(kod: u16, govde: &str, server_cf: bool) -> Hata {
    let k = govde.to_ascii_lowercase();
    if server_cf && (k.contains("just a moment") || k.contains("challenge-platform")) {
        return Hata::Engellendi;
    }
    match kod {
        401 | 403 => Hata::Yetki(kod),
        404 => Hata::Bulunamadi,
        429 => Hata::TooManyRequests,
        _ => Hata::Sunucu(kod),
    }
}

/// Uygulamanın TEK HTTP istemcisi (bağlantı havuzu, TLS oturumları ve DNS önbelleği paylaşılır). Her çağrı aynı
/// istemcinin kopyasını verir (reqwest::Client içte Arc). Yalnızca ağ işçisinin tokio çalışma ortamında kullanılmalı:
/// havuzdaki bağlantıların görevleri o ortamda yaşar (HLS aracısı da artık aynı ortamda çalışır).
pub fn http_istemcisi() -> reqwest::Client {
    static ISTEMCI: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    ISTEMCI
        .get_or_init(|| {
            reqwest::Client::builder()
                .user_agent(HTTP_KIMLIGI)
                .timeout(Duration::from_secs(20))
                .connect_timeout(Duration::from_secs(10))
                // 90 sn: izleyici sayısı ~60 sn'de bir sorulur; 60 sn'lik ömür bağlantıyı tam istekten önce kapatıp
                // her yoklamada yeniden TCP+TLS el sıkışmasına yol açıyordu. Sunucu başına en fazla 8 boşta bağlantı
                // (uzun kullanımda soket birikmesin).
                .pool_idle_timeout(Duration::from_secs(90))
                .pool_max_idle_per_host(8)
                .tcp_keepalive(Duration::from_secs(30))
                .build()
                .expect("HTTP istemcisi oluşturulamadı")
        })
        .clone()
}

impl Istemci {
    pub fn new(http: reqwest::Client, client_id: String, secret: String) -> Self {
        Istemci { http, client_id, secret, token: Default::default() }
    }

    /// Client ID + Secret girilmiş mi. Girilmemişse herkese açık (hesapsız) uçlar kullanılır.
    pub fn kimlikli(&self) -> bool {
        !self.client_id.is_empty() && !self.secret.is_empty()
    }

    pub fn ayni_kimlik_mi(&self, client_id: &str, secret: &str) -> bool {
        self.client_id == client_id && self.secret == secret
    }

    async fn token(&self) -> Result<String, Hata> {
        if self.client_id.is_empty() || self.secret.is_empty() {
            return Err(Hata::KimlikYok);
        }
        // Kilit token alınana kadar tutulur: aynı anda gelen istekler tek token isteği yapar
        let mut onbellek = self.token.lock().await;
        if let Some((t, bitis)) = onbellek.as_ref() {
            if Instant::now() < *bitis {
                return Ok(t.clone());
            }
        }
        let y = self
            .http
            .post(format!("{}/oauth/token", id_taban()))
            .form(&[("grant_type", "client_credentials"), ("client_id", self.client_id.as_str()), ("client_secret", self.secret.as_str())])
            .send()
            .await
            .map_err(|e| Hata::Ag(e.without_url().to_string()))?;
        let kod = y.status().as_u16();
        let cf = y.headers().get("server").and_then(|s| s.to_str().ok()).is_some_and(|s| s.contains("cloudflare"));
        let govde = y.text().await.unwrap_or_default();
        if !(200..300).contains(&kod) {
            // 400 genellikle hatalı Client ID/Secret demektir
            return Err(if kod == 400 { Hata::Yetki(400) } else { durum_hatasi(kod, &govde, cf) });
        }
        let v: Value = serde_json::from_str(&govde).map_err(|_| Hata::Sunucu(kod))?;
        let t = v.get("access_token").and_then(|x| x.as_str()).ok_or(Hata::Sunucu(kod))?.to_string();
        let sure = v.get("expires_in").and_then(|x| x.as_u64()).unwrap_or(3600);
        // Süre dolmadan 5 dk önce yenile
        *onbellek = Some((t.clone(), Instant::now() + Duration::from_secs(sure.saturating_sub(300).max(60))));
        Ok(t)
    }

    async fn get(&self, yol: &str, sorgu: &[(&str, String)]) -> Result<Value, Hata> {
        match self.get_bir_kez(yol, sorgu).await {
            // Token süresi dolmadan geçersizleşmiş (ör. Kick'te iptal edilmiş): yenisiyle bir kez daha denenir
            Err(Hata::Yetki(401)) => self.get_bir_kez(yol, sorgu).await,
            r => r,
        }
    }

    async fn get_bir_kez(&self, yol: &str, sorgu: &[(&str, String)]) -> Result<Value, Hata> {
        let ag = |e: reqwest::Error| Hata::Ag(e.without_url().to_string());
        let tok = self.token().await?;
        let y = self.http.get(format!("{}{yol}", api_taban())).bearer_auth(&tok).query(sorgu).send().await.map_err(ag)?;
        let kod = y.status().as_u16();
        let cf = y.headers().get("server").and_then(|s| s.to_str().ok()).is_some_and(|s| s.contains("cloudflare"));
        let govde = y.text().await.map_err(ag)?;
        if kod == 401 {
            // Bir sonraki istekte yeni token alınır (bu arada başka istek yenilediyse onunki silinmez)
            let mut onbellek = self.token.lock().await;
            if onbellek.as_ref().is_some_and(|(t, _)| *t == tok) {
                *onbellek = None;
            }
        }
        if !(200..300).contains(&kod) {
            return Err(durum_hatasi(kod, &govde, cf));
        }
        serde_json::from_str(&govde).map_err(|_| Hata::Sunucu(kod))
    }

    fn yayinlari_ayir(v: &Value) -> Vec<Yayin> {
        v.get("data").and_then(|d| d.as_array()).map(|a| a.iter().filter_map(yayin_ayristir).collect()).unwrap_or_default()
    }

    /// v2: dil (çoklu) ve kategori filtresi; sıralama yok, en fazla 1000 sonuç
    async fn v2_yayinlar(&self, diller: &[String], kategori: Option<u64>) -> Result<Vec<Yayin>, Hata> {
        let mut q: Vec<(&str, String)> = diller.iter().take(25).map(|d| ("language_code", d.clone())).collect();
        if let Some(k) = kategori {
            q.push(("category_id", k.to_string()));
        }
        q.push(("limit", "1000".into()));
        Ok(Self::yayinlari_ayir(&self.get("/v2/livestreams", &q).await?))
    }

    /// Gözat listesi. Tüm dillerde sunucunun sıralı (izleyici / başlangıç) listesi (v1, en fazla 100);
    /// dil seçiliyse v2 (çoklu dil). v1 kullanılamazsa v2'ye düşülür. Sonuç her durumda yerelde sıralanır.
    pub async fn canli_yayinlar(&self, s: &YayinSorgusu) -> Result<Vec<Yayin>, Hata> {
        if !self.kimlikli() {
            return crate::kick::anonim::canli_yayinlar(&self.http, s).await;
        }
        let mut liste = if s.diller.is_empty() {
            let sira = if s.siralama == Siralama::Yeni { "started_at" } else { "viewer_count" };
            let mut q = vec![("sort", sira.to_string()), ("limit", "100".to_string())];
            if let Some(k) = s.kategori {
                q.push(("category_id", k.to_string()));
            }
            match self.get("/v1/livestreams", &q).await {
                Ok(v) => Self::yayinlari_ayir(&v),
                Err(Hata::Bulunamadi | Hata::Sunucu(_)) => self.v2_yayinlar(&[], s.kategori).await?,
                Err(e) => return Err(e),
            }
        } else {
            self.v2_yayinlar(&s.diller, s.kategori).await?
        };
        sirala(&mut liste, s.siralama);
        liste.truncate(300);
        Ok(liste)
    }

    /// Popüler kategoriler. Dil filtresi yoksa Kick'in kendi kategori listesi (sayılar kick.com ile aynı); filtre
    /// varsa ya da o liste alınamazsa o an canlı yayınlardan (sıralı ilk 100 + v2'den 1000) izleyici toplamıyla.
    /// Resmî API kategori izleyici sayısını vermediği için Kick'in herkese açık kategori listesi kullanılır.
    pub async fn populer_kategoriler(&self, diller: &[String]) -> Result<Vec<KategoriOzet>, Hata> {
        if !self.kimlikli() {
            return crate::kick::anonim::populer_kategoriler(&self.http, diller).await;
        }
        if diller.is_empty() {
            if let Some(l) = crate::kick::anonim::kick_kategori_listesi(&self.http).await {
                return Ok(l);
            }
        }
        let mut liste = Vec::new();
        if diller.is_empty() {
            if let Ok(v) = self.get("/v1/livestreams", &[("sort", "viewer_count".into()), ("limit", "100".into())]).await {
                liste.extend(Self::yayinlari_ayir(&v));
            }
        }
        match self.v2_yayinlar(diller, None).await {
            Ok(l) => liste.extend(l),
            Err(e) if liste.is_empty() => return Err(e),
            Err(_) => {}
        }
        let mut ozet = kategori_ozetleri(&liste);
        crate::kick::anonim::kick_bilgisiyle_tamamla(&self.http, &mut ozet).await;
        Ok(ozet)
    }

    /// Birden çok kanal adını (en fazla 50) çözümle — takip listesine toplu ekleme için
    pub async fn kanallar(&self, sluglar: &[String]) -> Result<Vec<Kanal>, Hata> {
        if !self.kimlikli() {
            return crate::kick::anonim::kanallar(&self.http, sluglar).await;
        }
        let q: Vec<(&str, String)> = sluglar.iter().take(50).map(|s| ("slug", s.trim().trim_start_matches('@').to_lowercase())).collect();
        if q.is_empty() {
            return Ok(Vec::new());
        }
        let v = self.get("/v1/channels", &q).await?;
        Ok(v.get("data").and_then(|d| d.as_array()).map(|a| a.iter().filter_map(kanal_ayristir).collect()).unwrap_or_default())
    }

    /// Verilen kanallardan (yayıncı kimliği, ad) şu an canlı olanlar (takip listesi için). Kimlik yoksa
    /// ya da hesapsız kullanımda kanal adıyla herkese açık uçtan sorulur.
    pub async fn canli_durumlari(&self, kanallar: &[(u64, String)]) -> Result<Vec<Yayin>, Hata> {
        let kimlikler: Vec<u64> = if self.kimlikli() { kanallar.iter().map(|k| k.0).filter(|k| *k > 0).collect() } else { Vec::new() };
        let adla: Vec<String> = kanallar.iter().filter(|k| !self.kimlikli() || k.0 == 0).map(|k| k.1.clone()).collect();
        let mut hepsi = if adla.is_empty() { Vec::new() } else { crate::kick::anonim::canli_durumlari(&self.http, &adla).await? };
        if kimlikler.is_empty() {
            return Ok(hepsi);
        }
        // Kick bir istekte en fazla 50 yayıncı kabul eder: uzun takip listeleri parça parça sorulur
        for parca in kimlikler.chunks(50) {
            let mut sorgu: Vec<(&str, String)> = parca.iter().map(|k| ("broadcaster_user_id", k.to_string())).collect();
            sorgu.push(("limit", "100".into()));
            let v = self.get("/v1/livestreams", &sorgu).await?;
            hepsi.extend(Self::yayinlari_ayir(&v));
        }
        Ok(hepsi)
    }

    /// YEREL FAVORİLERİN güncel durumu, TOPLU sorguyla. `kanallar`: (kullanıcı kimliği, kayıtlı ad, profil eksik mi).
    ///
    /// - Geliştirici uygulaması (Client ID + Secret) varsa: kimliği bilinen tüm kanallar TEK `/v1/channels?
    ///   broadcaster_user_id=…` isteğiyle (Kick bir istekte en çok 50 kimlik kabul eder; 50'yi aşan liste 50'lik
    ///   parçalara bölünür). Kimliği bilinmeyenler aynı uçta `slug=` ile (yine tek istek). Profil resmi/görünen adı
    ///   eksik olanlar için en fazla bir `/v1/users?id=…` isteği (yalnızca eksikler; hata verirse yok sayılır).
    ///   Yanıt kimliğe göre eşleşir: Kick'te ad değişmişse yeni ad döner.
    /// - Hesapsız kullanımda Kick'in herkese açık uçlarında TOPLU sorgu yoktur (2026-12-11 denendi: web.kick.com
    ///   canlı listesi kanal filtresini yok sayar, kanal uçları tek ad alır). Bu durumda kanal başına bir istek, aynı
    ///   anda en çok 3; yalnızca açılışta ve elle yenilemede çağrılır, arkada yoklama yoktur.
    pub async fn kanal_durumlari(&self, kanallar: &[(u64, String, bool)]) -> Result<Vec<KanalDurumu>, Hata> {
        let hesapsiz = || async {
            let sluglar: Vec<String> = kanallar.iter().map(|k| k.1.clone()).collect();
            crate::kick::anonim::kanal_durumlari(&self.http, &sluglar).await
        };
        if !self.kimlikli() {
            return hesapsiz().await;
        }
        match self.kanal_durumlari_resmi(kanallar).await {
            // Geliştirici uygulamasının bilgileri geçersizse herkese açık uçlarla devam
            Err(Hata::Yetki(_) | Hata::KimlikYok) => {
                tracing::warn!("yerel favoriler: resmî API yetkisi yok, herkese açık uçlar kullanılıyor");
                hesapsiz().await
            }
            r => r,
        }
    }

    async fn kanal_durumlari_resmi(&self, kanallar: &[(u64, String, bool)]) -> Result<Vec<KanalDurumu>, Hata> {
        let mut hepsi: Vec<KanalDurumu> = Vec::new();
        let kimlikler: Vec<u64> = kanallar.iter().map(|k| k.0).filter(|k| *k > 0).collect();
        for parca in kimlikler.chunks(50) {
            let q: Vec<(&str, String)> = parca.iter().map(|k| ("broadcaster_user_id", k.to_string())).collect();
            let v = self.get("/v1/channels", &q).await?;
            hepsi.extend(v.get("data").and_then(|d| d.as_array()).into_iter().flatten().filter_map(kanal_durumu_ayristir));
        }
        // Kimliği yanıtta eşleşen kayıtların sorgu adı kayıtlı addır (ad değişmiş olabilir)
        for d in &mut hepsi {
            if let Some(k) = kanallar.iter().find(|k| k.0 > 0 && k.0 == d.kimlik.kullanici_id) {
                d.sorgu_slug = k.1.clone();
            }
        }
        let adla: Vec<String> = kanallar.iter().filter(|k| k.0 == 0).map(|k| k.1.clone()).collect();
        for parca in adla.chunks(50) {
            let q: Vec<(&str, String)> = parca.iter().map(|s| ("slug", s.clone())).collect();
            match self.get("/v1/channels", &q).await {
                Ok(v) => hepsi.extend(v.get("data").and_then(|d| d.as_array()).into_iter().flatten().filter_map(kanal_durumu_ayristir)),
                Err(e) if hepsi.is_empty() => return Err(e),
                Err(e) => tracing::warn!("yerel favoriler: kimliksiz kanallar sorulamadı: {e:?}"),
            }
        }
        // Profil resmi / görünen ad yalnızca eksik olanlar için (zaten bilinen veri yeniden indirilmez)
        let eksik: Vec<u64> = hepsi
            .iter()
            .filter(|d| {
                d.kimlik.kullanici_id > 0 && kanallar.iter().any(|k| k.2 && ((k.0 > 0 && k.0 == d.kimlik.kullanici_id) || (k.0 == 0 && k.1 == d.sorgu_slug)))
            })
            .map(|d| d.kimlik.kullanici_id)
            .take(50)
            .collect();
        if !eksik.is_empty() {
            let q: Vec<(&str, String)> = eksik.iter().map(|k| ("id", k.to_string())).collect();
            match self.get("/v1/users", &q).await {
                Ok(v) => {
                    for u in v.get("data").and_then(|d| d.as_array()).into_iter().flatten() {
                        let id = sayi(u, &["/user_id", "/id"]);
                        if let Some(d) = hepsi.iter_mut().find(|d| d.kimlik.kullanici_id == id) {
                            d.kimlik.ad = metin(u, &["/name", "/username"]);
                            d.kimlik.avatar = crate::arkaplan::resim_adresi(&metin(u, &["/profile_picture"]));
                        }
                    }
                }
                Err(e) => tracing::warn!("yerel favoriler: profil bilgileri alınamadı: {e:?}"),
            }
        }
        for d in &mut hepsi {
            if let Some(y) = &mut d.yayin {
                if !d.kimlik.ad.is_empty() {
                    y.ad = d.kimlik.ad.clone();
                }
                y.avatar = d.kimlik.avatar.clone();
            }
        }
        Ok(hepsi)
    }

    /// Tam kanal adıyla (slug) kanal bilgisi. Resmî API serbest metin aramayı desteklemez.
    pub async fn kanal(&self, slug: &str) -> Result<Kanal, Hata> {
        if !self.kimlikli() {
            return crate::kick::anonim::kanal(&self.http, slug).await;
        }
        let slug = slug.trim().trim_start_matches('@').to_lowercase();
        let v = self.get("/v1/channels", &[("slug", slug)]).await?;
        v.pointer("/data/0").and_then(kanal_ayristir).ok_or(Hata::Bulunamadi)
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use serde_json::json;

    #[test]
    fn v1_bicimi() {
        let v = json!({"broadcaster_user_id": 5, "slug": "abc", "stream_title": " Merhaba ", "viewer_count": 42,
                       "category": {"name": "Just Chatting"}, "thumbnail": "https://x/t.webp", "language": "tr"});
        let y = yayin_ayristir(&v).unwrap();
        assert_eq!((y.yayinci_id, y.slug.as_str(), y.baslik.as_str(), y.izleyici), (5, "abc", "Merhaba", 42));
        assert_eq!(y.kucuk_resim.as_deref(), Some("https://x/t.webp"));
    }

    #[test]
    fn v2_bicimi() {
        let v = json!({"broadcaster_user": {"id": 9, "username": "Abc"}, "channel": {"slug": "abc"}, "title": "t",
                       "viewer_count": 3, "category": {"name": "Oyun"}, "thumbnail": "", "language_code": "tr"});
        let y = yayin_ayristir(&v).unwrap();
        assert_eq!((y.yayinci_id, y.slug.as_str(), y.dil.as_str()), (9, "abc", "tr"));
        assert_eq!(y.kucuk_resim, None);
    }

    #[test]
    fn kategori_ve_siralama() {
        let y = |slug: &str, kat: u64, iz: u64, bas: &str| {
            yayin_ayristir(&json!({"slug": slug, "viewer_count": iz, "category": {"id": kat, "name": format!("K{kat}"), "thumbnail": "https://k/1.webp"}, "started_at": bas})).unwrap()
        };
        let mut l = vec![
            y("a", 1, 10, "2026-12-01T10:00:00Z"),
            y("b", 2, 50, "2026-12-01T12:00:00Z"),
            y("c", 1, 30, "2026-12-01T11:00:00Z"),
            y("a", 1, 10, "2026-12-01T10:00:00Z"),
        ];
        let k = kategori_ozetleri(&l);
        // "a" iki kez geldi: bir kez sayılır
        assert_eq!((k[0].id, k[0].izleyici, k[0].yayin_sayisi), (2, 50, 1));
        assert_eq!((k[1].id, k[1].izleyici, k[1].yayin_sayisi), (1, 40, 2));
        assert_eq!(k[1].resim.as_deref(), Some("https://k/1.webp"));
        sirala(&mut l, Siralama::Yeni);
        assert_eq!(l[0].slug, "b");
        sirala(&mut l, Siralama::AzIzlenen);
        assert_eq!(l[0].izleyici, 10);
        assert_eq!(l[0].ad, "a");
    }

    #[test]
    fn kanal_durumu_bicimi() {
        // Resmî /v1/channels öğesi (Kick API belgesindeki alanlar)
        let v = json!({"broadcaster_user_id": 668, "slug": "XQC", "stream_title": " Merhaba ", "category": {"id": 15, "name": "Just Chatting", "thumbnail": "https://k/c.webp"},
                       "stream": {"is_live": true, "viewer_count": 4321, "thumbnail": "https://t/1.webp", "language": "en", "start_time": "2026-12-11T10:00:00Z"}});
        let d = kanal_durumu_ayristir(&v).unwrap();
        assert_eq!((d.kimlik.kullanici_id, d.kimlik.slug.as_str()), (668, "xqc"));
        let y = d.yayin.unwrap();
        assert_eq!((y.izleyici, y.baslik.as_str(), y.kategori.as_str(), y.yayinci_id), (4321, "Merhaba", "Just Chatting", 668));
        assert!(y.baslangic.is_some());
        // Çevrimdışı kanal: yayın yok ama kanal döner (listeden düşmez)
        let d = kanal_durumu_ayristir(&json!({"broadcaster_user_id": 5, "slug": "a", "stream": {"is_live": false}})).unwrap();
        assert!(d.yayin.is_none());
        assert!(kanal_durumu_ayristir(&json!({"broadcaster_user_id": 5})).is_none());
    }

    #[test]
    fn slug_yoksa_atla() {
        assert!(yayin_ayristir(&json!({"title": "x"})).is_none());
    }
}
