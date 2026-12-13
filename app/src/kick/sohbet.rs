//! RESMÎ OLMAYAN: Canlı sohbet okuma (Kick'in Centrifugo gerçek zamanlı sunucusu).
//!
//! kick.com'u oturum açmadan açan bir ziyaretçinin izlediği yol:
//!   1. POST web.kick.com/api/v1/realtime/connection       -> WebSocket adresi
//!   2. POST web.kick.com/api/v1/realtime/auth/connection  -> misafir token (~45 dk)
//!   3. WebSocket: connect -> subscribe chatrooms.{id}.v2; `{}` ping -> `{}` pong; süresi dolmadan refresh
//!
//! KURALLAR: Origin başlığı gönderilmez (kick.com taklidi yok). 401/403'te "Engellendi" olur ve
//! yeniden denenmez. Mesajlar günlüğe yazılmaz.

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use tokio_tungstenite::tungstenite::{self, Message};

#[derive(Debug, Clone, PartialEq)]
pub enum Parca {
    Metin(String),
    Emote { id: u64, ad: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mesaj {
    pub id: String,
    pub kullanici: String,
    pub renk: Option<[u8; 3]>,
    pub rozetler: Vec<String>,
    pub parcalar: Vec<Parca>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SohbetDurumu {
    Baglaniyor,
    Bagli,
    Koptu,
    Engellendi,
}

#[derive(Debug, Clone)]
pub enum SohbetOlayi {
    Durum(SohbetDurumu),
    Mesaj(Box<Mesaj>),
    Silindi(String),
    Temizlendi,
    /// Sohbet ayarları değişti (takipçi/abone/emote/yavaş mod)
    Ayarlar(crate::kick::sohbet_kurali::SohbetAyarlari),
    /// Bir kullanıcı yasaklandı / yasağı kalktı (kendimizsek ilişki yeniden sorulur)
    YasakDegisti(String),
}

fn web() -> String {
    std::env::var("RUSTKICKET_TEST_REALTIME").unwrap_or_else(|_| "https://web.kick.com/api/v1/realtime".into())
}

fn uuid4() -> String {
    let mut b = [0u8; 16];
    let _ = getrandom::fill(&mut b);
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// "[emote:123:KEKW] merhaba" -> [Emote, Metin]
pub fn parcala(icerik: &str) -> Vec<Parca> {
    let mut sonuc = Vec::new();
    let mut kalan = icerik;
    while let Some(bas) = kalan.find("[emote:") {
        let Some(son) = kalan[bas..].find(']') else { break };
        let govde = &kalan[bas + 7..bas + son];
        let mut p = govde.splitn(2, ':');
        let (Some(id), Some(ad)) = (p.next().and_then(|x| x.parse::<u64>().ok()), p.next()) else {
            // Geçersiz etiket: metin olarak bırak
            sonuc.push(Parca::Metin(kalan[..bas + son + 1].to_string()));
            kalan = &kalan[bas + son + 1..];
            continue;
        };
        if bas > 0 {
            sonuc.push(Parca::Metin(kalan[..bas].to_string()));
        }
        sonuc.push(Parca::Emote { id, ad: ad.to_string() });
        kalan = &kalan[bas + son + 1..];
    }
    if !kalan.is_empty() {
        sonuc.push(Parca::Metin(kalan.to_string()));
    }
    sonuc
}

fn renk(hex: &str) -> Option<[u8; 3]> {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 || !h.is_ascii() {
        return None;
    }
    let b = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some([b(0)?, b(2)?, b(4)?])
}

pub fn mesaj_ayristir(ic: &Value) -> Option<Mesaj> {
    let icerik = ic.get("content")?.as_str()?;
    Some(Mesaj {
        id: ic.get("id").map(|x| x.as_str().map(String::from).unwrap_or_else(|| x.to_string())).unwrap_or_default(),
        kullanici: ic.pointer("/sender/username").and_then(|x| x.as_str()).unwrap_or("?").to_string(),
        renk: ic.pointer("/sender/identity/color").and_then(|x| x.as_str()).and_then(renk),
        rozetler: ic
            .pointer("/sender/identity/badges")
            .and_then(|x| x.as_array())
            .map(|a| a.iter().filter_map(|b| b.get("type").and_then(|t| t.as_str()).map(String::from)).collect())
            .unwrap_or_default(),
        // Arapça metin egui'de bağlı ve sağdan sola görünsün diye görsel sıraya çevrilir (Latin metne dokunulmaz)
        parcalar: parcala(icerik)
            .into_iter()
            .map(|p| match p {
                Parca::Metin(t) => Parca::Metin(crate::localization::rtl::duzelt(t)),
                e => e,
            })
            .collect(),
    })
}

/// Centrifugo itmesindeki (push) olayı yorumlar.
pub fn olay_yorumla(v: &Value) -> Option<SohbetOlayi> {
    let pub_ = v.pointer("/push/pub/data")?;
    let olay = pub_.get("event")?.as_str()?;
    let ic = match pub_.get("data") {
        Some(Value::String(s)) => serde_json::from_str(s).unwrap_or(Value::Null),
        Some(o) => o.clone(),
        None => Value::Null,
    };
    match olay {
        "App\\Events\\ChatMessageEvent" => mesaj_ayristir(&ic).map(|m| SohbetOlayi::Mesaj(Box::new(m))),
        "App\\Events\\MessageDeletedEvent" => ic
            .pointer("/message/id")
            .and_then(|x| x.as_str())
            .map(|s| SohbetOlayi::Silindi(s.to_string())),
        "App\\Events\\ChatroomClearEvent" => Some(SohbetOlayi::Temizlendi),
        "App\\Events\\ChatroomUpdatedEvent" => crate::kick::sohbet_kurali::ayarlar_ayristir(&ic).map(SohbetOlayi::Ayarlar),
        "App\\Events\\UserBannedEvent" | "App\\Events\\UserUnbannedEvent" => ic
            .pointer("/user/username")
            .and_then(|x| x.as_str())
            .map(|s| SohbetOlayi::YasakDegisti(s.to_string())),
        _ => None,
    }
}

enum Bitis {
    Engellendi,
    Koptu(String),
}

async fn post(http: &reqwest::Client, url: &str, govde: Value) -> Result<Value, Bitis> {
    let y = http.post(url).json(&govde).send().await.map_err(|e| Bitis::Koptu(e.without_url().to_string()))?;
    let kod = y.status().as_u16();
    let sunucu = y.headers().get("server").and_then(|s| s.to_str().ok()).unwrap_or("").to_ascii_lowercase();
    let metin = y.text().await.unwrap_or_default();
    if crate::kick::resmi_olmayan::engel_mi(kod, &sunucu, &metin) || kod == 401 || kod == 403 {
        return Err(Bitis::Engellendi);
    }
    if !(200..300).contains(&kod) {
        return Err(Bitis::Koptu(format!("HTTP {kod}")));
    }
    serde_json::from_str(&metin).map_err(|_| Bitis::Koptu("geçersiz yanıt".into()))
}

async fn misafir_token(http: &reqwest::Client, istemci_id: &str) -> Result<String, Bitis> {
    let v = post(http, &format!("{}/auth/connection", web()), json!({ "client_id": istemci_id })).await?;
    v.pointer("/data/token").and_then(|x| x.as_str()).map(String::from).ok_or(Bitis::Koptu("token yok".into()))
}

/// Bir Centrifugo oturumu: bağlan, `kanallar`a abone ol, gelen her itmeyi (push) `itme`ye ver.
/// `abone`: ilk aboneliğin onayı geldi (bağlandı). Sohbet ve izleyici sayısı aynı yolu kullanır.
async fn bir_oturum(http: &reqwest::Client, kanallar: &[String], abone: &impl Fn(), itme: &impl Fn(&Value)) -> Bitis {
    let istemci_id = uuid4();
    let tanim = json!({
        "client": { "id": istemci_id, "type": "web" },
        "capabilities": { "accepted_providers": [ { "provider": "centrifugo" } ] }
    });
    let v = match post(http, &format!("{}/connection", web()), tanim).await {
        Ok(v) => v,
        Err(b) => return b,
    };
    let Some(ws_url) = v
        .pointer("/data/connections")
        .and_then(|c| c.as_array())
        .and_then(|a| a.iter().find(|c| c.get("provider").and_then(|p| p.as_str()) == Some("centrifugo")))
        .and_then(|c| c.pointer("/credentials/url"))
        .and_then(|u| u.as_str())
        .map(String::from)
    else {
        return Bitis::Koptu("sunucu adresi yok".into());
    };
    let token = match misafir_token(http, &istemci_id).await {
        Ok(t) => t,
        Err(b) => return b,
    };

    // Origin başlığı YOK
    let mut ws = match tokio::time::timeout(Duration::from_secs(15), tokio_tungstenite::connect_async(&ws_url)).await {
        Ok(Ok((ws, _))) => ws,
        Ok(Err(tungstenite::Error::Http(y))) if matches!(y.status().as_u16(), 401 | 403) => return Bitis::Engellendi,
        Ok(Err(e)) => return Bitis::Koptu(e.to_string()),
        Err(_) => return Bitis::Koptu("zaman aşımı".into()),
    };
    if ws.send(Message::Text(json!({"id":1,"connect":{"token":token,"name":"rustkicket"}}).to_string().into())).await.is_err() {
        return Bitis::Koptu("gönderilemedi".into());
    }
    // Abonelik istekleri 2, 3, … kimlikleriyle; diğer istekler (refresh) bunların ardından
    let mut sonraki_id = 2 + kanallar.len() as u64;
    let mut yenileme: Option<Instant> = None;

    loop {
        // Sunucu ~25 sn'de bir ping atar; 60 sn ses yoksa bağlantı ölü kabul edilir.
        let kare = match tokio::time::timeout(Duration::from_secs(60), ws.next()).await {
            Err(_) => return Bitis::Koptu("sunucu yanıt vermiyor".into()),
            Ok(None) => return Bitis::Koptu("bağlantı kapandı".into()),
            Ok(Some(Err(e))) => return Bitis::Koptu(e.to_string()),
            Ok(Some(Ok(k))) => k,
        };
        let metin = match kare {
            Message::Text(t) => t.to_string(),
            Message::Ping(p) => {
                let _ = ws.send(Message::Pong(p)).await;
                continue;
            }
            Message::Close(c) => return Bitis::Koptu(format!("kapatıldı: {c:?}")),
            _ => continue,
        };
        for satir in metin.split('\n').filter(|s| !s.trim().is_empty()) {
            let Ok(v) = serde_json::from_str::<Value>(satir) else { continue };
            if v.as_object().is_some_and(|o| o.is_empty()) {
                let _ = ws.send(Message::Text("{}".into())).await;
                continue;
            }
            if let Some(e) = v.get("error") {
                let kod = e.get("code").and_then(|c| c.as_u64()).unwrap_or(0);
                // 103 = yetkisiz, 109 = token süresi doldu
                if kod == 103 {
                    return Bitis::Engellendi;
                }
                return Bitis::Koptu(format!("sunucu hatası {e}"));
            }
            match v.get("id").and_then(|x| x.as_u64()) {
                Some(1) if v.get("connect").is_some() => {
                    let ttl = v.pointer("/connect/ttl").and_then(|x| x.as_u64());
                    yenileme = ttl.map(|t| Instant::now() + Duration::from_secs(t.saturating_sub(120).max(30)));
                    for (i, kanal) in kanallar.iter().enumerate() {
                        let _ = ws.send(Message::Text(json!({"id":2 + i as u64,"subscribe":{"channel":kanal}}).to_string().into())).await;
                    }
                    continue;
                }
                Some(2) if v.get("subscribe").is_some() => {
                    abone();
                    continue;
                }
                Some(_) => continue, // diğer abonelik ve refresh yanıtları
                None => {}
            }
            if v.get("push").is_some() {
                itme(&v);
            }
        }
        // Token süresi dolmadan yenile
        if yenileme.is_some_and(|z| Instant::now() >= z) {
            match misafir_token(http, &istemci_id).await {
                Ok(t) => {
                    let _ = ws.send(Message::Text(json!({"id":sonraki_id,"refresh":{"token":t}}).to_string().into())).await;
                    sonraki_id += 1;
                    yenileme = Some(Instant::now() + Duration::from_secs(30 * 60));
                }
                // Ağ kısa süreli kesildiyse çalışan bağlantı kapatılmaz: token'ın süresi dolmadan yeniden denenir
                Err(Bitis::Koptu(neden)) => {
                    tracing::info!("gerçek zamanlı bağlantı token'ı yenilenemedi ({neden}); yeniden denenecek");
                    yenileme = Some(Instant::now() + Duration::from_secs(30));
                }
                Err(b) => return b,
            }
        }
    }
}

/// Görev iptal edilene kadar çalışır; kopmalarda artan bekleme ile yeniden bağlanır.
pub async fn calistir(http: reqwest::Client, oda: u64, gonder: impl Fn(SohbetOlayi)) {
    let kanallar = [format!("chatrooms.{oda}.v2")];
    surekli(&http, &kanallar, "sohbet", &|d| gonder(SohbetOlayi::Durum(d)), &|v| {
        if let Some(o) = olay_yorumla(v) {
            gonder(o);
        }
    })
    .await
}

/// `bir_oturum`u iptal edilene (görev bırakılana) kadar sürdürür: kopmada 2, 4, 8 … en çok 30 sn bekleyip
/// yeniden bağlanır (uzun süre bağlı kaldıysa bekleme sıfırlanır). Sunucu reddederse (401/403) durur, aşılmaz.
pub async fn surekli(http: &reqwest::Client, kanallar: &[String], ad: &str, durum: &impl Fn(SohbetDurumu), itme: &impl Fn(&Value)) {
    let mut bekleme = 2u64;
    loop {
        durum(SohbetDurumu::Baglaniyor);
        let bas = Instant::now();
        match bir_oturum(http, kanallar, &|| durum(SohbetDurumu::Bagli), itme).await {
            Bitis::Engellendi => {
                tracing::warn!("{ad}: gerçek zamanlı sunucu bağlantıyı reddetti; aşılmayacak");
                durum(SohbetDurumu::Engellendi);
                return;
            }
            Bitis::Koptu(neden) => {
                tracing::info!("{ad} bağlantısı koptu: {neden}");
                durum(SohbetDurumu::Koptu);
            }
        }
        if bas.elapsed() > Duration::from_secs(120) {
            bekleme = 2; // uzun süre bağlı kaldıysa beklemeyi sıfırla
        }
        tokio::time::sleep(Duration::from_secs(bekleme)).await;
        bekleme = (bekleme * 2).min(30);
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn emote_parcalama() {
        assert_eq!(
            parcala("selam [emote:37226:KEKW] naber [emote:1:a]"),
            vec![
                Parca::Metin("selam ".into()),
                Parca::Emote { id: 37226, ad: "KEKW".into() },
                Parca::Metin(" naber ".into()),
                Parca::Emote { id: 1, ad: "a".into() }
            ]
        );
        assert_eq!(parcala("[emote:x:y] z"), vec![Parca::Metin("[emote:x:y]".into()), Parca::Metin(" z".into())]);
        assert_eq!(parcala("düz metin"), vec![Parca::Metin("düz metin".into())]);
    }

    #[test]
    fn renk_bozuksa_cokmez() {
        assert_eq!(renk("#FF8800"), Some([255, 136, 0]));
        assert_eq!(renk("#FF88"), None);
        assert_eq!(renk("ışık"), None); // 6 bayt ama harf sınırları çift değil
        assert_eq!(renk("aşaşş"), None);
        assert_eq!(renk("€€"), None); // 6 bayt
    }

    #[test]
    fn mesaj_ve_olaylar() {
        let ic = json!({"id":"m1","content":"hi [emote:5:LUL]","sender":{"username":"ali","identity":{"color":"#FF8800","badges":[{"type":"moderator"}]}}});
        let push = json!({"push":{"channel":"chatrooms.1.v2","pub":{"data":{"event":"App\\Events\\ChatMessageEvent","data": ic.to_string()}}}});
        match olay_yorumla(&push) {
            Some(SohbetOlayi::Mesaj(m)) => {
                assert_eq!(m.kullanici, "ali");
                assert_eq!(m.renk, Some([255, 136, 0]));
                assert_eq!(m.rozetler, vec!["moderator"]);
                assert_eq!(m.parcalar.len(), 2);
            }
            o => panic!("beklenmeyen: {o:?}"),
        }
        let sil = json!({"push":{"pub":{"data":{"event":"App\\Events\\MessageDeletedEvent","data":"{\"message\":{\"id\":\"m1\"}}"}}}});
        assert!(matches!(olay_yorumla(&sil), Some(SohbetOlayi::Silindi(id)) if id == "m1"));
    }
}
