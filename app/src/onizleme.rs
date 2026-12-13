//! Gözat kartı önizlemesi (YouTube benzeri): kartın üstüne gelince sesli canlı yayın başlar, fare karttan
//! ayrılınca tamamen durur.
//!
//! Kurallar:
//! - Aynı anda EN ÇOK BİR önizleme hattı. Başka karta geçilince eskisi o karede bırakılır (Drop: ses hemen
//!   kesilir, hat ayrı iş parçacığında Null'a geçer → ağ bağlantıları, çözücü, ses çıkışı, liste aracısı kapanır).
//! - Fare kartların üzerinden hızla geçerken hat açılmaz: kartta `ADRES_BEKLEME` dolmadan adres bile istenmez,
//!   oynatıcı en erken `ACILIS_BEKLEME` sonunda açılır.
//! - Yayın adresi `ADRES_OMRU` boyunca önbellekte: aynı karta dönüş ağ isteği beklemeden başlar.
//! - Hata/zaman aşımında kart `HATA_BEKLEMESI` boyunca denenmez (sonsuz yeniden deneme döngüsü yok). Arayüz hiçbir
//!   zaman beklemez: adres işçide alınır, hat kurulumu eşzamansızdır, kapatma ayrı iş parçacığında.
//! - Ana oynatıcıdan tamamen ayrı: kendi `Oynatici`'si, karesi, olay kanalı ve dokusu. Ana oynatıcı varken (ya da
//!   Gözat dışındayken) önizleme açılmaz; kart tıklanınca önizleme ana oynatıcı açılmadan önce durur.

use crate::arkaplan::{Isci, Komut};
use crate::video::{Oynatici, VideoOlayi};
use eframe::egui;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Kart üzerinde bu kadar durulmadan yayın adresi istenmez (üzerinden geçilen kartlar için ağ isteği olmasın)
const ADRES_BEKLEME: Duration = Duration::from_millis(90);
/// Kart üzerinde bu kadar durulmadan oynatıcı açılmaz (adres önbellekteyse; değilse ağ yanıtı zaten bu kadar sürer)
const ACILIS_BEKLEME: Duration = Duration::from_millis(220);
/// İlk önizlemede GStreamer ısınmasının en çok bu kadar beklenmesi
const ISINMA_BEKLEME: Duration = Duration::from_millis(800);
/// Kick'in imzalı oynatma adresi saatlerce geçerli; yine de kısa tutulur (yayın bitmiş/yeniden başlamış olabilir)
const ADRES_OMRU: Duration = Duration::from_secs(60);
/// Yanıtsız kalan adres isteği bu süreden sonra yeniden gönderilebilir
const ISTEK_ZAMAN_ASIMI: Duration = Duration::from_secs(10);
/// Açılamayan / hata veren kartın önizlemesi bu süre denenmez
const HATA_BEKLEMESI: Duration = Duration::from_secs(30);
/// Hat açıldı ama bu sürede kare gelmediyse bırakılır (arka planda boşa ağ/işlemci kullanmasın)
const ILK_KARE_ZAMAN_ASIMI: Duration = Duration::from_secs(12);

struct Calisan {
    slug: String,
    oynatici: Oynatici,
    baslangic: Instant,
    ilk_kare: bool,
    ses: (f32, bool),
}

#[derive(Default)]
pub struct Onizleme {
    /// Bu karede fare altındaki kart (Gözat çizilirken yazılır, `guncelle` tüketir). Hiçbir kart bildirilmezse
    /// (fare ayrıldı, başka sayfa, üstte açılır pencere) önizleme aynı karede durur.
    hedef: Option<(String, u32)>,
    /// Üzerinde durulan kart ve ne zamandan beri
    ustunde: Option<(String, Instant)>,
    /// Gönderilmiş, yanıtı beklenen adres istekleri
    istekler: HashMap<String, Instant>,
    adresler: HashMap<String, (String, Instant)>,
    basarisiz: HashMap<String, Instant>,
    calisan: Option<Calisan>,
    doku: Option<egui::TextureHandle>,
}

