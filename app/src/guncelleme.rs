//! Uygulama içi güncelleme: GitHub Releases'teki son sürümü denetler; istenirse Windows paketini indirir, SHA-256
//! ile doğrular ve uygulama kapandıktan sonra kurulu klasörü yeniler.
//!
//! Akış
//! 1. Denetim: `api.github.com/repos/<depo>/releases/latest` (taslak ve ön sürümler bu uçta dönmez). Etiket `vX.Y.Z`,
//!    çalışan sürüm `CARGO_PKG_VERSION` ile SemVer kurallarına göre karşılaştırılır.
//! 2. İndirme: `RustKicket-X.Y.Z-windows-x64.zip` `%LOCALAPPDATA%\RustKicket\guncelleme` klasörüne iner. GitHub'ın
//!    verdiği SHA-256 (varlığın `digest` alanı ya da yanındaki `.sha256` dosyası) tutmazsa dosya silinir; özet yoksa
//!    paket hiç kurulmaz. Zip, Windows'un kendi `tar.exe`'siyle açılır.
//! 3. Kurulum: kullanıcı "Yeniden başlat"a basınca uygulama temiz kapanır, çıkışta (`bekleyeni_baslat`) YENİ sürümün
//!    exe'si `--guncelleme-uygula <pid> <klasör>` ile çalışır. Eski süreç bitince dosyaları kurulu klasöre kopyalar
//!    (değişen her dosyanın eskisi `.eski` adıyla tutulur, bir adım başarısız olursa hepsi geri alınır) ve uygulamayı
//!    yeniden açar. Kullanıcının kurulu klasöre koyduğu diğer dosyalar (ör. eski sürümlerin giriş penceresi verisi
//!    `rustkicket-giris.exe.WebView2`) olduğu gibi kalır.
//!
//! Paket düzeni: kökte `rustkicket.exe` ve kitaplıklar; giriş yardımcısı `lib\rustkicket-giris.exe` (0.1.0'da kökteydi;
//! 0.1.0'ın indiricisi kökte arar, o yüzden 0.1.0'dan sonraki sürüme bir kez elle geçilir).
//!
//! SÖZLEŞME: `--guncelleme-uygula <pid> <klasör>` eski sürümler tarafından çağrılır; anlamı DEĞİŞTİRİLMEZ.
//! Gizlilik: istekte yalnızca uygulamanın standart HTTP kimliği gider; çerez, hesap ya da cihaz bilgisi gönderilmez.
//! Otomatik denetim Ayarlar → Hakkında'dan kapatılabilir.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

/// Projenin GitHub deposu (Hakkında → bağlantılar; yalnızca tıklanınca kullanıcının tarayıcısında açılır)
pub const DEPO_SAYFASI: &str = "https://github.com/nightbluees/RustKicket";
/// Sürümlerin listelendiği sayfa (paket indirilemiyorsa kullanıcı buraya yönlendirilir)
pub const SURUMLER_SAYFASI: &str = "https://github.com/nightbluees/RustKicket/releases";
const SON_SURUM_API: &str = "https://api.github.com/repos/nightbluees/RustKicket/releases/latest";
/// API istek sınırına takılınca: bu sayfa son sürümün etiket sayfasına yönlenir
const SON_SURUM_SAYFASI: &str = "https://github.com/nightbluees/RustKicket/releases/latest";
/// İndirme ve sayfa adresleri yalnızca bu öneklerle kabul edilir (yanıttaki başka bir adrese gidilmez)
const INDIRME_ONEKI: &str = "https://github.com/nightbluees/RustKicket/releases/download/";
const SAYFA_ONEKI: &str = "https://github.com/nightbluees/RustKicket/releases/tag/";
/// Otomatik denetim en sık bu aralıkla yapılır
pub const OTOMATIK_ARALIK_SN: u64 = 24 * 60 * 60;
const UYGULA_BAYRAGI: &str = "--guncelleme-uygula";
/// Sürüm notlarından gösterilecek en fazla karakter
const NOT_SINIRI: usize = 8000;

// ------------------------------------------------------------------ Sürüm (SemVer 2.0)

/// `BÜYÜK.KÜÇÜK.YAMA[-ön.sürüm][+derleme]`. Derleme bilgisi sıralamaya girmez.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surum {
    pub buyuk: u64,
    pub kucuk: u64,
    pub yama: u64,
    /// Ön sürüm tanımlayıcıları (ör. `rc.1` → ["rc", "1"]); boş = kararlı sürüm
    pub on: Vec<String>,
}

impl Surum {
    /// "v1.2.3", "1.2.3-rc.1" … Geçersizse None.
    pub fn ayristir(metin: &str) -> Option<Surum> {
        let s = metin.trim();
        let s = s.strip_prefix(['v', 'V']).unwrap_or(s);
        let s = s.split('+').next()?;
        let (cekirdek, on) = match s.split_once('-') {
            Some((c, o)) => (c, Some(o)),
            None => (s, None),
        };
        let sayi = |x: Option<&str>| -> Option<u64> {
            let x = x?;
            let gecerli = !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()) && !(x.len() > 1 && x.starts_with('0'));
            gecerli.then(|| x.parse().ok()).flatten()
        };
        let mut p = cekirdek.split('.');
        let (buyuk, kucuk, yama) = (sayi(p.next())?, sayi(p.next())?, sayi(p.next())?);
        if p.next().is_some() {
            return None;
        }
        let on = match on {
            None => Vec::new(),
            Some(o) => {
                let v: Vec<String> = o.split('.').map(str::to_string).collect();
                if v.iter().any(|x| x.is_empty() || !x.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')) {
                    return None;
                }
                v
            }
        };
        Some(Surum { buyuk, kucuk, yama, on })
    }

    /// Çalışan uygulamanın sürümü (Cargo.toml)
    pub fn calisan() -> Surum {
        Surum::ayristir(env!("CARGO_PKG_VERSION")).expect("Cargo.toml sürümü SemVer değil")
    }
}

impl Ord for Surum {
    fn cmp(&self, o: &Self) -> Ordering {
        (self.buyuk, self.kucuk, self.yama).cmp(&(o.buyuk, o.kucuk, o.yama)).then_with(|| on_karsilastir(&self.on, &o.on))
    }
}

