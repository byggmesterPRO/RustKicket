//! Arka plan işçisi: ağ istekleri, sohbet bağlantısı ve resim çözme UI thread'inden ayrı yürür.
//! Arayüz hiçbir zaman ağ beklerken donmaz.

use crate::kick::hls::Varyant;
use crate::kick::kimlik;
use crate::kick::oauth::{self, OauthHata, Oturum};
use crate::kick::resmi::{Hata, Istemci, Kanal, Yayin};
use crate::kick::resmi_olmayan::{self, KanalV2};
use crate::kick::sohbet::{self, SohbetOlayi};
use crate::kick::sohbet_kurali;
use crate::kick::web_oturum;
use eframe::egui;
use std::sync::mpsc;

pub enum Komut {
    Kimlik {
        client_id: String,
        secret: Option<String>,
    },
    /// Gözat listesi; `no` eski yanıtları ayırt etmek için
    Yayinlar {
        sorgu: crate::kick::resmi::YayinSorgusu,
        no: u64,
    },
    /// Sol paneldeki önerilen kanallar (tüm dillerde en çok izlenen)
    Onerilen,
    /// Kategoriler sekmesinin bir sayfası (1'den) ya da arama sonucu
    Kategoriler {
        sayfa: u32,
        arama: String,
        no: u64,
    },
    /// Kategori sayfasının başlığı için takipçi, etiketler, güncel izleyici
    KategoriAyrintisi(crate::kick::resmi::KategoriOzet),
    /// Takip listesine toplu ekleme: kanal adlarını çözümle. `hesap`: isteği yapan hesap (yanıt geldiğinde başka
    /// hesaba geçilmiş ya da çıkış yapılmışsa sonuç yok sayılır)
    KanallariBul {
        hesap: String,
        sluglar: Vec<String>,
    },
    KanalBul {
        slug: String,
    },
    Resim {
        url: String,
        tur: ResimTuru,
    },
    FavoriDurum {
        hesap: String,
        kanallar: Vec<(u64, String)>,
    },
    /// Yerel favorilerin (girişsiz) güncel durumu, TEK toplu sorguyla (yalnızca açılışta ve elle yenilemede).
    /// `kanallar`: (kullanıcı kimliği, kayıtlı ad, profil resmi/adı eksik mi). `no`: eski yanıtları ayırt etmek için
    YerelFavoriDurum {
        no: u64,
        kanallar: Vec<(u64, String, bool)>,
    },
    /// Resmî olmayan: yayın adresi + sohbet odası
    KanalAc {
        slug: String,
    },
    /// REST: izlenen yayının izleyici sayısı (`sayi`) ve/veya yayın kaydı (`kayit`: başlık/kategori/canlı durumu)
    Izleyici {
        slug: String,
        yayin_id: Option<String>,
        kayit: bool,
        sayi: bool,
    },
    /// Gerçek zamanlı izleyici sayısı: Some(kanal) = `viewer-count.{kanal}` dinle (öncekini kapatır), None = kapat
    IzleyiciCanli {
        kanal_id: Option<u64>,
    },
    /// Gözat kartı önizlemesi için yalnızca yayın adresi (sohbet, kalite listesi, kanal sayfası durumu yok)
    OnizlemeAdresi {
        slug: String,
    },
    Kaliteler {
        master: String,
    },
    /// Some(oda): sohbete bağlan (öncekini kapatır), None: sohbeti kapat
    Sohbet {
        oda: Option<u64>,
    },
    Emote {
        id: u64,
    },
    /// Tarayıcıda Kick ile giriş
    Giris,
    /// Kayıtlı yenileme token'ı ile oturumu sessizce aç (hesap: hangi kayıtlı hesap; hesap değiştirme de budur)
    OturumYukle {
        hesap: Option<u64>,
    },
    /// Açık hesaptan çık: o hesabın kayıtlı token'ı/oturum anahtarı silinir, Kick'te iptal edilir ve giriş
    /// yardımcısının (WebView) Kick çerezleri temizlenir. `hesap`: arayüzün bildiği açık hesap (işçide oturum
    /// henüz açılmamışsa — ör. yükleme sürerken çıkış — anahtarlar yine de silinsin diye)
    Cikis {
        hesap: Option<u64>,
    },
    /// RESMÎ OLMAYAN, isteğe bağlı: hesabın kayıtlı web oturum anahtarıyla takip listesini al
    /// (anahtar komutta taşınmaz; işçi Kimlik Bilgisi Yöneticisi'nden okur)
    TakipCek {
        hesap: String,
    },
    /// Profil resmi bilinmeyen takip edilen kanalların resim adreslerini bul (sırayla, yavaşça)
    Avatarlar {
        sluglar: Vec<String>,
    },
    /// KICK HESABIYLA GİRİŞ (resmî olmayan): ayrı WebView süreciyle Kick'in giriş sayfasını aç, oturum
    /// anahtarını al, sahibinin kimliğiyle kaydet ve oturumu aç
    /// `cerezleri_temizle`: bu bilgisayarda kayıtlı hesap yok → önce yardımcının eski Kick çerezleri silinir (eski
    /// sürümde çıkış yapılmışsa WebView'de kalan oturum, yeni girişte sorulmadan eski hesabı açmasın)
    WebGirisBaslat {
        cerezleri_temizle: bool,
    },
    /// Kayıtlı web oturumunu aç (açılışta / hesap değiştirirken)
    WebOturumYukle {
        id: u64,
    },
    /// `oda`: sohbet odası (web oturumuyla gönderim için), `yayinci_id`: resmî API ile gönderim için
    MesajGonder {
        yayinci_id: u64,
        oda: Option<u64>,
        metin: String,
    },
    /// Kanalın sohbet ayarları + (Kick hesabıyla girildiyse) kullanıcının kanalla ilişkisi
    SohbetKurali {
        slug: String,
    },
    /// Kick'in kanal sayfasını güvenli pencerede aç (takip/abone Kick'in kendi düğmeleriyle)
    /// `eylem`: Kick'in kendi takip düğmesine basılarak takip et / takibi bırak (None = yalnızca sayfa)
    KanalSayfasi {
        slug: String,
        eylem: Option<crate::yardimci::TakipEylemi>,
    },
}

