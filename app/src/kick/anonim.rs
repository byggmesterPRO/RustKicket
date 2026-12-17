//! RESMÎ OLMAYAN, HESAPSIZ erişim: Client ID/Secret girilmemişken Gözat, kategoriler, kanal arama ve
//! takip listesinin canlı durumu Kick web sitesinin girişsiz kullandığı herkese açık uçlardan alınır.
//!
//! İnceleme (REA / yerleşik tarayıcı, 4 Aralık 2026): kick.com/browse sayfası
//! `web.kick.com/api/v1/livestreams?limit=24&sort=viewer_count_desc&language=tr&after=<imleç>` çağırıyor;
//! çerez veya token gerekmiyor (çapraz kaynak, kimliksiz fetch 200). Doğrulanan parametreler:
//! `language` (birden çok kez yazılabilir), `category_id`, `limit` (≤100), `sort=viewer_count_desc`
//! (artan sıralama yok sayılıyor, başka sıralama 400). Kategoriler sayfası `kick.com/api/v1/subcategories?
//! limit=32&page=N` (id, name, viewers, banner). Kanal canlı durumu `kick.com/api/v2/channels/{slug}/livestream`
//! (`data` boşsa çevrimdışı).
//!
//! Dürüst User-Agent; tarayıcı taklidi, çerez, Cloudflare/Kasada aşma YOK. Engellenirse `Hata::Engellendi`.

use crate::kick::resmi::{kategori_ozetleri, sirala, Hata, Kanal, KategoriOzet, KategoriSayfasi, Yayin, YayinSorgusu};
use serde_json::Value;
use std::time::{Duration, Instant};

use crate::kick::uclar::uclar;

/// Kick "çok sık istek" (429) dedikten sonra bu süre boyunca hesapsız uçlara hiç istek gönderilmez: her yeni istek
/// (Yenile'ye art arda basmak, sekme değiştirmek) sınırı uzatır.
const SOGUMA: Duration = Duration::from_secs(20);
static SON_429: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);

fn soguyor_mu() -> bool {
    SON_429.lock().unwrap_or_else(|e| e.into_inner()).is_some_and(|t| t.elapsed() < SOGUMA)
}

async fn json_al(http: &reqwest::Client, adres: &str, sorgu: &[(&str, String)]) -> Result<Value, Hata> {
    if soguyor_mu() {
        return Err(Hata::TooManyRequests);
    }
    let r = crate::kick::resmi_olmayan::json_iste("hesapsız istek", uclar().basliklar(http.get(adres).query(sorgu))).await;
    if matches!(r, Err(Hata::TooManyRequests)) {
        *SON_429.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    }
    r
}

/// Yayın listesi ön belleği: Canlı Yayınlar, Kategoriler ve sol paneldeki önerilenler aynı listeyi kullanır
/// (aynı dil + kategori için `TAZE` süresinde tekrar istek yok). Kick sınır koyarsa `ESKI` süresine kadar eski
/// liste gösterilir.
const TAZE: Duration = Duration::from_secs(45);
const ESKI: Duration = Duration::from_secs(15 * 60);
type ListeAnahtari = (Vec<String>, Option<u64>);
static LISTELER: std::sync::Mutex<Vec<(ListeAnahtari, Instant, Vec<Yayin>)>> = std::sync::Mutex::new(Vec::new());

fn liste_anahtari(diller: &[String], kategori: Option<u64>) -> ListeAnahtari {
    let mut d: Vec<String> = diller.iter().take(25).cloned().collect();
    d.sort();
    d.dedup();
    (d, kategori)
}

fn bellekteki_liste(a: &ListeAnahtari, en_eski: Duration) -> Option<Vec<Yayin>> {
    let l = LISTELER.lock().unwrap_or_else(|e| e.into_inner());
    l.iter().find(|(k, t, _)| k == a && t.elapsed() < en_eski).map(|(_, _, v)| v.clone())
}

fn bellege_yaz(a: ListeAnahtari, v: &[Yayin]) {
    let mut l = LISTELER.lock().unwrap_or_else(|e| e.into_inner());
    l.retain(|(k, t, _)| k != &a && t.elapsed() < ESKI);
    l.push((a, Instant::now(), v.to_vec()));
    // Kategori sayfaları gezildikçe büyümesin
    if l.len() > 12 {
        l.sort_by_key(|(_, t, _)| std::cmp::Reverse(*t));
        l.truncate(12);
    }
}

