//! RESMÎ OLMAYAN: kick.com/api/v2/channels/{slug}
//! Yayın adresi (HLS) ve sohbet odası kimliği için. Resmî API bunları sunmaz.
//! Dürüst User-Agent; tarayıcı taklidi, çerez veya Cloudflare aşma YOK.

use crate::kick::resmi::Hata;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct KanalV2 {
    pub slug: String,
    pub yayinci_id: u64,
    /// Kanal kimliği (`id`; gerçek zamanlı `viewer-count.{id}` kanalı için)
    pub kanal_id: Option<u64>,
    pub chatroom_id: Option<u64>,
    pub playback_url: Option<String>,
    pub canli: bool,
    pub baslik: String,
    pub izleyici: u64,
    pub avatar: Option<String>,
    pub baslangic: Option<i64>,
    pub kategori: String,
    /// Görünen kullanıcı adı (büyük/küçük harfiyle)
    pub ad: String,
    pub takipci: Option<u64>,
    pub onayli: bool,
    pub biyografi: String,
    /// (platform, değer) — ör. ("instagram", "burhimum")
    pub sosyal: Vec<(String, String)>,
    /// Yayın dili (Kick'in verdiği biçimde, ör. "Turkish" ya da "tr")
    pub dil: String,
    pub yetiskin: bool,
    pub etiketler: Vec<String>,
    /// Canlı yayının küçük resmi (varsa)
    pub kucuk_resim: Option<String>,
    /// Kanalın kendi abone rozetleri: (en az kaç ay, resim adresi), aya göre artan. Sohbette abonelik süresine göre
    /// en yüksek uygun rozet gösterilir. Yalnızca kick.com sunucularındaki resimler.
    pub abone_rozetleri: Vec<(u32, String)>,
}

/// Sosyal bağlantının tarayıcıda açılacak adresi
pub fn sosyal_adres(platform: &str, deger: &str) -> String {
    let d = deger.trim().trim_start_matches('@');
    if d.starts_with("https://") || d.starts_with("http://") {
        return d.to_string();
    }
    match platform {
        "instagram" => format!("https://instagram.com/{d}"),
        "twitter" => format!("https://x.com/{d}"),
        "youtube" => format!("https://youtube.com/{d}"),
        "discord" => format!("https://discord.gg/{}", d.trim_start_matches("invite/").trim_start_matches("discord.gg/")),
        "tiktok" => format!("https://tiktok.com/@{d}"),
        "facebook" => format!("https://facebook.com/{d}"),
        _ => format!("https://{d}"),
    }
}

/// Yanıt, erişim kontrolünün (Cloudflare vb.) engel sayfası mı? Engel sayfası her zaman HTML'dir: JSON yanıtta
/// geçen aynı sözcükler (ör. yayın başlığı "just a moment") engel sayılmaz.
pub fn engel_mi(kod: u16, sunucu: &str, govde: &str) -> bool {
    if sunucu.contains("cloudflare") && matches!(kod, 403 | 503) {
        return true;
    }
    if !govde.trim_start().starts_with('<') {
        return false;
    }
    let g = govde.to_ascii_lowercase();
    g.contains("just a moment") || g.contains("challenge-platform")
}

/// Kick web uçlarının yanıt kodu → hata (başarılıysa None)
pub fn yanit_hatasi(kod: u16, sunucu: &str, govde: &str) -> Option<Hata> {
    if engel_mi(kod, sunucu, govde) {
        return Some(Hata::Engellendi);
    }
    match kod {
        200..=299 => None,
        401 | 403 | 419 => Some(Hata::Yetki(kod)),
        404 => Some(Hata::Bulunamadi),
        429 => Some(Hata::TooManyRequests),
        k => Some(Hata::Sunucu(k)),
    }
}

