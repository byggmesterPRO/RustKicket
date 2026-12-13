//! RESMÎ: Kick hesabıyla giriş (OAuth 2.1 Authorization Code + PKCE) ve sohbete mesaj gönderme.
//!
//! Seçenek A: kullanıcının kendi Kick geliştirici uygulaması (Client ID + Secret).
//! - Şifre uygulama tarafından asla görülmez; giriş Kick'in kendi sayfasında, tarayıcıda yapılır.
//! - Erişim token'ı yalnızca bellekte; yenileme token'ı Windows Kimlik Bilgisi Yöneticisi'nde.
//! - Token'lar günlüğe yazılmaz.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

pub const GERI_DONUS_PORTU: u16 = 53682;
const KAPSAMLAR: &str = "user:read chat:write";

fn id_taban() -> String {
    std::env::var("RUSTKICKET_TEST_ID").unwrap_or_else(|_| "https://id.kick.com".into())
}
fn api_taban() -> String {
    std::env::var("RUSTKICKET_TEST_API").unwrap_or_else(|_| "https://api.kick.com/public".into())
}

pub fn geri_donus_adresi() -> String {
    format!("http://localhost:{GERI_DONUS_PORTU}/callback")
}

#[derive(Debug, Clone)]
pub struct Oturum {
    pub erisim: String,
    pub yenileme: Option<String>,
    pub bitis: Instant,
    pub kullanici: String,
    /// Kick kullanıcı kimliği (takip listesi hesap başına bununla ayrılır; 0 = alınamadı)
    pub kullanici_id: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OauthHata {
    /// Kullanıcı vazgeçti veya Kick reddetti
    Reddedildi(String),
    ZamanAsimi,
    /// Client ID/Secret veya Redirect URL uyumsuz
    Yetki(u16),
    Port(String),
    Ag(String),
    Sunucu(u16),
}

/// İşletim sisteminin güvenli rastgele kaynağından n bayt. Kaynak hata verirse değer ÜRETİLMEZ: tahmin
/// edilebilir (sıfır dolu) bir PKCE doğrulayıcısı ya da `state` ile girişe devam edilmez, giriş iptal edilir.
fn rastgele_b64(n: usize) -> Result<String, OauthHata> {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).map_err(|e| {
        tracing::error!("güvenli rastgele değer üretilemedi, giriş iptal edildi: {e}");
        OauthHata::Reddedildi("rastgele".into())
    })?;
    Ok(URL_SAFE_NO_PAD.encode(b))
}

pub fn pkce() -> Result<(String, String), OauthHata> {
    let dogrulayici = rastgele_b64(32)?;
    let meydan = URL_SAFE_NO_PAD.encode(Sha256::digest(dogrulayici.as_bytes()));
    Ok((dogrulayici, meydan))
}

pub fn tarayicida_ac(url: &str) {
    #[cfg(windows)]
    let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    #[cfg(not(windows))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn sorgu(yol: &str, anahtar: &str) -> Option<String> {
    let u = reqwest::Url::parse(&format!("http://localhost{yol}")).ok()?;
    u.query_pairs().find(|(k, _)| k == anahtar).map(|(_, v)| v.into_owned())
}

