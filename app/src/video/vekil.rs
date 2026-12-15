//! DÜŞÜK GECİKME için yerel HLS liste aracısı (yalnızca 127.0.0.1).
//!
//! Neden: GStreamer'ın HLS ayrıştırıcısı (hlsdemux2) canlı yayına varsayılan olarak 3 hedef süre geriden başlar
//! (Kick'te 3 × 2 sn = 6 sn) ve Kick'in (Amazon IVS) standart dışı `#EXT-X-PREFETCH:` satırlarını tanımaz. Bu
//! satırlar henüz üretilmekte olan sonraki parçalardır; sunucu yanıtı parça üretildikçe akıtır. Streamlink'in
//! Kick eklentisi (`--kick-low-latency`) bunları normal parça gibi indirir ve canlı ucu en fazla 2 parçaya çeker.
//!
//! Aracı aynısını GStreamer için yapar; yalnızca LİSTE metnini değiştirir, video parçaları doğrudan Kick'ten iner:
//! - Ana liste: varyant adresleri aracıya yönlendirilir (BANDWIDTH vb. aynen kalır → kalite kilidi değişmez).
//! - Varyant listesi: göreli adresler mutlak yapılır; `EXT-X-PREFETCH` → `#EXTINF` + adres (ortalama süre);
//!   `#EXT-X-SERVER-CONTROL:HOLD-BACK` eklenir. GStreamer canlı başlangıcı listenin SONUNDAN HOLD-BACK geriye gidip o
//!   noktayı içeren parçanın başına yuvarlayarak seçer. Listenin sonundaki 2 PREFETCH parçası GELECEKTİR (ilki
//!   üretilmekte, ikincisi henüz başlamadı); bu yüzden HOLD-BACK = PREFETCH sayısı × ortalama − 0,25 sn → başlangıç
//!   tam olarak ÜRETİLMEKTE OLAN parçanın başı (canlı uç). 5 Aralık hatası: HOLD-BACK 0,5 parçaydı → başlangıç
//!   henüz başlamamış İKİNCİ prefetch parçasına düşüyordu → 8–13 sn yükleme ekranı, sıfıra yakın tampon, takılma.
//!   Tampon eşiği HOLD-BACK'ten bağımsız, açıkça verilir (`KADEME_TAMPON_SN`, hlsdemux2 high-watermark-time).
//!   `#EXT-X-TARGETDURATION` en uzun parçanın yuvarlanmışına indirilir (Kick 6 → 4): hlsdemux2 listeyi hedef süre
//!   aralığıyla yeniler; 6 sn aralık canlı uçta sonraki parça adresi gecikip takılmaya yol açabiliyordu.
//! - Listede gerçek düşük gecikmeli HLS (`EXT-X-PART`) varsa liste DEĞİŞTİRİLMEZ: GStreamer onu zaten destekler
//!   (PART-HOLD-BACK). Desteklenmeyen hiçbir özellik zorlanmaz.
//!
//! Ayrıca ölçüm için ilk sunulan listenin ilk parçasının yayın saati (`EXT-X-PROGRAM-DATE-TIME`) saklanır:
//! oynatma konumu + bu saat = oynayan karenin yayın saati → gerçek gecikme ölçülür.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

/// Kick listesinde görülen düşük gecikme özellikleri (günlük ve arayüz için)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListeOzellikleri {
    pub prefetch: usize,
    pub part: bool,
    pub server_control: bool,
    pub part_hold_back: bool,
    pub preload_hint: bool,
    pub pdt: bool,
    pub hedef_sure: f64,
}

/// Aracı ile oynatıcı arasında paylaşılan durum
#[derive(Default)]
pub struct VekilDurumu {
    /// İlk sunulan varyant listesinin ilk parçasının yayın saati (Unix sn). GStreamer akış zamanını bu
    /// parçadan 0 başlatır → oynayan karenin yayın saati = bu + oynatma konumu.
    pub ilk_pdt: Mutex<Option<f64>>,
    pub ozellikler: Mutex<Option<ListeOzellikleri>>,
    /// Tampon kademesi (0..=3): oynatmaya başlama/devam eşiği = KADEME_TAMPON_SN[k]
    pub kademe: AtomicU32,
    /// Sunucu saati − yerel saat (sn); listedeki `X-SERVER-TIME` örneklerinin en büyüğü (önbellek yaşı farkı küçültür)
    pub saat_farki: Mutex<Option<f64>>,
    /// Son görülen ortalama parça süresi (sn)
    pub ort_parca: Mutex<Option<f64>>,
}

/// Kademe → canlı uçta tutulan tampon (sn). Kick'in kendi oynatıcısı ~2 sn tutuyor; gerçek ağda (5 Aralık raporu)
/// 2 sn ile takılma oldu → 3 sn'den başlanır, takılma olursa büyür.
pub const KADEME_TAMPON_SN: [f64; 4] = [3.0, 4.5, 6.0, 8.0];

/// Kademe → tampon (sn)
pub fn kademe_tamponu(kademe: u32) -> f64 {
    KADEME_TAMPON_SN[(kademe as usize).min(KADEME_TAMPON_SN.len() - 1)]
}