impl PartialOrd for Surum {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

/// SemVer §11: ön sürüm, kararlıdan küçüktür; tanımlayıcılar sırayla, sayısallar sayı olarak karşılaştırılır
fn on_karsilastir(a: &[String], b: &[String]) -> Ordering {
    match (a.is_empty(), b.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        _ => {
            for (x, y) in a.iter().zip(b) {
                let o = match (x.parse::<u64>(), y.parse::<u64>()) {
                    (Ok(m), Ok(n)) => m.cmp(&n),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    _ => x.cmp(y),
                };
                if o != Ordering::Equal {
                    return o;
                }
            }
            a.len().cmp(&b.len())
        }
    }
}

impl fmt::Display for Surum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.buyuk, self.kucuk, self.yama)?;
        if !self.on.is_empty() {
            write!(f, "-{}", self.on.join("."))?;
        }
        Ok(())
    }
}

// ------------------------------------------------------------------ GitHub yanıtı

#[derive(Clone, Debug, PartialEq)]
pub struct YeniSurum {
    pub surum: Surum,
    /// Sürümün GitHub sayfası
    pub sayfa: String,
    /// Sürüm notları (Markdown, kısaltılmış)
    pub notlar: String,
    /// Windows paketi (yoksa yalnızca sayfa açılabilir)
    pub paket: Option<Paket>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Paket {
    pub adres: String,
    pub boyut: u64,
    /// GitHub'ın verdiği SHA-256 (küçük harf onaltılık)
    pub sha256: Option<String>,
    /// Özet yoksa yanındaki `.sha256` dosyasının adresi
    pub sha256_adresi: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hata {
    /// Bağlantı kurulamadı / zaman aşımı
    Ag,
    /// GitHub beklenmeyen bir durum kodu verdi (403/429: istek sınırı)
    Sunucu(u16),
    /// Yanıt ya da sürüm etiketi anlaşılamadı
    Bozuk,
    /// Bu sürüm için Windows paketi yok
    PaketYok,
    /// SHA-256 tutmadı ya da hiç verilmedi
    Dogrulama,
    /// Dosya yazılamadı, zip açılamadı …
    Kurulum(String),
}

#[derive(Deserialize)]
struct SurumYaniti {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Varlik>,
}

#[derive(Deserialize)]
struct Varlik {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
    /// "sha256:<64 onaltılık>" (GitHub her varlık için hesaplar)
    #[serde(default)]
    digest: Option<String>,
}

/// Paket dosyasının adı (`araclar/derle.ps1` ile aynı)
pub fn paket_adi(s: &Surum) -> String {
    format!("RustKicket-{s}-windows-x64.zip")
}

fn sha256_ayikla(metin: &str) -> Option<String> {
    let s = metin.trim();
    let s = s.strip_prefix("sha256:").unwrap_or(s);
    let ilk = s.split_whitespace().next()?;
    (ilk.len() == 64 && ilk.bytes().all(|b| b.is_ascii_hexdigit())).then(|| ilk.to_ascii_lowercase())
}

/// `releases/latest` yanıtı → çalışandan yeniyse bilgisi. Saf fonksiyon (testlerde ağsız denenir).
pub fn yaniti_coz(json: &str, calisan: &Surum) -> Result<Option<YeniSurum>, Hata> {
    let y: SurumYaniti = serde_json::from_str(json).map_err(|_| Hata::Bozuk)?;
    if y.draft || y.prerelease {
        return Ok(None);
    }
    let surum = Surum::ayristir(&y.tag_name).ok_or(Hata::Bozuk)?;
    if surum <= *calisan {
        return Ok(None);
    }
    let ad = paket_adi(&surum);
    let paket = y.assets.iter().find(|v| v.name == ad && v.browser_download_url.starts_with(INDIRME_ONEKI)).map(|v| Paket {
        adres: v.browser_download_url.clone(),
        boyut: v.size,
        sha256: v.digest.as_deref().and_then(sha256_ayikla),
        sha256_adresi: y
            .assets
            .iter()
            .find(|o| o.name == format!("{ad}.sha256") && o.browser_download_url.starts_with(INDIRME_ONEKI))
            .map(|o| o.browser_download_url.clone()),
    });
    let sayfa = if y.html_url.starts_with(SAYFA_ONEKI) { y.html_url } else { SURUMLER_SAYFASI.to_string() };
    let mut notlar = y.body.unwrap_or_default().replace("\r\n", "\n");
    // İş akışının eklediği kurulum/özet bilgisi ("---" ayracından sonrası) uygulamada gösterilmez
    if let Some(i) = notlar.find("\n---\n") {
        notlar.truncate(i);
    }
    if notlar.len() > NOT_SINIRI {
        let mut son = NOT_SINIRI;
        while !notlar.is_char_boundary(son) {
            son -= 1;
        }
        notlar.truncate(son);
        notlar.push('…');
    }
    Ok(Some(YeniSurum { surum, sayfa, notlar: notlar.trim().to_string(), paket }))
}

async fn son_surumu_al(http: &reqwest::Client) -> Result<Option<YeniSurum>, Hata> {
    let yanit = http
        .get(SON_SURUM_API)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .send()
        .await
        .map_err(|_| Hata::Ag)?;
    let kod = yanit.status().as_u16();
    // Henüz hiç sürüm yayımlanmamış
    if kod == 404 {
        return Ok(None);
    }
    // İstek sınırı (GitHub API'si IP başına saatte 60 istek verir; aynı IP'yi paylaşan bağlantılarda çabuk dolar)
    if kod == 403 || kod == 429 {
        tracing::info!("güncelleme denetimi: GitHub API sınırı ({kod}), sürüm sayfasından denetleniyor");
        return api_siz_al(http).await;
    }
    if !yanit.status().is_success() {
        return Err(Hata::Sunucu(kod));
    }
    let metin = yanit.text().await.map_err(|_| Hata::Ag)?;
    yaniti_coz(&metin, &Surum::calisan())
}

/// API'siz yol: `releases/latest` sayfası son sürümün `releases/tag/vX.Y.Z` adresine yönlenir. Paket ve yanındaki
/// `.sha256` dosyası bilinen adlarıyla indirilir (özet yine zorunlu). Sürüm notları bu yolda gelmez.
async fn api_siz_al(http: &reqwest::Client) -> Result<Option<YeniSurum>, Hata> {
    let yanit = http.get(SON_SURUM_SAYFASI).send().await.map_err(|_| Hata::Ag)?;
    if !yanit.status().is_success() {
        return Err(Hata::Sunucu(yanit.status().as_u16()));
    }
    yonlendirmeyi_coz(yanit.url().as_str(), &Surum::calisan())
}

/// `releases/latest` sayfasının yönlendiği adres → çalışandan yeniyse bilgisi. Saf fonksiyon (testlerde ağsız denenir).
pub fn yonlendirmeyi_coz(adres: &str, calisan: &Surum) -> Result<Option<YeniSurum>, Hata> {
    // Hiç sürüm yoksa `releases` sayfasında kalınır
    let Some(kalan) = adres.strip_prefix(SAYFA_ONEKI) else { return Ok(None) };
    let etiket = kalan.split(['?', '#', '/']).next().unwrap_or_default();
    let surum = Surum::ayristir(etiket).ok_or(Hata::Bozuk)?;
    // Adrese yalnızca "vX.Y.Z[-ön]" biçimindeki etiket girer
    if etiket != format!("v{surum}") {
        return Err(Hata::Bozuk);
    }
    if !surum.on.is_empty() || surum <= *calisan {
        return Ok(None);
    }
    let adres = format!("{INDIRME_ONEKI}{etiket}/{}", paket_adi(&surum));
    Ok(Some(YeniSurum {
        sayfa: format!("{SAYFA_ONEKI}{etiket}"),
        notlar: String::new(),
        paket: Some(Paket { sha256_adresi: Some(format!("{adres}.sha256")), adres, boyut: 0, sha256: None }),
        surum,
    }))
}

// ------------------------------------------------------------------ İndirme ve açma

/// İndirme/açma klasörü: `%LOCALAPPDATA%\RustKicket\guncelleme`
fn calisma_klasoru() -> PathBuf {
    let taban = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    taban.join("RustKicket").join("guncelleme")
}

fn io_hata(e: impl fmt::Display) -> Hata {
    Hata::Kurulum(e.to_string())
}

/// Paketi indir, doğrula ve aç; açılan sürümün klasörünü döndürür. `ilerleme(alinan, toplam)`
async fn indir_ve_ac(http: &reqwest::Client, yeni: &YeniSurum, ilerleme: impl Fn(u64, u64)) -> Result<PathBuf, Hata> {
    let paket = yeni.paket.as_ref().ok_or(Hata::PaketYok)?;
    let beklenen = match (&paket.sha256, &paket.sha256_adresi) {
        (Some(h), _) => h.clone(),
        (None, Some(adres)) => {
            let r = http.get(adres).send().await.map_err(|_| Hata::Ag)?;
            if !r.status().is_success() {
                return Err(Hata::Sunucu(r.status().as_u16()));
            }
            sha256_ayikla(&r.text().await.map_err(|_| Hata::Ag)?).ok_or(Hata::Dogrulama)?
        }
        // Özetsiz paket kurulmaz
        (None, None) => return Err(Hata::Dogrulama),
    };
    let klasor = calisma_klasoru();
    if klasor.exists() {
        std::fs::remove_dir_all(&klasor).map_err(io_hata)?;
    }
    std::fs::create_dir_all(&klasor).map_err(io_hata)?;
    let zip = klasor.join(paket_adi(&yeni.surum));

    let mut yanit = http.get(&paket.adres).timeout(Duration::from_secs(30 * 60)).send().await.map_err(|_| Hata::Ag)?;
    if !yanit.status().is_success() {
        return Err(Hata::Sunucu(yanit.status().as_u16()));
    }
    let toplam = yanit.content_length().unwrap_or(paket.boyut);
    let mut dosya = std::fs::File::create(&zip).map_err(io_hata)?;
    let mut ozet = Sha256::new();
    let mut alinan = 0u64;
    while let Some(parca) = yanit.chunk().await.map_err(|_| Hata::Ag)? {
        std::io::Write::write_all(&mut dosya, &parca).map_err(io_hata)?;
        ozet.update(&parca);
        alinan += parca.len() as u64;
        ilerleme(alinan, toplam);
    }
    drop(dosya);
    let bulunan: String = ozet.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if bulunan != beklenen {
        let _ = std::fs::remove_file(&zip);
        tracing::warn!("güncelleme paketinin SHA-256 özeti tutmadı; paket silindi");
        return Err(Hata::Dogrulama);
    }
    tracing::info!("güncelleme paketi indirildi ve doğrulandı ({alinan} bayt)");

    let acik = klasor.join("acik");
    let (z, a) = (zip.clone(), acik.clone());
    tokio::task::spawn_blocking(move || zip_ac(&z, &a)).await.map_err(io_hata)??;
    let _ = std::fs::remove_file(&zip);
    // Zip'te tek üst klasör var (RustKicket-X.Y.Z-windows-x64)
    let surum_klasoru = std::fs::read_dir(&acik)
        .map_err(io_hata)?
        .flatten()
        .map(|g| g.path())
        .find(|p| p.join("rustkicket.exe").is_file() && p.join("lib").join("rustkicket-giris.exe").is_file())
        .ok_or_else(|| Hata::Kurulum("pakette rustkicket.exe bulunamadı".into()))?;
    Ok(surum_klasoru)
}

/// Windows'un kendi tar.exe'si (bsdtar) zip açar; mutlak ve `..` içeren yolları reddeder
fn zip_ac(zip: &Path, hedef: &Path) -> Result<(), Hata> {
    std::fs::create_dir_all(hedef).map_err(io_hata)?;
    let tar = std::env::var_os("SystemRoot").map(|r| PathBuf::from(r).join("System32").join("tar.exe")).unwrap_or_else(|| PathBuf::from("tar"));
    let mut komut = std::process::Command::new(tar);
    komut.arg("-xf").arg(zip).arg("-C").arg(hedef);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        komut.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let cikti = komut.output().map_err(io_hata)?;
    if !cikti.status.success() {
        return Err(Hata::Kurulum(format!("zip açılamadı: {}", String::from_utf8_lossy(&cikti.stderr).trim())));
    }
    Ok(())
}

// ------------------------------------------------------------------ Kurulum

/// Bu kopya kendini güncelleyebilir mi: paketten kurulmuş (yanında GStreamer eklentileri ve giriş yardımcısı var)
/// ve klasöre yazılabiliyor. Geliştirme derlemesi (`target\…`) ya da yazma izni olmayan klasör → None.
pub fn kurulum_klasoru() -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    let klasor = std::env::current_exe().ok()?.parent()?.to_path_buf();
    if !klasor.join("lib").join("gstreamer-1.0").is_dir() || !klasor.join("lib").join("rustkicket-giris.exe").is_file() {
        return None;
    }
    if klasor.starts_with(calisma_klasoru()) {
        return None;
    }
    let deneme = klasor.join(".rustkicket-yazma-denemesi");
    std::fs::write(&deneme, b"").ok()?;
    let _ = std::fs::remove_file(&deneme);
    Some(klasor)
}

/// Uygulama kapanınca çalıştırılacak kurulum (yeni exe, hedef klasör)
static BEKLEYEN: std::sync::Mutex<Option<(PathBuf, PathBuf)>> = std::sync::Mutex::new(None);

/// Kapanışta `surum_klasoru`ndaki yeni sürüm `hedef` klasörüne kurulsun
pub fn kurulumu_planla(surum_klasoru: &Path, hedef: &Path) {
    if let Ok(mut b) = BEKLEYEN.lock() {
        *b = Some((surum_klasoru.join("rustkicket.exe"), hedef.to_path_buf()));
    }
}

/// `main` en sonda çağırır: planlanmış kurulum varsa yeni sürümün kurucusunu başlatır (bu süreci bekler)
pub fn bekleyeni_baslat() {
    let Some((exe, hedef)) = BEKLEYEN.lock().ok().and_then(|mut b| b.take()) else { return };
    let mut komut = std::process::Command::new(&exe);
    komut.arg(UYGULA_BAYRAGI).arg(std::process::id().to_string()).arg(&hedef);
    if let Some(k) = exe.parent() {
        komut.current_dir(k);
    }
    match komut.spawn() {
        Ok(_) => tracing::info!("güncelleme kurucusu başlatıldı"),
        Err(e) => tracing::error!("güncelleme kurucusu başlatılamadı: {e}"),
    }
}

/// `rustkicket.exe --guncelleme-uygula <pid> <klasör>` ile açıldıysa kurulumu yapar ve çıkış kodunu döndürür.
/// Normal açılışta None (uygulama her zamanki gibi başlar).
pub fn uygulama_kipi() -> Option<i32> {
    let a: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if a.get(1).and_then(|s| s.to_str()) != Some(UYGULA_BAYRAGI) {
        return None;
    }
    let (Some(pid), Some(hedef)) = (a.get(2).and_then(|p| p.to_str()?.parse::<u32>().ok()), a.get(3)) else {
        tracing::error!("güncelleme kurucusu: eksik bağımsız değişken");
        return Some(2);
    };
    let hedef = PathBuf::from(hedef);
    Some(match uygula(pid, &hedef) {
        Ok(()) => {
            tracing::info!("güncelleme kuruldu: {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Err(e) => {
            tracing::error!("güncelleme kurulamadı, eski sürüm korundu: {e}");
            1
        }
    })
}

fn uygula(pid: u32, hedef: &Path) -> std::io::Result<()> {
    sureci_bekle(pid, Duration::from_secs(60));
    let exe = std::env::current_exe()?;
    let kaynak = exe.parent().ok_or_else(|| std::io::Error::other("kaynak klasör yok"))?.to_path_buf();
    if !hedef.join("rustkicket.exe").is_file() {
        return Err(std::io::Error::other("hedef klasörde rustkicket.exe yok"));
    }
    if std::fs::canonicalize(&kaynak)? == std::fs::canonicalize(hedef)? {
        return Err(std::io::Error::other("kaynak ve hedef aynı klasör"));
    }
    let sonuc = dosyalari_degistir(&kaynak, hedef);
    // Başarılıysa yeni, geri alındıysa eski sürüm açılır
    let _ = std::process::Command::new(hedef.join("rustkicket.exe")).current_dir(hedef).spawn();
    sonuc
}

#[cfg(windows)]
fn sureci_bekle(pid: u32, sure: Duration) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE};
    // SAFETY: tutamaç yalnızca bu blokta kullanılır ve kapatılır; süreç yoksa OpenProcess boş döner
    unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if h.is_null() {
            return;
        }
        WaitForSingleObject(h, sure.as_millis().min(u32::MAX as u128) as u32);
        CloseHandle(h);
    }
}

