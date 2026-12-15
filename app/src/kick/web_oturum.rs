//! Kick HESABIYLA GİRİŞ (geliştirici uygulaması gerekmez) — resmî olmayan.
//!
//! İnceleme (REA, 4 Aralık 2026, kick.com web istemcisinin JS paketleri):
//! - Site, kullanıcının `session_token` çerezini `Authorization: Bearer <token>` olarak gönderiyor
//!   (istek sarmalayıcısı: Accept: application/json, Content-Type: application/json).
//! - Kullanıcı bilgisi: `GET kick.com/api/v1/user`.
//! - Sohbete mesaj: `POST kick.com/api/v2/messages/send/{chatroomId}`, gövde
//!   `{"content": "...", "type": "message", "message_ref": "<zaman damgası>"}`.
//!   Yanıtta `status.error` true ise gönderilmemiştir.
//! - Şifreyle giriş (`/mobile/login`, `web.kick.com/api/v1/user/identity/login`) Kasada bot korumasının
//!   listesinde (`KPSDK.configure`): bu uçlar tarayıcıda çalışan korumanın ürettiği belirteci istiyor.
//!   RustKicket bu korumayı AŞMAZ ve kullanıcının şifresini HİÇ almaz. Bu yüzden giriş, Kick'in gerçek giriş
//!   sayfasını açan ayrı pencerede (giriş yardımcısı, `yardimci.rs`) yapılır.
//!   Mesaj gönderme ucu Kasada listesinde DEĞİL.
//!
//! Anahtar yalnızca istek başlığında gider; günlüğe, ayar dosyasına ya da komut kanalına yazılmaz.

use crate::kick::resmi::Hata;
use crate::kick::resmi_olmayan::{json_iste, sunucu_adi, yanit_hatasi};
use crate::kick::uclar::uclar;
use serde_json::Value;

/// Oturum anahtarının sahibi
#[derive(Debug, Clone, PartialEq)]
pub struct WebKullanici {
    pub id: u64,
    pub ad: String,
}

/// Yanıttan kullanıcı kimliği ve adı (biçim farklarına dayanıklı)
pub fn kullanici_ayristir(v: &Value) -> Option<WebKullanici> {
    let kok = v.get("data").filter(|d| d.is_object()).unwrap_or(v);
    let id = ["/id", "/user_id", "/user/id"].iter().find_map(|p| kok.pointer(p).and_then(|x| x.as_u64()))?;
    let ad = ["/username", "/user/username", "/name", "/streamer_channel/slug"]
        .iter()
        .find_map(|p| kok.pointer(p).and_then(|x| x.as_str()))
        .unwrap_or_default()
        .to_string();
    (id > 0).then_some(WebKullanici { id, ad })
}

/// Anahtarı doğrula ve sahibini öğren
pub async fn kullanici(http: &reqwest::Client, anahtar: &str) -> Result<WebKullanici, Hata> {
    let u = uclar();
    let v = json_iste("kullanıcı bilgisi", u.basliklar(http.get(u.site_adresi(&u.kullanici, "", 0)).bearer_auth(anahtar))).await?;
    // Giriş yapılmamışsa bazı sürümler 200 + boş gövde döndürür
    kullanici_ayristir(&v).ok_or(Hata::Yetki(401))
}

/// Gönderim sonucu: Err(HTTP kodu ya da sunucu hata kodu; 0 = ağ hatası)
pub async fn mesaj_gonder(http: &reqwest::Client, anahtar: &str, oda: u64, metin: &str) -> Result<(), u16> {
    let u = uclar();
    let ref_no = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0).to_string();
    let govde = serde_json::json!({ "content": metin, "type": "message", "message_ref": ref_no });
    let y = u
        .basliklar(http.post(u.site_adresi(&u.mesaj_gonder, "", oda)).header("Accept", "application/json").bearer_auth(anahtar).json(&govde))
        .send()
        .await
        .map_err(|_| 0u16)?;
    let kod = y.status().as_u16();
    let sunucu = sunucu_adi(&y);
    let metin = y.text().await.unwrap_or_default();
    if let Some(h) = yanit_hatasi(kod, &sunucu, &metin) {
        tracing::warn!("sohbet mesajı (web oturumu) gönderilemedi: {h:?}");
        return Err(match h {
            Hata::Yetki(k) | Hata::Sunucu(k) => k,
            Hata::TooManyRequests => 429,
            Hata::Engellendi => 403,
            _ => kod,
        });
    }
    // 200 ama Kick reddettiyse (yavaş mod, takipçi modu, yasak…)
    if let Ok(v) = serde_json::from_str::<Value>(&metin) {
        if v.pointer("/status/error").and_then(|x| x.as_bool()) == Some(true) {
            let k = v.pointer("/status/code").and_then(|x| x.as_u64()).unwrap_or(400) as u16;
            tracing::warn!("Kick mesajı reddetti (kod {k})");
            return Err(if k == 200 { 400 } else { k });
        }
    }
    Ok(())
}

#[cfg(test)]
mod testler {
    use super::*;
    use serde_json::json;

    #[test]
    fn kullanici_bicimleri() {
        assert_eq!(kullanici_ayristir(&json!({"id": 5, "username": "Ornek"})), Some(WebKullanici { id: 5, ad: "Ornek".into() }));
        assert_eq!(kullanici_ayristir(&json!({"data": {"user": {"id": 7, "username": "a"}}})).map(|k| k.id), Some(7));
        assert_eq!(kullanici_ayristir(&json!({"message": "Unauthenticated."})), None);
        assert_eq!(kullanici_ayristir(&json!({"id": 0})), None);
    }
}
