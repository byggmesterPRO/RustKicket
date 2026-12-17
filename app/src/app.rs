//! Ana uygulama durumu ve pencere düzeni.

use crate::arkaplan::{Isci, Komut, Olay, OturumOlayi, ResimTuru};
use crate::config::Ayarlar;
use crate::database::{Favori, Veritabani};
use crate::kick::hls::Varyant;
use crate::kick::kimlik;
use crate::kick::oauth::OauthHata;
use crate::kick::resmi::{Hata, Kanal, KategoriOzet, Siralama, Yayin, YayinSorgusu};
use crate::kick::resmi_olmayan::KanalV2;
use crate::kick::sohbet::{Mesaj, SohbetDurumu, SohbetOlayi};
use crate::localization::{t, M};
use crate::ui;
use crate::video::kalite::Tercih;
use crate::video::{Oynatici, VideoOlayi};
use eframe::egui;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sayfa {
    Kesfet,
    /// Takip edilen kanallardan şu an canlı olanlar (Kick'teki "Takip Edilenler" sayfası gibi)
    Takip,
    Izle,
}

impl Sayfa {
    /// Kart ızgarası olan liste sayfaları (video/sohbet durur, kart önizlemesi açılabilir)
    pub fn liste_sayfasi(self) -> bool {
        matches!(self, Sayfa::Kesfet | Sayfa::Takip)
    }
}

/// Gözat sekmeleri (Kick'teki gibi; klipler bilinçli olarak yok)
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GozatSekme {
    Canli,
    Kategoriler,
}

pub enum KategoriListesi {
    Bos,
    Yukleniyor,
    Hazir(Vec<KategoriOzet>),
    Hata(Hata),
}

pub enum ResimDurumu {
    Yukleniyor,
    Hazir(egui::TextureHandle),
    /// Yüklenemedi; bu andan bir süre sonra yeniden denenir
    Yok(Instant),
}

/// Bellekteki resim (küçük resim/avatar/kapak) ve en son çizildiği an
pub struct Resim {
    pub durum: ResimDurumu,
    son_kullanim: Instant,
}

/// Bu süredir çizilmeyen resim bellekten atılır
const RESIM_OMRU: Duration = Duration::from_secs(180);

/// Yüklenemeyen resim kaç saniye sonra yeniden denensin
const RESIM_YENIDEN_SN: u64 = 90;

/// İzle sayfasında gösterilen kanal.
#[derive(Clone, Debug, Default)]
pub struct SeciliKanal {
    pub slug: String,
    pub yayinci_id: u64,
    pub baslik: String,
    pub kategori: String,
    pub izleyici: u64,
    pub canli: bool,
    pub avatar: Option<String>,
    pub baslangic: Option<i64>,
    /// Görünen ad (biliniyorsa)
    pub ad: String,
    pub kategori_id: u64,
    pub kategori_resmi: Option<String>,
}