/// Yayın listesi (en fazla 2 × 100): taze ön bellek → Kick → (sınır/ağ hatasında) eski ön bellek
async fn yayin_listesi(http: &reqwest::Client, diller: &[String], kategori: Option<u64>) -> Result<Vec<Yayin>, Hata> {
    let a = liste_anahtari(diller, kategori);
    if let Some(v) = bellekteki_liste(&a, TAZE) {
        return Ok(v);
    }
    match yayin_sayfalari(http, &a.0, kategori, 2).await {
        Ok(v) => {
            bellege_yaz(a, &v);
            Ok(v)
        }
        Err(e @ (Hata::TooManyRequests | Hata::Ag(_) | Hata::Sunucu(_) | Hata::Engellendi)) => match bellekteki_liste(&a, ESKI) {
            Some(v) => {
                tracing::info!("yayın listesi alınamadı ({e:?}); ön bellekteki liste gösteriliyor");
                Ok(v)
            }
            None => Err(e),
        },
        Err(e) => Err(e),
    }
}

/// web.kick.com canlı yayın öğesi → Yayin. `yayinci_id` bilinmiyor (yanıttaki kimlik kanalın kimliği,
/// yayıncının kullanıcı kimliği değil): 0 bırakılır, kanal açılınca doldurulur.
pub fn web_yayin(v: &Value) -> Option<Yayin> {
    let s = |yol: &str| v.pointer(yol).and_then(|x| x.as_str()).unwrap_or_default().to_string();
    let slug = s("/channel/slug").to_lowercase();
    if slug.is_empty() {
        return None;
    }
    // Kart 320×180'e küçültülür: 720p yerine 360p küçük resim yeter (daha az indirme)
    let resim = s("/thumbnail/src").replace("height=720", "height=360");
    let avatar = s("/channel/profile_pic");
    let ad = s("/channel/username");
    Some(Yayin {
        yayinci_id: 0,
        ad: if ad.is_empty() { slug.clone() } else { ad },
        slug,
        kategori_id: v.pointer("/category/id").and_then(|x| x.as_u64()).unwrap_or(0),
        kategori_resmi: None,
        baslik: crate::localization::rtl::duzelt(s("/title").trim().to_string()),
        izleyici: v.get("viewer_count").and_then(|x| x.as_u64()).unwrap_or(0),
        kategori: s("/category/name"),
        kucuk_resim: (!resim.is_empty()).then_some(resim),
        dil: s("/language"),
        avatar: (!avatar.is_empty()).then_some(avatar),
        baslangic: crate::zaman::iso_unix(&s("/start_time")),
    })
}

fn web_sayfasi(v: &Value) -> (Vec<Yayin>, Option<String>) {
    let liste = v.pointer("/data/livestreams").and_then(|l| l.as_array()).map(|a| a.iter().filter_map(web_yayin).collect()).unwrap_or_default();
    let imlec = v.pointer("/data/pagination/next_cursor").and_then(|x| x.as_str()).filter(|s| !s.is_empty()).map(String::from);
    (liste, imlec)
}

/// Gözat listesi (izleyiciye göre; en fazla `sayfa` × 100 yayın). Sıralama yerelde de uygulanır.
pub async fn canli_yayinlar(http: &reqwest::Client, s: &YayinSorgusu) -> Result<Vec<Yayin>, Hata> {
    let mut liste = yayin_listesi(http, &s.diller, s.kategori).await?;
    sirala(&mut liste, s.siralama);
    liste.truncate(300);
    Ok(liste)
}