#[derive(Debug, Clone)]
pub enum OturumOlayi {
    /// `web`: oturum Kick hesabıyla (oturum anahtarı) açıldı; değilse geliştirici uygulamasıyla (OAuth)
    Acildi {
        ad: String,
        id: u64,
        web: bool,
    },
    Kapandi,
    Hata(OauthHata),
    /// Kick hesabıyla giriş başarısız (anahtar geçersiz, engellendi, ağ…)
    WebHata(Hata),
    /// Giriş penceresi kullanıcı tarafından kapatıldı (sessizce iptal)
    Iptal,
    /// Giriş yardımcısı (WebView süreci) çalıştırılamadı
    YardimciHatasi,
}

pub enum Olay {
    /// `iliski`: None = bilinmiyor (giriş yok, geliştirici uygulamasıyla giriş ya da istek başarısız)
    SohbetKurali {
        slug: String,
        ayarlar: Option<crate::kick::sohbet_kurali::SohbetAyarlari>,
        iliski: Option<crate::kick::sohbet_kurali::KanalIliskisi>,
    },
    /// Kanal sayfası kapandı. `takipte`: pencere kapandıktan sonra Kick'e sorulan takip durumu (None = bilinmiyor).
    /// `basarili`: istenen `eylem` gerçekleşti mi (None = eylem yoktu ya da sonuç bilinmiyor).
    KanalSayfasiKapandi {
        slug: String,
        eylem: Option<crate::yardimci::TakipEylemi>,
        takipte: Option<bool>,
        basarili: Option<bool>,
    },
    TakipCekildi {
        hesap: String,
        sonuc: Result<Vec<crate::kick::resmi_olmayan::TakipKanali>, Hata>,
    },
    /// Bir kanalın profil resmi adresi bulundu
    Avatar {
        slug: String,
        url: String,
    },
    Yayinlar {
        no: u64,
        sonuc: Result<Vec<Yayin>, Hata>,
    },
    Onerilen(Vec<Yayin>),
    Kategoriler {
        no: u64,
        sayfa: u32,
        sonuc: Result<crate::kick::resmi::KategoriSayfasi, Hata>,
    },
    KategoriAyrintisi(Result<crate::kick::resmi::KategoriOzet, Hata>),
    KanallarBulundu {
        hesap: String,
        sonuc: Result<Vec<crate::kick::resmi::Kanal>, Hata>,
    },
    Kanal(Result<Kanal, Hata>),
    Resim {
        url: String,
        resim: Option<egui::ColorImage>,
    },
    FavoriDurum {
        hesap: String,
        sonuc: Result<Vec<Yayin>, Hata>,
    },
    YerelFavoriDurum {
        no: u64,
        sonuc: Result<Vec<crate::kick::resmi::KanalDurumu>, Hata>,
    },
    /// Kanal yanıtı kutuda: en büyük olay (~400 bayt) olduğu için kutusuz her olay (sohbet, resim…) o kadar yer kaplıyordu
    KanalV2 {
        slug: String,
        sonuc: Result<Box<KanalV2>, Hata>,
    },
    Izleyici {
        slug: String,
        sonuc: Result<crate::kick::izleyici::CanliDurum, Hata>,
    },
    IzleyiciItme(crate::kick::izleyici::Itme),
    /// Önizleme adresi: None = kanal canlı değil, engellendi ya da ağ hatası (önizleme bir süre denenmez)
    OnizlemeAdresi {
        slug: String,
        adres: Option<String>,
    },
    Kaliteler {
        master: String,
        liste: Vec<Varyant>,
    },
    Sohbet {
        oda: u64,
        olay: SohbetOlayi,
    },
    Emote {
        id: u64,
        resim: Option<egui::ColorImage>,
    },
    Oturum(OturumOlayi),
    MesajSonuc(Result<(), u16>),
}

/// Ağ işçisinin tokio çalışma ortamı: HLS aracısı gibi başka bileşenler kendi iş parçacığı/ortamını kurmak yerine
/// buraya görev ekler (paylaşılan HTTP bağlantı havuzu bu ortamda yaşar)
static CALISMA_ORTAMI: std::sync::OnceLock<tokio::runtime::Handle> = std::sync::OnceLock::new();

pub fn calisma_ortami() -> Option<tokio::runtime::Handle> {
    CALISMA_ORTAMI.get().cloned()
}

/// Arka plandan arayüzü uyandır. Gecikmesiz `request_repaint` egui'de İKİ kare çizdirir ("yerleşsin diye");
/// küçük bir gecikme tek kare çizdirir ve sık gelen olayları (sohbet mesajı, resim) aynı karede birleştirir.
pub fn uyandir(ctx: &egui::Context) {
    ctx.request_repaint_after(std::time::Duration::from_millis(15));
}

/// Sohbet mesajları için: patlamalı akışta (saniyede onlarca mesaj) arayüz en çok ~25 kare/sn çizilir
fn sohbet_uyandir(ctx: &egui::Context) {
    ctx.request_repaint_after(std::time::Duration::from_millis(40));
}