impl From<&Yayin> for SeciliKanal {
    fn from(y: &Yayin) -> Self {
        SeciliKanal {
            slug: y.slug.clone(),
            yayinci_id: y.yayinci_id,
            baslik: y.baslik.clone(),
            kategori: y.kategori.clone(),
            izleyici: y.izleyici,
            canli: true,
            avatar: y.avatar.clone(),
            baslangic: y.baslangic,
            ad: y.ad.clone(),
            kategori_id: y.kategori_id,
            kategori_resmi: y.kategori_resmi.clone(),
        }
    }
}
impl From<Kanal> for SeciliKanal {
    fn from(k: Kanal) -> Self {
        SeciliKanal {
            slug: k.slug,
            yayinci_id: k.yayinci_id,
            baslik: k.baslik,
            kategori: k.kategori,
            izleyici: k.izleyici,
            canli: k.canli,
            avatar: None,
            baslangic: None,
            ad: String::new(),
            kategori_id: 0,
            kategori_resmi: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum VideoDurumu {
    Yok,
    Hazirlaniyor,
    Oynuyor,
    Tampon(i32),
    Duraklatildi,
    Cevrimdisi,
    YenidenDeneniyor,
    Hata(String),
}

pub const SOHBET_SINIRI: usize = 250;
const KONTROL_GIZLEME: Duration = Duration::from_millis(2600);

pub enum Liste {
    Bos,
    Yukleniyor,
    Hazir(Vec<Yayin>),
    Hata(Hata),
}

pub struct Uygulama {
    pub ayarlar: Ayarlar,
    ayar_yolu: PathBuf,
    pub isci: Isci,
    db: Option<Veritabani>,
    pub sayfa: Sayfa,
    pub sekme: GozatSekme,
    /// Gözat sıralaması
    pub siralama: Siralama,
    /// Seçili kategori (kategori sayfası)
    pub kategori_secili: Option<KategoriOzet>,
    pub kategoriler: KategoriListesi,
    /// Gözat'ta gösterilen yayınlar (seçili sekme/kategori/filtreye göre)
    pub liste: Liste,
    /// Sol paneldeki önerilen kanallar (filtreden bağımsız)
    pub onerilen: Vec<Yayin>,
    istek_no: u64,
    pub dil_menusu: bool,
    pub dil_arama: String,
    pub kat_arama: String,
    /// Kategori araması en son ne zaman değişti (yazmayı bitirince Kick'e sorulur)
    pub kat_arama_zamani: Option<Instant>,
    /// Kategoriler listesi: yüklenen son sayfa, Kick'te devamı var mı, sonraki sayfa yükleniyor mu
    pub kat_sayfa: u32,
    pub kat_devam: bool,
    pub kat_ek_yukleniyor: bool,
    /// Takip listesinde tümünü göster
    pub takip_hepsi: bool,
    pub ayar_sekmesi: crate::ui::settings::AyarSekmesi,
    pub resimler: HashMap<String, Resim>,
    /// `resimler`'in son budandığı an
    resim_budama: Instant,
    pub secili: Option<SeciliKanal>,
    pub arama: String,
    pub araniyor: bool,
    pub mesaj: String,
    pub ayarlar_acik: bool,
    pub secret_girdisi: String,
    /// Açık oturum Kick hesabıyla (oturum anahtarı) mı açıldı (false: geliştirici uygulaması/OAuth)
    pub oturum_web: bool,
    /// Bu oturumda web anahtarıyla takip listesi alınmış hesaplar (otomatik alma bir kez)
    takip_cekilen: std::collections::HashSet<String>,
    pub takip_cekiliyor: bool,
    /// Açık hesap için web anahtarı kayıtlı mı (her karede Kimlik Bilgisi Yöneticisi'ni okumamak için önbellek)
    web_oturum_var: bool,
    pub secret_kayitli: bool,
    pub tam_ekran: bool,
    /// Tam ekrana geçmeden önce pencere ekranı kaplıyor muydu (çıkınca geri verilir)
    tam_ekran_oncesi_kapli: bool,
    pub tiyatro: bool,
    durum: Option<(String, Instant)>,
    // İzleme
    /// Açık kanalın bilgisi (paylaşımlı: çizim kodu her karede ucuza kopyalar)
    pub v2: Option<std::sync::Arc<KanalV2>>,
    pub video: Option<Oynatici>,
    pub video_doku: Option<egui::TextureHandle>,
    /// Gözat kartı önizlemesi (ana oynatıcıdan ayrı, en çok bir hat; `onizleme.rs`)
    pub onizleme: crate::onizleme::Onizleme,
    /// Kanal açma isteği anı: ilk video karesine kadar geçen süre günlüğe yazılır (açılış hızı ölçümü)
    izleme_istegi: Option<Instant>,
    pub video_durumu: VideoDurumu,
    video_deneme: u32,
    yeniden_deneme: Option<Instant>,
    pub kaliteler: Vec<Varyant>,
    /// Yayının yalnızca-ses varyantı (ses modunda buna kilitlenir; görüntü indirilmez)
    ses_varyanti: Option<Varyant>,
    pub son_hareket: Instant,
    pub kalite_menusu: bool,
    istenen_genislik: Option<(u32, Instant)>,
    /// İzlenen yayının izleyici sayısı yoklaması (Kick web istemcisinin ucu ve hızı; `kick::izleyici`)
    pub izleyici_zaman: Option<crate::kick::izleyici::Zamanlayici>,
    /// Gerçek zamanlı `viewer-count.{kanal}` aboneliği açık olan kanal
    izleyici_canli_kanal: Option<u64>,
    /// Son "canlıya yetişme" (yeniden bağlanma) zamanı
    son_yetisme: Option<Instant>,
    /// Düşük gecikme: canlı uca uzaklık kademesi (0 = canlı uç; takılırsa artar), ölçülen gecikme ve takılma takibi
    pub canli_kademe: u32,
    pub olculen_gecikme: Option<f64>,
    gecikme_taban: Option<f64>,
    gecikme_asim: Option<Instant>,
    son_atlama: Option<Instant>,
    /// Düşük gecikmede canlı uca yeniden bağlanmanın son zamanı (en sık 90 sn'de bir)
    son_yeniden_acma: Option<Instant>,
    son_tampon_sayisi: u32,
    tampon_anlari: std::collections::VecDeque<Instant>,
    kararlilik_baslangic: Instant,
    oynatma_baslangic: Option<Instant>,
    /// Bu kanalda düşük gecikme bağlantıya ağır geldi → kararlı moda geçildi (kanal değişince sıfırlanır)
    pub dusuk_gecici_kapali: bool,
    son_gecikme_gunlugu: Option<Instant>,
    /// Ekran boyutu öğrenildikten sonra ölçek bir kez yeniden uygulandı mı (ekrana sığdırma)
    olcek_ekrana_gore: bool,
    /// Son temizlenen "son izlenenler" (geri almak için kısa süre tutulur)
    pub son_izlenen_yedek: Option<(Vec<String>, Instant)>,
    /// Sohbet paneli gizlendiği an (uzun süre gizli kalırsa bağlantı bellek için kapatılır)
    sohbet_gizlendi: Option<Instant>,
    /// Sohbet, panel gizli olduğu için geçici olarak kapatıldı (panel açılınca yeniden bağlanır)
    sohbet_askida: bool,
    /// Bu oturumda profil resmi istenmiş kanallar (aynı kanal tekrar tekrar sorulmasın)
    avatar_istenen: HashSet<String>,
    /// Web anahtarıyla gelen takip listesindeki profil resimleri (kanallar eklenince kaydedilir)
    takip_avatarlari: HashMap<String, String>,
    // Sohbet
    pub sohbet: VecDeque<Mesaj>,
    pub sohbet_durumu: Option<SohbetDurumu>,
    sohbet_odasi: Option<u64>,
    pub emoteler: HashMap<u64, ResimDurumu>,
    // Favoriler
    pub favoriler: Vec<Favori>,
    /// kanal adı -> canlı yayın bilgisi
    pub favori_canli: HashMap<String, Yayin>,
    favori_kontrol: Option<Instant>,
    /// Takip listesinin canlı durumu yükleniyor / alınamadı
    pub takip_yukleniyor: bool,
    pub takip_hatasi: Option<String>,
    // Yerel favoriler (girişsiz; Kick takip listesinden AYRI, `yerel_favori.rs`)
    pub yerel: crate::yerel_favori::YerelFavoriler,
    /// Yerel favorilerin son bilinen canlı yayınları (kanal adı → yayın). Yalnızca başarılı yanıtla değişir:
    /// yenileme sürerken ve hata olduğunda son bilinen veri gösterilmeye devam eder.
    pub yerel_canli: HashMap<String, Yayin>,
    /// Durumu en az bir kez başarıyla alındı mı (ilk yüklemede iskelet/gösterge için)
    pub yerel_durum_alindi: bool,
    pub yerel_yukleniyor: bool,
    pub yerel_hatasi: Option<String>,
    yerel_istek_no: u64,
    yerel_son_istek: Option<Instant>,
    /// Sol panelde yerel favorilerin tümü gösterilsin
    pub yerel_hepsi: bool,
    // Kick hesabı
    pub oturum_kullanici: Option<String>,
    /// Çıkış istendi, işçinin `Kapandi` onayı bekleniyor: bu arada gelen (eski) oturum açılışları yok sayılır
    cikis_suruyor: bool,
    /// Takip listesinin ait olduğu hesap ('' = oturum yok, bu bilgisayarın listesi)
    pub hesap: String,
    pub giris_bekleniyor: bool,
    /// Kick hesabıyla giriş penceresi açık: uygulamada güven bilgisi kartı gösterilir
    pub web_giris_karti: bool,
    /// Karttaki "Ayrıntılar" açık mı
    pub web_giris_ayrinti: bool,
    pub mesaj_gonderiliyor: bool,
    /// İzlenen kanalın sohbet ayarları (takipçi/abone/emote/yavaş mod) ve kullanıcının kanalla ilişkisi
    pub sohbet_ayar: Option<crate::kick::sohbet_kurali::SohbetAyarlari>,
    pub kanal_iliski: Option<crate::kick::sohbet_kurali::KanalIliskisi>,
    /// Yavaş modda bir sonraki mesaja kadar
    pub yavas_bitis: Option<Instant>,
    /// Kick'in kanal sayfası (takip/abone) güvenli pencerede açık
    pub kanal_sayfasi_acik: bool,
    /// Sürmekte olan takip işlemi (düğmede bekleme göstergesi için)
    pub takip_islemi: Option<crate::yardimci::TakipEylemi>,
    /// "Takip için Kick hesabıyla giriş yap" kartı açık
    pub takip_giris_karti: bool,
    /// Girişten sonra takip edilecek kanal (kullanıcı oturumsuzken "Takip Et"e bastı ve girişi seçti)
    bekleyen_takip: Option<String>,
    kural_son_istek: Option<Instant>,
    pencere_odakta: bool,
    /// Pencere küçültülmüş ya da tamamen örtülü: çizim yok, yalnızca olaylar işlenir (`logic`)
    pencere_gizli: bool,
    /// Oynatıcının son karesi (ya da açılışı): uzun süre kare gelmezse yayın kendiliğinden yeniden bağlanır
    son_kare: Instant,
    /// Bu oynatıcıdan en az bir görüntü karesi geldi mi
    kare_geldi: bool,
    /// Oynatıcının kare sayacının son görülen değeri (pencere gizliyken kareler işlenmez ama sayılır)
    son_kare_sayisi: u64,
    /// Oynatıcı, video bileşeninin hazırlanmasını bekliyor (ne zamandan beri)
    pub video_bekliyor: Option<Instant>,
    /// Canlı gecikmenin son ölçüldüğü an (her karede değil, yarım saniyede bir ölçülür)
    gecikme_olcum: Option<Instant>,
    ilk_kare_cizildi: bool,
    ilk_liste_geldi: bool,
    /// Güncelleme denetimi ve indirme (`guncelleme.rs`)
    pub guncelleme: crate::guncelleme::Guncelleyici,
}

impl Uygulama {
    pub fn new(cc: &eframe::CreationContext<'_>, ayarlar: Ayarlar, ayar_yolu: PathBuf) -> Self {
        ui::tema::uygula(&cc.egui_ctx, ayarlar.tema);
        // Ctrl +/- ile egui'nin kendi yakınlaştırması kapalı: ölçek yalnızca Ayarlar'dan (kaydedilir)
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        olcek_uygula(&cc.egui_ctx, ayarlar.arayuz_boyutu);
        crate::localization::dil_ayarla(ayarlar.dil);
        let secret = kimlik::secret_oku();
        let secret_kayitli = secret.is_some();
        let isci = Isci::baslat(cc.egui_ctx.clone(), ayarlar.client_id.clone(), secret);
        let mut db = match Veritabani::ac(&crate::config::veri_klasoru().join("rustkicket.db")) {
            Ok(d) => Some(d),
            Err(e) => {
                tracing::error!("veritabanı açılamadı: {e}");
                None
            }
        };
        // Kayıtlı oturum varsa o hesabın listesi hemen gösterilir (oturum doğrulanınca teyit edilir);
        // böylece açılışta başka hesabın listesi bir an bile görünmez.
        let web_kayitli = ayarlar.son_hesap.is_some_and(|id| kimlik::web_oturum_oku(&id.to_string()).is_some());
        let hesap =
            if web_kayitli || kimlik::yenileme_var(ayarlar.son_hesap) { ayarlar.son_hesap.map(|h| h.to_string()).unwrap_or_default() } else { String::new() };
        // Çıkış yapılmış/kaldırılmış eski hesapların ve oturumsuz ('') eski listelerin artıkları silinir: bu
        // bilgisayarda yalnızca hâlâ kayıtlı hesapların takip listesi kopyası kalır
        if let Some(d) = &mut db {
            let tut: Vec<String> = ayarlar.hesaplar.iter().map(|h| h.id.to_string()).chain(ayarlar.son_hesap.map(|h| h.to_string())).collect();
            match d.kayitsiz_hesaplari_sil(&tut) {
                Ok(0) => {}
                Ok(n) => tracing::info!("eski hesaplardan kalan {n} takip kaydı silindi"),
                Err(e) => tracing::error!("eski takip kayıtları silinemedi: {e}"),
            }
        }
        let mut app = Uygulama {
            ayarlar,
            ayar_yolu,
            isci,
            db,
            sayfa: Sayfa::Kesfet,
            sekme: GozatSekme::Canli,
            siralama: Siralama::Populer,
            kategori_secili: None,
            kategoriler: KategoriListesi::Bos,
            liste: Liste::Bos,
            onerilen: Vec::new(),
            istek_no: 0,
            dil_menusu: false,
            dil_arama: String::new(),
            kat_arama: String::new(),
            kat_arama_zamani: None,
            kat_sayfa: 0,
            kat_devam: false,
            kat_ek_yukleniyor: false,
            takip_hepsi: false,
            // Test kancası: RUSTKICKET_TEST_AYAR=gorunum|hakkinda → ayarlar o sekmede açık başlar
            ayar_sekmesi: match std::env::var("RUSTKICKET_TEST_AYAR").as_deref() {
                Ok("gorunum") => crate::ui::settings::AyarSekmesi::Gorunum,
                Ok("hakkinda") => crate::ui::settings::AyarSekmesi::Hakkinda,
                _ => Default::default(),
            },
            resimler: HashMap::new(),
            resim_budama: Instant::now(),
            pencere_gizli: false,
            son_kare: Instant::now(),
            kare_geldi: false,
            son_kare_sayisi: 0,
            video_bekliyor: None,
            gecikme_olcum: None,
            secili: None,
            arama: String::new(),
            araniyor: false,
            mesaj: String::new(),
            ayarlar_acik: std::env::var_os("RUSTKICKET_TEST_AYAR").is_some(),
            secret_girdisi: String::new(),
            oturum_web: false,
            takip_cekilen: Default::default(),
            takip_cekiliyor: false,
            web_oturum_var: false,
            secret_kayitli,
            tam_ekran: false,
            tam_ekran_oncesi_kapli: false,
            tiyatro: false,
            durum: None,
            v2: None,
            video: None,
            video_doku: None,
            onizleme: Default::default(),
            izleme_istegi: None,
            video_durumu: VideoDurumu::Yok,
            video_deneme: 0,
            yeniden_deneme: None,
            kaliteler: Vec::new(),
            ses_varyanti: None,
            son_hareket: Instant::now(),
            kalite_menusu: false,
            istenen_genislik: None,
            izleyici_zaman: None,
            izleyici_canli_kanal: None,
            son_yetisme: None,
            canli_kademe: 0,
            olculen_gecikme: None,
            gecikme_taban: None,
            gecikme_asim: None,
            son_atlama: None,
            son_yeniden_acma: None,
            son_tampon_sayisi: 0,
            tampon_anlari: Default::default(),
            kararlilik_baslangic: Instant::now(),
            oynatma_baslangic: None,
            dusuk_gecici_kapali: false,
            son_gecikme_gunlugu: None,
            olcek_ekrana_gore: false,
            son_izlenen_yedek: None,
            sohbet_gizlendi: None,
            sohbet_askida: false,
            avatar_istenen: HashSet::new(),
            takip_avatarlari: HashMap::new(),
            sohbet: VecDeque::new(),
            sohbet_durumu: None,
            sohbet_odasi: None,
            emoteler: HashMap::new(),
            // Liste aşağıda `favorileri_yukle` ile yüklenir (yalnızca Kick hesabıyla giriş kayıtlıysa)
            favoriler: Vec::new(),
            favori_canli: HashMap::new(),
            favori_kontrol: None,
            takip_yukleniyor: false,
            takip_hatasi: None,
            // Açılışta TEK SEFERDE okunur (dosya yoksa/bozuksa boş liste; çökmez)
            yerel: crate::yerel_favori::YerelFavoriler::yukle(&crate::yerel_favori::YerelFavoriler::varsayilan_yol()),
            yerel_canli: HashMap::new(),
            yerel_durum_alindi: false,
            yerel_yukleniyor: false,
            yerel_hatasi: None,
            yerel_istek_no: 0,
            yerel_son_istek: None,
            yerel_hepsi: false,
            oturum_kullanici: None,
            cikis_suruyor: false,
            hesap,
            giris_bekleniyor: false,
            web_giris_karti: false,
            web_giris_ayrinti: false,
            mesaj_gonderiliyor: false,
            sohbet_ayar: None,
            kanal_iliski: None,
            yavas_bitis: None,
            kanal_sayfasi_acik: false,
            takip_islemi: None,
            takip_giris_karti: false,
            bekleyen_takip: None,
            kural_son_istek: None,
            pencere_odakta: true,
            ilk_kare_cizildi: false,
            ilk_liste_geldi: false,
            guncelleme: Default::default(),
        };
        app.surum_degisti_mi();
        // Kayıtlı Kick oturumu olan hesabın listesi hemen gösterilir; oturum yoksa liste boş kalır
        // (önceden burada denetimsiz yükleniyordu: çıkıştan sonra eski hesabın listesi ekranda kalıyordu)
        app.web_oturum_durumunu_oku();
        app.favorileri_yukle();
        app.yayinlari_yenile();
        // Yerel favorilerin güncel durumu: açılışta bir kez, tek toplu istekle (sonra yalnızca elle yenilemede)
        app.yerel_yenile();
        tracing::info!("açılış: uygulama durumu hazır ({} ms)", crate::BASLANGIC.get().map(|b| b.elapsed().as_millis()).unwrap_or(0));
        // Daha önce giriş yapıldıysa oturumu sessizce aç: önce Kick hesabıyla girişin kayıtlı oturumu,
        // yoksa geliştirici uygulamasıyla (OAuth) açılmış oturum
        match app.ayarlar.son_hesap {
            Some(id) if web_kayitli => {
                app.giris_bekleniyor = true;
                app.isci.gonder(Komut::WebOturumYukle { id });
            }
            _ if app.kimlik_hazir() && kimlik::yenileme_var(app.ayarlar.son_hesap) => {
                app.isci.gonder(Komut::OturumYukle { hesap: app.ayarlar.son_hesap });
            }
            _ => {}
        }
        // İsteğe bağlı (resmî olmayan): web anahtarı kayıtlıysa takip listesi açılışta bir kez alınır
        app.takip_cek_otomatik();
        app
    }

    pub fn m(&self, m: M) -> &'static str {
        t(self.ayarlar.dil, m)
    }

    pub fn kimlik_hazir(&self) -> bool {
        !self.ayarlar.client_id.is_empty() && self.secret_kayitli
    }

    pub fn bildir(&mut self, metin: impl Into<String>) {
        self.durum = Some((metin.into(), Instant::now()));
    }

    // ------------------------------------------------------------ Güncelleme

    /// Açılışta: sürüm değiştiyse (uygulama içinden ya da elle güncellendiyse) kısa bildirim
    fn surum_degisti_mi(&mut self) {
        let simdiki = env!("CARGO_PKG_VERSION");
        if self.ayarlar.son_calisan_surum == simdiki {
            return;
        }
        let onceki = crate::guncelleme::Surum::ayristir(&self.ayarlar.son_calisan_surum);
        if onceki.is_some_and(|o| o < crate::guncelleme::Surum::calisan()) {
            tracing::info!("sürüm değişti: {} → {simdiki}", self.ayarlar.son_calisan_surum);
            self.bildir(format!("{} v{simdiki}", self.m(M::GuncellemeYapildi)));
        }
        self.ayarlar.son_calisan_surum = simdiki.to_string();
        self.ayarlari_kaydet_sessiz();
    }

    /// Her karede: arka plandan gelen sonuçlar ve açılıştan ~8 sn sonra günde en çok bir kez otomatik denetim
    fn guncelleme_yonet(&mut self, ctx: &egui::Context) {
        let sonuc = self.guncelleme.isle(&self.ayarlar.atlanan_surum);
        if sonuc.denetim_basarili {
            self.ayarlar.guncelleme_son_denetim = unix_saniye();
            self.ayarlari_kaydet_sessiz();
        }
        if self.guncelleme.otomatik_yapildi {
            return;
        }
        if !self.ayarlar.guncelleme_denetle || !crate::guncelleme::otomatik_zamani(self.ayarlar.guncelleme_son_denetim, unix_saniye()) {
            self.guncelleme.otomatik_yapildi = true;
            return;
        }
        const GECIKME: Duration = Duration::from_secs(8);
        let gecen = crate::BASLANGIC.get().map(|b| b.elapsed()).unwrap_or(GECIKME);
        if gecen < GECIKME {
            ctx.request_repaint_after(GECIKME - gecen);
            return;
        }
        if self.guncelleme.denetle(ctx, false) {
            self.guncelleme.otomatik_yapildi = true;
        } else {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }

    pub fn guncellemeyi_denetle(&mut self, ctx: &egui::Context) {
        self.guncelleme.kart = false;
        self.guncelleme.denetle(ctx, true);
    }

    /// "Bu sürümü atla": o sürüm için bir daha bildirim kartı çıkmaz (Hakkında'da yine görünür)
    pub fn guncellemeyi_atla(&mut self) {
        if let crate::guncelleme::Durum::Yeni(y) = &self.guncelleme.durum {
            self.ayarlar.atlanan_surum = y.surum.to_string();
            self.ayarlari_kaydet_sessiz();
        }
        self.guncelleme.kart = false;
    }

    /// İndirilen güncellemeyi kur: uygulama temiz kapanır, kurucu dosyaları yenileyip yeniden açar
    pub fn guncellemeyi_uygula(&mut self, ctx: &egui::Context) {
        if self.guncelleme.kurulumu_hazirla() {
            tracing::info!("güncelleme için uygulama kapatılıyor");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// Otomatik denetim yeni sürüm bulduysa sağ altta küçük kart (Ayrıntılar / Sonra)
    fn guncelleme_karti_goster(&mut self, ctx: &egui::Context) {
        if !self.guncelleme.kart || self.ayarlar_acik || self.tam_ekran {
            return;
        }
        let crate::guncelleme::Durum::Yeni(y) = &self.guncelleme.durum else {
            self.guncelleme.kart = false;
            return;
        };
        let metin = format!("{} RustKicket {}", self.m(M::GuncellemeYeni), y.surum);
        let (mut ayrinti, mut sonra) = (false, false);
        egui::Area::new(egui::Id::unique("guncelleme_karti")).order(egui::Order::Foreground).anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-20.0, -20.0)).show(
            ctx,
            |ui| {
                egui::Frame::new()
                    .fill(ui::tema::YUZEY_UST())
                    .corner_radius(12.0)
                    .stroke(egui::Stroke::new(1.0, ui::tema::CIZGI()))
                    .inner_margin(egui::Margin::symmetric(16, 14))
                    .shadow(egui::epaint::Shadow { offset: [0, 4], blur: 18, spread: 0, color: egui::Color32::from_black_alpha(130) })
                    .show(ui, |ui| {
                        ui.set_width(300.0);
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                            ui::ikon::ciz(ui.painter(), r, ui::ikon::Ikon::Bilgi, ui::tema::VURGU());
                            ui.label(ui::tema::k(self.m(M::GuncellemeKartBaslik), 14.0).color(ui::tema::METIN()));
                        });
                        ui.add_space(4.0);
                        ui.add(egui::Label::new(egui::RichText::new(&metin).size(12.5).color(ui::tema::SOLUK())).wrap());
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ayrinti = ui::tema::birincil(ui, self.m(M::GuncellemeAyrinti)).clicked();
                            sonra = kart_iptal_dugmesi(ui, self.m(M::GuncellemeSonra));
                        });
                    });
            },
        );
        if ayrinti {
            self.guncelleme.kart = false;
            self.ayar_sekmesi = crate::ui::settings::AyarSekmesi::Hakkinda;
            self.ayarlar_acik = true;
        }
        if sonra {
            self.guncelleme.kart = false;
        }
    }

    pub fn hata_metni(&self, h: &Hata) -> String {
        match h {
            Hata::KimlikYok => self.m(M::KimlikGerekliBaslik).into(),
            Hata::Yetki(_) => self.m(M::HataYetki).into(),
            Hata::Engellendi => self.m(M::HataEngellendi).into(),
            Hata::TooManyRequests => self.m(M::HataCokIstek).into(),
            Hata::Sunucu(k) => format!("{} (HTTP {k})", self.m(M::HataSunucu)),
            Hata::Ag(_) => self.m(M::HataAg).into(),
            Hata::Bulunamadi => self.m(M::KanalBulunamadi).into(),
        }
    }

    // ------------------------------------------------------------ Keşfet

    pub fn yayinlari_yenile(&mut self) {
        self.gozat_iste();
        // Gözat zaten "tüm diller, en çok izlenen" listesini istiyorsa önerilenler ondan alınır (tekrar istek yok)
        if !self.gozat_varsayilan_mi() {
            self.isci.gonder(Komut::Onerilen);
        }
        self.favori_durumu_iste();
    }

    /// Gözat listesi ya da kategoriler yükleniyor mu (yenile düğmesi döner)
    pub fn gozat_yukleniyor(&self) -> bool {
        matches!(self.liste, Liste::Yukleniyor) || matches!(self.kategoriler, KategoriListesi::Yukleniyor)
    }

    /// Gözat'ın o anki sorgusu, sol paneldeki önerilenlerle aynı mı
    fn gozat_varsayilan_mi(&self) -> bool {
        self.ayarlar.gozat_diller.is_empty() && self.siralama == Siralama::Populer && self.kategori_secili.is_none() && self.sekme == GozatSekme::Canli
    }

    /// Gözat'ın o anki görünümü için veri iste (sekme, kategori, dil, sıralama)
    pub fn gozat_iste(&mut self) {
        self.istek_no += 1;
        let no = self.istek_no;
        let diller = self.ayarlar.gozat_diller.clone();
        if self.sekme == GozatSekme::Kategoriler && self.kategori_secili.is_none() {
            self.kategoriler = KategoriListesi::Yukleniyor;
            self.kat_sayfa = 0;
            self.kat_devam = false;
            self.kat_ek_yukleniyor = false;
            self.kat_arama_zamani = None;
            self.isci.gonder(Komut::Kategoriler { sayfa: 1, arama: self.kat_arama.trim().to_string(), no });
        } else {
            self.liste = Liste::Yukleniyor;
            let sorgu = YayinSorgusu { diller, kategori: self.kategori_secili.as_ref().map(|k| k.id), siralama: self.siralama };
            self.isci.gonder(Komut::Yayinlar { sorgu, no });
        }
    }

    pub fn sekme_sec(&mut self, s: GozatSekme) {
        if self.sekme != s || self.kategori_secili.is_some() {
            self.sekme = s;
            self.kategori_secili = None;
            self.dil_menusu = false;
            self.gozat_iste();
        }
    }

    /// Kategoriler listesinin sonuna gelindi: Kick'ten sonraki sayfayı iste (aynı anda tek istek)
    pub fn kategoriler_devam(&mut self) {
        if !self.kat_devam || self.kat_ek_yukleniyor || !matches!(self.kategoriler, KategoriListesi::Hazir(_)) {
            return;
        }
        self.kat_ek_yukleniyor = true;
        self.isci.gonder(Komut::Kategoriler { sayfa: self.kat_sayfa + 1, arama: String::new(), no: self.istek_no });
    }

    /// Kick'ten kategori sayfası geldi: ilk sayfa listeyi değiştirir, sonrakiler sona eklenir (aynı kategori iki kez
    /// görünmez: Kick'in sıralaması sayfalar arasında kayabilir)
    fn kategori_sayfasi_geldi(&mut self, sayfa: u32, sonuc: Result<crate::kick::resmi::KategoriSayfasi, Hata>) {
        if sayfa > 1 {
            self.kat_ek_yukleniyor = false;
        }
        match (sonuc, &mut self.kategoriler) {
            (Ok(s), KategoriListesi::Hazir(l)) if sayfa > 1 => {
                let var: HashSet<u64> = l.iter().map(|k| k.id).collect();
                l.extend(s.liste.into_iter().filter(|k| !var.contains(&k.id)));
                self.kat_sayfa = sayfa;
                self.kat_devam = s.devam;
            }
            (Ok(s), _) => {
                self.kategoriler = KategoriListesi::Hazir(s.liste);
                self.kat_sayfa = sayfa;
                self.kat_devam = s.devam;
            }
            // Sonraki sayfa alınamadı: liste kalır, aşağı kaydırınca bir daha denenmez (Yenile baştan alır)
            (Err(_), KategoriListesi::Hazir(_)) if sayfa > 1 => self.kat_devam = false,
            (Err(h), _) => self.kategoriler = KategoriListesi::Hata(h),
        }
    }

    pub fn kategori_sec(&mut self, k: Option<KategoriOzet>) {
        if let Some(k) = &k {
            self.isci.gonder(Komut::KategoriAyrintisi(k.clone()));
        }
        self.kategori_secili = k;
        if self.sayfa != Sayfa::Kesfet {
            self.sayfaya_git(Sayfa::Kesfet);
        }
        self.gozat_iste();
    }

    /// İzlenen yayının kategori bağlantısı: kategori sayfasına git (kimlik bilinmiyorsa listeden bulunur)
    pub fn kategoriye_git_ad(&mut self, ad: &str) {
        let bilinen = self.secili.as_ref().filter(|k| k.kategori_id > 0).map(|k| (k.kategori_id, k.kategori_resmi.clone()));
        let listeden = || match (&self.liste, self.onerilen.as_slice()) {
            (Liste::Hazir(l), o) => l.iter().chain(o.iter()).find(|y| y.kategori == ad && y.kategori_id > 0).map(|y| (y.kategori_id, y.kategori_resmi.clone())),
            (_, o) => o.iter().find(|y| y.kategori == ad && y.kategori_id > 0).map(|y| (y.kategori_id, y.kategori_resmi.clone())),
        };
        if let Some((id, resim)) = bilinen.or_else(listeden) {
            self.sekme = GozatSekme::Kategoriler;
            self.kategori_sec(Some(KategoriOzet { id, ad: ad.to_string(), resim, ..Default::default() }));
        } else {
            // Kimlik bilinmiyor: Kategoriler sekmesinde adıyla aranır
            self.kat_arama = ad.to_string();
            self.kategori_secili = None;
            self.sekme = GozatSekme::Kategoriler;
            self.sayfaya_git(Sayfa::Kesfet);
            self.gozat_iste();
        }
    }

    pub fn dil_degistir(&mut self, kod: &str) {
        let d = &mut self.ayarlar.gozat_diller;
        if let Some(i) = d.iter().position(|x| x == kod) {
            d.remove(i);
        } else if d.len() < 25 {
            d.push(kod.to_string());
        }
        self.ayarlari_kaydet_sessiz();
        self.gozat_iste();
    }

    pub fn diller_temizle(&mut self) {
        if !self.ayarlar.gozat_diller.is_empty() {
            self.ayarlar.gozat_diller.clear();
            self.ayarlari_kaydet_sessiz();
            self.gozat_iste();
        }
    }

    pub fn siralama_sec(&mut self, s: Siralama) {
        if self.siralama == s {
            return;
        }
        let eski = self.siralama;
        self.siralama = s;
        // Tüm dillerde sunucu "yeni başlayanlar" için farklı bir liste döndürür; diğerleri yerelde sıralanır
        let sunucudan = self.ayarlar.gozat_diller.is_empty() && (s == Siralama::Yeni || eski == Siralama::Yeni);
        match &mut self.liste {
            Liste::Hazir(l) if !sunucudan => crate::kick::resmi::sirala(l, s),
            _ => self.gozat_iste(),
        }
    }

    /// Web oturum anahtarı kayıtlı mı (açık hesap için)
    pub fn web_oturum_kayitli(&self) -> bool {
        self.web_oturum_var
    }

    fn web_oturum_durumunu_oku(&mut self) {
        self.web_oturum_var = kimlik::web_oturum_oku(&self.hesap).is_some();
    }

    /// Kayıtlı web anahtarıyla takip listesini al (resmî olmayan, isteğe bağlı)
    pub fn takip_cek(&mut self) {
        if self.takip_cekiliyor || !self.web_oturum_kayitli() {
            return;
        }
        self.takip_cekiliyor = true;
        self.takip_cekilen.insert(self.hesap.clone());
        self.bildir(self.m(M::WebOturumAliniyor));
        self.isci.gonder(Komut::TakipCek { hesap: self.hesap.clone() });
    }

    /// Açılışta / hesap değişince: anahtar kayıtlıysa bu oturumda bir kez otomatik al
    fn takip_cek_otomatik(&mut self) {
        if !self.takip_cekilen.contains(&self.hesap) && self.web_oturum_kayitli() {
            self.takip_cek();
        }
    }

    pub fn kanal_ara(&mut self) {
        if self.arama.trim().is_empty() || self.araniyor {
            return;
        }
        // "kick.com/ad", "@ad" ya da "Ad" yazılabilir; geçersiz karakterli ad sunucuya gönderilmez
        let Some(slug) = kanal_adi_ayikla(&self.arama) else {
            let m = self.hata_metni(&Hata::Bulunamadi);
            self.bildir(m);
            return;
        };
        self.araniyor = true;
        self.isci.gonder(Komut::KanalBul { slug });
    }

    /// Resim (küçük resim/avatar) dokusunu döndürür; yoksa indirme başlatır.
    pub fn resim(&mut self, url: &str, tur: ResimTuru) -> Option<egui::TextureHandle> {
        if let Some(r) = self.resimler.get_mut(url) {
            r.son_kullanim = Instant::now();
            match &r.durum {
                ResimDurumu::Hazir(d) => return Some(d.clone()),
                ResimDurumu::Yukleniyor => return None,
                ResimDurumu::Yok(t) if t.elapsed() < Duration::from_secs(RESIM_YENIDEN_SN) => return None,
                ResimDurumu::Yok(_) => {}
            }
        }
        self.resimler.insert(url.to_string(), Resim { durum: ResimDurumu::Yukleniyor, son_kullanim: Instant::now() });
        self.isci.gonder(Komut::Resim { url: url.to_string(), tur });
        None
    }

    /// Bir süredir çizilmeyen resimleri bellekten at (ör. yayın izlerken Gözat kartları). Gerekince yeniden yüklenir:
    /// avatar ve kapaklar disk önbelleğinden, küçük resimler Kick'ten (zaten sık değişir).
    fn resimleri_buda(&mut self) {
        if self.resim_budama.elapsed() < Duration::from_secs(30) {
            return;
        }
        self.resim_budama = Instant::now();
        self.resimler.retain(|_, r| r.son_kullanim.elapsed() < RESIM_OMRU);
    }

    // ------------------------------------------------------------ Kick hesabı

    /// "Giriş yap": Kick hesabıyla giriş. Ayrı WebView süreci Kick'in gerçek giriş sayfasını açar; şifre
    /// Kick'in kendi sayfasına girilir, bu uygulamaya değil. Geliştirici uygulaması/Client ID gerekmez.
    pub fn giris_yap(&mut self) {
        if self.giris_bekleniyor {
            return;
        }
        self.giris_bekleniyor = true;
        self.web_giris_karti = true;
        self.web_giris_ayrinti = false;
        self.isci.gonder(Komut::WebGirisBaslat { cerezleri_temizle: self.ayarlar.hesaplar.is_empty() });
    }

    /// Bilgi kartındaki "İptal": giriş penceresini (ayrı WebView sürecini) kapatır. İşçi `OturumOlayi::Iptal`
    /// gönderir ve uygulama sessizce önceki duruma döner.
    pub fn web_giris_iptal(&mut self) {
        self.web_giris_karti = false;
        crate::yardimci::iptal();
    }

    /// Kick hesabıyla giriş sürerken ortada duran sade güven kartı
    fn web_giris_karti_goster(&mut self, ctx: &egui::Context) {
        if !self.web_giris_karti {
            return;
        }
        let mut iptal = false;
        let mut ayrinti = self.web_giris_ayrinti;
        kart_goster(ctx, "web_giris_karti", 380.0, ui::ikon::Ikon::Kilit, self.m(M::GirisKartBaslik), self.m(M::GirisKartMetin), |ui| {
            if ayrinti {
                ui.add_space(8.0);
                ui.add(egui::Label::new(egui::RichText::new(self.m(M::GirisKartAyrintiMetin)).size(12.5).color(ui::tema::SOLUK())).wrap());
            }
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(16.0).color(ui::tema::VURGU()));
                let bag = if ayrinti { M::GirisKartGizle } else { M::GirisKartAyrinti };
                if ui.link(egui::RichText::new(self.m(bag)).size(13.0)).clicked() {
                    ayrinti = !ayrinti;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| iptal = kart_iptal_dugmesi(ui, self.m(M::Iptal)));
            });
        });
        self.web_giris_ayrinti = ayrinti;
        if iptal {
            self.web_giris_iptal();
        }
    }

    /// Geliştirici uygulamasıyla (Client ID + Secret, OAuth) giriş — isteğe bağlı, gelişmiş
    pub fn oauth_giris_yap(&mut self) {
        if !self.kimlik_hazir() {
            self.bildir(self.m(M::GirisOnce));
            self.ayarlar_acik = true;
            return;
        }
        // Beklerken tekrar istenirse (kullanıcı tarayıcı sekmesini kapatmış olabilir) önceki deneme
        // iptal edilir ve giriş sayfası yeniden açılır
        self.giris_bekleniyor = true;
        self.isci.gonder(Komut::Giris);
    }

    /// Açık hesaptan çık. Hesaba/oturuma ait HER ŞEY silinir: token ve oturum anahtarı (Kimlik Bilgisi
    /// Yöneticisi), giriş yardımcısının Kick çerezleri (işçi), takip listesinin yerel kopyası (veritabanı), kayıtlı
    /// hesap girdisi (ayarlar) ve bellekteki hesap durumu. Hesaptan bağımsız, hız için tutulan önbellekler
    /// (avatar/kapak/emote görselleri, disk önbelleği, Gözat listesi) KORUNUR.
    pub fn cikis_yap(&mut self) {
        let id = self.ayarlar.son_hesap.take().or_else(|| self.hesap.parse().ok());
        tracing::info!("çıkış yapılıyor: hesaba ait veriler temizleniyor");
        self.cikis_suruyor = true;
        self.isci.gonder(Komut::Cikis { hesap: id });
        if let Some(id) = id {
            self.ayarlar.hesaplar.retain(|h| h.id != id);
        }
        self.ayarlari_kaydet_sessiz();
        self.hesap_verilerini_sifirla();
    }

    /// Oturumu kapanan hesabın bellekteki ve veritabanındaki tüm izlerini sil (çıkışta). Ortak önbelleklere
    /// (görseller, emoteler, yayın listeleri) dokunulmaz.
    fn hesap_verilerini_sifirla(&mut self) {
        let eski = std::mem::take(&mut self.hesap);
        if let Some(db) = &mut self.db {
            if !eski.is_empty() {
                match db.hesabi_sil(&eski) {
                    Ok(n) => tracing::info!("çıkış: hesabın takip listesi kopyası silindi ({n} kanal)"),
                    Err(e) => tracing::error!("çıkış: takip listesi kopyası silinemedi: {e}"),
                }
            }
            // Oturumsuz ('') eski listeler ve kaydı kalmamış hesapların artıkları
            let tut: Vec<String> = self.ayarlar.hesaplar.iter().map(|h| h.id.to_string()).collect();
            if let Err(e) = db.kayitsiz_hesaplari_sil(&tut) {
                tracing::error!("çıkış: eski takip kayıtları silinemedi: {e}");
            }
        }
        // Oturum
        self.oturum_kullanici = None;
        self.oturum_web = false;
        self.web_oturum_var = false;
        self.giris_bekleniyor = false;
        self.web_giris_karti = false;
        // Takip listesi ve canlı durumu
        self.favoriler.clear();
        self.favori_canli.clear();
        self.favori_kontrol = None;
        self.takip_yukleniyor = false;
        self.takip_hatasi = None;
        self.takip_cekiliyor = false;
        self.takip_cekilen.clear();
        self.takip_avatarlari.clear();
        self.takip_hepsi = false;
        // Kanalla ilişki (takip/abone), sohbet taslağı, bekleyen takip işlemleri
        self.kanal_iliski = None;
        self.yavas_bitis = None;
        self.mesaj.clear();
        self.mesaj_gonderiliyor = false;
        self.bekleyen_takip = None;
        self.takip_islemi = None;
        self.takip_giris_karti = false;
        self.kanal_sayfasi_acik = false;
        // İzlenen kanalın sohbet kuralı oturumsuz duruma göre yeniden sorulur
        self.sohbet_kurali_yenile();
    }

    /// Kayıtlı başka bir hesaba geç (tarayıcı açılmaz; o hesabın kayıtlı oturumu yenilenir)
    pub fn hesap_degistir(&mut self, id: u64) {
        if self.ayarlar.son_hesap == Some(id) && self.oturum_kullanici.is_some() {
            return;
        }
        let web = kimlik::web_oturum_oku(&id.to_string()).is_some();
        if !web && !self.kimlik_hazir() {
            // Bu hesabın oturumu yok: yeniden giriş
            self.giris_yap();
            return;
        }
        tracing::info!("hesap değiştiriliyor");
        self.oturum_kullanici = None;
        self.giris_bekleniyor = true;
        self.mesaj_gonderiliyor = false;
        // Liste hemen o hesabınkine geçer (oturum doğrulanınca teyit edilir)
        self.hesaba_gec(id.to_string());
        self.isci.gonder(if web { Komut::WebOturumYukle { id } } else { Komut::OturumYukle { hesap: Some(id) } });
    }

    /// Etkin olmayan kayıtlı hesabı bu bilgisayardan kaldır (token'ı, oturum anahtarı ve takip listesi kopyası silinir)
    pub fn hesabi_kaldir(&mut self, id: u64) {
        if self.ayarlar.son_hesap == Some(id) {
            self.cikis_yap();
            return;
        }
        let _ = kimlik::yenileme_sil(Some(id));
        let _ = kimlik::web_oturum_sil(&id.to_string());
        if let Some(db) = &self.db {
            if let Err(e) = db.hesabi_sil(&id.to_string()) {
                tracing::error!("kaldırılan hesabın takip listesi silinemedi: {e}");
            }
        }
        self.ayarlar.hesaplar.retain(|h| h.id != id);
        self.ayarlari_kaydet_sessiz();
    }

    /// Takip listesini başka hesabınkiyle değiştir (canlı durumları da yenilenir)
    pub fn hesaba_gec(&mut self, hesap: String) {
        if self.hesap == hesap {
            return;
        }
        tracing::info!("takip listesi hesabı değişti ({} kanal önceki listede)", self.favoriler.len());
        self.hesap = hesap;
        self.web_oturum_durumunu_oku();
        self.favori_canli.clear();
        self.favorileri_yukle();
        self.favori_durumu_iste();
    }

    /// Takip listesinde sabitle / sabitlemeyi kaldır
    pub fn sabitle(&mut self, slug: &str, sabit: bool) {
        if let Some(db) = &self.db {
            if let Err(e) = db.sabitle(&self.hesap, slug, sabit) {
                tracing::error!("sabitlenemedi: {e}");
            }
        }
        self.favorileri_yukle();
    }

    /// Takip listesinin canlı durumunu yeniden iste
    pub fn takip_yenile(&mut self) {
        self.takip_hatasi = None;
        self.favori_durumu_iste();
    }

    /// "Takip Edilen Kanallar" yalnızca Kick'teki takiplerdir: Kick hesabıyla giriş yapılmış (oturum anahtarı kayıtlı)
    /// hesabın, Kick'ten alınan listesinin yerel kopyası gösterilir. Oturum yoksa liste boştur (eski sürümlerin
    /// elle eklenen yerel listeleri veritabanında kalır ama gösterilmez).
    fn favorileri_yukle(&mut self) {
        self.favoriler = if self.kick_listesi_var() { self.db.as_ref().and_then(|d| d.favoriler(&self.hesap).ok()).unwrap_or_default() } else { Vec::new() };
        self.eksik_avatarlari_iste();
    }

    /// Kick'teki takip listesi bu hesap için alınabilir mi (Kick hesabıyla giriş yapılmış)
    pub fn kick_listesi_var(&self) -> bool {
        !self.hesap.is_empty() && self.web_oturum_kayitli()
    }

    /// Profil resmi bilinmeyen takip edilen kanalların resmini arkada bul (kanala tıklamak gerekmesin).
    /// Her kanal oturum başına bir kez sorulur.
    fn eksik_avatarlari_iste(&mut self) {
        let mut sluglar: Vec<String> =
            self.favoriler.iter().filter(|f| f.avatar.is_none() && self.avatar_istenen.insert(f.slug.clone())).map(|f| f.slug.clone()).collect();
        // Son izlenenler de (resmi hatırlanmayanlar; en fazla 5 kanal)
        for s in &self.ayarlar.son_izlenenler {
            if !self.ayarlar.son_izlenen_avatarlari.contains_key(s) && self.avatar_istenen.insert(s.clone()) {
                sluglar.push(s.clone());
            }
        }
        if !sluglar.is_empty() {
            tracing::info!("profil resmi aranıyor: {} kanal", sluglar.len());
            self.isci.gonder(Komut::Avatarlar { sluglar });
        }
    }

    /// Kanalın profil resmini takip listesine kaydet (değiştiyse de günceller)
    fn avatar_kaydet(&mut self, slug: &str, url: &str) {
        self.son_izlenen_avatari(slug, url);
        let Some(f) = self.favoriler.iter_mut().find(|f| f.slug == slug) else { return };
        if f.avatar.as_deref() == Some(url) {
            return;
        }
        f.avatar = Some(url.to_string());
        if let Some(db) = &self.db {
            let _ = db.avatar_guncelle(slug, url);
        }
    }

    /// Son izlenen kanalın profil resmini hatırla (çevrimdışıyken de sol panelde görünsün)
    fn son_izlenen_avatari(&mut self, slug: &str, url: &str) {
        if !self.ayarlar.son_izlenenler.iter().any(|s| s == slug) || self.ayarlar.son_izlenen_avatarlari.get(slug).map(String::as_str) == Some(url) {
            return;
        }
        self.ayarlar.son_izlenen_avatarlari.insert(slug.to_string(), url.to_string());
        self.ayarlari_kaydet_sessiz();
    }

    pub fn mesaj_gonder(&mut self) {
        let metin = self.mesaj.trim().to_string();
        if metin.is_empty() || self.mesaj_gonderiliyor || self.oturum_kullanici.is_none() {
            return;
        }
        // Kısıtlama biliniyorsa Kick'e boşuna istek gönderilmez (sebep mesaj alanında gösteriliyor)
        if self.sohbet_kilidi() != crate::kick::sohbet_kurali::Kilit::Acik || self.yavas_kalan() > 0 {
            return;
        }
        let yayinci_id =
            self.secili.as_ref().map(|k| k.yayinci_id).filter(|k| *k > 0).or(self.v2.as_ref().map(|v| v.yayinci_id).filter(|k| *k > 0)).unwrap_or(0);
        // Kick hesabıyla girişte sohbet odasına, geliştirici uygulamasıyla girişte yayıncıya gönderilir
        let oda = self.v2.as_ref().and_then(|v| v.chatroom_id);
        if (self.oturum_web && oda.is_none()) || (!self.oturum_web && yayinci_id == 0) {
            self.bildir(self.m(M::MesajGonderilemedi));
            return;
        }
        self.mesaj_gonderiliyor = true;
        self.isci.gonder(Komut::MesajGonder { yayinci_id, oda, metin });
    }

    // ------------------------------------------------------------ Kick'te takip

    /// İzlenen kanal Kick'te takip ediliyor mu: önce Kick'e sorulan ilişki (`/me`), bilinmiyorsa Kick'ten alınan
    /// takip listesinin kopyası. Oturum yoksa false.
    pub fn takip_ediliyor(&self, slug: &str) -> bool {
        if self.oturum_kullanici.is_none() {
            return false;
        }
        if self.secili.as_ref().is_some_and(|k| k.slug == slug) {
            if let Some(i) = &self.kanal_iliski {
                return i.takip_baslangic.is_some();
            }
        }
        self.favoriler.iter().any(|f| f.slug == slug)
    }

    /// "Takip Et" / "Takip Ediliyor" düğmesi. Takip doğrudan Kick hesabında yapılır (Kick'in kendi düğmesiyle,
    /// güvenli pencerede); uygulamada ayrı bir liste YOKTUR. Kick hesabıyla giriş yoksa işlem yapılmaz, giriş kartı açılır.
    pub fn takip_dugmesi(&mut self) {
        let Some(k) = self.secili.clone() else { return };
        if self.kanal_sayfasi_acik || self.giris_bekleniyor {
            return;
        }
        // Takip Kick hesabının oturumuyla yapılır: misafir ya da geliştirici uygulamasıyla (OAuth) girişte olmaz
        if self.oturum_kullanici.is_none() || !self.oturum_web {
            self.takip_giris_karti = true;
            return;
        }
        let eylem = if self.takip_ediliyor(&k.slug) { crate::yardimci::TakipEylemi::Birak } else { crate::yardimci::TakipEylemi::Takip };
        self.kanal_sayfasini_ac(Some(eylem));
    }

    /// Giriş kartındaki "Giriş yap": giriş tamamlanınca bu kanal takip edilir
    pub fn takip_icin_giris(&mut self) {
        self.takip_giris_karti = false;
        self.bekleyen_takip = self.secili.as_ref().map(|k| k.slug.clone());
        self.giris_yap();
    }

    /// Oturumsuzken "Takip Et"e basılınca ortada çıkan kart: takip için Kick hesabıyla giriş gerekir
    fn takip_giris_karti_goster(&mut self, ctx: &egui::Context) {
        if !self.takip_giris_karti {
            return;
        }
        let (mut giris, mut kapat) = (false, false);
        kart_goster(ctx, "takip_giris_karti", 360.0, ui::ikon::Ikon::Kalp, self.m(M::TakipGirisBaslik), self.m(M::TakipGirisMetin), |ui| {
            ui.add_space(14.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let d = egui::Button::new(ui::tema::y(self.m(M::GirisYap), 13.5).color(egui::Color32::BLACK))
                    .fill(ui::tema::VURGU())
                    .corner_radius(8.0)
                    .min_size(egui::vec2(0.0, 30.0));
                giris = ui.add(d).clicked();
                kapat = kart_iptal_dugmesi(ui, self.m(M::Iptal));
            });
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            kapat = true;
        }
        if giris {
            self.takip_icin_giris();
        } else if kapat {
            self.takip_giris_karti = false;
        }
    }

    /// Kick'teki takip değişince sol paneldeki (Kick listesinin kopyası) liste de hemen güncellenir;
    /// bir sonraki açılışta liste Kick'ten yeniden alınıp eşitlenir.
    fn kick_listesini_guncelle(&mut self, slug: &str, takipte: bool) {
        if !self.kick_listesi_var() || self.favoriler.iter().any(|f| f.slug == slug) == takipte {
            return;
        }
        if let Some(db) = &self.db {
            let sonuc = if takipte {
                // Kanal bilgisi yalnızca izlenen kanalsa kullanılır (v2 o kanalındır)
                let secili = self.secili.as_ref().filter(|k| k.slug == slug);
                let v2 = self.v2.as_deref().filter(|_| secili.is_some());
                let yayinci_id = secili.map(|k| k.yayinci_id).filter(|i| *i > 0).or(v2.map(|v| v.yayinci_id)).unwrap_or(0);
                let avatar = secili.and_then(|k| k.avatar.clone()).or_else(|| v2.and_then(|v| v.avatar.clone()));
                db.favori_ekle(&self.hesap, &Favori { slug: slug.to_string(), yayinci_id, avatar, sabit: false })
            } else {
                db.favori_sil(&self.hesap, slug)
            };
            if let Err(e) = sonuc {
                tracing::error!("takip listesi kopyası güncellenemedi: {e}");
            }
        }
        self.favorileri_yukle();
        self.favori_durumu_iste();
    }

    fn favori_durumu_iste(&mut self) {
        let kanallar: Vec<(u64, String)> = self.favoriler.iter().map(|f| (f.yayinci_id, f.slug.clone())).collect();
        if kanallar.is_empty() {
            return;
        }
        self.favori_kontrol = Some(Instant::now());
        self.takip_yukleniyor = true;
        self.isci.gonder(Komut::FavoriDurum { hesap: self.hesap.clone(), kanallar });
    }

    // ------------------------------------------------------------ Yerel favoriler (girişsiz)

    /// Kanal yerel favorilerde mi (kimlik biliniyorsa kimlikle, değilse adla)
    pub fn yerel_favori_mi(&self, kullanici_id: u64, slug: &str) -> bool {
        self.yerel.iceriyor(kullanici_id, slug)
    }

    /// Favorilere ekle / çıkar. İYİMSER: liste hemen değişir ve dosyaya hemen (atomik) yazılır; Kick'e İSTEK
    /// GÖNDERİLMEZ (canlı bilgisi eldeyse — ör. Gözat kartı — doğrudan kullanılır). Yazılamazsa değişiklik geri alınır.
    pub fn yerel_favori_degistir(&mut self, k: &SeciliKanal) {
        // İzlenen kanalsa kanal bilgisinden (v2) eksikler tamamlanır
        let v2 = self.v2.as_deref().filter(|v| v.slug.eq_ignore_ascii_case(&k.slug));
        let id = if k.yayinci_id > 0 { k.yayinci_id } else { v2.map(|v| v.yayinci_id).unwrap_or(0) };
        let onceki = self.yerel.liste.clone();
        let eklendi = if self.yerel.iceriyor(id, &k.slug) {
            self.yerel.cikar(id, &k.slug);
            false
        } else {
            let ad = if !k.ad.is_empty() { k.ad.clone() } else { v2.map(|v| v.ad.clone()).unwrap_or_default() };
            let avatar = k.avatar.clone().or_else(|| v2.and_then(|v| v.avatar.as_deref().and_then(crate::arkaplan::resim_adresi)));
            if !self.yerel.ekle(crate::yerel_favori::KanalKimligi { kullanici_id: id, slug: k.slug.clone(), ad, avatar }) {
                return;
            }
            true
        };
        if let Err(e) = self.yerel.kaydet() {
            tracing::error!("yerel favoriler kaydedilemedi: {e}");
            self.yerel.liste = onceki;
            self.bildir(self.m(M::FavoriKaydedilemedi));
            return;
        }
        let slug = k.slug.to_lowercase();
        if eklendi {
            // Bilinen canlı bilgisi (kart/izlenen kanal) hemen kullanılır: yeni istek yok
            if k.canli {
                let y = Yayin {
                    yayinci_id: id,
                    slug: slug.clone(),
                    ad: if k.ad.is_empty() { k.slug.clone() } else { k.ad.clone() },
                    kategori_id: k.kategori_id,
                    kategori_resmi: k.kategori_resmi.clone(),
                    baslik: k.baslik.clone(),
                    izleyici: k.izleyici,
                    kategori: k.kategori.clone(),
                    kucuk_resim: self.yayin_bul(&slug).and_then(|y| y.kucuk_resim.clone()),
                    dil: String::new(),
                    avatar: k.avatar.clone(),
                    baslangic: k.baslangic,
                };
                self.yerel_canli.insert(slug, y);
            }
            self.bildir(self.m(M::FavoriyeEklendi));
        } else {
            self.yerel_canli.remove(&slug);
            self.bildir(self.m(M::FavoridenCikarildi));
        }
    }

    /// Gözat/önerilen listelerinde zaten bulunan yayın (yeni istek gerekmez)
    fn yayin_bul(&self, slug: &str) -> Option<&Yayin> {
        let liste: &[Yayin] = if let Liste::Hazir(l) = &self.liste { l } else { &[] };
        liste.iter().chain(self.onerilen.iter()).find(|y| y.slug == slug)
    }

    /// Yerel favorilerin güncel durumunu TEK toplu istekle iste. Yalnızca açılışta ve kullanıcı yenile dediğinde
    /// çağrılır (arkada yoklama YOK). İstek sürerken ya da 5 sn içinde yeniden basılırsa yeni istek gönderilmez.
    pub fn yerel_yenile(&mut self) {
        if self.yerel.liste.is_empty() || self.yerel_yukleniyor || self.yerel_son_istek.is_some_and(|z| z.elapsed() < Duration::from_secs(5)) {
            return;
        }
        let kanallar: Vec<(u64, String, bool)> =
            self.yerel.liste.iter().map(|f| (f.kullanici_id, f.slug.clone(), f.avatar.is_none() || f.ad.is_empty())).collect();
        self.yerel_istek_no += 1;
        self.yerel_yukleniyor = true;
        self.yerel_hatasi = None;
        self.yerel_son_istek = Some(Instant::now());
        self.isci.gonder(Komut::YerelFavoriDurum { no: self.yerel_istek_no, kanallar });
    }

    /// Toplu sorgunun yanıtı. Başarılıysa: kanal kimlik bilgileri (ad değişikliği, profil resmi) dosyaya işlenir,
    /// canlı durumları değişir. Yanıtta olmayan kanal (bulunamadı) listeden SİLİNMEZ; son bilinen durumu korunur.
    fn yerel_durum_geldi(&mut self, sonuc: Result<Vec<crate::kick::resmi::KanalDurumu>, Hata>) {
        self.yerel_yukleniyor = false;
        let liste = match sonuc {
            Ok(l) => l,
            Err(h) => {
                // Favoriler ve son bilinen bilgiler korunur; yalnızca uyarı gösterilir
                self.yerel_hatasi = Some(self.hata_metni(&h));
                return;
            }
        };
        self.yerel_hatasi = None;
        self.yerel_durum_alindi = true;
        let mut degisti = false;
        for d in liste {
            let Some(eski_slug) =
                self.yerel.liste.iter().find(|f| f.eslesir(d.kimlik.kullanici_id, &d.sorgu_slug) || f.slug == d.sorgu_slug).map(|f| f.slug.clone())
            else {
                continue;
            };
            if let Some(once) = self.yerel.guncelle(&eski_slug, &d.kimlik) {
                degisti = true;
                if once != d.kimlik.slug {
                    tracing::info!("yerel favori: kanal adı değişmiş, kayıt güncellendi");
                    self.yerel_canli.remove(&once);
                }
            }
            let slug =
                self.yerel.liste.iter().find(|f| f.eslesir(d.kimlik.kullanici_id, &d.kimlik.slug)).map(|f| f.slug.clone()).unwrap_or(d.kimlik.slug.clone());
            match d.yayin {
                Some(mut y) => {
                    y.slug = slug.clone();
                    if y.avatar.is_none() {
                        y.avatar = self.yerel.liste.iter().find(|f| f.slug == slug).and_then(|f| f.avatar.clone());
                    }
                    self.yerel_canli.insert(slug, y);
                }
                None => {
                    self.yerel_canli.remove(&slug);
                }
            }
        }
        if degisti {
            if let Err(e) = self.yerel.kaydet() {
                tracing::error!("yerel favoriler kaydedilemedi: {e}");
            }
        }
    }

    /// Açılan kanalın bilgisi (zaten indirilen v2) yerel favoriyse kayda ve canlı durumuna işlenir: ek istek yok
    fn yerel_kanal_bilgisi(&mut self, v2: &KanalV2) {
        let slug = v2.slug.to_lowercase();
        if !self.yerel.iceriyor(v2.yayinci_id, &slug) {
            return;
        }
        let kimlik = crate::yerel_favori::KanalKimligi {
            kullanici_id: v2.yayinci_id,
            slug: slug.clone(),
            ad: v2.ad.clone(),
            avatar: v2.avatar.as_deref().and_then(crate::arkaplan::resim_adresi),
        };
        let eski = self.yerel.liste.iter().find(|f| f.eslesir(v2.yayinci_id, &slug)).map(|f| f.slug.clone()).unwrap_or(slug.clone());
        if self.yerel.guncelle(&eski, &kimlik).is_some() {
            if let Err(e) = self.yerel.kaydet() {
                tracing::error!("yerel favoriler kaydedilemedi: {e}");
            }
        }
        if !v2.canli {
            self.yerel_canli.remove(&slug);
        } else if let Some(k) = self.secili.as_ref().filter(|k| k.slug.eq_ignore_ascii_case(&slug)) {
            let onceki = self.yerel_canli.get(&slug);
            let y = Yayin {
                yayinci_id: v2.yayinci_id,
                slug: slug.clone(),
                ad: if v2.ad.is_empty() { slug.clone() } else { v2.ad.clone() },
                kategori_id: if k.kategori_id > 0 { k.kategori_id } else { onceki.map_or(0, |y| y.kategori_id) },
                kategori_resmi: k.kategori_resmi.clone(),
                baslik: if k.baslik.is_empty() { v2.baslik.clone() } else { k.baslik.clone() },
                izleyici: if k.izleyici > 0 { k.izleyici } else { v2.izleyici },
                kategori: if k.kategori.is_empty() { v2.kategori.clone() } else { k.kategori.clone() },
                kucuk_resim: v2.kucuk_resim.clone().or_else(|| onceki.and_then(|y| y.kucuk_resim.clone())),
                dil: v2.dil.clone(),
                avatar: kimlik.avatar.clone(),
                baslangic: k.baslangic.or(v2.baslangic),
            };
            self.yerel_canli.insert(slug, y);
        }
    }

    // ------------------------------------------------------------ İzleme

    pub fn yayini_ac(&mut self, k: SeciliKanal) {
        tracing::info!("yayın seçildi: {}", k.slug);
        // Kart önizlemesi ana oynatıcı açılmadan önce kapanır (iki ses / iki hat üst üste olmasın)
        self.onizleme.durdur();
        let ayni = self.secili.as_ref().is_some_and(|s| s.slug == k.slug);
        if !ayni {
            self.izlemeyi_durdur();
        }
        // Son izlenenler (en fazla 5, en yenisi başta; yalnızca kanal adları, bu bilgisayarda)
        let son = &mut self.ayarlar.son_izlenenler;
        son.retain(|s| s != &k.slug);
        son.insert(0, k.slug.clone());
        son.truncate(5);
        let son = son.clone();
        let avatarlar = &mut self.ayarlar.son_izlenen_avatarlari;
        avatarlar.retain(|s, _| son.contains(s));
        if let Some(a) = k.avatar.as_ref().filter(|a| a.starts_with("http")) {
            avatarlar.insert(k.slug.clone(), a.clone());
        }
        self.ayarlari_kaydet_sessiz();
        self.secili = Some(k);
        self.sayfaya_git(Sayfa::Izle);
    }

    pub fn sayfaya_git(&mut self, sayfa: Sayfa) {
        self.sayfa = sayfa;
        match sayfa {
            // Keşfet'e dönünce video ve sohbet durur: boşta CPU/ağ kullanımı olmasın
            Sayfa::Kesfet => {
                self.izlemeyi_durdur();
                self.tiyatro = false;
            }
            // Takip Edilenler: aynı şekilde video/sohbet durur; canlı durumu 30 sn'den eskiyse tazelenir
            Sayfa::Takip => {
                self.izlemeyi_durdur();
                self.tiyatro = false;
                if self.favori_kontrol.is_none_or(|z| z.elapsed() > Duration::from_secs(30)) {
                    self.takip_yenile();
                }
            }
            Sayfa::Izle => {
                if self.video.is_none() && self.sohbet_odasi.is_none() && self.yeniden_deneme.is_none() {
                    self.izlemeyi_baslat();
                }
            }
        }
    }

    /// Resmî olmayan kaynaktan yayın adresi ve sohbet odasını ister.
    pub fn izlemeyi_baslat(&mut self) {
        let Some(k) = &self.secili else { return };
        // Video her zaman açık (Ayarlar'da yalnızca Video / Ses modu seçilir)
        self.video_durumu = VideoDurumu::Hazirlaniyor;
        self.izleme_istegi = Some(Instant::now());
        self.isci.gonder(Komut::KanalAc { slug: k.slug.clone() });
        // İzleyici sayısı hemen Kick'in gösterdiği kaynaktan sorulur (liste değeri dakikalarca eski olabilir).
        // Aynı kanalın yoklaması sürüyorsa (elle yenileme, yeniden deneme) baştan kurulmaz.
        if self.izleyici_zaman.as_ref().is_none_or(|z| z.slug != k.slug) {
            self.izleyici_zaman = Some(crate::kick::izleyici::Zamanlayici::yeni(&k.slug, Instant::now()));
        }
        // Kanal bilgisi alınırken video eklentileri arka planda ısınır (ilk oynatıcı kurulumu arayüzü bekletmesin)
        crate::video::isit_arkada();
        self.sohbet_kurali_yenile();
    }

    /// İzlenen kanalın sohbet kurallarını (ve Kick hesabıyla girildiyse kullanıcının kanalla ilişkisini) yeniden sor
    pub fn sohbet_kurali_yenile(&mut self) {
        let Some(k) = &self.secili else { return };
        self.kural_son_istek = Some(Instant::now());
        self.isci.gonder(Komut::SohbetKurali { slug: k.slug.clone() });
    }

    /// Şu an mesaj yazılabilir mi (oturum yoksa Açık döner; giriş çağrısı ayrıca gösterilir)
    pub fn sohbet_kilidi(&self) -> crate::kick::sohbet_kurali::Kilit {
        use crate::kick::sohbet_kurali::{kilit, Kilit};
        if self.oturum_kullanici.is_none() {
            return Kilit::Acik;
        }
        let varsayilan = Default::default();
        kilit(self.sohbet_ayar.as_ref().unwrap_or(&varsayilan), self.kanal_iliski.as_ref(), crate::zaman::simdi())
    }

    /// Sohbet kilitliyken pencereye geri dönülünce (ör. kullanıcı Kick'te takip etti) durum yeniden sorulur;
    /// en sık 5 sn'de bir. Kilitli ve süreli durumlarda (takip süresi, susturma) dakikada bir kendiliğinden.
    fn sohbet_kurali_odak(&mut self, ctx: &egui::Context) {
        use crate::kick::sohbet_kurali::Kilit;
        let odakta = ctx.input(|i| i.focused);
        let geri_dondu = odakta && !self.pencere_odakta;
        self.pencere_odakta = odakta;
        if self.sayfa != Sayfa::Izle || self.oturum_kullanici.is_none() || self.kanal_sayfasi_acik {
            return;
        }
        let kilit = self.sohbet_kilidi();
        if kilit == Kilit::Acik {
            return;
        }
        let gecen = self.kural_son_istek.map(|z| z.elapsed()).unwrap_or(Duration::MAX);
        let sureli = matches!(kilit, Kilit::TakipSuresi { .. } | Kilit::Susturuldu { .. });
        if (geri_dondu && gecen > Duration::from_secs(5)) || (sureli && gecen > Duration::from_secs(60)) {
            self.sohbet_kurali_yenile();
        }
        if sureli {
            ctx.request_repaint_after(Duration::from_secs(30));
        }
    }

    /// Yavaş mod geri sayımı (kalan saniye; 0 = yazılabilir)
    pub fn yavas_kalan(&self) -> u64 {
        self.yavas_bitis.map(|b| b.saturating_duration_since(Instant::now()).as_secs_f32().ceil() as u64).unwrap_or(0)
    }

    /// "Kick'te takip et / abone ol": Kick'in kanal sayfası güvenli pencerede açılır; işlem Kick'in kendi
    /// düğmeleriyle yapılır (takip ucu Kasada korumalı, uygulama bunu kendisi YAPMAZ). Pencere kapanınca
    /// durum yeniden sorulur.
    /// `eylem`: Kick'in kendi takip düğmesine pencerede bir kez basılır (yalnızca istenenin tersi hâlindeyse;
    /// yardımcı bunu sayfada denetler, zaten istenen hâldeyse dokunmaz).
    pub fn kanal_sayfasini_ac(&mut self, eylem: Option<crate::yardimci::TakipEylemi>) {
        let Some(k) = &self.secili else { return };
        if self.kanal_sayfasi_acik {
            return;
        }
        self.kanal_sayfasi_acik = true;
        self.takip_islemi = eylem;
        self.isci.gonder(Komut::KanalSayfasi { slug: k.slug.clone(), eylem });
    }

    /// İzleme ekranındaki "Yenile": oynatıcı, yayın adresi, kalite listesi ve sohbet baştan kurulur
    pub fn yayini_yenile(&mut self) {
        if self.secili.is_none() {
            return;
        }
        tracing::info!("yayın elle yenilendi");
        // Aynı kanal: izleyici yoklaması ve gerçek zamanlı bağlantı korunur (yenileme yalnızca video/sohbet içindir;
        // önceden her basışta bağlantı kapanıyor, ~80 sn eski REST değeri itilen değerin üzerine yazılıyordu)
        let zaman = self.izleyici_zaman.take();
        let canli = self.izleyici_canli_kanal.take();
        self.izlemeyi_durdur();
        self.izleyici_zaman = zaman;
        self.izleyici_canli_kanal = canli;
        self.son_yetisme = None;
        self.izlemeyi_baslat();
    }

    pub fn izlemeyi_durdur(&mut self) {
        self.sohbet_askida = false;
        self.sohbet_gizlendi = None;
        self.video = None;
        self.video_doku = None;
        self.video_durumu = VideoDurumu::Yok;
        self.video_deneme = 0;
        self.yeniden_deneme = None;
        self.kaliteler.clear();
        self.ses_varyanti = None;
        self.kalite_menusu = false;
        self.v2 = None;
        if self.sohbet_odasi.take().is_some() {
            self.isci.gonder(Komut::Sohbet { oda: None });
        }
        self.sohbet.clear();
        self.sohbet_durumu = None;
        self.sohbet_ayar = None;
        self.kanal_iliski = None;
        self.yavas_bitis = None;
        self.canli_kademe = 0;
        self.dusuk_gecici_kapali = false;
        self.tampon_anlari.clear();
        self.olculen_gecikme = None;
        // İzleyici yoklaması ve gerçek zamanlı bağlantı yalnızca izlerken (Gözat/Takip sayfasında istek yok)
        self.izleyici_zaman = None;
        if self.izleyici_canli_kanal.take().is_some() {
            self.isci.gonder(Komut::IzleyiciCanli { kanal_id: None });
        }
        // Sohbet emotelerinin dokularını bırak (bellek)
        self.emoteler.clear();
    }

    /// Oynatıcı her zaman ana (master) listeyi açar; kalite, ayrıştırıcının bit hızı sınırlarıyla
    /// kilitlenir. Böylece kalite değişimi oynatıcıyı yeniden açmadan, kesintisiz olur.
    fn master_uri(&self) -> Option<String> {
        self.v2.as_ref()?.playback_url.clone()
    }

    /// Seçili kalitenin bit hızı (kilit için). Kalite listesi henüz yoksa None (ayrıştırıcı kendisi seçer).
    fn kilit_bant(&self) -> Option<u64> {
        if self.ayarlar.ses_modu {
            // Ses modu: yalnızca-ses varyantı (yoksa en düşük bit hızlı varyant; görüntüsü zaten çözülmez)
            return self.ses_varyanti.as_ref().map(|v| v.bant).or_else(|| self.kaliteler.iter().map(|v| v.bant).filter(|b| *b > 0).min());
        }
        self.secili_varyant().map(|v| v.bant).filter(|b| *b > 0)
    }

    /// Video / Ses modunu değiştir (kaydedilir). İzleniyorsa oynatıcı yeni modda yeniden açılır
    /// (ses modunda görüntü hattı hiç kurulmaz; geri dönüşte yeniden kurulmalı).
    pub fn ses_modu_ayarla(&mut self, ctx: &egui::Context, acik: bool) {
        if self.ayarlar.ses_modu == acik {
            return;
        }
        self.ayarlar.ses_modu = acik;
        self.ayarlari_kaydet_sessiz();
        tracing::info!("oynatma modu: {}", if acik { "ses" } else { "video" });
        if self.video.is_some() || matches!(self.video_durumu, VideoDurumu::Duraklatildi | VideoDurumu::Tampon(_)) {
            self.video_doku = None;
            self.videoyu_baslat(ctx);
        }
        if acik {
            self.video_doku = None;
        }
    }

    /// Düşük gecikme / Kararlı mod (kaydedilir). İzleniyorsa oynatıcı yeni modda yeniden açılır.
    pub fn gecikme_modu_ayarla(&mut self, ctx: &egui::Context, dusuk: bool) {
        if self.ayarlar.dusuk_gecikme == dusuk {
            return;
        }
        self.ayarlar.dusuk_gecikme = dusuk;
        self.ayarlari_kaydet_sessiz();
        self.canli_kademe = 0;
        self.dusuk_gecici_kapali = false;
        self.tampon_anlari.clear();
        if self.video.is_some() {
            self.videoyu_baslat(ctx);
        }
    }

    /// Düşük gecikme modunda: gerçek gecikmeyi ölç, canlı uçtan geri kalınca yaklaş, takılmaları yönet.
    /// Oynatıcı canlı uçta (üretilmekte olan parça) başlar; kademe yalnızca TAMPON eşiğidir: 3 → 4,5 → 6 → 8 sn
    /// (`vekil::KADEME_TAMPON_SN`). Kademe artınca oynatıcı YENİDEN AÇILMAZ: sonraki takılmada daha çok veri beklenir.
    /// - 60 sn içinde 2 takılma → kademe +1. Kademe 3'te 60 sn'de 3 takılma → bu kanal için kararlı mod (bildirim).
    /// - 90 sn takılmasız ve kademe > 0 → kademe −1 ve (başarabilirse) canlıya atla.
    /// - Ölçülen gecikme, oturumdaki en düşük değerin 3 sn üstüne 5 sn boyunca çıkarsa canlıya atla (en sık 45 sn'de bir).
    /// - Atlama başarısızsa oynatıcı YENİDEN AÇILMAZ (5 Aralık raporu: yeniden açma her seferinde 10+ sn yükleme ekranıydı).
    fn dusuk_gecikme_yonet(&mut self, ctx: &egui::Context) {
        let Some(v) = self.video.as_ref() else { return };
        if !v.dusuk_gecikme() {
            self.olculen_gecikme = None;
            return;
        }
        let simdi = Instant::now();
        let baslangic = *self.oynatma_baslangic.get_or_insert(simdi);
        let g = v.gecikme_sn();
        self.olculen_gecikme = g;
        if let Some(g) = g {
            if self.son_gecikme_gunlugu.is_none_or(|t| t.elapsed() >= Duration::from_secs(10)) {
                self.son_gecikme_gunlugu = Some(simdi);
                tracing::info!("canlı gecikme: {g:.2} sn (kademe {}, takılma {})", self.canli_kademe, v.yeniden_tampon_sayisi());
            }
            // Oynatma başladıktan 1 sn sonraki en düşük gecikme taban (ulaşılabilir canlı uç). Önceden 5 sn bekleniyordu;
            // ilk saniyelerdeki takılmalar tabana karışıp "geride kalma" hiç algılanmıyordu.
            if baslangic.elapsed() > Duration::from_secs(1) {
                self.gecikme_taban = Some(self.gecikme_taban.map_or(g, |t| t.min(g)));
            }
        }
        // Takılmalar
        let rb = v.yeniden_tampon_sayisi();
        if rb > self.son_tampon_sayisi {
            // Açılıştaki ilk 15 sn "oturma" takılmaları bağlantı kalitesini göstermez: sayılmaz
            if baslangic.elapsed() > Duration::from_secs(15) {
                for _ in self.son_tampon_sayisi..rb {
                    self.tampon_anlari.push_back(simdi);
                }
                self.kararlilik_baslangic = simdi;
            }
            self.son_tampon_sayisi = rb;
        }
        while self.tampon_anlari.front().is_some_and(|t| t.elapsed() > Duration::from_secs(60)) {
            self.tampon_anlari.pop_front();
        }
        let son_takilmalar = self.tampon_anlari.len();
        if self.canli_kademe < 3 && son_takilmalar >= 2 {
            self.canli_kademe += 1;
            v.kademe_ayarla(self.canli_kademe);
            self.tampon_anlari.clear();
            self.kararlilik_baslangic = simdi;
            tracing::info!("takılmalar: canlı uca uzaklık kademe {} yapıldı", self.canli_kademe);
        } else if self.canli_kademe >= 3 && son_takilmalar >= 3 {
            tracing::warn!("düşük gecikme bu bağlantıda kararsız (60 sn'de {son_takilmalar} takılma); bu kanal için kararlı moda geçiliyor");
            self.dusuk_gecici_kapali = true;
            self.tampon_anlari.clear();
            self.bildir(self.m(M::DusukGecikmeKapandi));
            self.videoyu_baslat(ctx);
            return;
        } else if self.canli_kademe > 0 && son_takilmalar == 0 && self.kararlilik_baslangic.elapsed() > Duration::from_secs(90) {
            self.canli_kademe -= 1;
            v.kademe_ayarla(self.canli_kademe);
            self.kararlilik_baslangic = simdi;
            tracing::info!("90 sn takılmasız: canlı uca uzaklık kademe {} yapıldı", self.canli_kademe);
            let fazla = g.zip(self.gecikme_taban).map(|(g, t)| g - t);
            if v.canliya_atla(fazla) {
                self.son_atlama = Some(simdi);
                self.gecikme_taban = None;
                self.oynatma_baslangic = Some(simdi);
            }
        }
        // Canlıya yaklaşma
        let atlama_serbest = self.son_atlama.is_none_or(|t| t.elapsed() >= Duration::from_secs(45));
        let geride = match (g, self.gecikme_taban) {
            (Some(g), Some(t)) => g > t + 3.0,
            // Yayın saati yoksa: takılmalarla biriken bekleme 4 sn'yi geçtiyse
            (None, _) => v.canlidan_geride() >= Duration::from_secs(4),
            _ => false,
        };
        if geride {
            let ilk = *self.gecikme_asim.get_or_insert(simdi);
            if ilk.elapsed() >= Duration::from_secs(5) && atlama_serbest {
                self.gecikme_asim = None;
                self.son_atlama = Some(simdi);
                tracing::info!("canlıdan geri kalındı ({}); canlı uca yaklaşılıyor", g.map(|g| format!("{g:.1} sn")).unwrap_or_else(|| "takılma".into()));
                let fazla = g.zip(self.gecikme_taban).map(|(g, t)| g - t);
                if v.canliya_atla(fazla) {
                    self.oynatma_baslangic = Some(simdi);
                    self.gecikme_taban = None;
                } else {
                    // GStreamer canlı HLS'te ileri atlamayı reddediyor (Windows 1.28 ve Linux 1.24'te görüldü). Tek yol
                    // oynatıcıyı canlı uçtan yeniden açmak; açılış artık ~1–3 sn. Yalnızca çok geride (≥5 sn fazla),
                    // ağ şu an düzgünken (30 sn takılmasız) ve en sık 90 sn'de bir — önceki sürüm her 20 sn'de, takılan
                    // ağda bile yeniden açıp 10+ sn yükleme ekranı gösteriyordu.
                    let cok_geride = fazla.is_some_and(|f| f >= 5.0);
                    let ag_duzgun = self.tampon_anlari.back().is_none_or(|t| t.elapsed() >= Duration::from_secs(30));
                    let seyrek = self.son_yeniden_acma.is_none_or(|t| t.elapsed() >= Duration::from_secs(90));
                    if cok_geride && ag_duzgun && seyrek {
                        self.son_yeniden_acma = Some(simdi);
                        tracing::info!("canlı uca yeniden bağlanılıyor ({:.1} sn fazla gecikme)", fazla.unwrap_or_default());
                        self.videoyu_baslat(ctx);
                        return;
                    }
                }
            }
        } else {
            self.gecikme_asim = None;
        }
        ctx.request_repaint_after(Duration::from_millis(500));
    }

    /// Kaynağın en büyük genişliği (gereksiz büyütme yapılmasın)
    fn kaynak_genisligi(&self) -> u32 {
        let secili = self.secili_varyant();
        let en_buyuk = self.kaliteler.iter().filter_map(|v| v.cozunurluk).map(|(w, _)| w).max();
        secili.and_then(|v| v.cozunurluk).map(|(w, _)| w).or(en_buyuk).unwrap_or(1920)
    }

    /// Kullanıcının seçtiği (yoksa en yüksek) kalite
    pub fn secili_varyant(&self) -> Option<&crate::kick::hls::Varyant> {
        crate::video::kalite::varyant_sec(&self.kaliteler, &self.tercih())
    }

    fn tercih(&self) -> Tercih {
        if self.ayarlar.kalite.is_empty() {
            Tercih::EnYuksek
        } else {
            Tercih::Ad(self.ayarlar.kalite.clone())
        }
    }

    pub fn videoyu_baslat(&mut self, ctx: &egui::Context) {
        self.video = None;
        let Some(uri) = self.master_uri() else { return };
        self.oynaticiyi_ac(ctx, &uri);
    }

    fn oynaticiyi_ac(&mut self, ctx: &egui::Context, uri: &str) {
        // GStreamer hâlâ hazırlanıyorsa arayüz BEKLEMEZ (ilk açılışta ~60 sn sürüp pencereyi dondurabiliyordu):
        // hazırlık bitince `video_isle` oynatıcıyı açar
        if !crate::video::hazirlik_bitti() {
            self.video_bekliyor.get_or_insert_with(Instant::now);
            self.video_durumu = VideoDurumu::Hazirlaniyor;
            ctx.request_repaint_after(Duration::from_millis(250));
            return;
        }
        self.video_bekliyor = None;
        let genislik = self.istenen_genislik.map(|(w, _)| w).unwrap_or(1280).min(self.kaynak_genisligi());
        // RUSTKICKET_TEST_KADEME: yalnızca ölçüm testleri için başlangıç kademesi
        let kademe = std::env::var("RUSTKICKET_TEST_KADEME").ok().and_then(|k| k.parse().ok()).unwrap_or(self.canli_kademe);
        let gmod = crate::video::GecikmeModu { dusuk: self.ayarlar.dusuk_gecikme && !self.dusuk_gecici_kapali, kademe };
        let sessiz = self.ayarlar.sessiz || test_kancasi::perf_acik();
        match Oynatici::baslat(ctx.clone(), uri, self.ayarlar.ses as f64, sessiz, genislik, self.kilit_bant(), self.ayarlar.ses_modu, gmod) {
            Ok(o) => {
                self.video = Some(o);
                // Gecikme takibi bu oynatıcı için sıfırdan
                self.olculen_gecikme = None;
                self.gecikme_taban = None;
                self.gecikme_asim = None;
                self.son_tampon_sayisi = 0;
                self.oynatma_baslangic = None;
                self.son_kare = Instant::now();
                self.kare_geldi = false;
                self.son_kare_sayisi = 0;
                self.kararlilik_baslangic = Instant::now();
                self.video_durumu = VideoDurumu::Hazirlaniyor;
            }
            Err(e) => {
                tracing::error!("video başlatılamadı: {e}");
                self.video_durumu = VideoDurumu::Hata(if crate::video::hazir_mi().is_err() { self.m(M::GstreamerYok).into() } else { e });
            }
        }
    }

    /// Oynatıcı alanının fiziksel piksel genişliği değişince kareleri o boyuta ölçekle (gecikmeli).
    pub fn video_alani(&mut self, piksel_genislik: f32) {
        // 64'ün katı: RGBA satırı 256 baytın katı olur → GPU'dan indirilen karede satır dolgusu olmaz (düz kopya)
        let hedef = ((piksel_genislik as u32).div_ceil(64) * 64).min(self.kaynak_genisligi()).max(320);
        let simdiki = self.video.as_ref().map(|v| v.genislik()).unwrap_or(0);
        if simdiki == 0 || (hedef as i64 - simdiki as i64).unsigned_abs() < 48 {
            self.istenen_genislik = Some((hedef, Instant::now()));
            return;
        }
        match self.istenen_genislik {
            Some((w, z)) if w == hedef => {
                if z.elapsed() > Duration::from_millis(350) {
                    if let Some(v) = &mut self.video {
                        v.genislik_ayarla(hedef);
                    }
                }
            }
            _ => self.istenen_genislik = Some((hedef, Instant::now())),
        }
    }

    pub fn oynat_duraklat(&mut self, ctx: &egui::Context) {
        if self.video_durumu == VideoDurumu::Duraklatildi {
            // Canlı yayında devam etmek = en güncel ana dönmek (geri sarma yok)
            self.videoyu_baslat(ctx);
        } else if let Some(v) = &self.video {
            v.duraklat();
            self.video_durumu = VideoDurumu::Duraklatildi;
        }
    }

    pub fn kalite_sec(&mut self, ctx: &egui::Context, ad: String) {
        self.ayarlar.kalite = ad;
        self.kalite_menusu = false;
        // Ses modundayken bir görüntü kalitesi seçmek görüntüyü açar
        if self.ayarlar.ses_modu {
            self.ses_modu_ayarla(ctx, false);
            return;
        }
        self.ayarlari_kaydet_sessiz();
        self.kaliteyi_uygula(ctx);
    }

    /// Seçili kaliteyi açık oynatıcıya uygula: yeniden açma yok, ayrıştırıcı bir sonraki parçadan
    /// itibaren yeni kaliteye geçer (görüntü kesilmez, ses-görüntü eşzamanı bozulmaz).
    fn kaliteyi_uygula(&mut self, ctx: &egui::Context) {
        let bant = self.kilit_bant();
        let genislik = self.istenen_genislik.map(|(w, _)| w).unwrap_or(1280).min(self.kaynak_genisligi());
        let duraklatildi = self.video_durumu == VideoDurumu::Duraklatildi;
        match &mut self.video {
            // Duraklatılmışsa devamda zaten canlıdan yeniden açılır; kilit yine de saklanır
            Some(v) => {
                v.kalite_kilitle(bant);
                v.genislik_ayarla(genislik);
            }
            None if duraklatildi => self.videoyu_baslat(ctx),
            None => {}
        }
    }

    pub fn ses_uygula(&self) {
        if let Some(v) = &self.video {
            v.ses_ayarla(self.ayarlar.ses as f64, self.ayarlar.sessiz);
        }
    }

    pub fn emote(&mut self, id: u64) -> Option<egui::TextureHandle> {
        match self.emoteler.get(&id) {
            Some(ResimDurumu::Hazir(d)) => return Some(d.clone()),
            Some(ResimDurumu::Yukleniyor) => return None,
            // İnemeyen emote bir süre sonra yeniden denenir (kısa ağ kesintisinde kalıcı olarak boş kalmasın)
            Some(ResimDurumu::Yok(t)) if t.elapsed() < Duration::from_secs(RESIM_YENIDEN_SN) => return None,
            _ => {}
        }
        if self.emoteler.len() > 400 {
            // Önce başarısızları at; ekrandaki dokular ve yoldaki indirmeler korunur (hepsini silmek yeniden indirme fırtınası yapıyordu)
            self.emoteler.retain(|_, d| !matches!(d, ResimDurumu::Yok(_)));
            if self.emoteler.len() > 400 {
                self.emoteler.clear();
            }
        }
        self.emoteler.insert(id, ResimDurumu::Yukleniyor);
        self.isci.gonder(Komut::Emote { id });
        None
    }

    /// Kopma/hata sonrası artan beklemeyle yeniden dene (taze, imzalı yayın adresiyle)
    fn yeniden_dene_planla(&mut self) {
        self.video = None;
        let sn = (3u64 << self.video_deneme.min(4)).min(30);
        self.video_deneme += 1;
        self.yeniden_deneme = Some(Instant::now() + Duration::from_secs(sn));
        self.video_durumu = VideoDurumu::YenidenDeneniyor;
    }

    /// Hata bildirmeden donan yayını kurtar: oynatıcı açıkken uzun süre hiç görüntü karesi gelmezse (ör. ağ değişti,
    /// bilgisayar uykudan uyandı) yayın taze adresle yeniden açılır. Açılışta daha uzun beklenir (yavaş bağlantı).
    fn donan_videoyu_onar(&mut self, ctx: &egui::Context) {
        if self.video.is_none() {
            return;
        }
        let bekleniyor = match self.video_durumu {
            VideoDurumu::Hazirlaniyor | VideoDurumu::Tampon(_) => true,
            // Oynarken yalnızca bu oynatıcıdan daha önce kare geldiyse (görüntüsüz yayında sürekli yeniden açılmasın)
            VideoDurumu::Oynuyor => self.kare_geldi && !self.ayarlar.ses_modu,
            _ => false,
        };
        if !bekleniyor {
            return;
        }
        let sinir = if self.kare_geldi { DONMA_SURESI } else { ACILIS_SURESI };
        let gecen = self.son_kare.elapsed();
        if gecen >= sinir {
            tracing::warn!("{} sn'dir görüntü gelmiyor ({:?}); yayın yeniden açılıyor", gecen.as_secs(), self.video_durumu);
            self.yeniden_dene_planla();
        } else if gecen > Duration::from_secs(1) {
            // Kareler akarken gerekmez; akış durunca zamanında uyan
            ctx.request_repaint_after(sinir - gecen + Duration::from_millis(50));
        }
    }

    fn video_isle(&mut self, ctx: &egui::Context) {
        // Video bileşeni hazırlanırken bekleyen oynatıcı: hazırlık bitince aç (izleme sayfasından çıkıldıysa vazgeç)
        if self.video_bekliyor.is_some() {
            if self.sayfa != Sayfa::Izle || self.video.is_some() || self.video_durumu != VideoDurumu::Hazirlaniyor {
                self.video_bekliyor = None;
            } else if crate::video::hazirlik_bitti() {
                self.videoyu_baslat(ctx);
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }
        // Yalnızca test: her saniye oynatma konumunu günlüğe yaz (takılma ölçümü)
        if test_kancasi::konum_acik() {
            static SON: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);
            let mut son = SON.lock().unwrap_or_else(|e| e.into_inner());
            if son.is_none_or(|t| t.elapsed() >= Duration::from_secs(1)) {
                *son = Some(Instant::now());
                if let Some(p) = self.video.as_ref().and_then(|v| v.konum_sn()) {
                    tracing::info!("test-konum {p:.2} durum {:?}", self.video_durumu);
                }
            }
            ctx.request_repaint_after(Duration::from_millis(500));
        }
        let mut olaylar = Vec::new();
        if let Some(v) = &self.video {
            while let Ok(o) = v.olaylar.try_recv() {
                olaylar.push(o);
            }
            // Pencere gizliyken oynatıcı kareyi hiç hazırlamaz (kopya ve uyandırma yok); görününce yeniden başlar
            v.goruntu_gerekli(!self.pencere_gizli);
            let kare = v.kare.lock().ok().and_then(|mut k| k.take());
            if let Some(img) = kare {
                test_kancasi::video_karesi();
                // Gizlenmeden hemen önce hazırlanmış kare: ekrana yüklenmez (çizim yok: yüklemeler birikirdi)
                if !self.pencere_gizli {
                    crate::video::doku_guncelle(ctx, &mut self.video_doku, "video", img);
                }
            }
            // Görüntü akıyor mu: kare sayacı (pencere gizliyken de artar; donma bekçisi gizliyken yanılmasın)
            let sayi = v.kare_sayisi();
            if sayi != self.son_kare_sayisi {
                self.son_kare_sayisi = sayi;
                if let Some(t) = self.izleme_istegi.take() {
                    tracing::info!("açılış: ilk video karesi ({} ms, kanal seçiminden)", t.elapsed().as_millis());
                }
                self.son_kare = Instant::now();
                self.kare_geldi = true;
                // Görüntü geliyorsa bağlantı sağlam: sonraki kopmada bekleme yine en kısadan başlar
                self.video_deneme = 0;
                if matches!(self.video_durumu, VideoDurumu::Hazirlaniyor | VideoDurumu::Tampon(_)) {
                    self.video_durumu = VideoDurumu::Oynuyor;
                }
            }
        }
        for o in olaylar {
            match &o {
                // Ses modunda kare gelmez: hat oynamaya geçince oynuyor sayılır
                VideoOlayi::Calisiyor => {
                    if self.ayarlar.ses_modu && matches!(self.video_durumu, VideoDurumu::Hazirlaniyor | VideoDurumu::Tampon(_)) {
                        self.video_durumu = VideoDurumu::Oynuyor;
                        self.video_deneme = 0;
                    }
                }
                VideoOlayi::Tampon(p) => {
                    if self.video_durumu != VideoDurumu::Duraklatildi {
                        // Ses modunda kare gelmez: takılma süresi tamponun boşaldığı andan sayılır
                        if self.ayarlar.ses_modu && self.video_durumu == VideoDurumu::Oynuyor {
                            self.son_kare = Instant::now();
                        }
                        self.video_durumu = if *p < 100 { VideoDurumu::Tampon(*p) } else { VideoDurumu::Oynuyor };
                    }
                }
                VideoOlayi::Bitti | VideoOlayi::Hata(_) => {
                    if let VideoOlayi::Hata(e) = &o {
                        tracing::warn!("video durdu: {e}; yeniden denenecek");
                        // Kalite kilidi bu yayının hiçbir kalitesine uymuyor: yeniden denemede liste baştan alınsın
                        if e.contains("Invalid manifest") || e.contains("Internal data stream") {
                            self.kaliteler.clear();
                            self.ses_varyanti = None;
                        }
                    }
                    self.yeniden_dene_planla();
                    break;
                }
            }
        }
        self.donan_videoyu_onar(ctx);
        // Canlıya yetişme: takılmalarda biriken gecikme eşiği aşınca canlı uca yeniden bağlan
        // (Kick'in web oynatıcısı hızlanarak yetişir; GStreamer'da canlı HLS hız değişimi güvenilir değil).
        // Ölçüm GStreamer'a konum sorar: saniyede 60 kez (her karede) değil, yarım saniyede bir yapılır.
        let olc = self.video_durumu == VideoDurumu::Oynuyor && self.gecikme_olcum.is_none_or(|t| t.elapsed() >= Duration::from_millis(450));
        if olc {
            self.gecikme_olcum = Some(Instant::now());
        }
        if olc && self.video.as_ref().is_some_and(|v| v.dusuk_gecikme()) {
            self.dusuk_gecikme_yonet(ctx);
        } else if olc {
            // Kararlı modda da gerçek gecikme gösterilir (aracı listeyi değiştirmeden geçirip yayın saatini ölçer)
            self.olculen_gecikme = self.video.as_ref().and_then(|v| v.gecikme_sn());
            if let Some(g) = self.olculen_gecikme.filter(|_| self.son_gecikme_gunlugu.is_none_or(|t| t.elapsed() >= Duration::from_secs(10))) {
                self.son_gecikme_gunlugu = Some(Instant::now());
                tracing::info!("canlı gecikme: {g:.2} sn (kararlı)");
            }
            let geride = self.video.as_ref().map(|v| v.canlidan_geride()).unwrap_or_default();
            // Kötü bağlantıda art arda yeniden bağlanmasın: iki yetişme arasında en az 60 sn
            let bekleme_bitti = self.son_yetisme.is_none_or(|t| t.elapsed() >= Duration::from_secs(60));
            if geride >= CANLIYA_YETIS_ESIGI && bekleme_bitti {
                self.son_yetisme = Some(Instant::now());
                tracing::info!("takılmalar nedeniyle canlıdan ~{} sn geride; canlıya yeniden bağlanılıyor", geride.as_secs());
                self.videoyu_baslat(ctx);
            }
        }
        if let Some(z) = self.yeniden_deneme {
            if Instant::now() >= z {
                self.yeniden_deneme = None;
                self.video_durumu = VideoDurumu::Hazirlaniyor;
                if let Some(k) = &self.secili {
                    self.isci.gonder(Komut::KanalAc { slug: k.slug.clone() });
                }
            } else {
                ctx.request_repaint_after(z - Instant::now());
            }
        }
    }

    /// Video kontrollerinin görünür olup olmadığı (fare hareketinden sonra kısa süre)
    pub fn kontroller_gorunur(&self, ctx: &egui::Context) -> bool {
        let gecen = self.son_hareket.elapsed();
        let gorunur = gecen < KONTROL_GIZLEME || self.kalite_menusu || self.video_durumu != VideoDurumu::Oynuyor;
        if gorunur && gecen < KONTROL_GIZLEME {
            ctx.request_repaint_after(KONTROL_GIZLEME - gecen);
        }
        gorunur
    }

    // ------------------------------------------------------------ Ayarlar

    pub fn ayarlari_kaydet(&mut self) {
        match self.ayarlar.kaydet(&self.ayar_yolu) {
            Ok(()) => self.bildir(self.m(M::AyarlarKaydedildi)),
            Err(e) => {
                tracing::error!("ayarlar kaydedilemedi: {e}");
                self.bildir(self.m(M::AyarlarKaydedilemedi));
            }
        }
    }

    /// Arayüz dilini anında değiştir ve kaydet
    pub fn dil_sec(&mut self, dil: crate::localization::Dil) {
        self.ayarlar.dil = dil;
        crate::localization::dil_ayarla(dil);
        self.ayarlari_kaydet_sessiz();
    }

    /// Arayüz boyutunu değiştir (%5 adımlarla, standarda göre %70–%130) ve kaydet
    pub fn olcek_sec(&mut self, ctx: &egui::Context, olcek: f32) {
        let olcek = olcek_sinirla(olcek);
        if (self.ayarlar.arayuz_boyutu - olcek).abs() > 0.001 {
            self.ayarlar.arayuz_boyutu = olcek;
            olcek_uygula(ctx, olcek);
            self.ayarlari_kaydet_sessiz();
        }
    }

    pub fn tema_sec(&mut self, ctx: &egui::Context, tema: ui::tema::TemaTuru) {
        if self.ayarlar.tema != tema {
            self.ayarlar.tema = tema;
            ui::tema::tema_uygula(ctx, tema);
            self.ayarlari_kaydet_sessiz();
        }
    }

    /// Sohbet paneli oynatıcıdaki düğmeyle kapatılınca bağlantı HEMEN kesilir (veri çekilmez), mesajlar ve
    /// emote dokuları bellekten atılır. Yalnızca tam ekran yüzünden gizliyse 60 sn beklenir (kısa tam ekran
    /// geçişlerinde yeniden bağlanma olmasın). Panel yeniden görününce tekrar bağlanır.
    fn sohbet_gorunurlugu(&mut self, ctx: &egui::Context) {
        let gizli_sure = if self.ayarlar.sohbet_paneli_acik { Duration::from_secs(60) } else { Duration::ZERO };
        if self.sayfa != Sayfa::Izle {
            self.sohbet_gizlendi = None;
            return;
        }
        let gorunur = self.ayarlar.sohbet_paneli_acik && !self.tam_ekran;
        if gorunur {
            self.sohbet_gizlendi = None;
            if self.sohbet_askida && self.sohbet_odasi.is_none() {
                self.sohbet_askida = false;
                if let Some(oda) = self.v2.as_ref().and_then(|v| v.chatroom_id) {
                    tracing::info!("sohbet paneli açıldı; sohbete yeniden bağlanılıyor");
                    self.sohbet_odasi = Some(oda);
                    self.isci.gonder(Komut::Sohbet { oda: Some(oda) });
                }
            }
        } else if self.sohbet_odasi.is_some() {
            let gizlendi = *self.sohbet_gizlendi.get_or_insert_with(Instant::now);
            let gecen = gizlendi.elapsed();
            if gecen >= gizli_sure {
                tracing::info!("sohbet paneli gizli; sohbet bağlantısı kapatıldı (veri çekilmiyor)");
                self.sohbet_odasi = None;
                self.isci.gonder(Komut::Sohbet { oda: None });
                self.sohbet = Default::default();
                self.sohbet_durumu = None;
                self.emoteler = Default::default();
                self.sohbet_askida = true;
                self.sohbet_gizlendi = None;
            } else {
                ctx.request_repaint_after(gizli_sure - gecen);
            }
        }
    }

    /// "Son İzlenenler" listesini temizle (8 sn içinde geri alınabilir); kalıcı ayara yazılır
    pub fn son_izlenenleri_temizle(&mut self) {
        if self.ayarlar.son_izlenenler.is_empty() {
            return;
        }
        let eski = std::mem::take(&mut self.ayarlar.son_izlenenler);
        self.son_izlenen_yedek = Some((eski, Instant::now()));
        self.ayarlari_kaydet_sessiz();
    }

    pub fn son_izlenenleri_geri_al(&mut self) {
        if let Some((eski, _)) = self.son_izlenen_yedek.take() {
            // Bu arada yeni izlenen olduysa o başta kalır
            for s in eski {
                if !self.ayarlar.son_izlenenler.contains(&s) {
                    self.ayarlar.son_izlenenler.push(s);
                }
            }
            self.ayarlar.son_izlenenler.truncate(5);
            self.ayarlari_kaydet_sessiz();
        }
    }

    /// Önerilen kanallar bölümünü aç/kapat (kalıcı)
    pub fn onerilen_ac_kapat(&mut self) {
        self.ayarlar.onerilen_gizli = !self.ayarlar.onerilen_gizli;
        self.ayarlari_kaydet_sessiz();
    }

    /// Disk önbelleğini (profil resmi, kapak, emote) sil; bellekteki resimler de yeniden yüklenir
    pub fn onbellegi_temizle(&mut self) {
        match crate::onbellek::hepsini_sil() {
            Ok(()) => {
                self.resimler.clear();
                self.bildir(self.m(M::OnbellekTemizlendi));
            }
            Err(e) => {
                tracing::warn!("önbellek silinemedi: {e}");
                self.bildir(e.to_string());
            }
        }
    }

    /// Ses/panel gibi küçük tercihler: bildirim göstermeden kaydet
    /// Arka planda yazılır: ses kaydırıcısı, panel aç/kapa gibi sık değişimlerde arayüz diski beklemez
    pub fn ayarlari_kaydet_sessiz(&mut self) {
        self.ayarlar.arkada_kaydet(&self.ayar_yolu);
    }

    /// Ayarlar penceresindeki Kaydet: Client ID dosyaya, Secret Kimlik Bilgisi Yöneticisi'ne.
    pub fn kimlik_kaydet(&mut self) {
        self.ayarlar.client_id = self.ayarlar.client_id.trim().to_string();
        let yeni = std::mem::take(&mut self.secret_girdisi);
        if !yeni.trim().is_empty() {
            match kimlik::secret_kaydet(&yeni) {
                Ok(()) => self.secret_kayitli = true,
                Err(e) => {
                    tracing::error!("secret kaydedilemedi: {e}");
                    self.bildir(self.m(M::SecretKaydedilemedi));
                }
            }
        }
        self.ayarlari_kaydet();
        self.isci.gonder(Komut::Kimlik { client_id: self.ayarlar.client_id.clone(), secret: kimlik::secret_oku() });
        self.yayinlari_yenile();
        if self.oturum_kullanici.is_none() && self.kimlik_hazir() && kimlik::yenileme_var(self.ayarlar.son_hesap) {
            self.isci.gonder(Komut::OturumYukle { hesap: self.ayarlar.son_hesap });
        }
    }

    pub fn secret_sil(&mut self) {
        if let Err(e) = kimlik::secret_sil() {
            tracing::error!("secret silinemedi: {e}");
        }
        self.secret_kayitli = kimlik::secret_var_mi();
        self.isci.gonder(Komut::Kimlik { client_id: self.ayarlar.client_id.clone(), secret: None });
        self.yayinlari_yenile();
    }

    pub fn tam_ekran_ayarla(&mut self, ctx: &egui::Context, acik: bool) {
        if self.tam_ekran == acik {
            return;
        }
        self.tam_ekran = acik;
        // Ekranı kaplayan çerçevesiz pencerede winit istemci alanını görev çubuğunun üstünde keser: tam ekrana
        // geçmeden önce kaplama kaldırılır, çıkınca geri verilir.
        if acik {
            self.tam_ekran_oncesi_kapli = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            if self.tam_ekran_oncesi_kapli {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            }
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(acik));
        // Çerçevesiz pencerenin gölge payı (üstte 1 piksel) tam ekranda kapanır, çıkınca açılır (egui-winit bunu burada ayarlar)
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
        if !acik && self.tam_ekran_oncesi_kapli {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        }
    }

    // ------------------------------------------------------------ Olaylar

    fn olaylari_isle(&mut self, ctx: &egui::Context) {
        while let Ok(o) = self.isci.al.try_recv() {
            match o {
                Olay::Yayinlar { no, .. } | Olay::Kategoriler { no, .. } if no != self.istek_no => {}
                Olay::Onerilen(l) => self.onerilen = l,
                Olay::Kategoriler { sayfa, sonuc, .. } => self.kategori_sayfasi_geldi(sayfa, sonuc),
                Olay::KategoriAyrintisi(Ok(yeni)) => {
                    if let Some(k) = self.kategori_secili.as_mut().filter(|k| k.id == yeni.id) {
                        let resim = k.resim.take();
                        *k = KategoriOzet { resim: yeni.resim.or(resim), ..yeni };
                    }
                }
                Olay::KategoriAyrintisi(Err(_)) => {}
                Olay::TakipCekildi { hesap, sonuc } => {
                    self.takip_cekiliyor = false;
                    match sonuc {
                        // Başka hesaba geçildiyse eski hesabın listesi yeni hesaba eklenmez
                        Ok(kanallar) if hesap == self.hesap => {
                            if kanallar.is_empty() {
                                self.bildir(self.m(M::TakipBos));
                            } else {
                                let mut sluglar = Vec::with_capacity(kanallar.len());
                                for (slug, avatar) in kanallar {
                                    if let Some(a) = avatar {
                                        self.takip_avatarlari.insert(slug.clone(), a);
                                    }
                                    sluglar.push(slug);
                                }
                                self.isci.gonder(Komut::KanallariBul { hesap, sluglar });
                            }
                        }
                        Ok(_) => {}
                        Err(Hata::Yetki(_)) => self.bildir(self.m(M::WebOturumYetki)),
                        Err(Hata::Engellendi) => self.bildir(self.m(M::WebOturumEngel)),
                        Err(e) => {
                            let m = self.hata_metni(&e);
                            self.bildir(m);
                        }
                    }
                }
                // Yanıt geldiğinde başka hesaba geçilmiş ya da çıkış yapılmışsa eski hesabın listesi YAZILMAZ
                // (önceden çıkış sırasında gelen yanıt eski listeyi oturumsuz kayda yazabiliyordu)
                Olay::KanallarBulundu { hesap, .. } if hesap != self.hesap || !self.kick_listesi_var() => {
                    tracing::info!("eski hesabın takip listesi yanıtı yok sayıldı");
                    self.takip_avatarlari.clear();
                }
                Olay::KanallarBulundu { sonuc: Ok(kanallar), .. } => {
                    // Kick'teki takip listesi geldi: yerel kopya onunla EŞİTLENİR (Kick'te bırakılanlar silinir)
                    if let Some(db) = &mut self.db {
                        // Web anahtarıyla gelen listede profil resmi varsa hemen kaydedilir
                        let liste: Vec<Favori> = kanallar
                            .iter()
                            .map(|k| Favori {
                                slug: k.slug.clone(),
                                yayinci_id: k.yayinci_id,
                                avatar: self.takip_avatarlari.get(&k.slug).cloned(),
                                sabit: false,
                            })
                            .collect();
                        match db.listeyi_esitle(&self.hesap, &liste) {
                            Ok(silinen) => tracing::info!("takip listesi Kick ile eşitlendi: {} kanal, {silinen} çıkarıldı", liste.len()),
                            Err(e) => tracing::error!("takip listesi eşitlenemedi: {e}"),
                        }
                    }
                    // Zaten listede olan kanalların resimleri de güncellensin (eksik resim aranmadan önce)
                    self.favoriler = self.db.as_ref().and_then(|d| d.favoriler(&self.hesap).ok()).unwrap_or_default();
                    for (slug, a) in std::mem::take(&mut self.takip_avatarlari) {
                        self.avatar_kaydet(&slug, &a);
                    }
                    self.favorileri_yukle();
                    self.bildir(format!("{}: {}", self.m(M::TakipListesiGuncellendi), kanallar.len()));
                    self.favori_durumu_iste();
                }
                Olay::KanallarBulundu { sonuc: Err(h), .. } => {
                    let m = self.hata_metni(&h);
                    self.bildir(m);
                }
                Olay::Yayinlar { sonuc: Ok(liste), .. } => {
                    if matches!(self.liste, Liste::Yukleniyor) && !self.ilk_liste_geldi {
                        self.ilk_liste_geldi = true;
                        tracing::info!("açılış: ilk liste ({} ms)", crate::BASLANGIC.get().map(|b| b.elapsed().as_millis()).unwrap_or(0));
                    }
                    // Artık listede olmayan küçük resimleri ve avatarları bellekten at
                    let mut gecerli: HashSet<String> = liste.iter().filter_map(|y| y.kucuk_resim.clone()).collect();
                    gecerli.extend(liste.iter().filter_map(|y| y.avatar.clone()));
                    gecerli.extend(self.favoriler.iter().filter_map(|f| f.avatar.clone()));
                    gecerli.extend(self.onerilen.iter().filter_map(|y| y.avatar.clone()));
                    gecerli.extend(self.favori_canli.values().filter_map(|y| y.avatar.clone()));
                    gecerli.extend(self.yerel.liste.iter().filter_map(|f| f.avatar.clone()));
                    gecerli.extend(self.yerel_canli.values().flat_map(|y| [y.avatar.clone(), y.kucuk_resim.clone()]).flatten());
                    if let KategoriListesi::Hazir(k) = &self.kategoriler {
                        gecerli.extend(k.iter().filter_map(|k| k.resim.clone()));
                    }
                    if let Some(r) = self.kategori_secili.as_ref().and_then(|k| k.resim.clone()) {
                        gecerli.insert(r);
                    }
                    if let Some(a) = self.secili.as_ref().and_then(|k| k.avatar.clone()) {
                        gecerli.insert(a);
                    }
                    self.resimler.retain(|k, _| gecerli.contains(k));
                    if self.gozat_varsayilan_mi() {
                        self.onerilen = liste.iter().take(24).cloned().collect();
                    }
                    self.liste = Liste::Hazir(liste);
                }
                Olay::Yayinlar { sonuc: Err(h), .. } => self.liste = Liste::Hata(h),
                Olay::Kanal(r) => {
                    self.araniyor = false;
                    match r {
                        Ok(k) => {
                            self.arama.clear();
                            self.yayini_ac(k.into());
                        }
                        Err(h) => {
                            let m = self.hata_metni(&h);
                            self.bildir(m);
                        }
                    }
                }
                Olay::Oturum(o) => {
                    self.giris_bekleniyor = false;
                    self.web_giris_karti = false;
                    // Girişten sonra yapılacak takip yalnızca bu giriş başarılı olursa (iptal/hata → unutulur)
                    let bekleyen = self.bekleyen_takip.take();
                    match o {
                        // Çıkış istendikten sonra gelen açılış, çıkıştan önce başlamış bir yüklemenin sonucudur
                        // (işçi o görevi iptal edip anahtarları sildi): eski hesap geri açılmaz
                        OturumOlayi::Acildi { .. } if self.cikis_suruyor => {
                            tracing::info!("çıkış sürerken gelen oturum açılışı yok sayıldı");
                        }
                        OturumOlayi::Acildi { ad, id, web } => {
                            // Kayıtlı oturum ağ yokken açıldıysa ad gelmez: kayıtlı ad kullanılır
                            let ad = if ad.is_empty() {
                                self.ayarlar.hesaplar.iter().find(|h| h.id == id).map(|h| h.ad.clone()).unwrap_or_else(|| id.to_string())
                            } else {
                                ad
                            };
                            self.oturum_web = web;
                            self.bildir(format!("{}: {ad}", self.m(M::GirisYapildi)));
                            self.oturum_kullanici = Some(ad.clone());
                            // Takip listesi hesaba göre: kimlik alınamadıysa ad kullanılır
                            let hesap = if id > 0 { id.to_string() } else { format!("ad:{ad}") };
                            self.ayarlar.son_hesap = (id > 0).then_some(id);
                            if id > 0 {
                                match self.ayarlar.hesaplar.iter_mut().find(|h| h.id == id) {
                                    Some(h) => h.ad = ad,
                                    None => self.ayarlar.hesaplar.push(crate::config::KayitliHesap { id, ad }),
                                }
                            }
                            self.ayarlari_kaydet_sessiz();
                            self.hesaba_gec(hesap);
                            // Hesaba geçildikten sonra: anahtar kayıtlıysa takip listesi (bu oturumda bir kez)
                            self.web_oturum_durumunu_oku();
                            self.favorileri_yukle();
                            self.takip_cek_otomatik();
                            // Yeni hesabın izlenen kanalla ilişkisi (takip/abonelik) sorulur
                            self.kanal_iliski = None;
                            self.sohbet_kurali_yenile();
                            // Oturumsuzken "Takip Et"e basılıp giriş seçildiyse: aynı kanaldaysak takip edilir
                            // (yardımcı sayfada denetler: zaten takipteyse dokunmaz, takibi bırakmaz)
                            if let Some(s) = bekleyen {
                                if web && self.secili.as_ref().is_some_and(|k| k.slug == s) {
                                    self.kanal_sayfasini_ac(Some(crate::yardimci::TakipEylemi::Takip));
                                }
                            }
                        }
                        OturumOlayi::WebHata(h) => {
                            let m = match h {
                                Hata::Yetki(_) => self.m(M::WebOturumYetki).to_string(),
                                Hata::Engellendi => self.m(M::WebOturumEngel).to_string(),
                                h => self.hata_metni(&h),
                            };
                            self.bildir(m);
                        }
                        OturumOlayi::Iptal => {
                            // Kullanıcı giriş penceresini kapattı: sessizce eski duruma dön
                            if self.oturum_kullanici.is_none() {
                                self.hesaba_gec(String::new());
                            }
                        }
                        OturumOlayi::YardimciHatasi => {
                            self.bildir(self.m(M::GirisYardimciHatasi));
                            if self.oturum_kullanici.is_none() {
                                self.hesaba_gec(String::new());
                            }
                        }
                        OturumOlayi::Kapandi => {
                            // İşçi çıkışı tamamladı (anahtarlar silindi). Bu arada durum değiştiyse yeniden temizlenir.
                            self.cikis_suruyor = false;
                            if self.oturum_kullanici.is_some() || !self.hesap.is_empty() || !self.favoriler.is_empty() {
                                self.hesap_verilerini_sifirla();
                            }
                            self.web_oturum_durumunu_oku();
                            self.favorileri_yukle();
                        }
                        OturumOlayi::Hata(h) => {
                            if self.oturum_kullanici.is_none() {
                                self.hesaba_gec(String::new());
                            }
                            let m = match h {
                                OauthHata::Yetki(_) => M::GirisYetkiHatasi,
                                OauthHata::Port(_) => M::GirisPortHatasi,
                                OauthHata::ZamanAsimi => M::GirisZamanAsimi,
                                OauthHata::Reddedildi(_) => M::GirisReddedildi,
                                OauthHata::Ag(_) => M::HataAg,
                                OauthHata::Sunucu(_) => M::HataSunucu,
                            };
                            self.bildir(self.m(m));
                        }
                    }
                }
                Olay::MesajSonuc(r) => {
                    self.mesaj_gonderiliyor = false;
                    match r {
                        Ok(()) => {
                            self.mesaj.clear();
                            // Yavaş mod: bir sonraki mesaja kadar geri sayım (yayıncı/moderatör muaf)
                            let yetkili = self.kanal_iliski.as_ref().is_some_and(|i| i.yetkili);
                            if let Some(a) = self.sohbet_ayar.as_ref().filter(|a| a.yavas_sn > 0 && !yetkili) {
                                self.yavas_bitis = Some(Instant::now() + Duration::from_secs(a.yavas_sn));
                                ctx.request_repaint_after(Duration::from_millis(500));
                            }
                        }
                        Err(kod) => {
                            // Kick reddetti: kural/ilişki değişmiş olabilir → yeniden sor; sebep mesaj alanında görünür
                            self.sohbet_kurali_yenile();
                            let m = match kod {
                                429 => self.m(M::MesajYavas).to_string(),
                                403 => self.m(M::MesajYetkisiz).to_string(),
                                401 => self.m(M::GirisGerekli).to_string(),
                                k => format!("{} (HTTP {k})", self.m(M::MesajGonderilemedi)),
                            };
                            self.bildir(m);
                        }
                    }
                }
                // Başka hesabın (ya da çıkış öncesinin) canlı durumu: yok sayılır
                Olay::FavoriDurum { hesap, .. } if hesap != self.hesap => {}
                Olay::FavoriDurum { sonuc: Ok(liste), .. } => {
                    self.takip_yukleniyor = false;
                    self.takip_hatasi = None;
                    // Canlı olanların profil resmi resmî yanıtta zaten var: kaydedilir (ayrı istek gerekmez)
                    for y in &liste {
                        if let Some(a) = &y.avatar {
                            let eksik = self.favoriler.iter().any(|f| f.slug == y.slug && f.avatar.is_none());
                            if eksik {
                                let (slug, a) = (y.slug.clone(), a.clone());
                                self.avatar_kaydet(&slug, &a);
                            }
                        }
                    }
                    self.favori_canli = liste.into_iter().map(|y| (y.slug.clone(), y)).collect();
                }
                Olay::Avatar { slug, url } => self.avatar_kaydet(&slug, &url),
                // Eski (yerini yenisi almış) istek yanıtı yok sayılır
                Olay::YerelFavoriDurum { no, .. } if no != self.yerel_istek_no => {}
                Olay::YerelFavoriDurum { sonuc, .. } => self.yerel_durum_geldi(sonuc),
                Olay::FavoriDurum { sonuc: Err(h), .. } => {
                    tracing::warn!("takip listesi durumu alınamadı: {h:?}");
                    self.takip_yukleniyor = false;
                    self.takip_hatasi = Some(self.hata_metni(&h));
                }
                Olay::KanalV2 { slug, sonuc } => {
                    if self.secili.as_ref().map(|k| k.slug.as_str()) != Some(slug.as_str()) || self.sayfa != Sayfa::Izle {
                        continue; // eski bir isteğin yanıtı
                    }
                    match sonuc {
                        Ok(v2) => self.kanal_v2_geldi(ctx, *v2),
                        Err(Hata::Engellendi) => {
                            self.video_durumu = VideoDurumu::Hata(self.m(M::ResmiOlmayanEngel).into());
                        }
                        Err(h) => {
                            // Ağ/sunucu sorunlarında beklemeyi artırarak (en çok 30 sn) denemeye devam et:
                            // bağlantı uzun süre kopsa da geri gelince yayın kendiliğinden açılır
                            if !matches!(h, Hata::Bulunamadi | Hata::Yetki(_) | Hata::KimlikYok) {
                                self.yeniden_dene_planla();
                            } else {
                                self.video_durumu = VideoDurumu::Hata(self.hata_metni(&h));
                            }
                        }
                    }
                }
                Olay::Izleyici { slug, sonuc } => self.izleyici_geldi(slug, sonuc),
                Olay::IzleyiciItme(i) => self.izleyici_itme(i),
                Olay::OnizlemeAdresi { slug, adres } => {
                    // RUSTKICKET_TEST_ONIZLEME=hata: bağlantı hatası benzetimi (kapalı yerel port)
                    let adres = if test_kancasi::onizleme_hata() { adres.map(|_| "http://127.0.0.1:9/yok.m3u8".to_string()) } else { adres };
                    self.onizleme.adres_geldi(slug, adres)
                }
                Olay::Kaliteler { master, liste } => {
                    // YALNIZCA şu anki yayının listesi kabul edilir. Önceden "liste boşsa" her liste kabul ediliyordu: kanal
                    // değişince önceki kanalın geç gelen listesi yeni kanala uygulanıyor, oynatıcı o kanalın bit hızına
                    // kilitlenip "Could not find an initial variant to play" ile açılamıyordu (4–5 Aralık günlükleri).
                    if self.v2.as_ref().and_then(|v| v.playback_url.as_deref()) == Some(master.as_str()) {
                        // Yalnızca-ses varyantı kalite menüsünde gösterilmez; ses modu için ayrı tutulur
                        let (ses, goruntu): (Vec<Varyant>, Vec<Varyant>) = liste.into_iter().partition(|v| v.yalniz_ses());
                        self.ses_varyanti = ses.into_iter().next();
                        self.kaliteler = goruntu;
                        let bant = self.kilit_bant();
                        match &self.video {
                            // Oynatıcı zaten açıksa seçili kaliteyi kilitle (yeniden açmadan)
                            Some(v) => v.kalite_kilitle(bant),
                            // Liste bekleniyordu (liste alınamadıysa da oynatıcı kilitsiz açılır)
                            None if self.video_durumu == VideoDurumu::Hazirlaniyor && self.sayfa == Sayfa::Izle => self.videoyu_baslat(ctx),
                            None => {}
                        }
                    }
                }
                Olay::SohbetKurali { slug, ayarlar, iliski } => {
                    if self.secili.as_ref().is_some_and(|k| k.slug == slug) {
                        if ayarlar.is_some() {
                            self.sohbet_ayar = ayarlar;
                        }
                        self.kanal_iliski = iliski;
                    }
                }
                Olay::KanalSayfasiKapandi { slug, eylem, takipte, basarili } => {
                    use crate::yardimci::TakipEylemi;
                    self.kanal_sayfasi_acik = false;
                    self.takip_islemi = None;
                    // Kick'ten öğrenilen durum: düğme ve sol paneldeki liste hemen ona göre
                    if let Some(t) = takipte {
                        // (İlişki bilinmiyorsa uydurulmaz: aşağıda Kick'e yeniden sorulur)
                        if let Some(i) = self.kanal_iliski.as_mut().filter(|_| self.secili.as_ref().is_some_and(|k| k.slug == slug)) {
                            if i.takip_baslangic.is_some() != t {
                                i.takip_baslangic = t.then(crate::zaman::simdi);
                            }
                        }
                        self.kick_listesini_guncelle(&slug, t);
                    }
                    let mesaj = match (eylem, basarili) {
                        (Some(TakipEylemi::Takip), Some(true)) => Some(M::KickteTakipEdildi),
                        (Some(TakipEylemi::Takip), Some(false)) => Some(M::KickteTakipEdilemedi),
                        (Some(TakipEylemi::Birak), Some(true)) => Some(M::KickteTakipBirakildi),
                        (Some(TakipEylemi::Birak), Some(false)) => Some(M::KickteTakipBirakilamadi),
                        _ => None,
                    };
                    if let Some(m) = mesaj {
                        self.bildir(format!("{}: {slug}", self.m(m)));
                    }
                    if self.secili.as_ref().is_some_and(|k| k.slug == slug) {
                        self.sohbet_kurali_yenile();
                    }
                }
                Olay::Sohbet { oda, olay } => {
                    if self.sohbet_odasi != Some(oda) {
                        continue;
                    }
                    match olay {
                        SohbetOlayi::Durum(d) => self.sohbet_durumu = Some(d),
                        SohbetOlayi::Mesaj(m) => {
                            self.sohbet.push_back(*m);
                            while self.sohbet.len() > SOHBET_SINIRI {
                                self.sohbet.pop_front();
                            }
                        }
                        SohbetOlayi::Silindi(id) => self.sohbet.retain(|m| m.id != id),
                        SohbetOlayi::Temizlendi => self.sohbet.clear(),
                        SohbetOlayi::Ayarlar(a) => self.sohbet_ayar = Some(a),
                        SohbetOlayi::YasakDegisti(ad) => {
                            if self.oturum_kullanici.as_deref().is_some_and(|b| b.eq_ignore_ascii_case(&ad)) {
                                self.sohbet_kurali_yenile();
                            }
                        }
                    }
                }
                Olay::Emote { id, resim } => {
                    if let Some(ResimDurumu::Yukleniyor) = self.emoteler.get(&id) {
                        let durum = match resim {
                            Some(r) => ResimDurumu::Hazir(ctx.load_texture(format!("emote-{id}"), r, egui::TextureOptions::LINEAR)),
                            None => ResimDurumu::Yok(Instant::now()),
                        };
                        self.emoteler.insert(id, durum);
                    }
                }
                Olay::Resim { url, resim } => {
                    if let Some(r) = self.resimler.get_mut(&url) {
                        r.durum = match resim {
                            Some(img) => ResimDurumu::Hazir(ctx.load_texture(&url, img, egui::TextureOptions::LINEAR)),
                            None => ResimDurumu::Yok(Instant::now()),
                        };
                    }
                }
            }
        }
    }

    /// İzle sayfasında sırası gelince izleyici sayısını sor. Pencere küçültülmüşse istek gönderilmez
    /// (ağ trafiği yok); geri açılınca süre dolmuşsa hemen sorulur.
    fn izleyici_yokla(&mut self, ctx: &egui::Context) {
        let Some(k) = self.secili.as_ref().filter(|_| self.sayfa == Sayfa::Izle) else { return };
        let simdi = Instant::now();
        if self.izleyici_zaman.as_ref().is_none_or(|z| z.slug != k.slug) {
            self.izleyici_zaman = Some(crate::kick::izleyici::Zamanlayici::yeni(&k.slug, simdi));
        }
        let Some(z) = self.izleyici_zaman.as_mut() else { return };
        if ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
            return;
        }
        if z.sira_geldi(simdi) {
            if let Some((kayit, sayi)) = z.gonderildi(simdi) {
                self.isci.gonder(Komut::Izleyici { slug: z.slug.clone(), yayin_id: z.yayin_id.clone(), kayit, sayi });
            }
        }
        // egui yalnızca çizimde çalışır: boşta da zamanında uyan (bayatlık göstergesi için en geç 60 sn)
        ctx.request_repaint_after(z.kalan(simdi).max(Duration::from_millis(250)).min(crate::kick::izleyici::ARALIK));
    }

    fn izleyici_geldi(&mut self, slug: String, sonuc: Result<crate::kick::izleyici::CanliDurum, Hata>) {
        let simdi = Instant::now();
        let Some(z) = self.izleyici_zaman.as_mut().filter(|z| z.slug == slug) else { return }; // eski kanalın yanıtı
        let d = match sonuc {
            Ok(d) => d,
            Err(e) => {
                z.basarisiz(simdi);
                tracing::warn!("izleyici sayısı alınamadı ({slug}): {e:?}; {} sn sonra yeniden denenecek", z.kalan(simdi).as_secs());
                return;
            }
        };
        // İtmeler akıyorsa REST değeri (~80 sn eski) ekrana yazılmaz
        let rest_sayi = d.izleyici.filter(|_| d.goster && !z.itme_taze(simdi));
        z.basarili(simdi, &d);
        if test_kancasi::izleyici_gunlugu() {
            tracing::info!(
                "test-izleyici rest slug={slug} sayi={:?} kayit={} yazildi={} onbellek_yasi={:?} sonraki_sn={} simdi_ms={}",
                d.izleyici,
                d.kayit.is_some(),
                rest_sayi.is_some(),
                d.yas,
                z.kalan(simdi).as_secs(),
                unix_ms()
            );
        }
        let Some(k) = self.secili.as_mut().filter(|k| k.slug == slug) else { return };
        if let Some(kayit) = &d.kayit {
            if let Some(y) = kayit {
                if !y.baslik.is_empty() {
                    k.baslik = y.baslik.clone();
                }
                if !y.kategori.is_empty() {
                    k.kategori = y.kategori.clone();
                }
            }
            let canli = kayit.is_some();
            if k.canli && !canli {
                // Yayın bitti
                k.canli = false;
                self.video = None;
                self.video_doku = None;
                self.video_durumu = VideoDurumu::Cevrimdisi;
                self.tiyatro = false;
            } else if !k.canli && canli && self.video_durumu == VideoDurumu::Cevrimdisi {
                // Çevrimdışı kanal yayına başladı: izlemeyi başlat (kanal bilgisi henüz yoldaysa yeniden istenmez)
                self.isci.gonder(Komut::KanalAc { slug: slug.clone() });
            }
        }
        if let Some(n) = rest_sayi {
            self.izleyici_yaz(&slug, n);
        }
    }

    /// Gerçek zamanlı itme (15 sn'de bir): yalnızca izlenen kanalınki ve sıra numarası daha yeniyse
    fn izleyici_itme(&mut self, i: crate::kick::izleyici::Itme) {
        if self.izleyici_canli_kanal != Some(i.kanal_id) {
            return;
        }
        let Some(z) = self.izleyici_zaman.as_mut() else { return };
        if !z.itme_geldi(Instant::now(), i.seq) {
            return;
        }
        let slug = z.slug.clone();
        if test_kancasi::izleyici_gunlugu() {
            tracing::info!("test-izleyici canli slug={slug} sayi={} olculen={:?} alindi_ms={} simdi_ms={}", i.sayi, i.olculen, i.alindi_ms, unix_ms());
        }
        self.izleyici_yaz(&slug, i.sayi);
    }

    /// İzlenen kanalın sayısını yaz; aynı kanal sol panelde / Gözat'ta da görünüyorsa orada da (ek istek yok)
    fn izleyici_yaz(&mut self, slug: &str, n: u64) {
        if let Some(k) = self.secili.as_mut().filter(|k| k.slug == slug && k.canli) {
            k.izleyici = n;
        }
        if let Some(y) = self.favori_canli.get_mut(slug) {
            y.izleyici = n;
        }
        if let Some(y) = self.yerel_canli.get_mut(slug) {
            y.izleyici = n;
        }
        for y in self.onerilen.iter_mut().filter(|y| y.slug == slug) {
            y.izleyici = n;
        }
        if let Liste::Hazir(l) = &mut self.liste {
            for y in l.iter_mut().filter(|y| y.slug == slug) {
                y.izleyici = n;
            }
        }
    }

    /// Ekrandaki izleyici sayısı bayat mı (son başarılı yoklama 3 dakikadan eski / art arda hatalar)
    pub fn izleyici_bayat(&self) -> bool {
        self.izleyici_zaman.as_ref().is_some_and(|z| z.bayat_mi(Instant::now()))
    }

    fn kanal_v2_geldi(&mut self, ctx: &egui::Context, v2: KanalV2) {
        if let (Some(slug), Some(url)) = (self.secili.as_ref().map(|k| k.slug.clone()), v2.avatar.as_deref().and_then(crate::arkaplan::resim_adresi)) {
            self.son_izlenen_avatari(&slug, &url);
        }
        if let Some(k) = &mut self.secili {
            k.canli = v2.canli;
            if k.yayinci_id == 0 {
                k.yayinci_id = v2.yayinci_id;
            }
            // Önceden `max(v2, liste)`: listedeki (dakikalarca eski) daha büyük değer ekranda takılı kalıyor, sayı hiç
            // düşmüyordu. Artık v2 değeri yalnızca Kick'in izleyici ucundan henüz yanıt gelmediyse yazılır.
            let taze_var = self.izleyici_zaman.as_ref().is_some_and(|z| z.slug == k.slug && z.son_deger.is_some());
            // Sayı kanal bilgisinden ÖNCE geldiyse (kanal o an canlı bilinmiyordu) ekrana yazılamamıştır: "0" kalmasın
            if v2.canli && (!taze_var || k.izleyici == 0) {
                k.izleyici = v2.izleyici;
            }
            // Kick'in kendi sayfası gibi gerçek zamanlı izleyici sayısını dinle (15 sn'de bir itme)
            if v2.canli && v2.kanal_id.is_some() && self.izleyici_canli_kanal != v2.kanal_id {
                self.izleyici_canli_kanal = v2.kanal_id;
                self.isci.gonder(Komut::IzleyiciCanli { kanal_id: v2.kanal_id });
            }
            if v2.canli {
                if k.baslik.is_empty() {
                    k.baslik = v2.baslik.clone();
                }
                if k.kategori.is_empty() {
                    k.kategori = v2.kategori.clone();
                }
                k.baslangic = k.baslangic.or(v2.baslangic);
            }
            if k.avatar.is_none() {
                k.avatar = v2.avatar.clone();
            }
        }
        // Favori kaydındaki avatarı güncelle
        if let Some(a) = v2.avatar.as_deref().and_then(crate::arkaplan::resim_adresi) {
            self.avatar_kaydet(&v2.slug, &a);
        }
        // Yerel favoriyse güncel bilgisi (ad, resim, canlı durumu) bu yanıttan alınır
        self.yerel_kanal_bilgisi(&v2);
        let master = v2.playback_url.clone();
        let oda = v2.chatroom_id;
        let canli = v2.canli;
        self.v2 = Some(std::sync::Arc::new(v2));
        if self.sohbet_odasi.is_none() && oda.is_some() {
            if self.ayarlar.sohbet_paneli_acik {
                self.sohbet_odasi = oda;
                self.isci.gonder(Komut::Sohbet { oda });
            } else {
                // Sohbet paneli kapalı: hiç bağlanılmaz (veri çekilmez); panel açılınca bağlanılır
                self.sohbet_askida = true;
            }
        }
        if !canli {
            self.video = None;
            self.video_doku = None;
            self.video_durumu = VideoDurumu::Cevrimdisi;
            // Çevrimdışı kanalda oynatıcı gösterilmez: tiyatro modundan çıkılır
            self.tiyatro = false;
        } else if let Some(m) = master {
            // Çevrimdışı kanal yayına başladı: kalite listesi gelince oynatıcı açılabilsin (yoksa kart açık kalırdı)
            if self.video_durumu == VideoDurumu::Cevrimdisi {
                self.video_durumu = VideoDurumu::Hazirlaniyor;
            }
            if self.kaliteler.is_empty() {
                // Oynatıcı kalite listesi gelince açılır: seçili kalite ilk parçadan itibaren kilitli olur
                // (önce rastgele bir kaliteyle başlayıp sonra geçiş yapmaz)
                self.isci.gonder(Komut::Kaliteler { master: m });
            } else {
                self.videoyu_baslat(ctx);
            }
        } else if self.video.is_none() {
            // Canlı ama yayın adresi henüz yok (yayın yeni başlıyor): sonsuz yükleme yerine biraz sonra yeniden sor
            tracing::warn!("kanal canlı ama yayın adresi gelmedi; yeniden denenecek");
            self.yeniden_dene_planla();
        }
    }

    fn kisayollar(&mut self, ctx: &egui::Context) {
        let yazi_odakta = ctx.egui_wants_keyboard_input();
        let (f11, esc, bosluk, t_tusu) =
            ctx.input(|i| (i.key_pressed(egui::Key::F11), i.key_pressed(egui::Key::Escape), i.key_pressed(egui::Key::Space), i.key_pressed(egui::Key::T)));
        if f11 {
            let yeni = !self.tam_ekran;
            self.tam_ekran_ayarla(ctx, yeni);
        } else if esc && self.kalite_menusu {
            // Esc önce oynatıcının ayar menüsünü kapatır (tam ekrandan çıkmaz)
            self.kalite_menusu = false;
        } else if esc && self.tam_ekran {
            self.tam_ekran_ayarla(ctx, false);
        } else if esc && self.tiyatro && self.sayfa == Sayfa::Izle && !ctx.egui_wants_keyboard_input() {
            // Tiyatroda üst çubuk ve kenar paneli gizli: Esc normal görünüme döndürür
            self.tiyatro = false;
        }
        // Bir düğme klavye odağındaysa Boşluk o düğmeye basar (egui); ayrıca oynat/duraklat tetiklenmez
        let dugme_odakta = ctx.memory(|m| m.focused().is_some());
        if self.sayfa == Sayfa::Izle && !yazi_odakta {
            if bosluk && !dugme_odakta {
                self.oynat_duraklat(ctx);
            }
            if t_tusu {
                self.tiyatro = !self.tiyatro;
            }
        }
    }

    fn alt_cubuk(&mut self, ui: &mut egui::Ui) {
        const SURE: Duration = Duration::from_secs(5);
        let Some((m, zaman)) = &self.durum else { return };
        if zaman.elapsed() >= SURE {
            self.durum = None;
            return;
        }
        ui.ctx().request_repaint_after(SURE - zaman.elapsed());
        let metin = m.clone();
        // Bildirimler sağ altta küçük bir balon olarak gösterilir
        egui::Area::new(egui::Id::unique("bildirim"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-20.0, -20.0))
            .interactable(false)
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(ui::tema::YUZEY_UST())
                    .corner_radius(10.0)
                    .stroke(egui::Stroke::new(1.0, ui::tema::CIZGI()))
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .shadow(egui::epaint::Shadow { offset: [0, 4], blur: 16, spread: 0, color: egui::Color32::from_black_alpha(120) })
                    .show(ui, |ui| {
                        ui.set_max_width(360.0);
                        ui.label(metin);
                    });
            });
    }
}