#[cfg(not(windows))]
fn sureci_bekle(_pid: u32, _sure: Duration) {
    std::thread::sleep(Duration::from_secs(2));
}

/// Kurulu klasörde güncellemenin yönettiği dosyalar: kökteki exe/dll/metin dosyaları ile `lib\` ve `lisanslar\`.
/// Başka her şey (giriş penceresinin verisi, kullanıcının koyduğu dosyalar) dokunulmadan kalır.
fn yonetilen_dosyalar(klasor: &Path) -> std::io::Result<Vec<PathBuf>> {
    fn gez(kok: &Path, alt: &Path, sonuc: &mut Vec<PathBuf>) -> std::io::Result<()> {
        for g in std::fs::read_dir(kok.join(alt))? {
            let g = g?;
            let goreli = alt.join(g.file_name());
            if g.file_type()?.is_dir() {
                gez(kok, &goreli, sonuc)?;
            } else if !goreli.to_string_lossy().ends_with(".eski") {
                sonuc.push(goreli);
            }
        }
        Ok(())
    }
    let mut v = Vec::new();
    for g in std::fs::read_dir(klasor)? {
        let g = g?;
        let ad = PathBuf::from(g.file_name());
        let tur = g.file_type()?;
        if tur.is_dir() {
            if ad == Path::new("lib") || ad == Path::new("lisanslar") {
                gez(klasor, &ad, &mut v)?;
            }
        } else {
            let k = ad.to_string_lossy().to_ascii_lowercase();
            if [".exe", ".dll", ".txt"].iter().any(|e| k.ends_with(e)) {
                v.push(ad);
            }
        }
    }
    Ok(v)
}

