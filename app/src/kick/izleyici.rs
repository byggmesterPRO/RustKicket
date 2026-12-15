//! İzlenen yayının izleyici sayısı — Kick web istemcisinin kullandığı kaynakla ve onun hızında.
//!
//! İnceleme (9 Aralık 2026, yerleşik tarayıcıda kick.com/<kanal>, girişsiz; sayfanın kendi ağ istekleri izlendi):
//! Kick kanal sayfası izleyici sayısını `GET web.kick.com/api/v1/livestreams/{yayın uuid}/viewer-count`
//! (`{"data":{"show_view_count":true,"viewer_count":N}}`, ~75 bayt) ile 60 sn'de bir sorar. Yayın uuid'si
//! `GET web.kick.com/api/v1/channels/{slug}/livestream` yanıtında (`data.livestream.id`; çevrimdışıyken `data: {}`).
//! Yanıt Cloudflare'de `Cache-Control: public, max-age=60` ile önbellekli; `Age` başlığı değerin önbellekte ne kadar
//! beklediğini söyler. Biten/bilinmeyen yayın uuid'si → 404. Çerez/token gerekmez; dürüst User-Agent ile 200.
//!
//! ASIL KAYNAK GERÇEK ZAMANLI: sayfa ayrıca Centrifugo'da `viewer-count.{kanal kimliği}` kanalına abone olur;
//! `ViewerCountUpdated` itmesi (`{"channel_id","viewer_count","measured_at","seq"}`) 15 sn'de bir gelir. Kick,
//! itilen değer son 30 sn içindeyse onu, değilse yoklanan değeri gösterir. ÖLÇÜM (9 Ara, rraenee, 5 dk): REST uçları
//! (viewer-count, v2 kanal, v2 livestream) Kick ekranındaki sayıyı ~80 sn GERİDEN veriyor; itme ölçümden ~1,4 sn
//! sonra ulaşıyor. Misafir token'ıyla abonelik çalışıyor (sohbetle aynı yol, Origin yok).
//!
//! Strateji: itme tazeyse (son 45 sn) sayı için hiç istek atılmaz; yalnızca 2 dk'da bir yayın kaydı (başlık,
//! kategori, canlı durumu). İtme gelmiyorsa (bağlantı koptu/engellendi) REST yedeği devreye girer: değer önbellekte en
//! çok 60 sn yaşadığı için daha sık sormak yeni bilgi getirmez; bir sonraki istek önbellekteki kopyanın süresi dolduktan
//! hemen SONRAYA kurulur (`60 − Age + pay`).

use crate::kick::resmi::Hata;
use crate::kick::uclar::uclar;
use serde_json::Value;
use std::time::{Duration, Instant};

/// Kick web istemcisinin yoklama aralığı = sunucu önbellek ömrü
pub const ARALIK: Duration = Duration::from_secs(60);
/// Önbellek süresi dolduktan sonra beklenen pay (saat/yuvarlama farkı; Cloudflare'in yeni kopyayı alması)
const PAY: Duration = Duration::from_millis(1500);
/// Önbellek bilgisinden bağımsız en kısa bekleme (aynı değeri art arda sormamak için)
const EN_KISA: Duration = Duration::from_secs(5);
/// Her kaçıncı yoklamada yayın kaydı da alınır (başlık, kategori, canlı durumu, yeni yayın uuid'si) → 2 dk
const KAYIT_HER: u32 = 2;
/// Yanıt gelmeyen istek bu süreden sonra kayıp sayılır (HTTP zaman aşımı 20 sn)
const KAYIP: Duration = Duration::from_secs(30);
/// Son itme bu kadar yeniyse REST ile sayı sorulmaz (itme 15 sn'de bir; 2 itme kaçırılabilir)
const ITME_TAZE: Duration = Duration::from_secs(45);