/// `#EXT-X-PROGRAM-DATE-TIME` → Unix sn (milisaniyeli)
fn pdt_coz(s: &str) -> Option<f64> {
    let s = s.trim();
    let tam = crate::zaman::iso_unix(s)? as f64;
    // Saniye kesri (".160")
    let kesir =
        s.get(19..).and_then(|k| k.strip_prefix('.')).map(|k| k.chars().take_while(|c| c.is_ascii_digit()).collect::<String>()).filter(|k| !k.is_empty());
    let ek = kesir.and_then(|k| format!("0.{k}").parse::<f64>().ok()).unwrap_or(0.0);
    Some(tam + ek)
}

/// Göreli adresi taban adrese göre mutlak yap
pub fn mutlak(taban: &str, yol: &str) -> String {
    let yol = yol.trim();
    if yol.starts_with("http://") || yol.starts_with("https://") {
        return yol.to_string();
    }
    let sorgusuz = taban.split(['?', '#']).next().unwrap_or(taban);
    if let Some(kok) = yol.strip_prefix('/') {
        // Kök göreli: şema + sunucu
        let sema_sonu = sorgusuz.find("://").map(|i| i + 3).unwrap_or(0);
        let sunucu_sonu = sorgusuz[sema_sonu..].find('/').map(|i| sema_sonu + i).unwrap_or(sorgusuz.len());
        return format!("{}/{}", &sorgusuz[..sunucu_sonu], kok);
    }
    let dizin = &sorgusuz[..sorgusuz.rfind('/').map(|i| i + 1).unwrap_or(sorgusuz.len())];
    format!("{dizin}{yol}")
}

/// `ANAHTAR=değer` özniteliğini (tırnaklı ya da tırnaksız) satırdan sil
fn oznitelik_sil(satir: &str, anahtar: &str) -> String {
    let Some((bas, liste)) = satir.split_once(':') else { return satir.to_string() };
    let mut parcalar: Vec<String> = Vec::new();
    let mut tirnak = false;
    let mut simdiki = String::new();
    for c in liste.chars() {
        match c {
            '"' => {
                tirnak = !tirnak;
                simdiki.push(c);
            }
            ',' if !tirnak => parcalar.push(std::mem::take(&mut simdiki)),
            _ => simdiki.push(c),
        }
    }
    parcalar.push(simdiki);
    let on = format!("{anahtar}=");
    let kalan: Vec<String> = parcalar.into_iter().filter(|p| !p.trim_start().starts_with(&on)).collect();
    format!("{bas}:{}", kalan.join(","))
}

/// Ana listeyi dönüştür: varyant/rendition adresleri `/v/{i}.m3u8` olur. Dönen vektör: i → mutlak Kick adresi.
///
/// ALTYAZI izleri (`EXT-X-MEDIA:TYPE=SUBTITLES` ve varyantların `SUBTITLES="…"` bağı) ÇIKARILIR. 7 Aralık ölçümü
/// (gerçek Kick, GST_DEBUG=adaptivedemux2:5): hlsdemux2 yayının dilindeki altyazı izini (ör. Arapça) kendiliğinden
/// SEÇİYOR; Kick'in altyazı listesi video canlı ucundan ~12 sn geride ve parçaları ~4 sn'de bir geliyor. Tampon yüzdesi
/// izlerin EN AZINDAN hesaplandığı için video 1 sn'de inse de oynatma altyazı parçasını bekliyordu → açılış ~10 sn,
/// her 4–8 sn'de takılma, gecikme 13 → 25 sn. Altyazı zaten gösterilmiyor (playbin `text` bayrağı kapalı).
pub fn ana_liste_donustur(metin: &str, taban: &str) -> (String, Vec<String>) {
    let mut adresler = Vec::new();
    let mut cikti = String::new();
    for satir in metin.lines() {
        let t = satir.trim();
        if t.is_empty() {
            continue;
        }
        if t.starts_with("#EXT-X-MEDIA:") && (t.contains("TYPE=SUBTITLES") || t.contains("TYPE=CLOSED-CAPTIONS")) {
            continue;
        }
        let silinmis;
        let t = if t.starts_with("#EXT-X-STREAM-INF:") && (t.contains("SUBTITLES=") || t.contains("CLOSED-CAPTIONS=")) {
            silinmis = oznitelik_sil(&oznitelik_sil(t, "SUBTITLES"), "CLOSED-CAPTIONS");
            silinmis.as_str()
        } else {
            t
        };
        if !t.starts_with('#') {
            cikti.push_str(&format!("/v/{}.m3u8\n", adresler.len()));
            adresler.push(mutlak(taban, t));
            continue;
        }
        // EXT-X-MEDIA / EXT-X-I-FRAME-STREAM-INF içindeki URI="..."
        if let Some(i) = t.find("URI=\"") {
            let bas = i + 5;
            if let Some(son) = t[bas..].find('"') {
                let adres = mutlak(taban, &t[bas..bas + son]);
                cikti.push_str(&format!("{}/v/{}.m3u8{}\n", &t[..bas], adresler.len(), &t[bas + son..]));
                adresler.push(adres);
                continue;
            }
        }
        cikti.push_str(t);
        cikti.push('\n');
    }
    (cikti, adresler)
}