async fn yayin_sayfalari(http: &reqwest::Client, diller: &[String], kategori: Option<u64>, sayfa: usize) -> Result<Vec<Yayin>, Hata> {
    let mut q: Vec<(&str, String)> = vec![("limit", "100".into()), ("sort", "viewer_count_desc".into())];
    q.extend(diller.iter().take(25).map(|d| ("language", d.clone())));
    if let Some(k) = kategori {
        q.push(("category_id", k.to_string()));
    }
    let adres = uclar().web_adresi(&uclar().yayinlar);
    let mut hepsi: Vec<Yayin> = Vec::new();
    let mut imlec: Option<String> = None;
    for i in 0..sayfa {
        let mut q2 = q.clone();
        if let Some(c) = &imlec {
            q2.push(("after", c.clone()));
        }
        let v = match json_al(http, &adres, &q2).await {
            Ok(v) => v,
            Err(e) if i == 0 => return Err(e),
            Err(_) => break, // ikinci sayfa alınamazsa ilk sayfayla yetin
        };
        let (l, sonraki) = web_sayfasi(&v);
        for y in l {
            if !hepsi.iter().any(|h| h.slug == y.slug) {
                hepsi.push(y);
            }
        }
        match sonraki {
            Some(c) => imlec = Some(c),
            None => break,
        }
    }
    Ok(hepsi)
}

/// Kick bu uçta en çok 32'lik sayfa veriyor (izleyiciye göre sıralı; sonda izleyicisizler)
const KATEGORI_SAYFASI: usize = 32;

/// Kategoriler sekmesi. Arama yoksa Kick'in kategori listesinin `sayfa`'sı (kick.com/browse/categories ile aynı sıra ve
/// sayılar: tüm dillerdeki izleyici; aşağı kaydırdıkça sonraki sayfa). Arama varsa Kick'in aramasının kategorileri.
/// Sayfalar `TAZE` süresince bellekte tutulur (sekme değiştirmek yeni istek göndermez); Kick sınır koyarsa `ESKI` süresine
/// kadar eski sayfa, o da yoksa ilk sayfa yerine canlı yayınlardan hesaplanan liste gösterilir.
pub async fn kategoriler(http: &reqwest::Client, sayfa: u32, arama: &str) -> Result<KategoriSayfasi, Hata> {
    let arama = arama.trim();
    if !arama.is_empty() {
        let adres = uclar().site_adresi(&uclar().arama, "", 0);
        let v = json_al(http, &adres, &[("searched_word", arama.chars().take(60).collect())]).await?;
        let liste = v.get("categories").map(kategori_dizisi).unwrap_or_default();
        return Ok(KategoriSayfasi { liste, devam: false });
    }
    let sayfa = sayfa.max(1);
    type Bellek = Vec<(u32, Instant, KategoriSayfasi)>;
    static SAYFALAR: std::sync::Mutex<Bellek> = std::sync::Mutex::new(Vec::new());
    let bellekte = |en_eski: Duration| {
        let l = SAYFALAR.lock().unwrap_or_else(|e| e.into_inner());
        l.iter().find(|(s, t, _)| *s == sayfa && t.elapsed() < en_eski).map(|(_, _, k)| k.clone())
    };
    if let Some(k) = bellekte(TAZE) {
        return Ok(k);
    }
    let adres = uclar().site_adresi(&uclar().kategoriler, "", 0);
    let sorgu = [("limit", KATEGORI_SAYFASI.to_string()), ("page", sayfa.to_string())];
    match json_al(http, &adres, &sorgu).await {
        Ok(v) => {
            let k = kategori_sayfasi(&v);
            let mut l = SAYFALAR.lock().unwrap_or_else(|e| e.into_inner());
            l.retain(|(s, t, _)| *s != sayfa && t.elapsed() < ESKI);
            l.push((sayfa, Instant::now(), k.clone()));
            if l.len() > 40 {
                l.sort_by_key(|(_, t, _)| std::cmp::Reverse(*t));
                l.truncate(40);
            }
            Ok(k)
        }
        Err(e @ (Hata::TooManyRequests | Hata::Ag(_) | Hata::Sunucu(_) | Hata::Engellendi)) => {
            if let Some(k) = bellekte(ESKI) {
                tracing::info!("kategori sayfası alınamadı ({e:?}); ön bellekteki gösteriliyor");
                return Ok(k);
            }
            if sayfa > 1 {
                return Err(e);
            }
            // Kick'in listesi alınamadı: Canlı Yayınlar sekmesinin listesinden hesaplanır (eksik ama boş değil)
            let liste = yayin_listesi(http, &[], None).await.map_err(|_| e)?;
            Ok(KategoriSayfasi { liste: kategori_ozetleri(&liste), devam: false })
        }
        Err(e) => Err(e),
    }
}