/// Ortada duran bilgi kartı (ikon + başlık + metin + `icerik`). Arka plan hafifçe kararır: odak kartta olur
/// (tıklamaları engellemez).
fn kart_goster(ctx: &egui::Context, id: &str, genislik: f32, ikon: ui::ikon::Ikon, baslik: &str, metin: &str, icerik: impl FnOnce(&mut egui::Ui)) {
    ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::unique((id, "karartma")))).rect_filled(
        ctx.content_rect(),
        0.0,
        egui::Color32::from_black_alpha(110),
    );
    egui::Area::new(egui::Id::unique(id)).order(egui::Order::Foreground).anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0)).show(ctx, |ui| {
        egui::Frame::new()
            .fill(ui::tema::YUZEY_UST())
            .corner_radius(14.0)
            .stroke(egui::Stroke::new(1.0, ui::tema::CIZGI()))
            .inner_margin(egui::Margin::symmetric(22, 18))
            .shadow(egui::epaint::Shadow { offset: [0, 6], blur: 28, spread: 0, color: egui::Color32::from_black_alpha(140) })
            .show(ui, |ui| {
                ui.set_width(genislik);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
                    ui::ikon::ciz(ui.painter(), r, ikon, ui::tema::VURGU());
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(ui::tema::k(baslik, 15.0).color(ui::tema::METIN())).wrap());
                });
                ui.add_space(8.0);
                ui.add(egui::Label::new(egui::RichText::new(metin).size(13.0).color(ui::tema::SOLUK())).wrap());
                icerik(ui);
            });
    });
}