/// Dönüştürülmüş ana listeden varyant sırası → "RESOLUTION BANDWIDTH" (yalnızca günlük için: hangi kalitenin
/// oynatıldığı görülsün; adres/imza içermez)
fn varyant_ozetleri(donusmus: &str) -> std::collections::HashMap<usize, String> {
    let mut ozet = std::collections::HashMap::new();
    let mut son_inf: Option<&str> = None;
    for t in donusmus.lines() {
        if let Some(inf) = t.strip_prefix("#EXT-X-STREAM-INF:") {
            son_inf = Some(inf);
        } else if let (Some(inf), Some(sira)) =
            (son_inf.take(), t.strip_prefix("/v/").and_then(|r| r.strip_suffix(".m3u8")).and_then(|r| r.parse::<usize>().ok()))
        {
            let al = |ad: &str| inf.split(',').find_map(|p| p.strip_prefix(ad)).unwrap_or("?").to_string();
            ozet.insert(sira, format!("{} {}", al("RESOLUTION="), al("BANDWIDTH=")));
        }
    }
    ozet
}

/// Listedeki `X-SERVER-TIME="…"` (IVS: playlist-creation DATERANGE) → Unix sn
pub fn sunucu_saati(metin: &str) -> Option<f64> {
    let i = metin.find("X-SERVER-TIME=\"")? + 15;
    let son = metin[i..].find('"')?;
    metin[i..i + son].trim().parse().ok()
}

/// Normal parçaların ortalama süresi
pub fn ortalama_parca(metin: &str) -> Option<f64> {
    let s: Vec<f64> = metin.lines().filter_map(|l| l.trim().strip_prefix("#EXTINF:")).filter_map(|v| v.split(',').next()?.trim().parse().ok()).collect();
    (!s.is_empty()).then(|| s.iter().sum::<f64>() / s.len() as f64)
}

/// KARARLI mod: liste YALNIZCA adresleri mutlak yapılarak aynen geçirilir (PREFETCH, hedef süre, HOLD-BACK
/// değişmez → GStreamer'ın davranışı aracısız oynatmayla aynı). Aracı burada yalnızca gecikme ölçümü (ilk parçanın
/// yayın saati) ve altyazı izlerini çıkarmak için kullanılır. Dönen: (liste, ilk parçanın yayın saati)
pub fn varyant_gecir(metin: &str, taban: &str) -> (String, Option<f64>) {
    let mut cikti = String::new();
    let mut bekleyen_pdt: Option<f64> = None;
    let mut ilk_pdt: Option<f64> = None;
    let mut ilk_parca_goruldu = false;
    for satir in metin.lines() {
        let t = satir.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(v) = t.strip_prefix("#EXT-X-PROGRAM-DATE-TIME:") {
            bekleyen_pdt = pdt_coz(v);
        }
        if !t.starts_with('#') {
            if !ilk_parca_goruldu {
                ilk_parca_goruldu = true;
                ilk_pdt = bekleyen_pdt;
            }
            cikti.push_str(&mutlak(taban, t));
            cikti.push('\n');
            continue;
        }
        if let Some(i) = t.find("URI=\"") {
            let bas = i + 5;
            if let Some(son) = t[bas..].find('"') {
                cikti.push_str(&format!("{}{}{}\n", &t[..bas], mutlak(taban, &t[bas..bas + son]), &t[bas + son..]));
                continue;
            }
        }
        cikti.push_str(t);
        cikti.push('\n');
    }
    (cikti, ilk_pdt)
}

/// Varyant listesinde kullanılan HLS özellikleri
pub fn liste_ozellikleri(metin: &str) -> ListeOzellikleri {
    let mut oz = ListeOzellikleri::default();
    for s in metin.lines().map(str::trim) {
        if s.starts_with("#EXT-X-PREFETCH:") {
            oz.prefetch += 1;
        } else if s.starts_with("#EXT-X-PART:") {
            oz.part = true;
        } else if s.starts_with("#EXT-X-SERVER-CONTROL:") {
            oz.server_control = true;
            oz.part_hold_back |= s.contains("PART-HOLD-BACK");
        } else if s.starts_with("#EXT-X-PRELOAD-HINT:") {
            oz.preload_hint = true;
        } else if s.starts_with("#EXT-X-PROGRAM-DATE-TIME:") {
            oz.pdt = true;
        } else if let Some(v) = s.strip_prefix("#EXT-X-TARGETDURATION:") {
            oz.hedef_sure = v.trim().parse().unwrap_or(0.0);
        }
    }
    oz
}