/// Kategori sayfası açılınca: Kick'teki takipçi sayısı, etiketler, kapak ve güncel izleyici. Adres adı (slug)
/// bilinmiyorsa (yayın kartındaki kategoriye tıklandıysa) Kick'in aramasında kimliğiyle bulunur.
pub async fn kategori_ayrintisi(http: &reqwest::Client, k: &KategoriOzet) -> Result<KategoriOzet, Hata> {
    let mut slug = k.slug.clone();
    if slug.is_empty() {
        let bulunan = kategoriler(http, 1, &k.ad).await?.liste.into_iter().find(|x| x.id == k.id).ok_or(Hata::Bulunamadi)?;
        slug = bulunan.slug;
    }
    let slug = crate::kick::resmi_olmayan::guvenli_slug(&slug)?;
    let adres = uclar().site_adresi(&uclar().kategori, &slug, 0);
    let v = json_al(http, &adres, &[]).await?;
    kick_kategorisi(&v).ok_or(Hata::Bulunamadi)
}

fn kategori_sayfasi(v: &Value) -> KategoriSayfasi {
    let liste = v.get("data").map(kategori_dizisi).unwrap_or_default();
    let son = v.get("last_page").and_then(|x| x.as_u64());
    let simdiki = v.get("current_page").and_then(|x| x.as_u64());
    let devam = match (simdiki, son) {
        (Some(s), Some(l)) => s < l,
        _ => liste.len() >= KATEGORI_SAYFASI,
    };
    KategoriSayfasi { liste, devam }
}

fn kategori_dizisi(v: &Value) -> Vec<KategoriOzet> {
    let mut gorulen = std::collections::HashSet::new();
    v.as_array().map(|a| a.iter().filter_map(kick_kategorisi).filter(|k| gorulen.insert(k.id)).collect()).unwrap_or_default()
}

/// Kick'in kategori öğesi (`/api/v1/subcategories`, `/api/v1/subcategories/{slug}`, `/api/search` → categories):
/// id, name, slug, tags, viewers, followers_count (yalnızca tek kategoride), banner{responsive|srcset, url}
fn kick_kategorisi(k: &Value) -> Option<KategoriOzet> {
    let id = k.get("id").and_then(|x| x.as_u64()).filter(|i| *i > 0)?;
    let ad = k.get("name").and_then(|x| x.as_str()).unwrap_or_default().trim().to_string();
    if ad.is_empty() {
        return None;
    }
    let ham = ["/banner/responsive", "/banner/srcset", "/banner/src", "/banner/url", "/banner"]
        .iter()
        .find_map(|p| k.pointer(p).and_then(|x| x.as_str()).filter(|s| !s.is_empty()))
        .unwrap_or_default();
    // srcset'te en büyük ilk gelir; kapak küçültülerek çizildiği için 285 genişlik yeter
    let adres = ham.split(',').map(|p| p.trim()).find(|p| p.ends_with(" 285w")).or_else(|| ham.split(',').next()).unwrap_or_default();
    let etiketler = k
        .get("tags")
        .and_then(|t| t.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).take(6).collect())
        .unwrap_or_default();
    Some(KategoriOzet {
        id,
        ad,
        slug: k.get("slug").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        resim: crate::arkaplan::resim_adresi(adres).filter(|u| u.starts_with("http")),
        izleyici: k.get("viewers").and_then(|x| x.as_u64()).unwrap_or(0),
        yayin_sayisi: 0,
        etiketler,
        takipci: k.get("followers_count").and_then(|x| x.as_u64()),
    })
}

/// Kanal adından kanal (arama / ada göre ekleme)
pub async fn kanal(http: &reqwest::Client, slug: &str) -> Result<Kanal, Hata> {
    let v = crate::kick::resmi_olmayan::kanal(http, slug).await?;
    Ok(Kanal { yayinci_id: v.yayinci_id, slug: v.slug, baslik: v.baslik, kategori: v.kategori, canli: v.canli, izleyici: v.izleyici })
}