/// Bilgi kartlarındaki "İptal" düğmesi; basıldıysa true
fn kart_iptal_dugmesi(ui: &mut egui::Ui, metin: &str) -> bool {
    let d = egui::Button::new(ui::tema::y(metin, 13.5).color(ui::tema::METIN()))
        .fill(ui::tema::YUZEY())
        .stroke(egui::Stroke::new(1.0, ui::tema::CIZGI()))
        .corner_radius(8.0)
        .min_size(egui::vec2(84.0, 30.0));
    ui.add(d).clicked()
}

/// Arama kutusuna yazılandan kanal adını çıkar: "kick.com/ad", "@ad" ya da "Ad" yazılabilir (ilk geçerli olan)
fn kanal_adi_ayikla(metin: &str) -> Option<String> {
    let gecerli = |s: &str| !s.is_empty() && s.len() <= 40 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    metin.to_lowercase().split(|c: char| c == ',' || c == ';' || c.is_whitespace()).find_map(|p| {
        let ad = p
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_start_matches("www.")
            .trim_start_matches("kick.com/")
            .trim_start_matches('@')
            .trim_end_matches('/');
        gecerli(ad).then(|| ad.to_string())
    })
}

fn unix_saniye() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// 81712 -> "81.712" (Türkçe) / "81,712" (İngilizce)
pub fn sayi_bicimle(n: u64) -> String {
    let ayrac = crate::localization::aktif_dil().binlik();
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(ayrac);
        }
        out.push(c);
    }
    out
}