/// Varyant listesini düşük gecikme için dönüştür. Dönen: (yeni liste, özellikler, ilk parçanın yayın saati)
pub fn varyant_donustur(metin: &str, taban: &str) -> (String, ListeOzellikleri, Option<f64>) {
    let ort_tum = ortalama_parca(metin).unwrap_or(2.0).max(0.5);
    let oz = liste_ozellikleri(metin);
    // Başlangıç: üretilmekte olan (ilk PREFETCH) parçanın başı. PREFETCH yoksa son (tamamlanmış) parçanın başı.
    let hb = if oz.prefetch > 0 { (oz.prefetch as f64 * ort_tum - 0.25).max(0.25) } else { ort_tum * 0.9 };
    // Hedef süre: en uzun parçanın (PREFETCH için ortalama) yuvarlanmışı; HLS kuralı EXTINF yuvarlanmışı ≤ hedef süre
    let en_uzun =
        metin.lines().filter_map(|l| l.trim().strip_prefix("#EXTINF:")).filter_map(|v| v.split(',').next()?.trim().parse::<f64>().ok()).fold(ort_tum, f64::max);
    let yeni_hedef = (en_uzun.round() as u64).max(1);
    // Gerçek LL-HLS: GStreamer kendisi destekler → yalnızca adresler mutlak yapılır
    let yerel_ll = oz.part;
    let mut cikti = String::new();
    let mut sureler: Vec<f64> = Vec::new();
    let mut bekleyen_pdt: Option<f64> = None;
    let mut ilk_pdt: Option<f64> = None;
    let mut son_pdt: Option<f64> = None; // son parçanın yayın saati (PDT'si olmayan parçalar için ilerletilir)
    let mut son_sure = 0.0;
    let mut ilk_parca_goruldu = false;
    let mut son_extinf: Option<f64> = None;
    for satir in metin.lines() {
        let t = satir.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(v) = t.strip_prefix("#EXT-X-PROGRAM-DATE-TIME:") {
            bekleyen_pdt = pdt_coz(v);
        }
        if let Some(v) = t.strip_prefix("#EXTINF:") {
            son_extinf = v.split(',').next().and_then(|x| x.trim().parse().ok());
        }
        if let Some(v) = t.strip_prefix("#EXT-X-PREFETCH:") {
            if yerel_ll {
                continue;
            }
            // Streamlink: önceden istenen parçanın süresi = normal parçaların ortalaması
            let ort = if sureler.is_empty() { oz.hedef_sure.max(1.0) } else { sureler.iter().sum::<f64>() / sureler.len() as f64 };
            cikti.push_str(&format!("#EXTINF:{ort:.3},\n{}\n", mutlak(taban, v)));
            continue;
        }
        if t.starts_with("#EXT-X-SERVER-CONTROL:") && !yerel_ll {
            // Var olan HOLD-BACK bizimkiyle değiştirilir (diğer öznitelikler korunur)
            let oz_list: Vec<&str> = t["#EXT-X-SERVER-CONTROL:".len()..].split(',').filter(|a| !a.trim_start().starts_with("HOLD-BACK=")).collect();
            let mut yeni = format!("#EXT-X-SERVER-CONTROL:HOLD-BACK={hb:.3}");
            for a in oz_list.iter().filter(|a| !a.is_empty()) {
                yeni.push(',');
                yeni.push_str(a);
            }
            cikti.push_str(&yeni);
            cikti.push('\n');
            continue;
        }
        if !t.starts_with('#') {
            // Parça adresi
            let pdt = bekleyen_pdt.take().or_else(|| son_pdt.map(|p| p + son_sure));
            if !ilk_parca_goruldu {
                ilk_parca_goruldu = true;
                ilk_pdt = pdt;
            }
            son_pdt = pdt;
            son_sure = son_extinf.take().unwrap_or(0.0);
            sureler.push(son_sure);
            cikti.push_str(&mutlak(taban, t));
            cikti.push('\n');
            continue;
        }
        // URI="..." öznitelikleri (EXT-X-MAP, EXT-X-KEY, EXT-X-PART, EXT-X-PRELOAD-HINT) mutlak yapılır
        if let Some(i) = t.find("URI=\"") {
            let bas = i + 5;
            if let Some(son) = t[bas..].find('"') {
                cikti.push_str(&format!("{}{}{}\n", &t[..bas], mutlak(taban, &t[bas..bas + son]), &t[bas + son..]));
                continue;
            }
        }
        if t.starts_with("#EXT-X-TARGETDURATION:") && !yerel_ll && (yeni_hedef as f64) < oz.hedef_sure {
            cikti.push_str(&format!("#EXT-X-TARGETDURATION:{yeni_hedef}\n"));
        } else {
            cikti.push_str(t);
            cikti.push('\n');
        }
        // HOLD-BACK hedef süre satırından hemen sonra eklenir (yoksa)
        if t.starts_with("#EXT-X-TARGETDURATION:") && !yerel_ll && !oz.server_control {
            cikti.push_str(&format!("#EXT-X-SERVER-CONTROL:HOLD-BACK={hb:.3}\n"));
        }
    }
    (cikti, oz, ilk_pdt)
}

/// Yerel aracı. Bırakılınca (Drop) dinleyici kapanır.
pub struct Vekil {
    pub master_adres: String,
    pub durum: Arc<VekilDurumu>,
    kapat: Option<tokio::sync::oneshot::Sender<()>>,
}

impl Drop for Vekil {
    fn drop(&mut self) {
        if let Some(k) = self.kapat.take() {
            let _ = k.send(());
        }
    }
}

struct Paylasilan {
    master: String,
    varyantlar: Mutex<Vec<String>>,
    /// Varyant sırası → çözünürlük/bit hızı (günlük için)
    ozetler: Mutex<std::collections::HashMap<usize, String>>,
    durum: Arc<VekilDurumu>,
    http: reqwest::Client,
    /// false = kararlı mod: varyant listesi değiştirilmeden geçirilir (`varyant_gecir`)
    dusuk: bool,
}