pub struct Isci {
    gonder: tokio::sync::mpsc::UnboundedSender<Komut>,
    pub al: mpsc::Receiver<Olay>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResimTuru {
    /// Küçük resim: tam olarak 320x180'e kırp
    Kart,
    /// Profil resmi: 64x64 kare
    Avatar,
    /// Kategori kapağı: 3:4 dikey (180x240)
    Kapak,
    /// Emote: yükseklik 28, en fazla 84 genişlik
    Emote,
    /// Sohbet rozeti (kanal abone rozeti, seviye, kozmetik): en fazla 36x36 (ekranda 16 px; yüksek DPI için iki kat).
    /// Diske YAZILMAZ: yalnızca bellekte, izlenen sohbet süresince; çizilmeyince bellekten atılır.
    Rozet,
}

impl Isci {
    pub fn baslat(ctx: egui::Context, client_id: String, secret: Option<String>) -> Isci {
        let (gonder, mut komutlar) = tokio::sync::mpsc::unbounded_channel::<Komut>();
        let (olay_gonder, al) = mpsc::channel::<Olay>();
        std::thread::Builder::new()
            .name("rustkicket-ag".into())
            .spawn(move || {
                let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("tokio başlatılamadı");
                let _ = CALISMA_ORTAMI.set(rt.handle().clone());
                rt.block_on(async move {
                    let mut kimlik_bilgisi = (client_id.clone(), secret.clone().unwrap_or_default());
                    // Tek HTTP istemcisi (bağlantı havuzu paylaşılır)
                    let http = crate::kick::resmi::http_istemcisi();
                    let mut istemci = Istemci::new(http.clone(), client_id, secret.unwrap_or_default());
                    // Ağ istekleri ayrı görevlerde yürür: yavaş bir istek (ör. kategoriler) kanal açmayı bekletmez
                    macro_rules! arkada {
                        ($govde:expr) => {{
                            let og = olay_gonder.clone();
                            let c = ctx.clone();
                            tokio::spawn(async move {
                                let o: Option<Olay> = $govde.await;
                                if let Some(o) = o {
                                    let _ = og.send(o);
                                    uyandir(&c);
                                }
                            });
                        }};
                    }
                    let oturum: std::sync::Arc<tokio::sync::Mutex<Option<Oturum>>> = Default::default();
                    // Kick hesabıyla açılmış oturum: (kullanıcı kimliği, anahtar). Yalnızca bellekte.
                    let web_oturum: std::sync::Arc<tokio::sync::Mutex<Option<(u64, String)>>> = Default::default();
                    let sinir = std::sync::Arc::new(tokio::sync::Semaphore::new(6));
                    let mut sohbet_gorevi: Option<tokio::task::JoinHandle<()>> = None;
                    // Gerçek zamanlı izleyici sayısı (izlenen kanal başına tek bağlantı; kanal değişince/izleme bitince kapanır)
                    let mut izleyici_gorevi: Option<tokio::task::JoinHandle<()>> = None;
                    // Yeni giriş denemesi eskisini iptal eder (port serbest kalır, ikinci deneme hata vermez)
                    let mut giris_gorevi: Option<tokio::task::JoinHandle<()>> = None;
                    // Giriş yardımcısı (WebView) sırası: çıkışta Kick çerezleri temizlenirken yeni bir giriş ya da kanal
                    // sayfası penceresi açılmaz (temizlik bitene kadar bekler; yoksa eski hesabın çerezi yeni pencereye kalırdı)
                    let yardimci_sirasi: std::sync::Arc<tokio::sync::Mutex<()>> = Default::default();
                    while let Some(k) = komutlar.recv().await {
                        let gonder = |o: Olay| {
                            let _ = olay_gonder.send(o);
                            uyandir(&ctx);
                        };
                        match k {
                            Komut::Kimlik { client_id, secret } => {
                                let s = secret.unwrap_or_default();
                                kimlik_bilgisi = (client_id.clone(), s.clone());
                                if !istemci.ayni_kimlik_mi(&client_id, &s) {
                                    istemci = Istemci::new(http.clone(), client_id, s);
                                }
                            }
                            Komut::Yayinlar { sorgu, no } => {
                                let ist = istemci.clone();
                                arkada!(async move {
                                    let r = ist.canli_yayinlar(&sorgu).await;
                                    if let Err(e) = &r {
                                        tracing::warn!("canlı yayın listesi alınamadı: {e:?}");
                                    }
                                    Some(Olay::Yayinlar { no, sonuc: r })
                                });
                            }
                            Komut::Onerilen => {
                                let ist = istemci.clone();
                                arkada!(async move {
                                    let s = crate::kick::resmi::YayinSorgusu::default();
                                    ist.canli_yayinlar(&s).await.ok().map(|mut l| {
                                        l.truncate(24);
                                        Olay::Onerilen(l)
                                    })
                                });
                            }
                            Komut::Kategoriler { sayfa, arama, no } => {
                                let ist = istemci.clone();
                                arkada!(async move {
                                    let r = ist.kategoriler(sayfa, &arama).await;
                                    if let Err(e) = &r {
                                        tracing::warn!("kategoriler alınamadı (sayfa {sayfa}): {e:?}");
                                    }
                                    Some(Olay::Kategoriler { no, sayfa, sonuc: r })
                                });
                            }
                            Komut::KategoriAyrintisi(k) => {
                                let ist = istemci.clone();
                                arkada!(async move {
                                    let r = ist.kategori_ayrintisi(&k).await;
                                    if let Err(e) = &r {
                                        tracing::info!("kategori ayrıntısı alınamadı: {e:?}");
                                    }
                                    Some(Olay::KategoriAyrintisi(r))
                                });
                            }
                            Komut::KanallariBul { hesap, sluglar } => {
                                let istemci = istemci.clone();
                                arkada!(async move {
                                    // Kick en fazla 50 adı bir istekte çözümler
                                    let mut hepsi = Vec::new();
                                    let mut hata = None;
                                    for parca in sluglar.chunks(50) {
                                        match istemci.kanallar(parca).await {
                                            Ok(k) => hepsi.extend(k),
                                            Err(e) => {
                                                hata = Some(e);
                                                break;
                                            }
                                        }
                                    }
                                    tracing::info!("Kick takip listesi çözümlendi: {} ad istendi, {} kanal bulundu", sluglar.len(), hepsi.len());
                                    // Liste Kick'teki takiplerle EŞİTLENİR (olmayanlar silinir): eksik sonuçla silme yapılmasın
                                    Some(Olay::KanallarBulundu {
                                        hesap,
                                        sonuc: match hata {
                                            Some(e) => Err(e),
                                            None => Ok(hepsi),
                                        },
                                    })
                                });
                            }
                            Komut::TakipCek { hesap } => {
                                let web = http.clone();
                                arkada!(async move {
                                    let sonuc = match kimlik::web_oturum_oku(&hesap) {
                                        Some(a) => resmi_olmayan::takip_edilenler(&web, &a).await,
                                        None => Err(Hata::Yetki(401)),
                                    };
                                    Some(Olay::TakipCekildi { hesap, sonuc })
                                });
                            }
                            Komut::Avatarlar { sluglar } => {
                                let (web, og, c) = (http.clone(), olay_gonder.clone(), ctx.clone());
                                tokio::spawn(async move {
                                    // Aynı anda en fazla 3 istek; uzun listede Kick'i yormamak için aralıklı
                                    let sinir = std::sync::Arc::new(tokio::sync::Semaphore::new(3));
                                    let mut gorevler = Vec::new();
                                    for slug in sluglar {
                                        let izin = sinir.clone().acquire_owned().await;
                                        let (web, og, c) = (web.clone(), og.clone(), c.clone());
                                        gorevler.push(tokio::spawn(async move {
                                            let _izin = izin;
                                            if let Ok(v2) = resmi_olmayan::kanal(&web, &slug).await {
                                                if let Some(url) = v2.avatar.and_then(|a| resim_adresi(&a)) {
                                                    let _ = og.send(Olay::Avatar { slug, url });
                                                    uyandir(&c);
                                                }
                                            }
                                        }));
                                        tokio::time::sleep(std::time::Duration::from_millis(120)).await;
                                    }
                                    for g in gorevler {
                                        let _ = g.await;
                                    }
                                });
                            }
                            Komut::KanalBul { slug } => {
                                let ist = istemci.clone();
                                arkada!(async move { Some(Olay::Kanal(ist.kanal(&slug).await)) });
                            }
                            Komut::KanalAc { slug } => {
                                let web = http.clone();
                                arkada!(async move {
                                    let sonuc = resmi_olmayan::kanal(&web, &slug).await;
                                    if let Err(e) = &sonuc {
                                        tracing::warn!("kanal (v2) alınamadı: {e:?}");
                                    }
                                    Some(Olay::KanalV2 { slug, sonuc: sonuc.map(Box::new) })
                                });
                            }
                            Komut::SohbetKurali { slug } => {
                                let (http, wo) = (http.clone(), web_oturum.clone());
                                arkada!(async move {
                                    let ayarlar = match sohbet_kurali::ayarlar(&http, &slug).await {
                                        Ok(a) => Some(a),
                                        Err(e) => {
                                            tracing::warn!("sohbet ayarları alınamadı ({slug}): {e:?}");
                                            None
                                        }
                                    };
                                    let anahtar = wo.lock().await.as_ref().map(|(_, a)| a.clone());
                                    let iliski = match anahtar {
                                        Some(a) => match sohbet_kurali::iliski(&http, &a, &slug).await {
                                            Ok(i) => Some(i),
                                            Err(e) => {
                                                tracing::warn!("kanal ilişkisi alınamadı ({slug}): {e:?}");
                                                None
                                            }
                                        },
                                        None => None,
                                    };
                                    Some(Olay::SohbetKurali { slug, ayarlar, iliski })
                                });
                            }
                            Komut::KanalSayfasi { slug, eylem } => {
                                let (http, wo, sira) = (http.clone(), web_oturum.clone(), yardimci_sirasi.clone());
                                arkada!(async move {
                                    // Çıkıştaki çerez temizliği sürüyorsa bitmesini bekle
                                    drop(sira.lock().await);
                                    let s = slug.clone();
                                    let sonuc = tokio::task::spawn_blocking(move || crate::yardimci::kanal_sayfasi_ac(&s, eylem)).await;
                                    let cikti = match sonuc {
                                        Ok(crate::yardimci::Sonuc::Anahtar(m)) => m,
                                        _ => String::new(),
                                    };
                                    // Yardımcının sonucu yalnızca ipucu (Kick'in arayüzü iyimser): asıl durum Kick'e sorulur.
                                    // Kullanıcı pencerede düğmeye kendisi de basmış olabilir; bu yüzden her kapanışta sorulur.
                                    let hedef = eylem.map(|e| e.hedef_takipte());
                                    let anahtar = wo.lock().await.as_ref().map(|(_, a)| a.clone());
                                    let mut takipte = None;
                                    if let Some(a) = anahtar {
                                        // Kick'in kaydı birkaç saniye gecikebilir: eylem varsa hedefe ulaşana kadar 3 deneme
                                        for deneme in 0..3 {
                                            if deneme > 0 {
                                                tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
                                            }
                                            match sohbet_kurali::iliski(&http, &a, &slug).await {
                                                Ok(i) => takipte = Some(i.takip_baslangic.is_some()),
                                                Err(e) => tracing::warn!("takip durumu alınamadı ({slug}): {e:?}"),
                                            }
                                            if hedef.is_none() || takipte == hedef {
                                                break;
                                            }
                                        }
                                    }
                                    let basarili = eylem.and_then(|e| match takipte {
                                        Some(t) => Some(t == e.hedef_takipte()),
                                        // Kick'e sorulamadıysa yardımcının sonucu kullanılır
                                        None if cikti.starts_with(e.ad()) => Some(cikti.ends_with("-tamam") || cikti.ends_with("-zaten")),
                                        None => None,
                                    });
                                    Some(Olay::KanalSayfasiKapandi { slug, eylem, takipte, basarili })
                                });
                            }
                            Komut::IzleyiciCanli { kanal_id } => {
                                if let Some(g) = izleyici_gorevi.take() {
                                    g.abort();
                                }
                                if let Some(id) = kanal_id {
                                    let og = olay_gonder.clone();
                                    let c = ctx.clone();
                                    let h = http.clone();
                                    izleyici_gorevi = Some(tokio::spawn(crate::kick::izleyici::canli_dinle(h, id, move |i| {
                                        let _ = og.send(Olay::IzleyiciItme(i));
                                        uyandir(&c);
                                    })));
                                }
                            }
                            Komut::Izleyici { slug, yayin_id, kayit, sayi } => {
                                let web = http.clone();
                                arkada!(async move {
                                    use crate::kick::izleyici;
                                    let sonuc = match izleyici::yokla(&web, &slug, yayin_id, kayit, sayi).await {
                                        // Uç bozulduysa/engellendiyse ya da yalnızca web.kick.com'a ulaşılamıyorsa eski kaynakla
                                        // devam (internet tümden yoksa yedek de hemen başarısız olur; bekleme aralığı aynı)
                                        Err(e) => {
                                            tracing::warn!("izleyici sayısı alınamadı ({slug}): {e:?}; yedek kaynak deneniyor");
                                            izleyici::yedekle(&web, &slug).await
                                        }
                                        r => r,
                                    };
                                    Some(Olay::Izleyici { slug, sonuc })
                                });
                            }
                            Komut::OnizlemeAdresi { slug } => {
                                let web = http.clone();
                                arkada!(async move {
                                    let adres = match resmi_olmayan::kanal(&web, &slug).await {
                                        Ok(v2) if v2.canli => v2.playback_url,
                                        Ok(_) => None,
                                        Err(e) => {
                                            tracing::warn!("önizleme adresi alınamadı ({slug}): {e:?}");
                                            None
                                        }
                                    };
                                    Some(Olay::OnizlemeAdresi { slug, adres })
                                });
                            }
                            Komut::Kaliteler { master } => {
                                let web = http.clone();
                                arkada!(async move {
                                    let liste = resmi_olmayan::kaliteler(&web, &master).await;
                                    Some(Olay::Kaliteler { master, liste })
                                });
                            }
                            Komut::Sohbet { oda } => {
                                if let Some(g) = sohbet_gorevi.take() {
                                    g.abort();
                                }
                                if let Some(oda) = oda {
                                    let og = olay_gonder.clone();
                                    let c = ctx.clone();
                                    sohbet_gorevi = Some(tokio::spawn(sohbet::calistir(http.clone(), oda, move |olay| {
                                        let _ = og.send(Olay::Sohbet { oda, olay });
                                        sohbet_uyandir(&c);
                                    })));
                                }
                            }
                            Komut::Resim { url, tur } => {
                                let (http, og, c, s) = (http.clone(), olay_gonder.clone(), ctx.clone(), sinir.clone());
                                tokio::spawn(async move {
                                    let _izin = s.acquire_owned().await;
                                    let resim = resim_indir(&http, &url, tur).await;
                                    let _ = og.send(Olay::Resim { url, resim });
                                    uyandir(&c);
                                });
                            }
                            Komut::Giris | Komut::OturumYukle { .. } => {
                                let (cid, sec) = kimlik_bilgisi.clone();
                                let (http, og, c, ot) = (http.clone(), olay_gonder.clone(), ctx.clone(), oturum.clone());
                                let tarayicida = matches!(k, Komut::Giris);
                                let kayitli = if let Komut::OturumYukle { hesap } = &k { *hesap } else { None };
                                let wo = web_oturum.clone();
                                // Hesap değiştirirken eski hesabın erişimi hemen bırakılır (mesaj yanlış hesaptan gitmesin).
                                // Tarayıcıdan girişte ise açık oturum ancak yenisi açılınca bırakılır: kullanıcı vazgeçerse
                                // arayüzde "girişli" görünüp mesaj gönderememe durumu olmasın.
                                if !tarayicida {
                                    *oturum.lock().await = None;
                                    *web_oturum.lock().await = None;
                                }
                                if let Some(g) = giris_gorevi.take() {
                                    g.abort();
                                }
                                giris_gorevi = Some(tokio::spawn(async move {
                                    let sonuc = if tarayicida {
                                        oauth::giris(&http, &cid, &sec).await
                                    } else {
                                        match kimlik::yenileme_oku(kayitli) {
                                            Some(r) => oauth::yenile(&http, &cid, &sec, &r).await,
                                            None => {
                                                // Kayıtlı oturum yok: arayüz "giriş bekleniyor" durumunda kalmasın
                                                let _ = og.send(Olay::Oturum(OturumOlayi::Iptal));
                                                uyandir(&c);
                                                return;
                                            }
                                        }
                                    };
                                    let olay = match sonuc {
                                        Ok(o) => {
                                            if let Some(r) = &o.yenileme {
                                                if let Err(e) = kimlik::yenileme_kaydet(o.kullanici_id, r) {
                                                    tracing::error!("oturum kaydedilemedi: {e}");
                                                }
                                            }
                                            tracing::info!("Kick oturumu açıldı");
                                            let (ad, id) = (o.kullanici.clone(), o.kullanici_id);
                                            *ot.lock().await = Some(o);
                                            *wo.lock().await = None;
                                            OturumOlayi::Acildi { ad, id, web: false }
                                        }
                                        Err(h) => {
                                            tracing::warn!("Kick girişi başarısız: {h:?}");
                                            if !tarayicida && matches!(h, OauthHata::Yetki(_)) {
                                                let _ = kimlik::yenileme_sil(kayitli);
                                                // geçersiz kayıtlı oturum
                                            }
                                            OturumOlayi::Hata(h)
                                        }
                                    };
                                    let _ = og.send(Olay::Oturum(olay));
                                    uyandir(&c);
                                }));
                            }
                            Komut::WebGirisBaslat { cerezleri_temizle } => {
                                let (http, og, c, wo, ot, sira) =
                                    (http.clone(), olay_gonder.clone(), ctx.clone(), web_oturum.clone(), oturum.clone(), yardimci_sirasi.clone());
                                if let Some(g) = giris_gorevi.take() {
                                    g.abort();
                                }
                                // Açık oturum, yenisi doğrulanana kadar korunur (kullanıcı girişten vazgeçebilir)
                                giris_gorevi = Some(tokio::spawn(async move {
                                    // Çıkıştan hemen sonra giriş: eski hesabın çerezleri silinene kadar bekle
                                    drop(sira.lock().await);
                                    if cerezleri_temizle {
                                        let silindi = tokio::task::spawn_blocking(crate::yardimci::kick_cerezlerini_sil).await.unwrap_or(false);
                                        tracing::info!("girişten önce eski Kick çerezleri temizlendi: {silindi}");
                                    }
                                    // Ayrı WebView süreci giriş boyunca çalışır, anahtarı verince kapanır (sıfır artık)
                                    let sonuc = tokio::task::spawn_blocking(crate::yardimci::oturum_anahtari_al).await;
                                    let olay = match sonuc {
                                        Ok(crate::yardimci::Sonuc::Anahtar(ham)) => match kimlik::web_oturum_duzelt(&ham) {
                                            None => OturumOlayi::YardimciHatasi,
                                            Some(anahtar) => match web_oturum::kullanici(&http, &anahtar).await {
                                                Ok(kul) => {
                                                    if let Err(e) = kimlik::web_oturum_kaydet(&kul.id.to_string(), &anahtar) {
                                                        tracing::error!("oturum kaydedilemedi: {e}");
                                                    }
                                                    tracing::info!("Kick oturumu açıldı (hesap girişi, WebView)");
                                                    *wo.lock().await = Some((kul.id, anahtar));
                                                    *ot.lock().await = None;
                                                    OturumOlayi::Acildi { ad: kul.ad, id: kul.id, web: true }
                                                }
                                                Err(h) => {
                                                    tracing::warn!("WebView girişi doğrulanamadı: {h:?}");
                                                    OturumOlayi::WebHata(h)
                                                }
                                            },
                                        },
                                        Ok(crate::yardimci::Sonuc::Iptal) => OturumOlayi::Iptal,
                                        Ok(crate::yardimci::Sonuc::Hata(m)) => {
                                            tracing::warn!("giriş yardımcısı: {m}");
                                            OturumOlayi::YardimciHatasi
                                        }
                                        Err(_) => OturumOlayi::YardimciHatasi,
                                    };
                                    let _ = og.send(Olay::Oturum(olay));
                                    uyandir(&c);
                                }));
                            }
                            Komut::WebOturumYukle { id } => {
                                let (http, og, c, wo) = (http.clone(), olay_gonder.clone(), ctx.clone(), web_oturum.clone());
                                if let Some(g) = giris_gorevi.take() {
                                    g.abort();
                                }
                                // Başka hesaba geçiliyor: eski hesapların erişimi hemen bırakılır
                                *web_oturum.lock().await = None;
                                *oturum.lock().await = None;
                                giris_gorevi = Some(tokio::spawn(async move {
                                    let Some(anahtar) = kimlik::web_oturum_oku(&id.to_string()) else {
                                        let _ = og.send(Olay::Oturum(OturumOlayi::WebHata(Hata::Yetki(401))));
                                        uyandir(&c);
                                        return;
                                    };
                                    let olay = match web_oturum::kullanici(&http, &anahtar).await {
                                        Ok(kul) => {
                                            tracing::info!("Kick oturumu açıldı (hesap girişi)");
                                            *wo.lock().await = Some((kul.id, anahtar));
                                            OturumOlayi::Acildi { ad: kul.ad, id: kul.id, web: true }
                                        }
                                        // Kayıtlı oturum, geçici bir ağ/sunucu sorununda yine açılır (mesaj gönderirken anlaşılır)
                                        Err(Hata::Ag(_) | Hata::Sunucu(_) | Hata::TooManyRequests) => {
                                            tracing::warn!("Kick oturumu doğrulanamadı (ağ); kayıtlı oturumla devam ediliyor");
                                            *wo.lock().await = Some((id, anahtar));
                                            OturumOlayi::Acildi { ad: String::new(), id, web: true }
                                        }
                                        Err(h) => {
                                            tracing::warn!("Kick hesabıyla giriş başarısız: {h:?}");
                                            OturumOlayi::WebHata(h)
                                        }
                                    };
                                    let _ = og.send(Olay::Oturum(olay));
                                    uyandir(&c);
                                }));
                            }
                            Komut::Cikis { hesap } => {
                                // Bekleyen giriş/yenileme çıkıştan sonra oturumu yeniden açmasın; açık giriş ya da kanal
                                // sayfası penceresi (WebView süreci) de hemen kapanır
                                if let Some(g) = giris_gorevi.take() {
                                    g.abort();
                                }
                                crate::yardimci::iptal();
                                // Kick hesabıyla açılmış oturum: anahtar bu bilgisayardan silinir. İşçide oturum henüz
                                // açılmamış olsa da (yükleme sürerken çıkış) arayüzün bildiği hesabın anahtarı silinir.
                                let web_id = web_oturum.lock().await.take().map(|(id, _)| id);
                                for id in web_id.into_iter().chain(hesap).filter(|i| *i > 0) {
                                    let _ = kimlik::web_oturum_sil(&id.to_string());
                                }
                                let _ = kimlik::web_oturum_sil("bekleyen"); // eski sürümden kalmış olabilir
                                                                            // Yerel oturum hemen silinir; token iptali (ağ) arkada yapılır
                                let eski = oturum.lock().await.take();
                                let oauth_id = eski.as_ref().map(|o| o.kullanici_id).filter(|i| *i > 0);
                                let _ = kimlik::yenileme_sil(oauth_id);
                                if let Some(id) = hesap.filter(|i| *i > 0 && Some(*i) != oauth_id) {
                                    let _ = kimlik::yenileme_sil(Some(id));
                                }
                                tracing::info!("Kick oturumu kapatıldı");
                                gonder(Olay::Oturum(OturumOlayi::Kapandi));
                                // Giriş yardımcısının (WebView) kayıtlı Kick çerezleri silinir: yoksa sonraki "Giriş yap"
                                // eski hesabı sormadan yeniden açar, "Takip Et" de eski hesapla yapılırdı. Önbelleğe
                                // (sayfa dosyaları) dokunulmaz → giriş sayfası yine hızlı açılır. Bu sürerken yeni yardımcı
                                // penceresi açılmaz (`yardimci_sirasi`).
                                let sira = yardimci_sirasi.clone().lock_owned().await;
                                tokio::spawn(async move {
                                    let _sira = sira;
                                    match tokio::task::spawn_blocking(crate::yardimci::kick_cerezlerini_sil).await {
                                        Ok(true) => tracing::info!("giriş yardımcısının Kick çerezleri silindi"),
                                        _ => tracing::warn!("giriş yardımcısının Kick çerezleri silinemedi"),
                                    }
                                });
                                if let Some(o) = eski {
                                    let http = http.clone();
                                    tokio::spawn(async move {
                                        oauth::iptal(&http, &o.erisim, "access_token").await;
                                        if let Some(r) = &o.yenileme {
                                            oauth::iptal(&http, r, "refresh_token").await;
                                        }
                                    });
                                }
                            }
                            Komut::MesajGonder { yayinci_id, oda, metin } => {
                                let (cid, sec) = kimlik_bilgisi.clone();
                                let (http, og, c, ot, wo) = (http.clone(), olay_gonder.clone(), ctx.clone(), oturum.clone(), web_oturum.clone());
                                tokio::spawn(async move {
                                    // Kick hesabıyla giriş yapıldıysa sitenin kendi gönderme ucu (geliştirici uygulaması gerekmez)
                                    let web_anahtar = wo.lock().await.as_ref().map(|(_, a)| a.clone());
                                    if let (Some(a), Some(oda)) = (web_anahtar, oda) {
                                        let sonuc = web_oturum::mesaj_gonder(&http, &a, oda, &metin).await;
                                        let _ = og.send(Olay::MesajSonuc(sonuc));
                                        uyandir(&c);
                                        return;
                                    }
                                    let mut kilit = ot.lock().await;
                                    let Some(o) = kilit.as_mut() else {
                                        let _ = og.send(Olay::MesajSonuc(Err(401)));
                                        uyandir(&c);
                                        return;
                                    };
                                    // Süresi dolmuşsa önce yenile
                                    if std::time::Instant::now() >= o.bitis {
                                        oturumu_yenile(&http, &cid, &sec, o).await;
                                    }
                                    let mut sonuc = oauth::mesaj_gonder(&http, &o.erisim, yayinci_id, &metin).await;
                                    if sonuc == Err(401) && oturumu_yenile(&http, &cid, &sec, o).await {
                                        sonuc = oauth::mesaj_gonder(&http, &o.erisim, yayinci_id, &metin).await;
                                    }
                                    let _ = og.send(Olay::MesajSonuc(sonuc));
                                    uyandir(&c);
                                });
                            }
                            Komut::FavoriDurum { hesap, kanallar } => {
                                let ist = istemci.clone();
                                arkada!(async move { Some(Olay::FavoriDurum { hesap, sonuc: ist.canli_durumlari(&kanallar).await }) });
                            }
                            Komut::YerelFavoriDurum { no, kanallar } => {
                                let ist = istemci.clone();
                                arkada!(async move {
                                    let t = std::time::Instant::now();
                                    let sonuc = ist.kanal_durumlari(&kanallar).await;
                                    match &sonuc {
                                        Ok(l) => tracing::info!(
                                            "yerel favoriler güncellendi: {} kanal soruldu, {} yanıt, {} canlı ({} ms)",
                                            kanallar.len(),
                                            l.len(),
                                            l.iter().filter(|d| d.yayin.is_some()).count(),
                                            t.elapsed().as_millis()
                                        ),
                                        Err(e) => tracing::warn!("yerel favorilerin durumu alınamadı: {e:?}"),
                                    }
                                    Some(Olay::YerelFavoriDurum { no, sonuc })
                                });
                            }
                            Komut::Emote { id } => {
                                let (http, og, c, s) = (http.clone(), olay_gonder.clone(), ctx.clone(), sinir.clone());
                                tokio::spawn(async move {
                                    let _izin = s.acquire_owned().await;
                                    let url = format!("https://files.kick.com/emotes/{id}/fullsize");
                                    let resim = resim_indir(&http, &url, ResimTuru::Emote).await;
                                    let _ = og.send(Olay::Emote { id, resim });
                                    uyandir(&c);
                                });
                            }
                        }
                    }
                });
            })
            .expect("ağ iş parçacığı başlatılamadı");
        Isci { gonder, al }
    }