impl Onizleme {
    /// Gözat kartı: fare bu kartın üstünde. `genislik_px`: kartın fiziksel piksel genişliği (kare bu boyuta ölçeklenir)
    pub fn kart_ustunde(&mut self, slug: &str, genislik_px: u32) {
        self.hedef = Some((slug.to_string(), genislik_px));
    }

    /// Bu kartın önizleme karesi (yalnızca ilk kare geldiyse; öncesinde kartın küçük resmi kalır)
    pub fn doku(&self, slug: &str) -> Option<egui::TextureHandle> {
        self.calisan.as_ref().filter(|c| c.slug == slug && c.ilk_kare).and(self.doku.clone())
    }

    /// Kartın üstündeyken önizleme hazırlanıyor (gösterge için)
    pub fn yukleniyor(&self, slug: &str) -> bool {
        let ustunde = self.ustunde.as_ref().is_some_and(|(s, t)| s == slug && t.elapsed() >= ADRES_BEKLEME);
        ustunde && !self.basarisiz.contains_key(slug) && !self.calisan.as_ref().is_some_and(|c| c.slug == slug && c.ilk_kare)
    }

    pub fn calisiyor(&self) -> bool {
        self.calisan.is_some()
    }

    /// İşçiden adres yanıtı. Fare artık o kartta olmasa da önbelleğe alınır (karta dönüş anında başlar).
    pub fn adres_geldi(&mut self, slug: String, adres: Option<String>) {
        self.istekler.remove(&slug);
        match adres {
            Some(a) => {
                self.adresler.insert(slug, (a, Instant::now()));
            }
            None => {
                self.basarisiz.insert(slug, Instant::now());
            }
        }
    }

    /// Önizlemeyi tamamen durdur: hat, aracı, ağ bağlantıları ve doku bırakılır
    pub fn durdur(&mut self) {
        if let Some(c) = self.calisan.take() {
            tracing::info!("önizleme durdu: {} ({:.1} sn)", c.slug, c.baslangic.elapsed().as_secs_f32());
        }
        self.doku = None;
    }

    /// Her karenin başında: önizleme hattının olaylarını ve son karesini al (karenin çiziminden önce)
    pub fn kareleri_al(&mut self, ctx: &egui::Context) {
        let Some(c) = self.calisan.as_mut() else { return };
        let mut hata: Option<String> = None;
        while let Ok(o) = c.oynatici.olaylar.try_recv() {
            match o {
                VideoOlayi::Hata(e) => {
                    hata = Some(e);
                    break;
                }
                VideoOlayi::Bitti => {
                    hata = Some("yayın bitti".into());
                    break;
                }
                _ => {}
            }
        }
        if hata.is_none() {
            match c.oynatici.kare.lock().ok().and_then(|mut k| k.take()) {
                Some(img) => {
                    if !c.ilk_kare {
                        c.ilk_kare = true;
                        tracing::info!("önizleme: {} ilk kare ({} ms)", c.slug, c.baslangic.elapsed().as_millis());
                    }
                    crate::video::doku_guncelle(ctx, &mut self.doku, "onizleme", img);
                }
                None if !c.ilk_kare => {
                    if c.baslangic.elapsed() > ILK_KARE_ZAMAN_ASIMI {
                        hata = Some("ilk kare gelmedi (zaman aşımı)".into());
                    } else {
                        // Zaman aşımı denetimi için (kare gelince GStreamer zaten uyandırır)
                        ctx.request_repaint_after(Duration::from_millis(250));
                    }
                }
                None => {}
            }
        }
        if let Some(e) = hata {
            let slug = c.slug.clone();
            tracing::warn!("önizleme kapatıldı ({slug}): {e}");
            // Adres eskimiş olabilir: sonraki denemede taze adres alınsın
            self.adresler.remove(&slug);
            self.basarisiz.insert(slug, Instant::now());
            self.durdur();
        }
    }