/// Ağ işçisinin kalite listesi için az önce indirdiği ana liste. Aracı oynatıcının ilk `/master.m3u8` isteğinde
/// bunu kullanır: kanal açılışında aynı ana liste Kick'ten İKİ KEZ inmez. Tek kullanımlık ve kısa ömürlü
/// (yeniden bağlanma / canlıya yetişme her zaman taze liste ister).
static SON_ANA_LISTE: Mutex<Option<(String, String, std::time::Instant)>> = Mutex::new(None);

/// Ana liste metnini aracı için sakla (yalnızca `ana_liste_al` tarafından bir kez kullanılır)
pub fn ana_liste_sakla(adres: &str, metin: &str) {
    *SON_ANA_LISTE.lock().unwrap_or_else(|e| e.into_inner()) = Some((adres.to_string(), metin.to_string(), std::time::Instant::now()));
}

/// Aynı adres için 10 sn'den yeni saklanmış ana liste varsa onu al (ve sil)
fn ana_liste_al(adres: &str) -> Option<String> {
    let mut s = SON_ANA_LISTE.lock().unwrap_or_else(|e| e.into_inner());
    match s.take() {
        Some((a, m, an)) if a == adres && an.elapsed() < std::time::Duration::from_secs(10) => Some(m),
        _ => None,
    }
}

async fn getir(http: &reqwest::Client, adres: &str) -> Result<String, String> {
    // Liste canlı uçta 2–4 sn'de bir istenir: takılan istek 8 sn'den fazla beklenmez (oynatıcı yeniden dener)
    let y = http.get(adres).timeout(std::time::Duration::from_secs(8)).send().await.map_err(|e| e.without_url().to_string())?;
    let kod = y.status();
    if !kod.is_success() {
        return Err(format!("HTTP {}", kod.as_u16()));
    }
    y.text().await.map_err(|e| e.without_url().to_string())
}

async fn yanitla(akis: &mut tokio::net::TcpStream, kod: u16, govde: &str) {
    use tokio::io::AsyncWriteExt;
    let durum = if kod == 200 { "OK" } else { "Error" };
    let bas = format!(
        "HTTP/1.1 {kod} {durum}\r\nContent-Type: application/vnd.apple.mpegurl\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        govde.len()
    );
    let _ = akis.write_all(bas.as_bytes()).await;
    let _ = akis.write_all(govde.as_bytes()).await;
    let _ = akis.shutdown().await;
}