    pub fn gonder(&self, k: Komut) {
        let _ = self.gonder.send(k);
    }
}

/// Erişim süresi dolan oturumu (geliştirici uygulamasıyla giriş) yenile; yenilendiyse true
async fn oturumu_yenile(http: &reqwest::Client, cid: &str, sec: &str, o: &mut Oturum) -> bool {
    let Some(r) = o.yenileme.clone() else { return false };
    let Ok(yeni) = oauth::yenile(http, cid, sec, &r).await else { return false };
    if let Some(r2) = &yeni.yenileme {
        let _ = kimlik::yenileme_kaydet(yeni.kullanici_id, r2);
    }
    *o = yeni;
    true
}

/// Resim adresini düzelt: bazı Kick alanları "url 1920w, url2 1606w" biçiminde
/// (srcset) gelir; ilk adresi al.
pub fn resim_adresi(ham: &str) -> Option<String> {
    let ilk = ham.split(',').next()?.split_whitespace().next()?.trim();
    (ilk.starts_with("https://") || ilk.starts_with("http://")).then(|| ilk.to_string())
}

/// Resim sorunlarını günlüğe (her sunucu + neden için bir kez) yazar.
/// Adresin sorgu kısmı yazılmaz (imzalı olabilir).
fn resim_tanisi(url: &str, neden: &str) {
    static GORULEN: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> = std::sync::OnceLock::new();
    let sunucu = url.split("://").nth(1).and_then(|s| s.split('/').next()).unwrap_or("?");
    let yol = url.split('?').next().unwrap_or(url);
    let anahtar = format!("{sunucu} {}", neden.split(':').next().unwrap_or(neden));
    let mut g = GORULEN.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    if g.len() < 64 && g.insert(anahtar) {
        tracing::warn!("resim yüklenemedi ({sunucu}): {neden} — {yol}");
    }
}

/// Kick küçük resimleri farklı boyutlarda üretilir (…/720.webp, …/480.webp). API'nin verdiği
/// boyut henüz/artık yoksa sunucu 403 (S3 "AccessDenied") döner; diğer boyutlar denenir.
pub fn kucuk_resim_adaylari(url: &str) -> Vec<String> {
    let mut v = vec![url.to_string()];
    if url.contains("/video_thumbnails/") {
        if let Some((bas, son)) = url.rsplit_once('/') {
            if let Some(boyut) = son.strip_suffix(".webp").filter(|b| b.chars().all(|c| c.is_ascii_digit())) {
                for b in ["720", "360", "1080", "160"] {
                    if b != boyut {
                        v.push(format!("{bas}/{b}.webp"));
                    }
                }
            }
        }
    }
    v
}

/// Tek adresi indirir. Ok(bayt, içerik türü) ya da Err((kalıcı_mı/yeniden denenebilir, neden)).
async fn bayt_indir(http: &reqwest::Client, url: &str) -> Result<(Vec<u8>, String), (u16, String)> {
    const EN_COK: usize = 8 * 1024 * 1024;
    let mut y = http
        .get(url)
        .header(reqwest::header::ACCEPT, "image/webp,image/png,image/jpeg,image/gif;q=0.9,*/*;q=0.5")
        .send()
        .await
        .map_err(|e| (0, format!("bağlantı hatası: {}", hata_kisa(&e))))?;
    let durum = y.status();
    let tur = y.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    if !durum.is_success() {
        let cf = y.headers().contains_key("cf-mitigated") || (durum.as_u16() == 403 && tur.contains("html"));
        let neden = if cf {
            format!("HTTP {}: erişim koruması engelledi (aşılmaya çalışılmaz)", durum.as_u16())
        } else {
            format!("HTTP {}: {tur}", durum.as_u16())
        };
        return Err((durum.as_u16(), neden));
    }
    if y.content_length().is_some_and(|n| n > EN_COK as u64) {
        return Err((0, "çok büyük".into()));
    }
    // Parça parça alınır: boyutunu bildirmeyen dev bir yanıt belleğe tümüyle inmeden kesilir
    let mut bayt = Vec::with_capacity(y.content_length().unwrap_or(0) as usize);
    while let Some(p) = y.chunk().await.map_err(|e| (0, format!("indirme kesildi: {}", hata_kisa(&e))))? {
        if bayt.len() + p.len() > EN_COK {
            return Err((0, "çok büyük".into()));
        }
        bayt.extend_from_slice(&p);
    }
    Ok((bayt, tur))
}

/// Rozet resminin açılmasına izin verilen en büyük kenar (piksel); daha büyüğü hiç çözülmez
const ROZET_EN_FAZLA: u32 = 256;

/// İndirir, çözer ve küçültür (bellek kullanımını düşük tutmak için).
async fn resim_indir(http: &reqwest::Client, url: &str, boyut: ResimTuru) -> Option<egui::ColorImage> {
    // Avatar, kapak ve emoteler diskte önbelleklenir; canlı küçük resimler (sık değişir) her zaman indirilir
    let onbellek_turu = match boyut {
        ResimTuru::Kart => None,
        ResimTuru::Avatar => Some("avatar"),
        ResimTuru::Kapak => Some("kapak"),
        ResimTuru::Emote => Some("emote"),
        ResimTuru::Rozet => None,
    };
    if let Some(t) = onbellek_turu {
        let u = url.to_string();
        if let Ok(Some(img)) = tokio::task::spawn_blocking(move || crate::onbellek::oku(t, &u)).await {
            return Some(img);
        }
    }
    let adaylar = if matches!(boyut, ResimTuru::Kart) { kucuk_resim_adaylari(url) } else { vec![url.to_string()] };
    let mut sonuc = None;
    let mut ilk_hata = None;
    for (i, aday) in adaylar.iter().enumerate() {
        match bayt_indir(http, aday).await {
            Ok(b) => {
                if i > 0 {
                    tracing::debug!("küçük resim yedek boyutla yüklendi: {}", aday.split('?').next().unwrap_or(""));
                }
                sonuc = Some(b);
                break;
            }
            // Yalnızca "yok/erişilemez" yanıtlarında diğer boyutları dene
            Err((kod, neden)) => {
                let devam = matches!(kod, 403 | 404) && !neden.contains("erişim koruması");
                ilk_hata.get_or_insert(neden);
                if !devam {
                    break;
                }
            }
        }
    }
    let Some((bayt, tur)) = sonuc else {
        if let Some(h) = ilk_hata {
            let ek = if adaylar.len() > 1 { " (diğer boyutlar da denendi)" } else { "" };
            resim_tanisi(url, &format!("{h}{ek}"));
        }
        return None;
    };
    let url2 = url.to_string();
    tokio::task::spawn_blocking(move || {
        // Rozet küçük çizilir: asıl boyutu çok büyükse (sunucu küçültmediyse) açılmaz; açmak bir anlığına onlarca MB
        // bellek ister. Boyut, resim çözülmeden başlığından okunur.
        if boyut == ResimTuru::Rozet {
            let boyutlar = image::ImageReader::new(std::io::Cursor::new(&bayt[..])).with_guessed_format().ok().and_then(|r| r.into_dimensions().ok());
            if boyutlar.is_none_or(|(w, h)| w > ROZET_EN_FAZLA || h > ROZET_EN_FAZLA) {
                resim_tanisi(&url2, &format!("rozet çok büyük ya da okunamadı: {boyutlar:?}"));
                return None;
            }
        }
        let img = match image::load_from_memory(&bayt) {
            Ok(i) => i,
            Err(e) => {
                let imza: String = bayt.iter().take(12).map(|b| if b.is_ascii_graphic() { *b as char } else { '.' }).collect();
                resim_tanisi(&url2, &format!("çözülemedi: {e} (tür {tur}, {} bayt, başlangıç \"{imza}\")", bayt.len()));
                return None;
            }
        };
        let kucuk = match boyut {
            ResimTuru::Kart => img.resize_to_fill(320, 180, image::imageops::FilterType::Triangle),
            ResimTuru::Avatar => img.resize_to_fill(64, 64, image::imageops::FilterType::Triangle),
            ResimTuru::Kapak => img.resize_to_fill(180, 240, image::imageops::FilterType::Triangle),
            ResimTuru::Emote => img.resize(84, 28, image::imageops::FilterType::Triangle),
            ResimTuru::Rozet => img.resize(36, 36, image::imageops::FilterType::Triangle),
        }
        .to_rgba8();
        let (w, h) = kucuk.dimensions();
        let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], kucuk.as_raw());
        if let Some(t) = onbellek_turu {
            crate::onbellek::yaz(t, &url2, &img);
        }
        Some(img)
    })
    .await
    .ok()
    .flatten()
}