/// Birden çok kanal adı (aynı anda en fazla 3 istek). Bulunamayanlar atlanır.
pub async fn kanallar(http: &reqwest::Client, sluglar: &[String]) -> Result<Vec<Kanal>, Hata> {
    let mut sonuc = Vec::new();
    let mut ilk_hata = None;
    for parca in sluglar.chunks(3) {
        let istekler = parca.iter().map(|s| kanal(http, s));
        for r in futures_util::future::join_all(istekler).await {
            match r {
                Ok(k) => sonuc.push(k),
                Err(Hata::Bulunamadi) => {}
                Err(e) => {
                    ilk_hata.get_or_insert(e);
                }
            }
        }
    }
    match ilk_hata {
        Some(e) if sonuc.is_empty() => Err(e),
        _ => Ok(sonuc),
    }
}

/// Yerel favorilerin durumu (hesapsız). Kick'in herkese açık uçlarında toplu kanal sorgusu YOK: kanal başına bir
/// `kick.com/api/v2/channels/{slug}` isteği, aynı anda en çok 3. Bu yanıt kimlik, görünen ad, profil resmi ve canlı
/// durumu birlikte verir (ayrı profil isteği gerekmez). Bulunamayan kanal atlanır (listeden silinmez).
pub async fn kanal_durumlari(http: &reqwest::Client, sluglar: &[String]) -> Result<Vec<crate::kick::resmi::KanalDurumu>, Hata> {
    use crate::kick::resmi::KanalDurumu;
    let mut sonuc = Vec::new();
    let mut basarili = 0usize;
    let mut ilk_hata = None;
    for parca in sluglar.chunks(3) {
        let istekler = parca.iter().map(|s| async move { (s.clone(), crate::kick::resmi_olmayan::kanal(http, s).await) });
        for (sorgu, r) in futures_util::future::join_all(istekler).await {
            match r {
                Ok(v) => {
                    basarili += 1;
                    let yayin = v.canli.then(|| Yayin {
                        yayinci_id: v.yayinci_id,
                        slug: v.slug.to_lowercase(),
                        ad: if v.ad.is_empty() { v.slug.clone() } else { v.ad.clone() },
                        kategori_id: 0,
                        kategori_resmi: None,
                        baslik: v.baslik.clone(),
                        izleyici: v.izleyici,
                        kategori: v.kategori.clone(),
                        kucuk_resim: v.kucuk_resim.clone(),
                        dil: v.dil.clone(),
                        avatar: v.avatar.clone(),
                        baslangic: v.baslangic,
                    });
                    let kimlik = crate::yerel_favori::KanalKimligi {
                        kullanici_id: v.yayinci_id,
                        slug: v.slug.to_lowercase(),
                        ad: v.ad,
                        avatar: v.avatar.as_deref().and_then(crate::arkaplan::resim_adresi),
                    };
                    sonuc.push(KanalDurumu { sorgu_slug: sorgu, kimlik, yayin });
                }
                Err(Hata::Bulunamadi) => basarili += 1,
                Err(e) => {
                    ilk_hata.get_or_insert(e);
                }
            }
        }
    }
    match ilk_hata {
        Some(e) if basarili == 0 => Err(e),
        _ => Ok(sonuc),
    }
}

/// `kick.com/api/v2/channels/{slug}/livestream` yanıtı → Yayin (çevrimdışıysa None).
/// Gerçek yanıt (2026-12 doğrulandı): `viewers`, `category{id,name}`, `created_at`, `language`, `thumbnail.src`.
/// Eski/alternatif adlar (`viewer_count`, `categories[0]`, `start_time`, `lang_iso`) yedek olarak okunur.
pub fn canli_kaydi(slug: &str, v: &Value) -> Option<Yayin> {
    let d = v.get("data").filter(|d| d.as_object().is_some_and(|o| !o.is_empty()))?;
    if d.get("is_live").and_then(|x| x.as_bool()) == Some(false) {
        return None;
    }
    let s =
        |yollar: &[&str]| yollar.iter().filter_map(|y| d.pointer(y).and_then(|x| x.as_str())).find(|x| !x.trim().is_empty()).unwrap_or_default().to_string();
    let sayi = |yollar: &[&str]| yollar.iter().find_map(|y| d.pointer(y).and_then(|x| x.as_u64()));
    let resim = s(&["/thumbnail/src", "/thumbnail/url"]).replace("height=720", "height=360");
    Some(Yayin {
        yayinci_id: 0,
        slug: slug.to_string(),
        ad: slug.to_string(),
        kategori_id: sayi(&["/category/id", "/categories/0/id"]).unwrap_or(0),
        kategori_resmi: None,
        baslik: crate::localization::rtl::duzelt(s(&["/session_title", "/title"]).trim().to_string()),
        izleyici: sayi(&["/viewers", "/viewer_count"]).unwrap_or(0),
        kategori: s(&["/category/name", "/categories/0/name"]),
        kucuk_resim: (!resim.is_empty()).then_some(resim),
        dil: s(&["/lang_iso", "/language"]),
        avatar: None,
        baslangic: crate::zaman::iso_unix(&s(&["/created_at", "/start_time"]).replacen(' ', "T", 1)),
    })
}