async fn baglanti(mut akis: tokio::net::TcpStream, p: Arc<Paylasilan>) {
    use tokio::io::AsyncReadExt;
    let mut tampon = vec![0u8; 4096];
    let mut n = 0;
    // İstek satırı + başlıklar (gövde yok)
    while n < tampon.len() {
        match tokio::time::timeout(std::time::Duration::from_secs(5), akis.read(&mut tampon[n..])).await {
            Ok(Ok(0)) | Err(_) | Ok(Err(_)) => break,
            Ok(Ok(k)) => {
                n += k;
                if tampon[..n].windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
        }
    }
    let istek = String::from_utf8_lossy(&tampon[..n]);
    let yol = istek.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("").to_string();
    if yol.starts_with("/master.m3u8") {
        let liste = match ana_liste_al(&p.master) {
            Some(m) => Ok(m),
            None => getir(&p.http, &p.master).await,
        };
        match liste {
            Ok(m) => {
                let (yeni, adresler) = ana_liste_donustur(&m, &p.master);
                *p.varyantlar.lock().unwrap_or_else(|e| e.into_inner()) = adresler;
                *p.ozetler.lock().unwrap_or_else(|e| e.into_inner()) = varyant_ozetleri(&yeni);
                yanitla(&mut akis, 200, &yeni).await;
            }
            Err(e) => {
                tracing::warn!("düşük gecikme aracısı: ana liste alınamadı ({e})");
                yanitla(&mut akis, 502, "").await;
            }
        }
        return;
    }
    let sira = yol.strip_prefix("/v/").and_then(|r| r.split('.').next()).and_then(|r| r.parse::<usize>().ok());
    let adres = sira.and_then(|i| p.varyantlar.lock().unwrap_or_else(|e| e.into_inner()).get(i).cloned());
    let Some(adres) = adres else {
        yanitla(&mut akis, 404, "").await;
        return;
    };
    match getir(&p.http, &adres).await {
        Ok(m) => {
            let yerel_simdi = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
            if let Some(ss) = sunucu_saati(&m) {
                let fark = ss - yerel_simdi;
                let mut f = p.durum.saat_farki.lock().unwrap_or_else(|e| e.into_inner());
                // Örneklerin en büyüğü: önbellekten gelen eski liste farkı küçük gösterir
                if fark.abs() < 600.0 {
                    *f = Some(f.map_or(fark, |x| x.max(fark)));
                }
            }
            *p.durum.ort_parca.lock().unwrap_or_else(|e| e.into_inner()) = ortalama_parca(&m);
            let (yeni, oz, ilk) = if p.dusuk {
                varyant_donustur(&m, &adres)
            } else {
                let (yeni, ilk) = varyant_gecir(&m, &adres);
                (yeni, liste_ozellikleri(&m), ilk)
            };
            {
                let mut o = p.durum.ozellikler.lock().unwrap_or_else(|e| e.into_inner());
                if o.is_none() {
                    // Kick'in gerçek liste yapısı günlüğe (yalnızca etiket adları/sayıları; adres ya da imza YOK)
                    tracing::info!(
                        "yayın listesi özellikleri: varyant={} ({}) PREFETCH={} EXT-X-PART={} SERVER-CONTROL={} PART-HOLD-BACK={} PRELOAD-HINT={} PROGRAM-DATE-TIME={} hedef süre={}",
                        sira.unwrap_or_default(),
                        sira.and_then(|s| p.ozetler.lock().unwrap_or_else(|e| e.into_inner()).get(&s).cloned()).unwrap_or_default(),
                        oz.prefetch,
                        oz.part,
                        oz.server_control,
                        oz.part_hold_back,
                        oz.preload_hint,
                        oz.pdt,
                        oz.hedef_sure
                    );
                }
                *o = Some(oz);
            }
            {
                let mut i = p.durum.ilk_pdt.lock().unwrap_or_else(|e| e.into_inner());
                if i.is_none() {
                    *i = ilk;
                }
            }
            yanitla(&mut akis, 200, &yeni).await;
        }
        Err(e) => {
            tracing::warn!("düşük gecikme aracısı: varyant listesi alınamadı ({e})");
            yanitla(&mut akis, 502, "").await;
        }
    }
}

impl Vekil {
    /// Aracıyı başlat; dönen `master_adres` GStreamer'a verilir
    pub fn baslat(kick_master: &str, kademe: u32, dusuk: bool) -> Result<Vekil, String> {
        let dinleyici = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        dinleyici.set_nonblocking(true).map_err(|e| e.to_string())?;
        let port = dinleyici.local_addr().map_err(|e| e.to_string())?.port();
        let durum = Arc::new(VekilDurumu::default());
        durum.kademe.store(kademe.min(3), Ordering::Relaxed);
        let (kapat, mut kapandi) = tokio::sync::oneshot::channel::<()>();
        // Ağ işçisinin çalışma ortamı ve paylaşılan HTTP istemcisi: önceden her oynatıcı açılışında (kanal değişimi,
        // yeniden bağlanma, canlıya yetişme) yeni iş parçacığı + tokio ortamı + HTTP istemcisi kuruluyordu → her seferinde
        // Kick/IVS'e yeni TCP+TLS el sıkışması (açılışa ~100–300 ms) ve uzun kullanımda boşa iş parçacığı/soket.
        // Paylaşılan havuzda ağ işçisinin az önce kalite listesi için açtığı bağlantı yeniden kullanılır.
        let ortam = crate::arkaplan::calisma_ortami();
        let http = if ortam.is_some() {
            crate::kick::resmi::http_istemcisi()
        } else {
            reqwest::Client::builder()
                .user_agent(crate::kick::resmi::HTTP_KIMLIGI)
                .connect_timeout(std::time::Duration::from_secs(5))
                .build()
                .map_err(|e| e.to_string())?
        };
        let p = Arc::new(Paylasilan {
            master: kick_master.to_string(),
            varyantlar: Mutex::new(Vec::new()),
            ozetler: Default::default(),
            durum: durum.clone(),
            http,
            dusuk,
        });
        let dongu = async move {
            let Ok(dinleyici) = tokio::net::TcpListener::from_std(dinleyici) else { return };
            loop {
                tokio::select! {
                    _ = &mut kapandi => break,
                    b = dinleyici.accept() => {
                        match b {
                            Ok((akis, _)) => {
                                tokio::spawn(baglanti(akis, p.clone()));
                            }
                            // Geçici hata (ör. soket kalmadı): döngü işlemciyi boşa harcamasın
                            Err(_) => tokio::time::sleep(std::time::Duration::from_millis(100)).await,
                        }
                    }
                }
            }
        };
        match ortam {
            Some(o) => {
                o.spawn(dongu);
            }
            // Ağ işçisi yoksa (yalnızca testler) kendi iş parçacığında
            None => {
                std::thread::Builder::new()
                    .name("rustkicket-hls-araci".into())
                    .spawn(move || {
                        if let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() {
                            rt.block_on(dongu);
                        }
                    })
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(Vekil { master_adres: format!("http://127.0.0.1:{port}/master.m3u8"), durum, kapat: Some(kapat) })
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    const TABAN: &str = "https://x.playback.live-video.net/api/video/v1/kanal/variant.m3u8?token=abc";

    /// hlsdemux2 `gst_hls_media_playlist_get_starting_segment` benzetimi: listenin sonundan HOLD-BACK geri, o noktayı
    /// içeren parçanın başı (SNAP_BEFORE)
    fn baslangic_parcasi(liste: &str) -> String {
        let hb: f64 = liste.split("HOLD-BACK=").nth(1).unwrap().split([',', '\n']).next().unwrap().parse().unwrap();
        let mut parcalar = Vec::new();
        let mut sure = 0.0;
        for l in liste.lines() {
            if let Some(v) = l.strip_prefix("#EXTINF:") {
                sure = v.split(',').next().unwrap().parse().unwrap();
            } else if !l.starts_with('#') && !l.is_empty() {
                parcalar.push((sure, l.to_string()));
            }
        }
        let toplam: f64 = parcalar.iter().map(|p| p.0).sum();
        let nokta = toplam - hb;
        let mut bas = 0.0;
        for (s, a) in &parcalar {
            if nokta < bas + s {
                return a.clone();
            }
            bas += s;
        }
        parcalar.last().unwrap().1.clone()
    }

    #[test]
    fn mutlak_adresler() {
        assert_eq!(mutlak(TABAN, "seg5.ts"), "https://x.playback.live-video.net/api/video/v1/kanal/seg5.ts");
        assert_eq!(mutlak(TABAN, "/a/b.ts"), "https://x.playback.live-video.net/a/b.ts");
        assert_eq!(mutlak(TABAN, "https://c/d.ts"), "https://c/d.ts");
    }

    #[test]
    fn prefetch_ve_hold_back() {
        let liste = "#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-TARGETDURATION:2\n#EXT-X-MEDIA-SEQUENCE:10\n\
            #EXT-X-PROGRAM-DATE-TIME:2026-12-04T18:00:00.500Z\n#EXTINF:2.000,\nseg10.ts\n#EXTINF:2.000,\nseg11.ts\n\
            #EXTINF:1.900,\nseg12.ts\n#EXT-X-PREFETCH:seg13.ts\n#EXT-X-PREFETCH:seg14.ts\n";
        let (yeni, oz, ilk) = varyant_donustur(liste, TABAN);
        assert_eq!(oz.prefetch, 2);
        assert!(!oz.part && oz.pdt);
        // 2 PREFETCH × ortalama (2+2+1,9)/3 − 0,25 → üretilmekte olan parçanın başı
        assert!(yeni.contains("#EXT-X-SERVER-CONTROL:HOLD-BACK=3.683\n"), "{yeni}");
        assert_eq!(baslangic_parcasi(&yeni), "https://x.playback.live-video.net/api/video/v1/kanal/seg13.ts");
        assert!(!yeni.contains("PREFETCH"));
        // Önceden istenen parçalar normal parça oldu (ortalama süre), adresler mutlak
        assert!(yeni.contains("#EXTINF:1.967,\nhttps://x.playback.live-video.net/api/video/v1/kanal/seg14.ts\n"));
        assert_eq!(yeni.matches("#EXTINF").count(), 5);
        let beklenen = crate::zaman::iso_unix("2026-12-04T18:00:00Z").unwrap() as f64 + 0.5;
        assert_eq!(ilk, Some(beklenen));
    }

    #[test]
    fn gercek_ll_hls_degistirilmez() {
        let liste = "#EXTM3U\n#EXT-X-TARGETDURATION:4\n#EXT-X-SERVER-CONTROL:CAN-BLOCK-RELOAD=YES,PART-HOLD-BACK=1.0\n\
            #EXT-X-PART-INF:PART-TARGET=0.33\n#EXTINF:4.0,\ns1.mp4\n#EXT-X-PART:DURATION=0.33,URI=\"p1.mp4\"\n#EXT-X-PRELOAD-HINT:TYPE=PART,URI=\"p2.mp4\"\n";
        let (yeni, oz, _) = varyant_donustur(liste, TABAN);
        assert!(oz.part && oz.part_hold_back && oz.preload_hint);
        assert!(yeni.contains("#EXT-X-SERVER-CONTROL:CAN-BLOCK-RELOAD=YES,PART-HOLD-BACK=1.0\n"));
        assert!(!yeni.contains("HOLD-BACK=8"));
        assert!(yeni.contains("URI=\"https://x.playback.live-video.net/api/video/v1/kanal/p2.mp4\""));
    }

    #[test]
    fn var_olan_hold_back_degistirilir() {
        let liste = "#EXTM3U\n#EXT-X-TARGETDURATION:2\n#EXT-X-SERVER-CONTROL:HOLD-BACK=6.0,CAN-SKIP-UNTIL=12\n#EXTINF:2,\na.ts\n";
        let (yeni, _, ilk) = varyant_donustur(liste, TABAN);
        // PREFETCH yok: son (tamamlanmış) parçanın başı
        assert!(yeni.contains("#EXT-X-SERVER-CONTROL:HOLD-BACK=1.800,CAN-SKIP-UNTIL=12\n"), "{yeni}");
        assert_eq!(ilk, None);
    }

    #[test]
    fn gercek_kick_listesi() {
        // kick.com (IVS) varyant listesi, 5 Aralık 2026 (adresler kısaltıldı): parçalar ~4,17 sn, 2 PREFETCH, PDT, sunucu saati
        let liste = "#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-TARGETDURATION:6\n#EXT-X-MEDIA-SEQUENCE:2647\n\
            #EXT-X-DATERANGE:ID=\"playlist-creation-1796444869\",CLASS=\"timestamp\",START-DATE=\"2026-12-05T04:27:49.173Z\",END-ON-NEXT=YES,X-SERVER-TIME=\"1796444869.17\"\n\
            #EXT-X-PROGRAM-DATE-TIME:2026-12-05T04:27:37.671Z\n#EXTINF:4.167,live\nhttps://c/v1/segment/a.ts\n\
            #EXT-X-PROGRAM-DATE-TIME:2026-12-05T04:27:41.838Z\n#EXTINF:4.167,live\nhttps://c/v1/segment/b.ts\n\
            #EXT-X-PREFETCH:https://c/v1/segment/c.ts?dna=x\n#EXT-X-PREFETCH:https://c/v1/segment/d.ts?dna=x\n";
        assert_eq!(sunucu_saati(liste), Some(1796444869.17));
        let (yeni, oz, ilk) = varyant_donustur(liste, TABAN);
        assert_eq!((oz.prefetch, oz.hedef_sure, oz.pdt), (2, 6.0, true));
        assert!(yeni.contains("#EXT-X-SERVER-CONTROL:HOLD-BACK=8.084\n"), "{yeni}");
        assert!(yeni.contains("#EXT-X-TARGETDURATION:4\n") && !yeni.contains("TARGETDURATION:6"), "{yeni}");
        assert!(yeni.contains("#EXTINF:4.167,\nhttps://c/v1/segment/d.ts?dna=x\n"));
        // GStreamer'ın seçeceği başlangıç: henüz başlamamış d DEĞİL, üretilmekte olan c (5 Aralık hatası)
        assert_eq!(baslangic_parcasi(&yeni), "https://c/v1/segment/c.ts?dna=x");
        assert!(ilk.is_some());
    }

    #[test]
    fn ana_liste() {
        let m = "#EXTM3U\n#EXT-X-MEDIA:TYPE=VIDEO,GROUP-ID=\"chunked\",NAME=\"1080p\"\n#EXT-X-STREAM-INF:BANDWIDTH=8000000,VIDEO=\"chunked\"\nhttps://h/a.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=160000,VIDEO=\"audio_only\"\nb/c.m3u8\n";
        let (yeni, adresler) = ana_liste_donustur(m, "https://h/master.m3u8?t=1");
        assert_eq!(adresler, vec!["https://h/a.m3u8".to_string(), "https://h/b/c.m3u8".to_string()]);
        assert!(yeni.contains("BANDWIDTH=8000000,VIDEO=\"chunked\"\n/v/0.m3u8\n"));
        assert!(yeni.contains("/v/1.m3u8"));
    }

    #[test]
    fn kararli_liste_aynen_gecer() {
        let liste = "#EXTM3U\n#EXT-X-TARGETDURATION:6\n#EXT-X-PROGRAM-DATE-TIME:2026-12-05T04:27:37.671Z\n#EXTINF:4.167,live\nseg/a.ts\n\
            #EXT-X-PROGRAM-DATE-TIME:2026-12-05T04:27:41.838Z\n#EXTINF:4.167,live\nhttps://c/b.ts\n#EXT-X-PREFETCH:https://c/c.ts\n";
        let (yeni, ilk) = varyant_gecir(liste, TABAN);
        // Hedef süre, PREFETCH aynen; HOLD-BACK eklenmez; yalnızca göreli adres mutlak
        assert!(yeni.contains("#EXT-X-TARGETDURATION:6\n") && yeni.contains("#EXT-X-PREFETCH:https://c/c.ts\n") && !yeni.contains("HOLD-BACK"), "{yeni}");
        assert!(yeni.contains("https://x.playback.live-video.net/api/video/v1/kanal/seg/a.ts\n"));
        assert_eq!(ilk, Some(crate::zaman::iso_unix("2026-12-05T04:27:37Z").unwrap() as f64 + 0.671));
    }

    #[test]
    fn altyazi_izleri_cikarilir() {
        // Gerçek Kick ana listesi biçimi (7 Aralık 2026, adresler kısaltıldı)
        let m = "#EXTM3U\n#EXT-X-MEDIA:TYPE=VIDEO,GROUP-ID=\"chunked\",NAME=\"1080p60\",AUTOSELECT=YES,DEFAULT=YES\n\
            #EXT-X-STREAM-INF:BANDWIDTH=9008208,RESOLUTION=1920x1080,CODECS=\"avc1.64002A,mp4a.40.2\",VIDEO=\"chunked\",FRAME-RATE=60.000,SUBTITLES=\"subtitles\"\n\
            https://h/a.m3u8\n\
            #EXT-X-MEDIA:TYPE=SUBTITLES,GROUP-ID=\"subtitles\",NAME=\"Arabic\",AUTOSELECT=YES,DEFAULT=NO,FORCED=NO,LANGUAGE=\"ar\",IVS-DELAY-HINT-MS=4000,URI=\"https://h/ar.m3u8\"\n\
            #EXT-X-MEDIA:TYPE=SUBTITLES,GROUP-ID=\"subtitles\",NAME=\"Turkish\",AUTOSELECT=YES,DEFAULT=NO,LANGUAGE=\"tr\",URI=\"https://h/tr.m3u8\"\n";
        let (yeni, adresler) = ana_liste_donustur(m, "https://h/master.m3u8");
        assert_eq!(adresler, vec!["https://h/a.m3u8".to_string()]);
        assert!(!yeni.contains("SUBTITLES"), "{yeni}");
        assert!(
            yeni.contains(
                "#EXT-X-STREAM-INF:BANDWIDTH=9008208,RESOLUTION=1920x1080,CODECS=\"avc1.64002A,mp4a.40.2\",VIDEO=\"chunked\",FRAME-RATE=60.000\n/v/0.m3u8\n"
            ),
            "{yeni}"
        );
    }
}