/// Yanıtın `server` başlığı (küçük harf)
pub fn sunucu_adi(y: &reqwest::Response) -> String {
    y.headers().get("server").and_then(|s| s.to_str().ok()).unwrap_or("").to_ascii_lowercase()
}

/// İsteği gönder, hatayı sınıflandır, JSON gövdeyi oku. Kick'in web uçlarına giden tüm istekler bu yolu kullanır;
/// erişim kontrolü engellerse AŞILMAZ. `ne`: günlükte görünecek ad.
pub async fn json_iste(ne: &str, istek: reqwest::RequestBuilder) -> Result<Value, Hata> {
    let ag = |e: reqwest::Error| Hata::Ag(e.without_url().to_string());
    let y = istek.header("Accept", "application/json").send().await.map_err(ag)?;
    let kod = y.status().as_u16();
    let sunucu = sunucu_adi(&y);
    let govde = y.text().await.map_err(ag)?;
    if let Some(h) = yanit_hatasi(kod, &sunucu, &govde) {
        if h == Hata::Engellendi {
            tracing::warn!("{ne}: istek erişim kontrolü tarafından engellendi (HTTP {kod}); aşılmayacak");
        }
        return Err(h);
    }
    serde_json::from_str(&govde).map_err(|_| Hata::Sunucu(kod))
}

/// Takip listesindeki bir kanal: adı ve (yanıtta varsa) profil resmi
pub type TakipKanali = (String, Option<String>);

/// Takip yanıtının bir sayfası: kanallar (ad + profil resmi) ve sonraki sayfa imleci.
/// Kanal öğesinin adı `channel_slug`, `slug` ya da `channel.slug`; içteki kategori slug'ları alınmaz.
pub fn takip_sayfasi(v: &Value) -> (Vec<TakipKanali>, Option<String>) {
    let dizi = v.get("channels").or_else(|| v.get("data")).and_then(|d| d.as_array()).or_else(|| v.as_array());
    let adlar = dizi
        .into_iter()
        .flatten()
        .filter_map(|o| {
            let ad = ["/channel_slug", "/slug", "/channel/slug"].iter().find_map(|p| o.pointer(p).and_then(|s| s.as_str()))?;
            let resim = ["/profile_picture", "/user/profile_pic", "/channel/user/profile_pic", "/profile_pic"]
                .iter()
                .find_map(|p| o.pointer(p).and_then(|s| s.as_str()))
                .and_then(crate::arkaplan::resim_adresi)
                .filter(|u| u.starts_with("http"));
            Some((ad.to_lowercase(), resim))
        })
        .collect();
    let imlec = ["nextCursor", "next_cursor", "cursor"].iter().find_map(|k| match v.get(*k) {
        Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    });
    (adlar, imlec)
}

/// RESMÎ OLMAYAN, isteğe bağlı: kullanıcının KENDİ verdiği Kick web oturum anahtarıyla takip listesi.
/// Kick'in kullanım şartlarına aykırıdır (kullanıcı bilerek açar). Dürüst User-Agent; Cloudflare/erişim
/// kontrolü engellerse AŞILMAZ (`Hata::Engellendi`). Anahtar yalnızca başlıkta gider, hiçbir yere yazılmaz.
pub async fn takip_edilenler(http: &reqwest::Client, anahtar: &str) -> Result<Vec<TakipKanali>, Hata> {
    let mut hepsi: Vec<TakipKanali> = Vec::new();
    let mut imlec: Option<String> = None;
    let u = crate::kick::uclar::uclar();
    let mut yol_no = 0usize;
    // Kick sayfa başına 5–20 kanal veriyor; çok uzun listelerde de sınırlı kal
    for _ in 0..300 {
        let Some(yol) = u.takip.get(yol_no) else { return Err(Hata::Bulunamadi) };
        let mut istek = u.basliklar(http.get(u.site_adresi(yol, "", 0)).bearer_auth(anahtar));
        if let Some(c) = &imlec {
            istek = istek.query(&[("cursor", c.as_str())]);
        }
        let v = match json_iste("takip listesi", istek).await {
            Ok(v) => v,
            // Eski/yeni uç nokta: "followed-page" yoksa "followed" denenir
            Err(Hata::Bulunamadi) if hepsi.is_empty() && yol_no + 1 < u.takip.len() => {
                yol_no += 1;
                continue;
            }
            Err(e) => return Err(e),
        };
        let (adlar, sonraki) = takip_sayfasi(&v);
        let once = hepsi.len();
        for a in adlar {
            if !hepsi.iter().any(|h| h.0 == a.0) {
                hepsi.push(a);
            }
        }
        // İmleç yoksa ya da sayfa yeni kanal getirmediyse bitti (sonsuz döngüye karşı)
        match sonraki {
            Some(c) if hepsi.len() > once && Some(&c) != imlec.as_ref() => imlec = Some(c),
            _ => break,
        }
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    }
    tracing::info!("takip listesi (web oturumu): {} kanal", hepsi.len());
    Ok(hepsi)
}