impl eframe::App for Uygulama {
    /// eframe bunu her kareden önce, pencere küçültülmüşken/tamamen örtülüyken ise TEK BAŞINA (`ui` olmadan) çağırır.
    /// Görünürken her şey `ui` içinde yürür. Gizliyken gelen olaylar burada tüketilir: yoksa sohbet mesajları ve
    /// resimler kanalda birikiyordu (uzun süre küçültülmüş izlemede bellek şişmesi) ve kopan yayın kendini
    /// onaramıyordu (yeniden bağlanma ancak pencere açılınca başlıyordu).
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.pencere_gizli = ctx.input(|i| i.viewport().visible() == Some(false) || i.viewport().minimized == Some(true));
        if !self.pencere_gizli {
            return;
        }
        if self.onizleme.calisiyor() {
            self.onizleme.durdur(); // kart önizlemesinin sesi küçültülünce sürmesin
        }
        self.olaylari_isle(ctx);
        self.video_isle(ctx);
        self.sohbet_gorunurlugu(ctx);
        self.izleyici_yokla(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.ilk_kare_cizildi {
            self.ilk_kare_cizildi = true;
            tracing::info!("açılış: ilk kare ({} ms)", crate::BASLANGIC.get().map(|b| b.elapsed().as_millis()).unwrap_or(0));
            // Video bileşenini (GStreamer eklenti taraması) arka planda hazırla: ilk yayın açılışı beklemesin
            crate::video::hazirla_arkada();
        }
        if !self.olcek_ekrana_gore && ctx.input(|i| i.viewport().monitor_size.is_some()) {
            self.olcek_ekrana_gore = true;
            olcek_uygula(&ctx, self.ayarlar.arayuz_boyutu);
        }
        let perf_bas = test_kancasi::perf_acik().then(Instant::now);
        self.olaylari_isle(&ctx);
        self.test_kanali_ac();
        self.sohbet_kurali_odak(&ctx);
        self.video_isle(&ctx);
        self.onizleme.kareleri_al(&ctx);
        self.sohbet_gorunurlugu(&ctx);
        self.kisayollar(&ctx);

        // İzlenen kanalın izleyici sayısı (Kick'in ucu, önbellek süresine göre ~60 sn) ve 2 dk'da bir başlık/canlı
        // durumu. Önceden 90 sn'de bir ~10 KB'lık tam kanal yanıtı isteniyor, hata olursa 90 sn daha bekleniyordu.
        self.izleyici_yokla(&ctx);
        // Favorilerin canlı durumunu 2 dakikada bir yenile
        if self.favori_kontrol.is_none_or(|z| z.elapsed() > Duration::from_secs(120)) && !self.favoriler.is_empty() {
            self.favori_durumu_iste();
        }
        // Takip Edilenler açıkken boşta da 2 dakikalık yenileme gerçekleşsin (egui yalnızca çizimde çalışır)
        if self.sayfa == Sayfa::Takip {
            ctx.request_repaint_after(Duration::from_secs(121));
        }

        self.guncelleme_yonet(&ctx);
        self.alt_cubuk(ui);
        if !self.tam_ekran {
            ui::baslik_cubugu::goster(self, ui);
        }
        let sade = self.tam_ekran || (self.tiyatro && self.sayfa == Sayfa::Izle);
        if !sade {
            ui::ust_bar::goster(self, ui);
            ui::sidebar::goster(self, ui);
        }
        if self.sayfa == Sayfa::Izle && self.ayarlar.sohbet_paneli_acik && !self.tam_ekran {
            ui::chat::goster(self, ui);
        }
        match self.sayfa {
            Sayfa::Kesfet if !self.tam_ekran => ui::kesfet::goster(self, ui),
            Sayfa::Takip if !self.tam_ekran => ui::kesfet::takip_goster(self, ui),
            _ => ui::player::goster(self, ui),
        }
        ui::baslik_cubugu::kenarlar(self, ui);
        ui::settings::goster(self, &ctx);
        self.web_giris_karti_goster(&ctx);
        self.takip_giris_karti_goster(&ctx);
        self.guncelleme_karti_goster(&ctx);
        self.onizleme_yonet(&ctx);
        self.resimleri_buda();
        if let Some(b) = perf_bas {
            test_kancasi::kare_bitti(b.elapsed());
        }
    }
}