/// Gerçek zamanlı izleyici sayısı itmesi
#[derive(Debug, Clone, PartialEq)]
pub struct Itme {
    pub kanal_id: u64,
    pub sayi: u64,
    /// Artan sıra numarası (eski/yinelenen itme ayıklanır)
    pub seq: u64,
    /// Kick'in sayıyı ölçtüğü an (unix sn)
    pub olculen: Option<i64>,
    /// İşçinin itmeyi aldığı an (unix ms; ölçüm günlüğü için — arayüze geçiş gecikmesini ayırır)
    pub alindi_ms: u128,
}

/// Centrifugo itmesi → izleyici sayısı (yalnızca `ViewerCountUpdated`)
pub fn itme_ayristir(v: &Value) -> Option<Itme> {
    let d = v.pointer("/push/pub/data")?;
    if d.get("event").and_then(|e| e.as_str()) != Some("ViewerCountUpdated") {
        return None;
    }
    let ic = match d.get("data")? {
        Value::String(s) => serde_json::from_str::<Value>(s).ok()?,
        o => o.clone(),
    };
    Some(Itme {
        kanal_id: ic.get("channel_id").and_then(|x| x.as_u64())?,
        sayi: ic.get("viewer_count").and_then(|x| x.as_u64())?,
        seq: ic.get("seq").and_then(|x| x.as_u64()).unwrap_or(0),
        olculen: ic.get("measured_at").and_then(|x| x.as_i64()),
        alindi_ms: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0),
    })
}

/// Görev bırakılana kadar `viewer-count.{kanal_id}` kanalını dinler (kopmada kendiliğinden yeniden bağlanır)
pub async fn canli_dinle(http: reqwest::Client, kanal_id: u64, gonder: impl Fn(Itme)) {
    let kanallar = [format!("viewer-count.{kanal_id}")];
    crate::kick::sohbet::surekli(&http, &kanallar, "izleyici sayısı", &|_| {}, &|v| {
        if let Some(i) = itme_ayristir(v).filter(|i| i.kanal_id == kanal_id) {
            gonder(i);
        }
    })
    .await
}

/// Kanalın o anki yayın kaydından gereken alanlar
#[derive(Debug, Clone, PartialEq)]
pub struct YayinKaydi {
    pub id: String,
    pub baslik: String,
    pub kategori: String,
}

/// Bir yoklamanın sonucu
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CanliDurum {
    /// Yayın kaydı istendiyse: Some(Some) = canlı, Some(None) = çevrimdışı; istenmediyse None
    pub kayit: Option<Option<YayinKaydi>>,
    pub izleyici: Option<u64>,
    /// Kick izleyici sayısını gizliyorsa false
    pub goster: bool,
    /// Önbellekteki değerin yaşı (`Age` başlığı); bir sonraki isteğin zamanı buna göre kurulur
    pub yas: Option<Duration>,
    /// Önbellek ömrü (`Cache-Control: max-age`)
    pub omur: Option<Duration>,
}

/// `web.kick.com/api/v1/channels/{slug}/livestream` → yayın kaydı (çevrimdışıysa None)
pub fn kayit_ayristir(v: &Value) -> Option<YayinKaydi> {
    let l = v.pointer("/data/livestream").filter(|l| l.is_object())?;
    let id = l.get("id").and_then(|x| x.as_str()).filter(|s| !s.is_empty())?.to_string();
    let s = |yol: &str| l.pointer(yol).and_then(|x| x.as_str()).unwrap_or_default().trim().to_string();
    Some(YayinKaydi { id, baslik: crate::localization::rtl::duzelt(s("/title")), kategori: s("/category/name") })
}

/// `…/viewer-count` → (sayı, göster)
pub fn sayi_ayristir(v: &Value) -> Option<(u64, bool)> {
    let d = v.get("data")?;
    let n = d.get("viewer_count").and_then(|x| x.as_u64())?;
    Some((n, d.get("show_view_count").and_then(|x| x.as_bool()).unwrap_or(true)))
}