/// `subscriber_badges` → (ay, resim adresi), aya göre artan
fn abone_rozetleri(v: &Value) -> Vec<(u32, String)> {
    let mut r: Vec<(u32, String)> = v
        .get("subscriber_badges")
        .and_then(|x| x.as_array())
        .into_iter()
        .flatten()
        .filter_map(|b| {
            let ay = b.get("months")?.as_u64()?.min(u32::MAX as u64) as u32;
            let url = b.pointer("/badge_image/src").and_then(|x| x.as_str()).filter(|u| crate::kick::sohbet::kick_resmi_mi(u))?;
            Some((ay, url.to_string()))
        })
        .collect();
    r.sort_by_key(|(ay, _)| *ay);
    r
}

impl KanalV2 {
    /// `ay` aylık aboneye gösterilecek kanal rozeti: süresi `ay`ı geçmeyen en yüksek rozet (Kick'in seçimiyle aynı;
    /// ör. 14 ay → 12 aylık rozet). Kanalın rozeti yoksa None.
    pub fn abone_rozeti(&self, ay: u32) -> Option<&str> {
        self.abone_rozetleri.iter().rev().find(|(m, _)| *m <= ay).or(self.abone_rozetleri.first()).map(|(_, u)| u.as_str())
    }
}

pub fn ayristir(slug: &str, v: &Value) -> KanalV2 {
    let ls = v.get("livestream").filter(|l| !l.is_null());
    KanalV2 {
        slug: v.get("slug").and_then(|x| x.as_str()).unwrap_or(slug).to_string(),
        yayinci_id: v.get("user_id").and_then(|x| x.as_u64()).unwrap_or(0),
        kanal_id: v.get("id").and_then(|x| x.as_u64()).filter(|i| *i > 0),
        chatroom_id: v.pointer("/chatroom/id").and_then(|x| x.as_u64()),
        playback_url: v.get("playback_url").and_then(|x| x.as_str()).filter(|s| !s.is_empty()).map(String::from),
        canli: ls.is_some(),
        baslik: crate::localization::rtl::duzelt(ls.and_then(|l| l.get("session_title")).and_then(|x| x.as_str()).unwrap_or_default().to_string()),
        izleyici: ls.and_then(|l| l.get("viewer_count")).and_then(|x| x.as_u64()).unwrap_or(0),
        avatar: v.pointer("/user/profile_pic").and_then(|x| x.as_str()).filter(|s| !s.is_empty()).map(String::from),
        baslangic: ls.and_then(|l| l.get("start_time").or(l.get("created_at"))).and_then(|x| x.as_str()).and_then(crate::zaman::iso_unix),
        kategori: ls.and_then(|l| l.pointer("/categories/0/name")).and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        ad: v.pointer("/user/username").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        takipci: v.get("followers_count").or(v.get("followersCount")).and_then(|x| x.as_u64()),
        // "verified" Kick'te ya true/false ya da bir nesne (onaylıysa null değil)
        onayli: v.get("verified").is_some_and(|x| x.as_bool().unwrap_or(!x.is_null())),
        biyografi: crate::localization::rtl::duzelt(v.pointer("/user/bio").and_then(|x| x.as_str()).unwrap_or_default().trim().to_string()),
        sosyal: ["instagram", "twitter", "youtube", "discord", "tiktok", "facebook"]
            .iter()
            .filter_map(|p| {
                let d = v.pointer(&format!("/user/{p}")).and_then(|x| x.as_str())?.trim();
                (!d.is_empty()).then(|| (p.to_string(), d.to_string()))
            })
            .collect(),
        dil: ls.and_then(|l| l.get("language")).and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        yetiskin: ls.and_then(|l| l.get("is_mature")).and_then(|x| x.as_bool()).unwrap_or(false),
        etiketler: ls
            .and_then(|l| l.get("tags"))
            .and_then(|t| t.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).take(4).collect())
            .unwrap_or_default(),
        kucuk_resim: ls
            .and_then(|l| ["/thumbnail/url", "/thumbnail/src", "/thumbnail"].iter().find_map(|p| l.pointer(p).and_then(|x| x.as_str())))
            .and_then(crate::arkaplan::resim_adresi)
            .map(|u| u.replace("height=720", "height=360")),
        abone_rozetleri: abone_rozetleri(v),
    }
}