impl Uygulama {
    /// Kart önizlemesi: yalnızca Gözat açıkken, ana oynatıcı yokken ve üstte ayarlar/giriş kartı yokken
    fn onizleme_yonet(&mut self, ctx: &egui::Context) {
        let mut izin =
            self.sayfa.liste_sayfasi() && !self.tam_ekran && self.video.is_none() && !self.ayarlar_acik && !self.web_giris_karti && !self.takip_giris_karti;
        if let Some(h) = test_kancasi::onizleme_senaryosu(&self.liste, &self.onizleme) {
            ctx.request_repaint_after(Duration::from_millis(30));
            izin = izin && h.is_some();
            if let Some((slug, px)) = h {
                self.onizleme.kart_ustunde(&slug, px);
            }
        }
        let sessiz = self.ayarlar.sessiz || test_kancasi::perf_acik();
        self.onizleme.guncelle(ctx, &self.isci, izin, self.ayarlar.ses, sessiz);
    }

    /// Test kancası RUSTKICKET_TEST_KANAL=<kanal adı> | "ilk": açılışta o kanalı (ya da Gözat listesinin ilkini) bir kez aç
    fn test_kanali_ac(&mut self) {
        let Some(hedef) = test_kancasi::kanal() else { return };
        let k = if hedef == "ilk" {
            match &self.liste {
                Liste::Hazir(l) if !l.is_empty() => SeciliKanal::from(&l[0]),
                _ => return,
            }
        } else {
            SeciliKanal { slug: hedef, ..Default::default() }
        };
        test_kancasi::kanal_acildi();
        self.yayini_ac(k);
        // RUSTKICKET_TEST_TIYATRO=1: kanal tiyatro modunda açılır (yerleşim denemesi için)
        if std::env::var("RUSTKICKET_TEST_TIYATRO").is_ok_and(|v| v == "1") {
            self.tiyatro = true;
        }
    }
}