/// Yayın uuid'si adres yoluna yazılmadan önce doğrulanır
fn guvenli_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

fn max_age(cc: &str) -> Option<Duration> {
    cc.split(',').find_map(|p| p.trim().strip_prefix("max-age=")).and_then(|s| s.trim().parse::<u64>().ok()).map(Duration::from_secs)
}

async fn al(http: &reqwest::Client, adres: &str) -> Result<(Value, Option<Duration>, Option<Duration>), Hata> {
    let y = uclar().basliklar(http.get(adres).header("Accept", "application/json")).send().await.map_err(|e| Hata::Ag(e.without_url().to_string()))?;
    let kod = y.status().as_u16();
    let baslik = |ad: &str| y.headers().get(ad).and_then(|s| s.to_str().ok()).unwrap_or("").to_string();
    let yas = baslik("age").trim().parse::<u64>().ok().map(Duration::from_secs);
    let omur = max_age(&baslik("cache-control"));
    let sunucu = crate::kick::resmi_olmayan::sunucu_adi(&y);
    let govde = y.text().await.unwrap_or_default();
    if let Some(h) = crate::kick::resmi_olmayan::yanit_hatasi(kod, &sunucu, &govde) {
        if h == Hata::Engellendi {
            tracing::warn!("izleyici sayısı isteği erişim kontrolü tarafından engellendi (HTTP {kod}); aşılmayacak");
        }
        return Err(h);
    }
    serde_json::from_str(&govde).map(|v| (v, yas, omur)).map_err(|_| Hata::Sunucu(kod))
}

/// Bir yoklama. `yayin_id` bilinmiyorsa ya da `kayit_iste` ise önce yayın kaydı alınır (çevrimdışıysa sayı
/// istenmez). Yayın uuid'si 404 verirse (yayın bitti / yeniden başladı) kayıt yeniden alınıp bir kez daha denenir.
pub async fn yokla(http: &reqwest::Client, slug: &str, yayin_id: Option<String>, kayit_iste: bool, sayi_iste: bool) -> Result<CanliDurum, Hata> {
    let slug = crate::kick::resmi_olmayan::guvenli_slug(slug)?;
    let mut durum = CanliDurum::default();
    let mut id = yayin_id.filter(|i| guvenli_id(i));
    let kayit_al = |slug: String| async move {
        let (v, _, _) = al(http, &uclar().web_adresi(&uclar().canli_kayit.replace("{slug}", &slug))).await?;
        Ok::<_, Hata>(kayit_ayristir(&v))
    };
    if id.is_none() || kayit_iste {
        let k = kayit_al(slug.clone()).await?;
        id = k.as_ref().map(|k| k.id.clone()).filter(|i| guvenli_id(i));
        durum.kayit = Some(k);
    }
    if !sayi_iste {
        return Ok(durum);
    }
    for deneme in 0..2 {
        let Some(i) = id.clone() else { return Ok(durum) };
        match al(http, &uclar().web_adresi(&uclar().izleyici_sayisi.replace("{id}", &i))).await {
            Ok((v, yas, omur)) => {
                let (n, goster) = sayi_ayristir(&v).ok_or(Hata::Sunucu(200))?;
                durum.izleyici = Some(n);
                durum.goster = goster;
                durum.yas = yas;
                durum.omur = omur;
                return Ok(durum);
            }
            Err(Hata::Bulunamadi) if deneme == 0 => {
                let k = kayit_al(slug.clone()).await?;
                id = k.as_ref().map(|k| k.id.clone()).filter(|x| guvenli_id(x) && *x != i);
                durum.kayit = Some(k);
            }
            Err(e) => return Err(e),
        }
    }
    Ok(durum)
}