/// Geri dönüş portunu dinlemeye başla. Önceki (iptal edilmiş) giriş denemesi portu henüz
/// bırakmamış olabilir; kısa süre tekrar denenir.
async fn dinleyici_ac() -> Result<(TcpListener, Option<TcpListener>), OauthHata> {
    let mut son_hata = String::new();
    for _ in 0..10 {
        match TcpListener::bind(("127.0.0.1", GERI_DONUS_PORTU)).await {
            Ok(v4) => return Ok((v4, TcpListener::bind(("::1", GERI_DONUS_PORTU)).await.ok())),
            Err(e) => son_hata = e.to_string(),
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    Err(OauthHata::Port(son_hata))
}

async fn geri_donusu_bekle(v4: TcpListener, v6: Option<TcpListener>, state: &str) -> Result<String, OauthHata> {
    let son = Instant::now() + Duration::from_secs(240);
    loop {
        let kalan = son.saturating_duration_since(Instant::now());
        let kabul = async {
            match &v6 {
                Some(l) => tokio::select! { a = v4.accept() => a, b = l.accept() => b },
                None => v4.accept().await,
            }
        };
        let (mut soket, _) = match tokio::time::timeout(kalan, kabul).await {
            Err(_) => return Err(OauthHata::ZamanAsimi),
            Ok(Err(e)) => return Err(OauthHata::Port(e.to_string())),
            Ok(Ok(s)) => s,
        };
        // Tarayıcılar boş "ön bağlantılar" açabilir: veri göndermeyen bağlantıda takılıp kalma
        let mut buf = vec![0u8; 8192];
        let n = match tokio::time::timeout(Duration::from_secs(3), soket.read(&mut buf)).await {
            Ok(Ok(n)) if n > 0 => n,
            _ => continue,
        };
        let istek = String::from_utf8_lossy(&buf[..n]);
        let yol = istek.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("/").to_string();
        if !yol.starts_with("/callback") {
            let _ = soket.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await;
            continue;
        }
        let sonuc = if let Some(h) = sorgu(&yol, "error") {
            Err(OauthHata::Reddedildi(h))
        } else if sorgu(&yol, "state").as_deref() != Some(state) {
            Err(OauthHata::Reddedildi("state".into()))
        } else {
            sorgu(&yol, "code").ok_or(OauthHata::Reddedildi("code yok".into()))
        };
        let (baslik, alt) = if sonuc.is_ok() {
            (crate::localization::m(crate::localization::M::OauthTamamBaslik), crate::localization::m(crate::localization::M::OauthTamamMetin))
        } else {
            (crate::localization::m(crate::localization::M::OauthHataBaslik), crate::localization::m(crate::localization::M::OauthHataMetin))
        };
        let html = format!(
            "<!doctype html><html><meta charset=\"utf-8\"><title>RustKicket</title>\
<body style=\"margin:0;height:100vh;display:grid;place-items:center;background:#0b0d0f;color:#eef0f2;font-family:system-ui,sans-serif\">\
<div style=\"text-align:center\"><div style=\"font-size:28px;font-weight:700\">Rust<span style=\"color:#53fc18\">Kick</span></div>\
<h2>{baslik}</h2><p style=\"color:#8b939c\">{alt}</p></div></body></html>"
        );
        let yanit = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}", html.len());
        let _ = soket.write_all(yanit.as_bytes()).await;
        return sonuc;
    }
}

async fn token_iste(http: &reqwest::Client, form: &[(&str, &str)]) -> Result<Value, OauthHata> {
    let y = http.post(format!("{}/oauth/token", id_taban())).form(form).send().await.map_err(|e| OauthHata::Ag(e.without_url().to_string()))?;
    let kod = y.status().as_u16();
    let v: Value = y.json().await.unwrap_or(Value::Null);
    if !(200..300).contains(&kod) {
        return Err(if matches!(kod, 400 | 401 | 403) { OauthHata::Yetki(kod) } else { OauthHata::Sunucu(kod) });
    }
    Ok(v)
}

async fn oturum_kur(http: &reqwest::Client, v: Value, eski_yenileme: Option<String>) -> Result<Oturum, OauthHata> {
    let erisim = v.get("access_token").and_then(|x| x.as_str()).ok_or(OauthHata::Sunucu(200))?.to_string();
    let yenileme = v.get("refresh_token").and_then(|x| x.as_str()).map(String::from).or(eski_yenileme);
    let sure = v.get("expires_in").and_then(|x| x.as_u64()).unwrap_or(3600);
    let (kullanici, kullanici_id) = kullanici_bilgisi(http, &erisim).await.unwrap_or_default();
    if kullanici_id == 0 {
        tracing::warn!("oturum açıldı ama kullanıcı kimliği alınamadı");
    }
    Ok(Oturum { erisim, yenileme, bitis: Instant::now() + Duration::from_secs(sure.saturating_sub(120).max(60)), kullanici, kullanici_id })
}

/// Token sahibinin adı ve kimliği (GET /public/v1/users, kimlik verilmeden = yetkili kullanıcı)
async fn kullanici_bilgisi(http: &reqwest::Client, erisim: &str) -> Option<(String, u64)> {
    let v: Value = http.get(format!("{}/v1/users", api_taban())).bearer_auth(erisim).send().await.ok()?.json().await.ok()?;
    let ad = v.pointer("/data/0/name").and_then(|x| x.as_str()).map(String::from)?;
    let id = v.pointer("/data/0/user_id").and_then(|x| x.as_u64()).unwrap_or(0);
    Some((ad, id))
}

/// Tarayıcıda giriş: kullanıcı Kick sayfasında izin verene kadar bekler (en fazla 4 dk).
pub async fn giris(http: &reqwest::Client, client_id: &str, secret: &str) -> Result<Oturum, OauthHata> {
    let (dogrulayici, meydan) = pkce()?;
    let state = rastgele_b64(16)?;
    let mut url = reqwest::Url::parse(&format!("{}/oauth/authorize", id_taban())).expect("geçerli adres");
    url.query_pairs_mut()
        .append_pair("response_type", "code")
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", &geri_donus_adresi())
        .append_pair("scope", KAPSAMLAR)
        .append_pair("code_challenge", &meydan)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", &state);
    // Önce dinlemeye başla, sonra tarayıcıyı aç (yarış durumu olmasın)
    let (v4, v6) = dinleyici_ac().await?;
    tarayicida_ac(url.as_str());
    let kod = geri_donusu_bekle(v4, v6, &state).await?;
    let adres = geri_donus_adresi();
    let v = token_iste(
        http,
        &[
            ("grant_type", "authorization_code"),
            ("client_id", client_id),
            ("client_secret", secret),
            ("redirect_uri", adres.as_str()),
            ("code_verifier", dogrulayici.as_str()),
            ("code", kod.as_str()),
        ],
    )
    .await?;
    oturum_kur(http, v, None).await
}

pub async fn yenile(http: &reqwest::Client, client_id: &str, secret: &str, yenileme: &str) -> Result<Oturum, OauthHata> {
    let v = token_iste(
        http,
        &[("grant_type", "refresh_token"), ("client_id", client_id), ("client_secret", secret), ("refresh_token", yenileme)],
    )
    .await?;
    oturum_kur(http, v, Some(yenileme.to_string())).await
}

pub async fn iptal(http: &reqwest::Client, token: &str, tur: &str) {
    let _ = http
        .post(format!("{}/oauth/revoke", id_taban()))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .query(&[("token", token), ("token_hint_type", tur)])
        .send()
        .await;
}

/// Sohbete mesaj gönder. Ok(()) veya HTTP durum kodu.
pub async fn mesaj_gonder(http: &reqwest::Client, erisim: &str, yayinci_id: u64, metin: &str) -> Result<(), u16> {
    let y = http
        .post(format!("{}/v1/chat", api_taban()))
        .bearer_auth(erisim)
        .json(&json!({ "type": "user", "content": metin, "broadcaster_user_id": yayinci_id }))
        .send()
        .await
        .map_err(|_| 0u16)?;
    let kod = y.status().as_u16();
    let v: Value = y.json().await.unwrap_or(Value::Null);
    if (200..300).contains(&kod) && v.pointer("/data/is_sent").and_then(|x| x.as_bool()).unwrap_or(true) {
        Ok(())
    } else {
        Err(kod)
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    #[test]
    fn pkce_rfc7636() {
        let d = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(URL_SAFE_NO_PAD.encode(Sha256::digest(d.as_bytes())), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        let (d2, m2) = pkce().unwrap();
        assert_eq!((d2.len(), m2.len()), (43, 43));
        // Her çağrıda farklı ve sıfır dolu değil (rastgele kaynak gerçekten kullanılıyor)
        let (d3, _) = pkce().unwrap();
        assert_ne!(d2, d3);
        assert_ne!(d2, URL_SAFE_NO_PAD.encode([0u8; 32]));
    }
    #[test]
    fn sorgu_okuma() {
        assert_eq!(sorgu("/callback?code=a%2Bb&state=x", "code").as_deref(), Some("a+b"));
    }
}