/// Duvar saati (ms) — yalnızca ölçüm günlüğü için
fn unix_ms() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
}

/// Yalnızca ölçüm/test için ortam değişkeni kancaları (bir kez okunur; her karede ortam sorgusu yapılmaz)
pub mod test_kancasi {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::OnceLock;
    use std::time::{Duration, Instant};

    fn deger(ad: &'static str, hucre: &'static OnceLock<Option<String>>) -> Option<&'static str> {
        hucre.get_or_init(|| std::env::var(ad).ok().filter(|v| !v.is_empty())).as_deref()
    }

    static KANAL: OnceLock<Option<String>> = OnceLock::new();
    static KANAL_ACILDI: AtomicBool = AtomicBool::new(false);
    pub fn kanal() -> Option<String> {
        if KANAL_ACILDI.load(Ordering::Relaxed) {
            return None;
        }
        deger("RUSTKICKET_TEST_KANAL", &KANAL).map(str::to_string)
    }
    pub fn kanal_acildi() {
        KANAL_ACILDI.store(true, Ordering::Relaxed);
    }

    static KONUM: OnceLock<Option<String>> = OnceLock::new();
    pub fn konum_acik() -> bool {
        deger("RUSTKICKET_TEST_KONUM", &KONUM).is_some()
    }

    static ONIZLEME: OnceLock<Option<String>> = OnceLock::new();
    static ONIZLEME_BAS: std::sync::Mutex<Option<(Instant, u64, usize)>> = std::sync::Mutex::new(None);

    /// RUSTKICKET_TEST_ONIZLEME=1: fareyi taklit eden önizleme senaryosu (Gözat listesi gelince başlar, ~40 sn).
    /// None = kanca kapalı/bitti; Some(None) = "fare hiçbir kartta değil"; Some(Some(kart)) = fare o kartta.
    /// 0–3 sn: 8 kart arasında 70 ms'de bir geçiş (hızlı gezinme: hat açılmamalı) · 3–11: 1. kartta dur ·
    /// 11–14: hiçbiri · 14–22: 2. kart · 22–24: 150 ms'de bir geçiş · 24–32: 3. kart · 32–40: hiçbiri (temizlik).
    /// Saniyede bir "test-onizleme" satırı: hedef, çalışan önizleme, yaşayan GStreamer hattı sayısı (en çok).
    pub fn onizleme_senaryosu(liste: &super::Liste, o: &crate::onizleme::Onizleme) -> Option<Option<(String, u32)>> {
        deger("RUSTKICKET_TEST_ONIZLEME", &ONIZLEME)?;
        let super::Liste::Hazir(l) = liste else { return Some(None) };
        if l.len() < 8 {
            return Some(None);
        }
        let mut bas = ONIZLEME_BAS.lock().unwrap_or_else(|e| e.into_inner());
        let (t0, son_sn, en_cok) = bas.get_or_insert_with(|| (Instant::now(), u64::MAX, 0));
        let t = t0.elapsed().as_secs_f64();
        if t > 41.0 {
            return None;
        }
        let kart = |i: usize| Some((l[i].slug.clone(), 448u32));
        // =sabit: 1. kartta 38 sn dur (uzun süreli veri/bellek ölçümü)
        let sabit = deger("RUSTKICKET_TEST_ONIZLEME", &ONIZLEME) == Some("sabit");
        let hedef = match t {
            t if sabit && t < 38.0 => kart(0),
            _ if sabit => None,
            t if t < 3.0 => kart((t / 0.07) as usize % 8),
            t if t < 11.0 => kart(0),
            t if t < 14.0 => None,
            t if t < 22.0 => kart(1),
            t if t < 24.0 => kart(2 + (t / 0.15) as usize % 5),
            t if t < 32.0 => kart(2),
            _ => None,
        };
        let hat = crate::video::canli_hat_sayisi();
        *en_cok = (*en_cok).max(hat);
        if t as u64 != *son_sn {
            *son_sn = t as u64;
            tracing::info!(
                "test-onizleme t={:>2} hedef={} calisan={} canli_hat={} en_cok={}",
                t as u64,
                hedef.as_ref().map(|h| h.0.as_str()).unwrap_or("-"),
                o.calisiyor(),
                hat,
                en_cok
            );
        }
        Some(hedef)
    }

    pub fn onizleme_hata() -> bool {
        deger("RUSTKICKET_TEST_ONIZLEME", &ONIZLEME) == Some("hata")
    }

    /// RUSTKICKET_TEST_IZLEYICI=1: her izleyici sayısı güncellemesi günlüğe (kaynak, değer, gecikme) — ölçüm için
    static IZLEYICI: OnceLock<Option<String>> = OnceLock::new();
    pub fn izleyici_gunlugu() -> bool {
        deger("RUSTKICKET_TEST_IZLEYICI", &IZLEYICI).is_some()
    }

    static PERF: OnceLock<Option<String>> = OnceLock::new();
    pub fn perf_acik() -> bool {
        deger("RUSTKICKET_TEST_PERF", &PERF).is_some()
    }

    static KARE: AtomicU64 = AtomicU64::new(0);
    static KARE_US: AtomicU64 = AtomicU64::new(0);
    static EN_UZUN_US: AtomicU64 = AtomicU64::new(0);
    static VIDEO_KARE: AtomicU64 = AtomicU64::new(0);
    static SON: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);

    static URETILEN: AtomicU64 = AtomicU64::new(0);
    /// Oynatıcı bir kare üretti (GStreamer iş parçacığı)
    #[cfg(feature = "video")]
    pub fn uretilen_kare() {
        if perf_acik() {
            URETILEN.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Videodan arayüze bir kare yüklendi (yalnızca RUSTKICKET_TEST_PERF açıkken sayılır)
    pub fn video_karesi() {
        if perf_acik() {
            VIDEO_KARE.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Bir arayüz karesi bitti: 10 sn'de bir "perf:" satırı (kare sayısı, ortalama/en uzun kare süresi, video karesi)
    pub fn kare_bitti(sure: Duration) {
        let us = sure.as_micros() as u64;
        KARE.fetch_add(1, Ordering::Relaxed);
        KARE_US.fetch_add(us, Ordering::Relaxed);
        EN_UZUN_US.fetch_max(us, Ordering::Relaxed);
        let mut son = SON.lock().unwrap_or_else(|e| e.into_inner());
        let bas = *son.get_or_insert_with(Instant::now);
        let gecen = bas.elapsed();
        if gecen >= Duration::from_secs(10) {
            *son = Some(Instant::now());
            let n = KARE.swap(0, Ordering::Relaxed).max(1);
            let toplam = KARE_US.swap(0, Ordering::Relaxed);
            let en = EN_UZUN_US.swap(0, Ordering::Relaxed);
            let v = VIDEO_KARE.swap(0, Ordering::Relaxed);
            let u = URETILEN.swap(0, Ordering::Relaxed);
            tracing::info!(
                "perf: arayüz {:.1} kare/sn, ortalama {:.2} ms, en uzun {:.1} ms, video {:.1} kare/sn (üretilen {:.1})",
                n as f64 / gecen.as_secs_f64(),
                toplam as f64 / n as f64 / 1000.0,
                en as f64 / 1000.0,
                v as f64 / gecen.as_secs_f64(),
                u as f64 / gecen.as_secs_f64()
            );
        }
    }
}

/// Oynayan yayında bu kadar süre hiç kare gelmezse yayın donmuş sayılır
const DONMA_SURESI: Duration = Duration::from_secs(30);
/// Yeni açılan oynatıcının ilk kareyi getirmesi en çok bu kadar beklenir
const ACILIS_SURESI: Duration = Duration::from_secs(45);

/// Takılmalarla birikmiş gecikme bu süreyi aşınca canlıya yeniden bağlanılır
const CANLIYA_YETIS_ESIGI: Duration = Duration::from_secs(6);

/// Gösterilen %100'ün gerçek yakınlaştırması: yeni standart boyut eski %140'tır
pub const OLCEK_TABANI: f32 = 1.4;
/// Gösterilen boyut aralığı (standarda göre): %70 – %130
pub const OLCEK_EN_AZ: f32 = 0.7;
pub const OLCEK_EN_COK: f32 = 1.3;

/// Gösterilen boyutu aralığa ve %5 adımlara oturt
pub fn olcek_sinirla(olcek: f32) -> f32 {
    if !olcek.is_finite() {
        return 1.0;
    }
    ((olcek.clamp(OLCEK_EN_AZ, OLCEK_EN_COK) * 20.0).round() / 20.0).clamp(OLCEK_EN_AZ, OLCEK_EN_COK)
}

/// Ekranın kaldırabileceği en büyük gerçek yakınlaştırma: arayüz en az 1000×640 noktaya sığmalı
/// (en dar test edilen düzen 960×600). Ekran bilgisi yoksa sınır yok.
fn ekran_siniri(ctx: &egui::Context) -> f32 {
    let zoom = ctx.zoom_factor();
    match ctx.input(|i| i.viewport().monitor_size) {
        // monitor_size yakınlaştırma uygulanmış noktalarda gelir; yakınlaştırmasız boyuta çevrilir
        Some(m) if m.x > 0.0 && m.y > 0.0 => ((m.x * zoom) / 1000.0).min((m.y * zoom) / 640.0).max(1.0),
        _ => f32::MAX,
    }
}

/// Ölçeği uygula: egui'nin yakınlaştırma çarpanı tüm arayüzü (yazı, ikon, boşluk, panel) orantılı
/// büyütür. En küçük pencere boyutu mantıksal 960×600 noktada kalır (fiziksel olarak ölçekle büyür):
/// böylece hiçbir ölçekte yerleşim, test edilen en dar düzenden daha dar olmaz.
pub fn olcek_uygula(ctx: &egui::Context, olcek: f32) {
    let gercek = (olcek_sinirla(olcek) * OLCEK_TABANI).min(ekran_siniri(ctx));
    if (ctx.zoom_factor() - gercek).abs() > 0.001 {
        ctx.set_zoom_factor(gercek);
    }
    // Ekran küçükse en küçük boyut ekrandan büyük olmasın
    let ekran = ctx.input(|i| i.viewport().monitor_size).map(|m| m * ctx.zoom_factor() / gercek).unwrap_or(egui::vec2(f32::MAX, f32::MAX));
    let en_kucuk = egui::vec2(960.0, 600.0).min(ekran * 0.95);
    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(en_kucuk));
}

#[cfg(test)]
mod testler {
    use super::{kanal_adi_ayikla, olcek_sinirla};

    #[test]
    fn kanal_adi() {
        let ad = |m: &str| kanal_adi_ayikla(m);
        assert_eq!(ad("eray").as_deref(), Some("eray"));
        assert_eq!(ad("  @Jahrein ").as_deref(), Some("jahrein"));
        assert_eq!(ad("HTTPS://WWW.Kick.com/XQC/").as_deref(), Some("xqc"));
        assert_eq!(ad("https://kick.com/adinross").as_deref(), Some("adinross"));
        // İlk geçerli ad alınır; geçersiz karakterli ad sunucuya gönderilmez
        assert_eq!(ad("y! eray").as_deref(), Some("eray"));
        assert_eq!(ad("şğü"), None);
        assert_eq!(ad("  "), None);
    }

    #[test]
    fn olcek_siniri() {
        assert_eq!(olcek_sinirla(1.23), 1.25);
        assert_eq!(olcek_sinirla(0.5), 0.7);
        assert_eq!(olcek_sinirla(9.0), 1.3);
        assert_eq!(olcek_sinirla(f32::NAN), 1.0);
    }

    #[test]
    fn sayi_bicimi() {
        assert_eq!(super::sayi_bicimle(0), "0");
        assert_eq!(super::sayi_bicimle(81712), "81.712");
        assert_eq!(super::sayi_bicimle(1234567), "1.234.567");
    }
}