    /// Her karenin sonunda (Gözat çizildikten sonra): fare altındaki karta göre başlat / değiştir / durdur.
    /// `izin`: Gözat sayfası açık, ana oynatıcı yok, ayarlar/kart pencereleri kapalı.
    pub fn guncelle(&mut self, ctx: &egui::Context, isci: &Isci, izin: bool, ses: f32, sessiz: bool) {
        let hedef = self.hedef.take().filter(|_| izin);
        self.istekler.retain(|_, t| t.elapsed() < ISTEK_ZAMAN_ASIMI);
        self.adresler.retain(|_, (_, t)| t.elapsed() < ADRES_OMRU);
        self.basarisiz.retain(|_, t| t.elapsed() < HATA_BEKLEMESI);
        let Some((slug, genislik)) = hedef else {
            self.ustunde = None;
            if self.calisan.is_some() || self.doku.is_some() {
                self.durdur();
            }
            return;
        };
        if self.ustunde.as_ref().map(|(s, _)| s) != Some(&slug) {
            self.ustunde = Some((slug.clone(), Instant::now()));
            // Başka karta geçildi: eski önizleme hemen durur (yenisi bekleme süresinden sonra)
            if self.calisan.is_some() {
                self.durdur();
            }
        }
        let bekleme = self.ustunde.as_ref().map(|(_, t)| t.elapsed()).unwrap_or_default();
        if let Some(c) = &mut self.calisan {
            // Aynı kart oynuyor: ses ayarı ve kart boyutu değiştiyse uygula
            if c.ses != (ses, sessiz) {
                c.ses = (ses, sessiz);
                c.oynatici.ses_ayarla(ses as f64, sessiz);
            }
            if (genislik as i64 - c.oynatici.genislik() as i64).abs() >= 64 {
                c.oynatici.genislik_ayarla(genislik);
            }
            return;
        }
        if self.basarisiz.contains_key(&slug) {
            return;
        }
        if bekleme >= ADRES_BEKLEME {
            // İlk kez: GStreamer eklentileri arka planda ısınır (adres alınırken; hat kurulumu arayüzü bekletmesin)
            crate::video::isit_arkada();
        }
        match self.adresler.get(&slug) {
            Some((adres, _)) => {
                if bekleme < ACILIS_BEKLEME {
                    ctx.request_repaint_after(ACILIS_BEKLEME - bekleme);
                    return;
                }
                // İlk önizleme: eklenti ısınması sürüyorsa bitmesi beklenir (yoksa kurulum arayüzde ~80–210 ms takılır);
                // ısınma takılırsa en çok ISINMA_BEKLEME sonra yine açılır
                // Video bileşeni hâlâ hazırlanıyorsa (ilk açılış) süre sınırı olmadan beklenir: hat kurulumu onu bekler
                // ve arayüzü dondururdu
                if !crate::video::hazirlik_bitti() {
                    ctx.request_repaint_after(Duration::from_millis(250));
                    return;
                }
                if !crate::video::isindi() && bekleme < ACILIS_BEKLEME + ISINMA_BEKLEME {
                    ctx.request_repaint_after(Duration::from_millis(30));
                    return;
                }
                let adres = adres.clone();
                let kurulum = Instant::now();
                match Oynatici::onizleme(ctx.clone(), &adres, ses as f64, sessiz, genislik) {
                    Ok(oynatici) => {
                        tracing::info!("önizleme başladı: {slug} ({genislik} px, kurulum {} ms)", kurulum.elapsed().as_millis());
                        self.calisan = Some(Calisan { slug, oynatici, baslangic: Instant::now(), ilk_kare: false, ses: (ses, sessiz) });
                    }
                    Err(e) => {
                        tracing::warn!("önizleme açılamadı ({slug}): {e}");
                        self.basarisiz.insert(slug, Instant::now());
                    }
                }
            }
            None => {
                if bekleme < ADRES_BEKLEME {
                    ctx.request_repaint_after(ADRES_BEKLEME - bekleme);
                    return;
                }
                if !self.istekler.contains_key(&slug) {
                    self.istekler.insert(slug.clone(), Instant::now());
                    isci.gonder(Komut::OnizlemeAdresi { slug });
                }
                // Yanıt gelince işçi arayüzü uyandırır; yanıt hiç gelmezse istek zaman aşımında yeniden gönderilsin
                ctx.request_repaint_after(ISTEK_ZAMAN_ASIMI);
            }
        }
    }
}