fn hata_kisa(e: &reqwest::Error) -> String {
    let tur = if e.is_timeout() {
        "zaman aşımı"
    } else if e.is_connect() {
        "bağlanılamadı"
    } else if e.is_decode() || e.is_body() {
        "yanıt okunamadı"
    } else {
        "istek hatası"
    };
    // Kaynak zincirinin ilk ayrıntısı (adres içermez)
    let mut zincir = Vec::new();
    let mut kaynak = std::error::Error::source(e);
    while let Some(k) = kaynak {
        zincir.push(k.to_string());
        kaynak = k.source();
    }
    let ayrinti = zincir.join(" / ");
    format!("{tur} {}", ayrinti.chars().take(120).collect::<String>())
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn kucuk_resim_yedekleri() {
        let a = kucuk_resim_adaylari("https://images.kick.com/video_thumbnails/abc/def/480.webp");
        assert_eq!(a[0], "https://images.kick.com/video_thumbnails/abc/def/480.webp");
        assert!(a.contains(&"https://images.kick.com/video_thumbnails/abc/def/720.webp".to_string()));
        assert_eq!(a.len(), 5);
        // Başka adreslerde yedek yok
        assert_eq!(kucuk_resim_adaylari("https://files.kick.com/images/x.png").len(), 1);
    }

    #[test]
    fn srcset_adresi() {
        assert_eq!(resim_adresi("https://a/1.webp 1920w, https://a/2.webp 960w").as_deref(), Some("https://a/1.webp"));
        assert_eq!(resim_adresi("").as_deref(), None);
    }
}