/// Yedek: web.kick.com uçları engellenir/bozulursa eski kaynak (kick.com/api/v2/channels/{slug}, ~10 KB)
pub async fn yedekle(http: &reqwest::Client, slug: &str) -> Result<CanliDurum, Hata> {
    let v2 = crate::kick::resmi_olmayan::kanal(http, slug).await?;
    Ok(CanliDurum {
        kayit: Some(v2.canli.then(|| YayinKaydi { id: String::new(), baslik: v2.baslik.clone(), kategori: v2.kategori.clone() })),
        izleyici: v2.canli.then_some(v2.izleyici),
        goster: true,
        yas: None,
        omur: None,
    })
}

/// İzle sayfasındaki yoklamanın zamanlaması (arayüz iş parçacığında; ağ yok, saat dışarıdan verilir → test edilebilir)
#[derive(Debug, Clone)]
pub struct Zamanlayici {
    pub slug: String,
    pub yayin_id: Option<String>,
    sonraki: Instant,
    bekleyen: Option<Instant>,
    hata: u32,
    sayac: u32,
    /// Ekrandaki sayının en son tazelendiği an (itme ya da REST)
    pub son_deger: Option<Instant>,
    son_itme: Option<Instant>,
    son_seq: u64,
}

impl Zamanlayici {
    /// Kanal açılınca: ilk yoklama hemen (liste/v2 değeri Kick'in gösterdiğiyle değişsin)
    pub fn yeni(slug: &str, simdi: Instant) -> Self {
        Zamanlayici { slug: slug.to_string(), yayin_id: None, sonraki: simdi, bekleyen: None, hata: 0, sayac: 0, son_deger: None, son_itme: None, son_seq: 0 }
    }

    /// Gerçek zamanlı itme geldi: daha yeniyse true (ekrana yazılmalı)
    pub fn itme_geldi(&mut self, simdi: Instant, seq: u64) -> bool {
        if seq != 0 && seq <= self.son_seq {
            return false;
        }
        self.son_seq = seq;
        self.son_itme = Some(simdi);
        self.son_deger = Some(simdi);
        true
    }

    /// İtmeler akıyor mu (akıyorsa REST'ten sayı sorulmaz; REST değeri ~80 sn eski olduğu için yazılmaz da)
    pub fn itme_taze(&self, simdi: Instant) -> bool {
        self.son_itme.is_some_and(|t| simdi.duration_since(t) <= ITME_TAZE)
    }

    pub fn sira_geldi(&self, simdi: Instant) -> bool {
        self.bekleyen.is_none_or(|b| simdi.duration_since(b) > KAYIP) && simdi >= self.sonraki
    }

    /// Sonraki yoklamaya kalan süre (yeniden çizim zamanlaması için)
    pub fn kalan(&self, simdi: Instant) -> Duration {
        self.sonraki.saturating_duration_since(simdi)
    }

    /// Sıra geldiğinde çağrılır. Some((kayıt, sayı)) = bu istek gönderilmeli; None = gerek yok (itmeler akıyor ve
    /// yayın kaydının sırası değil), bir sonraki tura kadar beklenir.
    pub fn gonderildi(&mut self, simdi: Instant) -> Option<(bool, bool)> {
        let kayit = self.yayin_id.is_none() || self.sayac.is_multiple_of(KAYIT_HER);
        self.sayac += 1;
        let sayi = !self.itme_taze(simdi);
        if !kayit && !sayi {
            self.sonraki = simdi + ARALIK;
            return None;
        }
        self.bekleyen = Some(simdi);
        Some((kayit, sayi))
    }

    pub fn basarili(&mut self, simdi: Instant, d: &CanliDurum) {
        self.bekleyen = None;
        self.hata = 0;
        if d.izleyici.is_some() && !self.itme_taze(simdi) {
            self.son_deger = Some(simdi);
        }
        if let Some(k) = &d.kayit {
            // Boş kimlik = yedek kaynaktan (v2) gelen kayıt: bir sonraki yoklama yine kaydı ister
            self.yayin_id = k.as_ref().map(|k| k.id.clone()).filter(|i| !i.is_empty());
        }
        // Önbellekteki kopya ne zaman yenilenecekse hemen sonrasına kur (bilinmiyorsa düz 60 sn)
        let bekle = match (d.yas, d.omur) {
            (Some(yas), Some(omur)) if omur > Duration::ZERO => omur.saturating_sub(yas) + PAY,
            _ => ARALIK,
        };
        self.sonraki = simdi + bekle.clamp(EN_KISA, ARALIK + PAY);
    }