/// Takip listesinin canlı durumu (kanal başına bir istek; aynı anda en fazla 4)
pub async fn canli_durumlari(http: &reqwest::Client, sluglar: &[String]) -> Result<Vec<Yayin>, Hata> {
    let mut canli = Vec::new();
    let mut basarili = 0usize;
    let mut ilk_hata = None;
    for parca in sluglar.chunks(4) {
        let istekler = parca.iter().map(|slug| async move {
            let Some(guvenli) = crate::kick::resmi_olmayan::guvenli_slug(slug).ok() else { return (slug.clone(), Err(Hata::Bulunamadi)) };
            let adres = uclar().site_adresi(&uclar().canli, &guvenli, 0);
            (guvenli, json_al(http, &adres, &[]).await)
        });
        for (slug, r) in futures_util::future::join_all(istekler).await {
            match r {
                Ok(v) => {
                    basarili += 1;
                    if let Some(y) = canli_kaydi(&slug, &v) {
                        canli.push(y);
                    }
                }
                Err(Hata::Bulunamadi) => basarili += 1,
                Err(e) => {
                    ilk_hata.get_or_insert(e);
                }
            }
        }
    }
    match ilk_hata {
        Some(e) if basarili == 0 => Err(e),
        _ => Ok(canli),
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use serde_json::json;

    #[test]
    fn web_listesi() {
        let v = json!({"data":{"livestreams":[{"title":" IRL ","viewer_count":37307,
            "thumbnail":{"src":"https://web.kick.com/api/v1/channels/3862536/thumbnail.jpeg?height=720"},
            "start_time":"2026-12-04T00:19:18Z","channel":{"id":3862536,"slug":"Lonche","profile_pic":"https://files.kick.com/a.webp","username":"Lonche"},
            "category":{"id":8549,"name":"IRL","slug":"irl"},"language":"es"}],"pagination":{"next_cursor":"eyJvIjoyfQ"}}});
        let (l, c) = web_sayfasi(&v);
        assert_eq!(c.as_deref(), Some("eyJvIjoyfQ"));
        let y = &l[0];
        assert_eq!((y.slug.as_str(), y.ad.as_str(), y.izleyici, y.kategori_id, y.yayinci_id), ("lonche", "Lonche", 37307, 8549, 0));
        assert_eq!(y.baslik, "IRL");
        assert!(y.kucuk_resim.as_deref().unwrap().ends_with("height=360"));
        assert!(y.baslangic.is_some());
    }

    #[test]
    fn kick_kategori_listesi_ayristirma() {
        // kick.com/api/v1/subcategories?limit=32&page=1 yanıtının biçimi (2026-12-17; sayılar kick.com/browse/categories ile aynı)
        let v = json!({"current_page":1,"last_page":576,"data":[
            {"id":15,"name":"Just Chatting","slug":"just-chatting","tags":["IRL","Casual"],"viewers":380239,"banner":{"responsive":"https://files.kick.com/images/subcategories/15/banner/responsives/a___banner_501_501.webp 501w, https://files.kick.com/images/subcategories/15/banner/responsives/a___banner_285_285.webp 285w","url":"https://files.kick.com/images/subcategories/15/banner/x.webp"}},
            {"id":8,"name":"Grand Theft Auto V (GTA)","slug":"grand-theft-auto-v","viewers":152559,"banner":null},
            {"id":8,"name":"tekrar","viewers":1},
            {"id":0,"name":"bozuk","viewers":5}],"per_page":"32","total":18424});
        let s = kategori_sayfasi(&v);
        assert!(s.devam);
        let l = s.liste;
        assert_eq!(l.len(), 2);
        assert_eq!((l[0].id, l[0].ad.as_str(), l[0].slug.as_str(), l[0].izleyici), (15, "Just Chatting", "just-chatting", 380239));
        assert_eq!(l[0].etiketler, vec!["IRL".to_string(), "Casual".to_string()]);
        assert!(l[0].resim.as_deref().unwrap().contains("285_285"));
        assert_eq!((l[1].id, l[1].izleyici, l[1].resim.is_none(), l[1].takipci), (8, 152559, true, None));
        assert!(!kategori_sayfasi(&json!({"current_page":576,"last_page":576,"data":[]})).devam);
        assert!(kategori_sayfasi(&json!({"message":"x"})).liste.is_empty());
        // Tek kategori (kick.com/api/v1/subcategories/just-chatting): takipçi ve srcset
        let k = kick_kategorisi(&json!({"id":15,"name":"Just Chatting","slug":"just-chatting","viewers":359288,"followers_count":4145076,
            "banner":{"srcset":"https://files.kick.com/images/subcategories/15/banner/responsives/a___banner_285_285.webp 285w"}}))
        .unwrap();
        assert_eq!((k.takipci, k.izleyici), (Some(4145076), 359288));
        assert!(k.resim.is_some());
    }

    #[test]
    fn liste_on_bellegi() {
        // Dil sırası/tekrarı anahtarı değiştirmez; kategori değiştirir
        let a = liste_anahtari(&["tr".into(), "en".into(), "tr".into()], None);
        assert_eq!(a, liste_anahtari(&["en".into(), "tr".into()], None));
        assert_ne!(a, liste_anahtari(&["en".into(), "tr".into()], Some(15)));
        let b = liste_anahtari(&["zz-test".into()], Some(999_999));
        assert!(bellekteki_liste(&b, ESKI).is_none());
        bellege_yaz(b.clone(), &[]);
        assert_eq!(bellekteki_liste(&b, TAZE), Some(Vec::new()));
    }

    #[test]
    fn canli_kaydi_ayristirma() {
        // Kick'in gerçek yanıt biçimi (2026-12-04, kick.com/api/v2/channels/kendinemuzisyen/livestream)
        let v = json!({"data":{"id":141895781,"slug":"x","session_title":"GTA VI","created_at":"2026-12-04T14:03:55.000000Z",
            "language":"Turkish","is_mature":false,"viewers":10911,
            "category":{"id":15,"name":"Just Chatting","slug":"just-chatting"},
            "thumbnail":{"src":"https://web.kick.com/api/v1/channels/25652844/thumbnail.jpeg?height=720"}}});
        let y = canli_kaydi("abc", &v).unwrap();
        assert_eq!((y.izleyici, y.kategori.as_str(), y.kategori_id, y.dil.as_str()), (10911, "Just Chatting", 15, "Turkish"));
        assert!(y.baslangic.is_some());
        assert!(y.kucuk_resim.as_deref().unwrap().ends_with("height=360"));
        // Eski/alternatif alan adları da okunur
        let v = json!({"data":{"id":1,"session_title":"Merhaba","viewer_count":12,"is_live":true,"start_time":"2026-12-03 22:00:46","lang_iso":"tr","categories":[{"id":15,"name":"Just Chatting"}]}});
        let y = canli_kaydi("abc", &v).unwrap();
        assert_eq!((y.izleyici, y.kategori.as_str(), y.kategori_id), (12, "Just Chatting", 15));
        assert!(y.baslangic.is_some());
        assert!(canli_kaydi("abc", &json!({"data": null})).is_none());
        assert!(canli_kaydi("abc", &json!({"data": {}, "message": "x"})).is_none());
        assert!(canli_kaydi("abc", &json!({"data": {"is_live": false, "id": 3}})).is_none());
    }
}