/// Kanal adı adres yoluna yazılır: yalnızca Kick adlarında geçen karakterlere izin verilir
/// (ör. "a/../b" ya da "?x=" başka bir adrese gitmesin).
pub fn guvenli_slug(slug: &str) -> Result<String, Hata> {
    let s = slug.trim().trim_start_matches('@').to_lowercase();
    let gecerli = !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if gecerli {
        Ok(s)
    } else {
        Err(Hata::Bulunamadi)
    }
}

pub async fn kanal(http: &reqwest::Client, slug: &str) -> Result<KanalV2, Hata> {
    let slug = guvenli_slug(slug)?;
    let u = crate::kick::uclar::uclar();
    let v = json_iste("kanal bilgisi", http.get(u.site_adresi(&u.kanal, &slug, 0))).await.map_err(|e| match e {
        // Bu uç hesap istemez: 401/403 kullanıcının oturumuyla ilgili değil, geçici sunucu sorunu sayılır
        Hata::Yetki(k) => Hata::Sunucu(k),
        e => e,
    })?;
    Ok(ayristir(&slug, &v))
}

/// Yayının kalite listesi (ana HLS listesindeki varyantlar). Alınamazsa boş: oynatıcı kalite kilidi olmadan açılır.
pub async fn kaliteler(http: &reqwest::Client, master: &str) -> Vec<crate::kick::hls::Varyant> {
    match http.get(master).send().await {
        Ok(y) if y.status().is_success() => {
            let m = y.text().await.unwrap_or_default();
            // Oynatıcı birazdan aynı listeyi isteyecek: aracı bunu kullanır (ikinci indirme olmaz)
            crate::video::vekil::ana_liste_sakla(master, &m);
            crate::kick::hls::ayristir(master, &m)
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use serde_json::json;
    #[test]
    fn takip_sayfasi_ayristirma() {
        use serde_json::json;
        let v = json!({"channels":[{"channel_slug":"Eray","is_live":true,"profile_picture":"https://files.kick.com/images/user/1/profile_image/a.webp"},{"slug":"burhi","livestream":{"categories":[{"slug":"just-chatting"}]}}],"nextCursor":20});
        assert_eq!(
            takip_sayfasi(&v),
            (
                vec![("eray".to_string(), Some("https://files.kick.com/images/user/1/profile_image/a.webp".to_string())), ("burhi".to_string(), None)],
                Some("20".to_string())
            )
        );
        assert_eq!(takip_sayfasi(&json!({"channels":[],"nextCursor":null})), (vec![], None));
        assert_eq!(takip_sayfasi(&json!({"message":"Unauthenticated."})).0.len(), 0);
    }

    #[test]
    fn v2_ayristirma() {
        let v = json!({"id":26239555,"slug":"abc","chatroom":{"id":77},"playback_url":"https://p/x.m3u8?t=1",
                       "livestream":{"session_title":"Merhaba","viewer_count":12}});
        let k = ayristir("abc", &v);
        assert_eq!(k.chatroom_id, Some(77));
        assert_eq!(k.kanal_id, Some(26239555));
        assert!(k.canli);
        assert_eq!(k.izleyici, 12);
        let k3 = ayristir(
            "burhi",
            &json!({"slug":"burhi","followers_count":86500,"verified":{"id":1},
            "user":{"username":"Burhi","bio":"Ben Burhi.","instagram":"burhimum","twitter":"","discord":"invite/r7UvkPt"},
            "livestream":{"language":"Turkish","is_mature":true,"tags":["Türkçe","Sohbet"]}}),
        );
        assert_eq!((k3.ad.as_str(), k3.takipci, k3.onayli, k3.yetiskin), ("Burhi", Some(86500), true, true));
        assert_eq!(k3.sosyal, vec![("instagram".to_string(), "burhimum".to_string()), ("discord".to_string(), "invite/r7UvkPt".to_string())]);
        assert_eq!(sosyal_adres("discord", "invite/r7UvkPt"), "https://discord.gg/r7UvkPt");
        assert_eq!(sosyal_adres("twitter", "@burhimum"), "https://x.com/burhimum");
        assert!(!ayristir("x", &json!({"verified": null})).onayli);
        // Abone rozetleri (kick.com yanıtının biçimi, 14 Ara): aya göre sıralanır, süreye göre seçilir
        let r = |id: u32| format!("https://files.kick.com/channel_subscriber_badges/{id}/conversion/original-fullsize.png");
        let k4 = ayristir(
            "x",
            &json!({"subscriber_badges":[
            {"id":12,"months":12,"badge_image":{"srcset":"","src":r(12)}},
            {"id":1,"months":1,"badge_image":{"srcset":"","src":r(1)}},
            {"id":6,"months":6,"badge_image":{"srcset":"","src":r(6)}},
            {"id":9,"months":9,"badge_image":{"src":"https://kotu.test/9.png"}}]}),
        );
        assert_eq!(k4.abone_rozetleri.iter().map(|(m, _)| *m).collect::<Vec<_>>(), vec![1, 6, 12]);
        assert_eq!(k4.abone_rozeti(14), Some(r(12).as_str()));
        assert_eq!(k4.abone_rozeti(7), Some(r(6).as_str()));
        assert_eq!(k4.abone_rozeti(1), Some(r(1).as_str()));
        assert_eq!(ayristir("x", &json!({})).abone_rozeti(3), None);
        let k2 = ayristir("abc", &json!({"livestream": null, "playback_url": ""}));
        assert!(!k2.canli);
        assert_eq!(k2.playback_url, None);
    }
    #[test]
    fn cloudflare_tespiti() {
        assert!(engel_mi(403, "cloudflare", ""));
        assert!(engel_mi(503, "", "<title>Just a moment...</title>"));
        assert!(!engel_mi(200, "cloudflare", "{}"));
        // Yayın başlığında geçen sözcükler engel sayılmaz
        assert!(!engel_mi(200, "cloudflare", r#"{"title":"Just a moment..."}"#));
        assert_eq!(yanit_hatasi(200, "cloudflare", "{}"), None);
        assert_eq!(yanit_hatasi(401, "", ""), Some(Hata::Yetki(401)));
        assert_eq!(yanit_hatasi(502, "cloudflare", ""), Some(Hata::Sunucu(502)));
    }
}