    /// Ağ hatası / engel: 5, 10, 20, 40 sn… en çok 60 sn arayla yeniden dene (bağlantı gelince kendiliğinden toparlar)
    pub fn basarisiz(&mut self, simdi: Instant) {
        self.bekleyen = None;
        self.hata = self.hata.saturating_add(1);
        let bekle = EN_KISA.saturating_mul(1 << (self.hata - 1).min(4)).min(ARALIK);
        self.sonraki = simdi + bekle;
    }

    /// Son başarılı değer 3 aralıktan eskiyse ekrandaki sayı "bayat" gösterilir
    pub fn bayat_mi(&self, simdi: Instant) -> bool {
        match self.son_deger {
            Some(t) => simdi.duration_since(t) > ARALIK * 3,
            None => self.hata >= 3,
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use serde_json::json;

    #[test]
    fn ayristirma() {
        // Gerçek yanıtlar (9 Aralık 2026)
        let v = json!({"data":{"show_view_count":true,"viewer_count":21283},"message":"Success"});
        assert_eq!(sayi_ayristir(&v), Some((21283, true)));
        assert_eq!(sayi_ayristir(&json!({"data":{}})), None);
        let k = json!({"data":{"livestream":{"category":{"id":8,"name":"Grand Theft Auto V (GTA)"},"id":"01a25ba4-25f0-70d8-841c-fdfff2e2c79e","title":" BUYRUNNN "}},"message":"Success"});
        assert_eq!(
            kayit_ayristir(&k),
            Some(YayinKaydi { id: "01a25ba4-25f0-70d8-841c-fdfff2e2c79e".into(), baslik: "BUYRUNNN".into(), kategori: "Grand Theft Auto V (GTA)".into() })
        );
        assert_eq!(kayit_ayristir(&json!({"data":{},"message":"Success"})), None);
        assert!(guvenli_id("01a25ba4-25f0-70d8-841c-fdfff2e2c79e"));
        assert!(!guvenli_id("../x") && !guvenli_id(""));
        assert_eq!(max_age("public, max-age=60"), Some(Duration::from_secs(60)));
    }

    #[test]
    fn zamanlama() {
        let t0 = Instant::now();
        let mut z = Zamanlayici::yeni("a", t0);
        assert!(z.sira_geldi(t0));
        assert_eq!(z.gonderildi(t0), Some((true, true)), "uuid bilinmiyor → kayıt da istenir");
        assert!(!z.sira_geldi(t0 + Duration::from_secs(10)), "yanıt beklenirken ikinci istek yok");
        let d = CanliDurum {
            kayit: Some(Some(YayinKaydi { id: "ab-1".into(), baslik: String::new(), kategori: String::new() })),
            izleyici: Some(5),
            goster: true,
            yas: Some(Duration::from_secs(42)),
            omur: Some(Duration::from_secs(60)),
        };
        let t1 = t0 + Duration::from_millis(200);
        z.basarili(t1, &d);
        assert_eq!(z.yayin_id.as_deref(), Some("ab-1"));
        // Önbellek kopyası 18 sn sonra yenilenecek → 19,5 sn sonra sor
        assert_eq!(z.kalan(t1), Duration::from_millis(19_500));
        let t2 = t1 + z.kalan(t1);
        assert_eq!(z.gonderildi(t2), Some((false, true)), "2. yoklama yalnızca sayı");
        z.basarili(t2, &CanliDurum { yas: Some(Duration::ZERO), omur: Some(Duration::from_secs(60)), ..Default::default() });
        assert_eq!(z.kalan(t2), ARALIK + PAY);
        assert_eq!(z.gonderildi(t2 + ARALIK + PAY), Some((true, true)), "3. yoklama kayıtla (2 dk'da bir)");
        // Önbellek bilgisi yoksa düz 60 sn
        z.basarili(t2, &CanliDurum::default());
        assert_eq!(z.kalan(t2), ARALIK);
    }

    #[test]
    fn itme() {
        // Gerçek itme (9 Aralık 2026, misafir abonelik)
        let v = json!({"push":{"channel":"viewer-count.26239555","pub":{"data":{"event":"ViewerCountUpdated",
            "data":"{\"channel_id\":26239555,\"viewer_count\":21570,\"measured_at\":1796842171,\"seq\":1796842171592}"},"tags":{"event":"ViewerCountUpdated"}}}});
        let i = itme_ayristir(&v).unwrap();
        assert_eq!((i.kanal_id, i.sayi, i.seq, i.olculen), (26239555, 21570, 1796842171592, Some(1796842171)));
        assert_eq!(itme_ayristir(&json!({"push":{"pub":{"data":{"event":"App\\Events\\ChatMessageEvent","data":"{}"}}}})), None);

        let t0 = Instant::now();
        let mut z = Zamanlayici::yeni("a", t0);
        z.gonderildi(t0);
        z.basarili(
            t0,
            &CanliDurum {
                kayit: Some(Some(YayinKaydi { id: "x".into(), baslik: String::new(), kategori: String::new() })),
                izleyici: Some(1),
                ..Default::default()
            },
        );
        assert!(z.itme_geldi(t0, 10));
        assert!(!z.itme_geldi(t0, 10), "yinelenen itme");
        assert!(!z.itme_geldi(t0, 9), "eski itme");
        // İtmeler akarken: sayı sorulmaz; kaydın sırası değilse hiç istek yok
        let t1 = t0 + Duration::from_secs(20);
        assert!(z.itme_geldi(t1, 11));
        assert_eq!(z.gonderildi(t1), None);
        assert_eq!(z.kalan(t1), ARALIK);
        assert!(z.itme_geldi(t1 + ARALIK - Duration::from_secs(5), 12));
        assert_eq!(z.gonderildi(t1 + ARALIK), Some((true, false)), "2 dk'da bir yalnızca kayıt");
        z.basarili(t1 + ARALIK, &CanliDurum::default());
        // İtme kesildi (45 sn+): REST yedeği sayıyı yeniden sorar
        assert_eq!(z.gonderildi(t1 + ARALIK * 2), Some((false, true)));
        assert!(!z.bayat_mi(t1 + Duration::from_secs(170)));
    }

    #[test]
    fn hata_beklemesi_ve_bayatlik() {
        let t0 = Instant::now();
        let mut z = Zamanlayici::yeni("a", t0);
        let mut t = t0;
        let mut beklemeler = Vec::new();
        for _ in 0..6 {
            z.gonderildi(t);
            z.basarisiz(t);
            beklemeler.push(z.kalan(t).as_secs());
            t += z.kalan(t);
        }
        assert_eq!(beklemeler, vec![5, 10, 20, 40, 60, 60]);
        assert!(z.bayat_mi(t), "hiç başarı yok, 3+ hata");
        z.gonderildi(t);
        z.basarili(t, &CanliDurum { izleyici: Some(1), ..Default::default() });
        assert!(!z.bayat_mi(t + Duration::from_secs(170)));
        assert!(z.bayat_mi(t + Duration::from_secs(181)));
        // Kayıp yanıt 30 sn sonra yeniden denenebilir
        let mut k = Zamanlayici::yeni("b", t0);
        k.gonderildi(t0);
        assert!(!k.sira_geldi(t0 + Duration::from_secs(29)));
        assert!(k.sira_geldi(t0 + Duration::from_secs(31)));
    }
}