fn eski_adi(yol: &Path) -> PathBuf {
    let mut ad = yol.as_os_str().to_owned();
    ad.push(".eski");
    PathBuf::from(ad)
}

/// Dosya kısa süre kilitli olabilir (kapanan süreç, virüs tarayıcı): birkaç kez dene
fn tekrarla(mut is: impl FnMut() -> std::io::Result<()>) -> std::io::Result<()> {
    let mut son = None;
    for _ in 0..20 {
        match is() {
            Ok(()) => return Ok(()),
            Err(e) => son = Some(e),
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Err(son.unwrap_or_else(|| std::io::Error::other("bilinmeyen hata")))
}

/// Yeni paketi hedefe uygula. Her değişen/kalkan dosyanın eskisi `.eski` olur; hata olursa hepsi geri alınır.
fn dosyalari_degistir(kaynak: &Path, hedef: &Path) -> std::io::Result<()> {
    let yeni = yonetilen_dosyalar(kaynak)?;
    let yeni_kume: std::collections::HashSet<String> = yeni.iter().map(|p| p.to_string_lossy().to_lowercase()).collect();
    let fazla: Vec<PathBuf> = yonetilen_dosyalar(hedef)?.into_iter().filter(|p| !yeni_kume.contains(&p.to_string_lossy().to_lowercase())).collect();
    // (hedefteki yol, eskisinin yedeği)
    let mut yapilan: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let mut adim = || -> std::io::Result<()> {
        for g in &yeni {
            let h = hedef.join(g);
            let yedek = if h.exists() {
                let y = eski_adi(&h);
                let _ = std::fs::remove_file(&y);
                tekrarla(|| std::fs::rename(&h, &y))?;
                Some(y)
            } else {
                None
            };
            yapilan.push((h.clone(), yedek));
            if let Some(ust) = h.parent() {
                std::fs::create_dir_all(ust)?;
            }
            tekrarla(|| std::fs::copy(kaynak.join(g), &h).map(|_| ()))?;
        }
        // Yeni pakette olmayan eski kitaplıklar (ör. sürümü değişen bir DLL) kaldırılır
        for g in &fazla {
            let h = hedef.join(g);
            let y = eski_adi(&h);
            let _ = std::fs::remove_file(&y);
            tekrarla(|| std::fs::rename(&h, &y))?;
            yapilan.push((h, Some(y)));
        }
        Ok(())
    };
    match adim() {
        Ok(()) => {
            for (_, y) in &yapilan {
                if let Some(y) = y {
                    let _ = std::fs::remove_file(y);
                }
            }
            Ok(())
        }
        Err(e) => {
            for (h, y) in yapilan.iter().rev() {
                let _ = std::fs::remove_file(h);
                if let Some(y) = y {
                    let _ = std::fs::rename(y, h);
                }
            }
            Err(e)
        }
    }
}

/// Açılışta (arka planda): önceki güncellemenin indirme klasörünü ve silinemeyen `.eski` dosyalarını temizle
pub fn artiklari_temizle() {
    let _ = std::thread::Builder::new().name("guncelleme-temizlik".into()).spawn(|| {
        // Kurucu süreç kapanırken klasör birkaç saniye kilitli kalabilir
        std::thread::sleep(Duration::from_secs(10));
        let k = calisma_klasoru();
        if k.exists() {
            if let Err(e) = std::fs::remove_dir_all(&k) {
                tracing::debug!("güncelleme klasörü silinemedi (sonraki açılışta denenecek): {e}");
            }
        }
        let Some(kurulu) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) else { return };
        fn gez(k: &Path, derinlik: u8) {
            let Ok(ic) = std::fs::read_dir(k) else { return };
            for g in ic.flatten() {
                let p = g.path();
                if p.is_dir() {
                    let ad = g.file_name();
                    if derinlik == 0 && ad != "lib" && ad != "lisanslar" {
                        continue;
                    }
                    gez(&p, derinlik + 1);
                } else if p.to_string_lossy().ends_with(".eski") {
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
        gez(&kurulu, 0);
    });
}

// ------------------------------------------------------------------ Arayüz durumu

#[derive(Clone, Debug, PartialEq)]
pub enum Durum {
    Bos,
    Denetleniyor,
    /// Son denetimde daha yeni sürüm yoktu
    Guncel,
    Yeni(YeniSurum),
    Indiriliyor {
        yeni: YeniSurum,
        alinan: u64,
        toplam: u64,
    },
    /// İndirildi, doğrulandı, açıldı: yeniden başlatınca kurulur
    Hazir {
        yeni: YeniSurum,
        klasor: PathBuf,
    },
    Hata(Hata),
}

enum Ileti {
    Denetlendi { elle: bool, sonuc: Result<Option<YeniSurum>, Hata> },
    Ilerleme { alinan: u64, toplam: u64 },
    Indirildi(Result<PathBuf, Hata>),
}

/// `isle` sonucu: uygulamanın yapması gerekenler
#[derive(Default)]
pub struct IsleSonucu {
    /// Denetim GitHub'dan yanıt aldı (otomatik denetimin zamanı kaydedilir)
    pub denetim_basarili: bool,
}

pub struct Guncelleyici {
    pub durum: Durum,
    /// Kendini güncelleyebiliyorsa kurulu klasör (`kurulum_klasoru`)
    pub kurulum: Option<PathBuf>,
    /// Otomatik denetim yeni sürüm buldu: sağ altta bildirim kartı
    pub kart: bool,
    /// Bu oturumda otomatik denetim yapıldı (ya da gerekmedi)
    pub otomatik_yapildi: bool,
    gonder: mpsc::Sender<Ileti>,
    al: mpsc::Receiver<Ileti>,
}

impl Default for Guncelleyici {
    fn default() -> Self {
        let (gonder, al) = mpsc::channel();
        Guncelleyici { durum: Durum::Bos, kurulum: kurulum_klasoru(), kart: false, otomatik_yapildi: false, gonder, al }
    }
}

impl Guncelleyici {
    pub fn mesgul(&self) -> bool {
        matches!(self.durum, Durum::Denetleniyor | Durum::Indiriliyor { .. })
    }

    /// GitHub'a son sürümü sor. Ağ işçisi henüz hazır değilse false (sonra yeniden denenir).
    pub fn denetle(&mut self, ctx: &eframe::egui::Context, elle: bool) -> bool {
        if self.mesgul() || matches!(self.durum, Durum::Hazir { .. }) {
            return true;
        }
        let Some(rt) = crate::arkaplan::calisma_ortami() else { return false };
        self.durum = Durum::Denetleniyor;
        let (tx, ctx) = (self.gonder.clone(), ctx.clone());
        rt.spawn(async move {
            let sonuc = son_surumu_al(&crate::kick::resmi::http_istemcisi()).await;
            match &sonuc {
                Ok(Some(y)) => tracing::info!("güncelleme denetimi: yeni sürüm {}", y.surum),
                Ok(None) => tracing::info!("güncelleme denetimi: güncel"),
                Err(e) => tracing::warn!("güncelleme denetlenemedi: {e:?}"),
            }
            let _ = tx.send(Ileti::Denetlendi { elle, sonuc });
            crate::arkaplan::uyandir(&ctx);
        });
        true
    }

    /// Yeni sürümü indirip hazırla (yalnızca kendini güncelleyebilen kurulumda)
    pub fn indir(&mut self, ctx: &eframe::egui::Context) {
        let Durum::Yeni(yeni) = &self.durum else { return };
        if self.kurulum.is_none() {
            return;
        }
        let Some(rt) = crate::arkaplan::calisma_ortami() else { return };
        let yeni = yeni.clone();
        let toplam = yeni.paket.as_ref().map(|p| p.boyut).unwrap_or(0);
        self.durum = Durum::Indiriliyor { yeni: yeni.clone(), alinan: 0, toplam };
        let (tx, ctx) = (self.gonder.clone(), ctx.clone());
        rt.spawn(async move {
            let son_yuzde = std::sync::atomic::AtomicU64::new(u64::MAX);
            let sonuc = indir_ve_ac(&crate::kick::resmi::http_istemcisi(), &yeni, |alinan, toplam| {
                // Arayüz yüzde başına bir kez uyandırılır
                let yuzde = alinan.saturating_mul(100).checked_div(toplam).unwrap_or(0);
                if son_yuzde.swap(yuzde, std::sync::atomic::Ordering::Relaxed) != yuzde {
                    let _ = tx.send(Ileti::Ilerleme { alinan, toplam });
                    crate::arkaplan::uyandir(&ctx);
                }
            })
            .await;
            if let Err(e) = &sonuc {
                tracing::warn!("güncelleme indirilemedi: {e:?}");
            }
            let _ = tx.send(Ileti::Indirildi(sonuc));
            crate::arkaplan::uyandir(&ctx);
        });
    }

    /// Hazır güncellemeyi kapanışta kurulacak şekilde planla. Planlandıysa true (uygulama kapatılmalı).
    pub fn kurulumu_hazirla(&self) -> bool {
        match (&self.durum, &self.kurulum) {
            (Durum::Hazir { klasor, .. }, Some(hedef)) => {
                kurulumu_planla(klasor, hedef);
                true
            }
            _ => false,
        }
    }

    /// Arka plandan gelenleri uygula. `atlanan`: kullanıcının "Bu sürümü atla" dediği sürüm (kart gösterilmez)
    pub fn isle(&mut self, atlanan: &str) -> IsleSonucu {
        let mut s = IsleSonucu::default();
        while let Ok(i) = self.al.try_recv() {
            match i {
                Ileti::Denetlendi { elle, sonuc } => {
                    s.denetim_basarili = sonuc.is_ok();
                    self.durum = match sonuc {
                        Ok(Some(y)) => {
                            let atlandi = Surum::ayristir(atlanan).is_some_and(|a| a == y.surum);
                            self.kart = !elle && !atlandi;
                            Durum::Yeni(y)
                        }
                        Ok(None) => Durum::Guncel,
                        // Otomatik denetimin hatası sessiz kalır (Hakkında'da görünür)
                        Err(e) => Durum::Hata(e),
                    };
                }
                Ileti::Ilerleme { alinan, toplam } => {
                    if let Durum::Indiriliyor { alinan: a, toplam: t, .. } = &mut self.durum {
                        (*a, *t) = (alinan, toplam);
                    }
                }
                Ileti::Indirildi(sonuc) => {
                    let Durum::Indiriliyor { yeni, .. } = &self.durum else { continue };
                    self.durum = match sonuc {
                        Ok(klasor) => Durum::Hazir { yeni: yeni.clone(), klasor },
                        Err(e) => Durum::Hata(e),
                    };
                }
            }
        }
        s
    }
}

/// Otomatik denetimin zamanı geldi mi (`son`: son başarılı denetim, Unix saniyesi)
pub fn otomatik_zamani(son: u64, simdi: u64) -> bool {
    son > simdi || simdi - son >= OTOMATIK_ARALIK_SN
}

/// Sürüm notlarını sade satırlara çevirir: (başlık mı, metin). Markdown işaretleri atılır.
pub fn notlari_sadele(md: &str) -> Vec<(bool, String)> {
    let mut v = Vec::new();
    for satir in md.lines() {
        let s = satir.trim();
        if s.is_empty() {
            continue;
        }
        let (baslik, govde) = match s.trim_start_matches('#') {
            g if g.len() < s.len() => (true, g.trim()),
            _ => match s.strip_prefix("- ").or_else(|| s.strip_prefix("* ")) {
                Some(m) => (false, m),
                None => (false, s),
            },
        };
        let liste = !baslik && (s.starts_with("- ") || s.starts_with("* "));
        let mut temiz = String::with_capacity(govde.len());
        // [metin](adres) → metin; ** ve ` işaretleri atılır
        let mut kalan = govde;
        while let Some(i) = kalan.find('[') {
            temiz.push_str(&kalan[..i]);
            let geri = &kalan[i + 1..];
            match geri.find("](").and_then(|j| geri[j + 2..].find(')').map(|k| (j, j + 2 + k))) {
                Some((j, son)) => {
                    temiz.push_str(&geri[..j]);
                    kalan = &geri[son + 1..];
                }
                None => {
                    temiz.push('[');
                    kalan = geri;
                }
            }
        }
        temiz.push_str(kalan);
        let temiz = temiz.replace("**", "").replace('`', "");
        v.push((baslik, if liste { format!("• {temiz}") } else { temiz }));
    }
    v
}

#[cfg(test)]
mod testler {
    use super::*;

    fn s(x: &str) -> Surum {
        Surum::ayristir(x).unwrap()
    }

    #[test]
    fn surum_ayristirma() {
        assert_eq!(s("v1.2.3"), Surum { buyuk: 1, kucuk: 2, yama: 3, on: vec![] });
        assert_eq!(s("0.10.0-rc.1+abc").on, vec!["rc", "1"]);
        for kotu in ["", "1.2", "1.2.3.4", "01.2.3", "1.2.x", "v", "1.2.3-", "1.2.3-a..b"] {
            assert!(Surum::ayristir(kotu).is_none(), "{kotu}");
        }
        assert_eq!(s("1.2.3-beta.2").to_string(), "1.2.3-beta.2");
        assert!(Surum::ayristir(env!("CARGO_PKG_VERSION")).is_some());
    }

    #[test]
    fn surum_siralama() {
        // SemVer §11 örneği
        let sira = [
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
            "1.0.1",
            "1.1.0",
            "2.0.0",
        ];
        for c in sira.windows(2) {
            assert!(s(c[0]) < s(c[1]), "{} < {}", c[0], c[1]);
        }
        assert!(s("0.10.0") > s("0.9.9"));
        assert_eq!(s("1.0.0+a").cmp(&s("1.0.0+b")), Ordering::Equal);
    }

    const OZET: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn yanit(etiket: &str, ek: &str) -> String {
        format!(
            r####"{{"tag_name":"{etiket}","html_url":"https://github.com/nightbluees/RustKicket/releases/tag/{etiket}","body":"### Eklenenler\r\n- Yeni","draft":false,"prerelease":false,"assets":[{{"name":"RustKicket-{v}-windows-x64.zip","browser_download_url":"https://github.com/nightbluees/RustKicket/releases/download/{etiket}/RustKicket-{v}-windows-x64.zip","size":1234,"digest":"sha256:{OZET}"}}{ek}]}}"####,
            v = etiket.trim_start_matches('v')
        )
    }

    #[test]
    fn yeni_surum_bulunur() {
        let y = yaniti_coz(&yanit("v0.2.0", ""), &s("0.1.0")).unwrap().unwrap();
        assert_eq!(y.surum, s("0.2.0"));
        assert_eq!(y.sayfa, "https://github.com/nightbluees/RustKicket/releases/tag/v0.2.0");
        assert_eq!(y.notlar, "### Eklenenler\n- Yeni");
        let p = y.paket.unwrap();
        assert_eq!(p.boyut, 1234);
        assert_eq!(p.sha256.as_deref(), Some(OZET));
    }

    #[test]
    fn ayni_ya_da_eski_surum_yok_sayilir() {
        assert_eq!(yaniti_coz(&yanit("v0.1.0", ""), &s("0.1.0")).unwrap(), None);
        assert_eq!(yaniti_coz(&yanit("v0.0.9", ""), &s("0.1.0")).unwrap(), None);
        let on = yanit("v0.2.0", "").replace(r#""prerelease":false"#, r#""prerelease":true"#);
        assert_eq!(yaniti_coz(&on, &s("0.1.0")).unwrap(), None);
        assert_eq!(yaniti_coz("{bozuk", &s("0.1.0")), Err(Hata::Bozuk));
        assert_eq!(yaniti_coz(&yanit("son-surum", ""), &s("0.1.0")), Err(Hata::Bozuk));
    }

    #[test]
    fn baska_adrese_gidilmez() {
        let j = yanit("v0.2.0", "").replace("https://github.com/nightbluees/RustKicket/releases/download/", "https://kotu.test/");
        assert_eq!(yaniti_coz(&j, &s("0.1.0")).unwrap().unwrap().paket, None);
        let j = yanit("v0.2.0", "").replace("https://github.com/nightbluees/RustKicket/releases/tag/", "https://kotu.test/");
        assert_eq!(yaniti_coz(&j, &s("0.1.0")).unwrap().unwrap().sayfa, SURUMLER_SAYFASI);
    }

    #[test]
    fn ozet_dosyasi_yedek_olarak_kullanilir() {
        let ek = r#",{"name":"RustKicket-0.2.0-windows-x64.zip.sha256","browser_download_url":"https://github.com/nightbluees/RustKicket/releases/download/v0.2.0/RustKicket-0.2.0-windows-x64.zip.sha256","size":90}"#;
        let j = yanit("v0.2.0", ek).replace(&format!(r#","digest":"sha256:{OZET}""#), "");
        let p = yaniti_coz(&j, &s("0.1.0")).unwrap().unwrap().paket.unwrap();
        assert_eq!(p.sha256, None);
        assert!(p.sha256_adresi.unwrap().ends_with(".zip.sha256"));
        assert_eq!(sha256_ayikla(&format!("{}  RustKicket.zip\n", OZET.to_uppercase())).as_deref(), Some(OZET));
        assert_eq!(sha256_ayikla("kisa"), None);
    }

    #[test]
    fn otomatik_aralik() {
        assert!(otomatik_zamani(0, 1_000_000));
        assert!(!otomatik_zamani(1_000_000, 1_000_000 + 3600));
        assert!(otomatik_zamani(1_000_000, 1_000_000 + OTOMATIK_ARALIK_SN));
        // Saat geri alınmışsa beklemeden denetlenir
        assert!(otomatik_zamani(2_000_000, 1_000_000));
    }

    #[test]
    fn api_siz_yol() {
        let k = "https://github.com/nightbluees/RustKicket/releases/tag/";
        let y = yonlendirmeyi_coz(&format!("{k}v0.2.0"), &s("0.1.0")).unwrap().unwrap();
        assert_eq!(y.surum, s("0.2.0"));
        assert_eq!(y.sayfa, format!("{k}v0.2.0"));
        let p = y.paket.unwrap();
        assert_eq!(p.adres, "https://github.com/nightbluees/RustKicket/releases/download/v0.2.0/RustKicket-0.2.0-windows-x64.zip");
        assert_eq!(
            p.sha256_adresi.as_deref(),
            Some("https://github.com/nightbluees/RustKicket/releases/download/v0.2.0/RustKicket-0.2.0-windows-x64.zip.sha256")
        );
        assert!(p.sha256.is_none());
        // Güncel, sürüm yok, ön sürüm, başka adres, garip etiket
        assert_eq!(yonlendirmeyi_coz(&format!("{k}v0.2.0"), &s("0.2.0")), Ok(None));
        assert_eq!(yonlendirmeyi_coz("https://github.com/nightbluees/RustKicket/releases", &s("0.1.0")), Ok(None));
        assert_eq!(yonlendirmeyi_coz(&format!("{k}v0.3.0-rc.1"), &s("0.1.0")), Ok(None));
        assert_eq!(yonlendirmeyi_coz("https://x/releases/tag/v9.0.0", &s("0.1.0")), Ok(None));
        assert_eq!(yonlendirmeyi_coz(&format!("{k}v0.2.0+x%2F..%2F"), &s("0.1.0")), Err(Hata::Bozuk));
    }

    #[test]
    fn notlar_sadelesir() {
        let v = notlari_sadele("## [0.2.0] — 2026-12-13\n\n### Eklenenler\n- **Güncelleme** denetimi ([#3](https://x))\n* `kod`\nDüz satır");
        assert_eq!(
            v,
            vec![
                (true, "[0.2.0] — 2026-12-13".to_string()),
                (true, "Eklenenler".to_string()),
                (false, "• Güncelleme denetimi (#3)".to_string()),
                (false, "• kod".to_string()),
                (false, "Düz satır".to_string()),
            ]
        );
    }

    fn gecici(ad: &str) -> PathBuf {
        let k = std::env::temp_dir().join(format!("rustkicket-guncelleme-{}-{ad}", std::process::id()));
        let _ = std::fs::remove_dir_all(&k);
        std::fs::create_dir_all(&k).unwrap();
        k
    }

    fn yaz(k: &Path, yol: &str, icerik: &str) {
        let p = k.join(yol);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, icerik).unwrap();
    }

    #[test]
    fn dosyalar_degisir_kullanici_verisi_kalir() {
        let (kaynak, hedef) = (gecici("kaynak"), gecici("hedef"));
        yaz(&kaynak, "rustkicket.exe", "yeni");
        yaz(&kaynak, "yeni-1.dll", "yeni");
        yaz(&kaynak, "lib/gstreamer-1.0/gstapp.dll", "yeni");
        yaz(&kaynak, "lib/rustkicket-giris.exe", "yeni");
        yaz(&hedef, "rustkicket.exe", "eski");
        // 0.1.0 düzeni: giriş yardımcısı kökteydi → kaldırılır
        yaz(&hedef, "rustkicket-giris.exe", "eski");
        yaz(&hedef, "eski-1.dll", "eski");
        yaz(&hedef, "lib/gstreamer-1.0/gsteski.dll", "eski");
        yaz(&hedef, "rustkicket-giris.exe.WebView2/EBWebView/cerez", "kullanici");
        yaz(&hedef, "notlarim.md", "kullanici");
        dosyalari_degistir(&kaynak, &hedef).unwrap();
        assert_eq!(std::fs::read_to_string(hedef.join("rustkicket.exe")).unwrap(), "yeni");
        assert_eq!(std::fs::read_to_string(hedef.join("lib/gstreamer-1.0/gstapp.dll")).unwrap(), "yeni");
        assert!(hedef.join("yeni-1.dll").exists());
        assert!(!hedef.join("eski-1.dll").exists() && !hedef.join("eski-1.dll.eski").exists());
        assert!(!hedef.join("lib/gstreamer-1.0/gsteski.dll").exists());
        assert!(!hedef.join("rustkicket.exe.eski").exists());
        assert!(!hedef.join("rustkicket-giris.exe").exists() && !hedef.join("rustkicket-giris.exe.eski").exists());
        assert_eq!(std::fs::read_to_string(hedef.join("lib/rustkicket-giris.exe")).unwrap(), "yeni");
        assert_eq!(std::fs::read_to_string(hedef.join("rustkicket-giris.exe.WebView2/EBWebView/cerez")).unwrap(), "kullanici");
        assert_eq!(std::fs::read_to_string(hedef.join("notlarim.md")).unwrap(), "kullanici");
        let _ = std::fs::remove_dir_all(&kaynak);
        let _ = std::fs::remove_dir_all(&hedef);
    }

    #[test]
    fn hata_olursa_geri_alinir() {
        let (kaynak, hedef) = (gecici("kaynak-geri"), gecici("hedef-geri"));
        yaz(&kaynak, "a.dll", "yeni");
        yaz(&kaynak, "rustkicket.exe", "yeni");
        yaz(&hedef, "a.dll", "eski");
        yaz(&hedef, "rustkicket.exe", "eski");
        // Hedefte "lib" bir DOSYA: kaynaktaki lib\x.dll için klasör açılamaz → a.dll değiştirildikten sonra hata, geri alma
        yaz(&kaynak, "lib/x.dll", "yeni");
        yaz(&hedef, "lib", "engel");
        assert!(dosyalari_degistir(&kaynak, &hedef).is_err());
        assert_eq!(std::fs::read_to_string(hedef.join("lib")).unwrap(), "engel");
        assert_eq!(std::fs::read_to_string(hedef.join("a.dll")).unwrap(), "eski");
        assert_eq!(std::fs::read_to_string(hedef.join("rustkicket.exe")).unwrap(), "eski");
        assert!(!hedef.join("a.dll.eski").exists());
        let _ = std::fs::remove_dir_all(&kaynak);
        let _ = std::fs::remove_dir_all(&hedef);
    }
}
