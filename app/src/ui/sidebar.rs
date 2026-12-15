//! Sol panel: Kick'te takip edilen kanallar ve önerilen canlı kanallar (avatar, kategori, izleyici).
//! "Takip Edilen Kanallar": Kick hesabıyla girişte Kick'teki takipler (Kick'ten alınır; takip etmek/bırakmak yayın
//! sayfasındaki "Takip Et" düğmesiyle). Girişsizken aynı bölüm YEREL FAVORİLERİ gösterir (`yerel_favori.rs`; giriş
//! gerektirmez, bu bilgisayarda). Girişliyken yerel favoriler ayrı "Yerel Favoriler" başlığıyla altta durur.
//! Daraltılmış hâlde yalnızca avatarlar ve canlı göstergesi.

use crate::app::{Liste, Sayfa, SeciliKanal, Uygulama};
use crate::arkaplan::ResimTuru;
use crate::kick::resmi::Yayin;
use crate::localization::M;
use crate::ui::tema::{self, ARKA_PLAN, CANLI, CIZGI, SOLUK, YUZEY_UST};
use eframe::egui;

struct Satir {
    kanal: SeciliKanal,
    canli: bool,
    sabit: bool,
}

fn yayindan(y: &Yayin) -> Satir {
    Satir { kanal: SeciliKanal::from(y), canli: true, sabit: false }
}

pub fn goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    // Pencere (mantıksal genişlik; büyük ölçekte daha küçük) sohbetle birlikte izleme sayfasına dar
    // geliyorsa sol panel kendiliğinden simge görünümüne geçer (kayıtlı tercih değişmez)
    let sohbet_acik = app.sayfa == Sayfa::Izle && app.ayarlar.sohbet_paneli_acik && !app.tam_ekran;
    let otomatik_dar = sohbet_acik && ui.available_width() < 1100.0;
    let dar = !app.ayarlar.sol_panel_acik || otomatik_dar;
    let genislik = if dar { 64.0 } else { 248.0 };
    let cerceve =
        egui::Frame::new().fill(ARKA_PLAN()).inner_margin(egui::Margin::symmetric(if dar { 8 } else { 10 }, 12)).stroke(egui::Stroke::new(1.0, CIZGI()));

    // Favoriler: canlı olanlar önce, izleyiciye göre
    // Önce sıralanır, sonra yalnızca gösterilecek olanlar kopyalanır (bu kod her karede çalışır)
    let mut sirali: Vec<_> = app.favoriler.iter().map(|f| (f, app.favori_canli.get(&f.slug))).collect();
    // Sabitlenenler en üstte; sonra canlılar (izleyiciye göre)
    sirali.sort_by_key(|(f, y)| (!f.sabit, y.is_none(), std::cmp::Reverse(y.map_or(0, |y| y.izleyici))));
    let takip_toplam = sirali.len();
    if !app.takip_hepsi && !dar {
        sirali.truncate(TAKIP_ILK);
    }
    let favoriler: Vec<Satir> = sirali
        .into_iter()
        .map(|(f, y)| match y {
            Some(y) => {
                let mut s = Satir { sabit: f.sabit, ..yayindan(y) };
                // Hesapsız canlı durum yanıtında profil resmi yok: kayıtlı resim kullanılır
                if s.kanal.avatar.is_none() {
                    s.kanal.avatar = f.avatar.clone();
                }
                if s.kanal.yayinci_id == 0 {
                    s.kanal.yayinci_id = f.yayinci_id;
                }
                s
            }
            None => Satir {
                kanal: SeciliKanal { slug: f.slug.clone(), yayinci_id: f.yayinci_id, avatar: f.avatar.clone(), ..Default::default() },
                canli: false,
                sabit: f.sabit,
            },
        })
        .collect();
    // Yerel favoriler (girişsiz, bu bilgisayarda): canlılar önce (izleyiciye göre), sonra eklenme sırasıyla.
    // Çevrimdışı kanallar listede kalır.
    let mut yerel_sirali: Vec<_> = app.yerel.liste.iter().map(|f| (f, app.yerel_canli.get(&f.slug))).collect();
    yerel_sirali.sort_by_key(|(f, y)| (y.is_none(), std::cmp::Reverse(y.map_or(0, |y| y.izleyici)), f.eklendi));
    let yerel_toplam = yerel_sirali.len();
    if !app.yerel_hepsi && !dar {
        yerel_sirali.truncate(TAKIP_ILK);
    }
    let yerel: Vec<Satir> = yerel_sirali
        .into_iter()
        .map(|(f, y)| {
            let mut s = match y {
                Some(y) => yayindan(y),
                None => Satir { kanal: SeciliKanal { slug: f.slug.clone(), yayinci_id: f.kullanici_id, ..Default::default() }, canli: false, sabit: false },
            };
            if s.kanal.avatar.is_none() {
                s.kanal.avatar = f.avatar.clone();
            }
            if s.kanal.yayinci_id == 0 {
                s.kanal.yayinci_id = f.kullanici_id;
            }
            if s.kanal.ad.is_empty() || s.kanal.ad == s.kanal.slug {
                s.kanal.ad = if f.ad.is_empty() { f.slug.clone() } else { f.ad.clone() };
            }
            s
        })
        .collect();
    // Son izlenenler: takip listesinde olmayanlar; canlı bilgisi biliniyorsa kullanılır
    let bilinen = |slug: &str| -> Option<&Yayin> {
        app.onerilen
            .iter()
            .chain(match &app.liste {
                Liste::Hazir(l) => l.iter(),
                _ => [].iter(),
            })
            .find(|y| y.slug == slug)
    };
    let son_izlenen: Vec<Satir> = app
        .ayarlar
        .son_izlenenler
        .iter()
        .filter(|s| !app.favoriler.iter().any(|f| &f.slug == *s) && !app.yerel.iceriyor(0, s))
        .map(|s| {
            let mut satir = match bilinen(s) {
                Some(y) => yayindan(y),
                None => Satir { kanal: SeciliKanal { slug: s.clone(), ..Default::default() }, canli: false, sabit: false },
            };
            // Çevrimdışı kanalın resmi listelerde yok: hatırlanan resim kullanılır
            if satir.kanal.avatar.is_none() {
                satir.kanal.avatar = app.ayarlar.son_izlenen_avatarlari.get(s).cloned();
            }
            satir
        })
        .collect();
    let onerilen_kaynak: &[Yayin] = if !app.onerilen.is_empty() {
        &app.onerilen
    } else if let Liste::Hazir(l) = &app.liste {
        l
    } else {
        &[]
    };
    let onerilen: Vec<Satir> = onerilen_kaynak
        .iter()
        .filter(|y| {
            !app.favoriler.iter().any(|f| f.slug == y.slug) && !app.yerel.iceriyor(y.yayinci_id, &y.slug) && !app.ayarlar.son_izlenenler.contains(&y.slug)
        })
        .take(10)
        .map(yayindan)
        .collect();

    let mut ac: Option<SeciliKanal> = None;
    egui::Panel::left("sol").resizable(false).exact_size(genislik).frame(cerceve).show(ui, |ui| {
        // Gezinme: Keşfet
        let kesfette = app.sayfa == Sayfa::Kesfet;
        if gezinme(ui, crate::ui::ikon::Ikon::Pusula, app.m(M::Kesfet), kesfette, dar) {
            app.sayfaya_git(Sayfa::Kesfet);
        }
        // Takip Edilenler: takip edilen kanallardan yalnızca canlı olanlar (sağda canlı sayısı)
        let takipte = app.sayfa == Sayfa::Takip;
        if gezinme(ui, crate::ui::ikon::Ikon::Kalp, app.m(M::TakipEdilenler), takipte, dar) {
            app.sayfaya_git(Sayfa::Takip);
        }
        ui.add_space(6.0);
        tema::kaydirma(ui, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
            // --- Takip edilen kanallar
            // Girişsiz: bu bölüm YALNIZCA yerel favorileri gösterir. Kick hesabıyla girişte Kick'teki takipler burada,
            // yerel favoriler ayrı başlıkla hemen altında (iki liste birbirine karışmaz).
            if !app.kick_listesi_var() {
                if let Some(k) = yerel_bolumu(app, ui, &yerel, yerel_toplam, app.m(M::Favoriler), dar, true) {
                    ac = Some(k);
                }
                ui.add_space(12.0);
            } else {
                bolum_basligi(ui, app.m(M::Favoriler), dar);
                if !dar {
                    // Durum: yükleniyor / hata / boş
                    if app.takip_yukleniyor && !favoriler.is_empty() && app.favori_canli.is_empty() {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(tema::s(app.m(M::TakipYukleniyor), 12.0));
                        });
                    }
                    if let Some(h) = app.takip_hatasi.clone() {
                        ui.label(egui::RichText::new(h).size(11.5).color(tema::UYARI()));
                        if ui.small_button(app.m(M::Yenile)).clicked() {
                            app.takip_yenile();
                        }
                    }
                    if favoriler.is_empty() && !app.takip_cekiliyor {
                        ui.label(tema::s(app.m(M::FavoriYok), 12.5));
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new(app.m(M::TakipBilgi)).size(11.5).color(SOLUK()));
                    }
                }
                for s in favoriler.iter() {
                    let c = satir(app, ui, s, dar);
                    if c.clicked() {
                        ac = Some(s.kanal.clone());
                    }
                    // Sağ tık: başa sabitle (yalnızca görünüm; takibi bırakmak kanal sayfasındaki "Takip Ediliyor" düğmesiyle)
                    c.context_menu(|ui| {
                        let (m, yeni) = if s.sabit { (M::SabitlemeyiKaldir, false) } else { (M::Sabitle, true) };
                        if ui.button(app.m(m)).clicked() {
                            app.sabitle(&s.kanal.slug, yeni);
                            ui.close();
                        }
                        favori_menusu(app, ui, &s.kanal);
                    });
                }
                if !dar && takip_toplam > TAKIP_ILK {
                    let metin = if app.takip_hepsi { app.m(M::DahaAz) } else { app.m(M::DahaFazla) };
                    if ui
                        .add(egui::Label::new(tema::y(metin, 13.0).color(SOLUK())).sense(egui::Sense::click()))
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        app.takip_hepsi = !app.takip_hepsi;
                    }
                }
                ui.add_space(12.0);
                // --- Yerel favoriler (girişliyken ayrı bölüm; boşsa gösterilmez)
                if yerel_toplam > 0 {
                    if let Some(k) = yerel_bolumu(app, ui, &yerel, yerel_toplam, app.m(M::YerelFavoriler), dar, false) {
                        ac = Some(k);
                    }
                    ui.add_space(12.0);
                }
            }
            // --- Son izlenenler (takip listesinde olmayanlar); başlığın sağında "Temizle"
            if !son_izlenen.is_empty() && !dar {
                if baslik_ve_eylem(ui, app.m(M::SonIzlenenler), app.m(M::Temizle), None) {
                    app.son_izlenenleri_temizle();
                }
                for s in son_izlenen.iter() {
                    let c = satir(app, ui, s, dar);
                    if c.clicked() {
                        ac = Some(s.kanal.clone());
                    }
                    c.context_menu(|ui| favori_menusu(app, ui, &s.kanal));
                }
                ui.add_space(12.0);
            } else if !dar {
                // Temizlendikten sonra 8 sn boyunca "Geri al"
                let yedek_suresi = app.son_izlenen_yedek.as_ref().map(|(_, z)| z.elapsed());
                match yedek_suresi {
                    Some(g) if g < std::time::Duration::from_secs(8) => {
                        ui.ctx().request_repaint_after(std::time::Duration::from_secs(8) - g);
                        egui::Frame::new().fill(YUZEY_UST()).corner_radius(8.0).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(app.m(M::SonIzlenenlerTemizlendi)).size(12.0).color(SOLUK()));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui
                                        .add(egui::Label::new(tema::y(app.m(M::GeriAl), 12.5).color(tema::VURGU())).sense(egui::Sense::click()))
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        app.son_izlenenleri_geri_al();
                                    }
                                });
                            });
                        });
                        ui.add_space(12.0);
                    }
                    Some(_) => app.son_izlenen_yedek = None,
                    None => {}
                }
            }
            // --- Önerilen kanallar (başlığa tıklayınca açılır/kapanır; tercih hatırlanır)
            if !onerilen.is_empty() || app.ayarlar.onerilen_gizli {
                let acik = !app.ayarlar.onerilen_gizli;
                if dar {
                    bolum_basligi(ui, app.m(M::Onerilen), dar);
                } else {
                    let eylem = if acik { app.m(M::Gizle) } else { app.m(M::Goster) };
                    if baslik_ve_eylem(ui, app.m(M::Onerilen), eylem, Some(acik)) {
                        app.onerilen_ac_kapat();
                    }
                }
                if acik || dar {
                    for s in onerilen.iter() {
                        let c = satir(app, ui, s, dar);
                        if c.clicked() {
                            ac = Some(s.kanal.clone());
                        }
                        c.context_menu(|ui| favori_menusu(app, ui, &s.kanal));
                    }
                }
            }
        });
    });
    if let Some(k) = ac {
        app.yayini_ac(k);
    }
}

/// Yerel favoriler bölümü: başlık + sağda yenile düğmesi (elle yenileme; tek toplu istek, yüklenirken döner),
/// "giriş gerekmez" notu, ilk yükleme/hata/boş durumları ve satırlar. `misafir`: girişsiz (bölüm "Takip Edilen
/// Kanallar" başlığıyla gösterilir; boşsa giriş bağlantısı da çıkar). Tıklanan kanalı döndürür.
fn yerel_bolumu(app: &mut Uygulama, ui: &mut egui::Ui, satirlar: &[Satir], toplam: usize, baslik: &str, dar: bool, misafir: bool) -> Option<SeciliKanal> {
    let mut ac = None;
    if dar {
        bolum_basligi(ui, baslik, dar);
    } else {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(tema::k(baslik, 15.5));
            if toplam > 0 {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::ui::ikon::yenile_dugmesi(ui, 24.0, app.yerel_yukleniyor, false, app.m(M::Yenile)).clicked() {
                        app.yerel_yenile();
                    }
                });
            }
        });
        ui.add_space(2.0);
        if toplam > 0 {
            // Giriş yapmadan çalıştığı anlaşılsın
            ui.label(egui::RichText::new(app.m(M::YerelFavoriNot)).size(11.0).color(SOLUK()));
            ui.add_space(4.0);
        }
        // İlk yüklemede gösterge; sonraki yenilemelerde liste boşaltılmaz, son bilinen veri görünür kalır
        if app.yerel_yukleniyor && !app.yerel_durum_alindi {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tema::s(app.m(M::TakipYukleniyor), 12.0));
            });
        }
        if let Some(h) = app.yerel_hatasi.clone() {
            // Hata: favoriler ve son bilinen durumlar korunur, yalnızca uyarı
            ui.label(egui::RichText::new(h).size(11.5).color(tema::UYARI()));
        }
        if toplam == 0 {
            ui.label(tema::s(app.m(M::FavoriBos), 12.5));
            ui.add_space(4.0);
            ui.label(egui::RichText::new(app.m(M::FavoriBosBilgi)).size(11.5).color(SOLUK()));
            if misafir {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(app.m(M::TakipGirisBilgi)).size(11.5).color(SOLUK()));
                ui.add_space(2.0);
                if !app.giris_bekleniyor
                    && ui
                        .add(egui::Label::new(tema::y(app.m(M::GirisYap), 12.5).color(tema::VURGU())).sense(egui::Sense::click()))
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                {
                    app.giris_yap();
                }
            }
        }
    }
    for s in satirlar {
        let c = satir(app, ui, s, dar);
        if c.clicked() {
            ac = Some(s.kanal.clone());
        }
        c.context_menu(|ui| favori_menusu(app, ui, &s.kanal));
    }
    if !dar && toplam > TAKIP_ILK {
        let metin = if app.yerel_hepsi { app.m(M::DahaAz) } else { app.m(M::DahaFazla) };
        if ui.add(egui::Label::new(tema::y(metin, 13.0).color(SOLUK())).sense(egui::Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            app.yerel_hepsi = !app.yerel_hepsi;
        }
    }
    ac
}

/// Sağ tık menüsüne "Favorilere ekle / Favorilerden çıkar" (girişsiz yerel favoriler)
fn favori_menusu(app: &mut Uygulama, ui: &mut egui::Ui, k: &SeciliKanal) {
    let m = if app.yerel_favori_mi(k.yayinci_id, &k.slug) { M::FavoridenCikar } else { M::FavoriyeEkle };
    if ui.button(app.m(m)).clicked() {
        app.yerel_favori_degistir(k);
        ui.close();
    }
}

/// Bölüm başlığı + sağda küçük eylem bağlantısı. `acik` verilirse başlığın tamamı tıklanabilir ve sağda
/// açık/kapalı oku çizilir. Tıklandıysa true.
fn baslik_ve_eylem(ui: &mut egui::Ui, baslik: &str, eylem: &str, acik: Option<bool>) -> bool {
    ui.add_space(6.0);
    let (r, cevap) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::click());
    let p = ui.painter();
    let ustunde = cevap.hovered();
    let renk = if ustunde { tema::VURGU() } else { SOLUK() };
    // Uzun başlıklar (ör. Rusça) sağdaki eylem yazısıyla çakışmasın: kalan genişlikte "…" ile kısalır
    let eylem_genisligi = p.layout_no_wrap(eylem.to_string(), egui::FontId::new(12.5, tema::yari()), renk).size().x + if acik.is_some() { 30.0 } else { 10.0 };
    let mut is = egui::text::LayoutJob::simple_singleline(baslik.to_string(), egui::FontId::new(15.5, tema::kalin()), tema::METIN());
    is.wrap = egui::text::TextWrapping::truncate_at_width((r.width() - eylem_genisligi - 6.0).max(40.0));
    let gal = ui.fonts_mut(|f| f.layout_job(is));
    let p = ui.painter();
    p.galley(egui::pos2(r.left(), r.center().y - gal.size().y / 2.0), gal, tema::METIN());
    let mut sag = r.right() - 2.0;
    if let Some(a) = acik {
        let ok = egui::Rect::from_center_size(egui::pos2(sag - 8.0, r.center().y), egui::vec2(14.0, 14.0));
        // Açıkken aşağı, kapalıyken sağa bakan ok
        if a {
            crate::ui::ikon::ciz(p, ok, crate::ui::ikon::Ikon::AsagiOk, renk);
        } else {
            p.add(egui::Shape::line(
                vec![ok.left_top() + egui::vec2(5.0, 3.0), ok.left_center() + egui::vec2(9.0, 0.0), ok.left_bottom() + egui::vec2(5.0, -3.0)],
                egui::Stroke::new(1.6, renk),
            ));
        }
        sag -= 20.0;
    }
    p.text(egui::pos2(sag, r.center().y), egui::Align2::RIGHT_CENTER, eylem, egui::FontId::new(12.5, tema::yari()), renk);
    if ustunde {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.add_space(4.0);
    // Başlıksız bölümlerde yalnızca eylem yazısı tıklanabilir; aç/kapa başlığında tüm satır
    let eylem_g = ui.painter().layout_no_wrap(eylem.to_string(), egui::FontId::new(12.5, tema::yari()), renk).size().x + 6.0;
    let eylem_r = egui::Rect::from_min_max(egui::pos2(sag - eylem_g, r.top()), r.right_bottom());
    cevap.clicked() && (acik.is_some() || cevap.interact_pointer_pos().is_some_and(|p| eylem_r.contains(p)))
}

/// Takip listesinde en başta gösterilen kanal sayısı ("Daha Fazla Göster" ile tümü)
const TAKIP_ILK: usize = 5;

fn bolum_basligi(ui: &mut egui::Ui, baslik: &str, dar: bool) {
    if dar {
        ui.add_space(4.0);
        ui.separator();
    } else {
        ui.add_space(6.0);
        ui.label(tema::k(baslik, 15.5));
        ui.add_space(4.0);
    }
}

/// Sol menü gezinme düğmesi (seçiliyken yeşil vurgu)
fn gezinme(ui: &mut egui::Ui, ikon: crate::ui::ikon::Ikon, ad: &str, secili: bool, dar: bool) -> bool {
    let (rect, cevap) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return false;
    }
    let p = ui.painter();
    if secili {
        p.rect_filled(rect, 8.0, YUZEY_UST());
        p.rect_filled(egui::Rect::from_min_size(egui::pos2(rect.left(), rect.top() + 10.0), egui::vec2(3.0, rect.height() - 20.0)), 2.0, tema::VURGU());
    } else if cevap.hovered() {
        p.rect_filled(rect, 8.0, YUZEY_UST());
    }
    if cevap.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let renk = if secili { tema::VURGU() } else { tema::METIN() };
    let ikon_merkez = if dar { rect.center() } else { egui::pos2(rect.left() + 22.0, rect.center().y) };
    crate::ui::ikon::ciz(p, egui::Rect::from_center_size(ikon_merkez, egui::vec2(20.0, 20.0)), ikon, renk);
    if !dar {
        p.text(egui::pos2(rect.left() + 46.0, rect.center().y), egui::Align2::LEFT_CENTER, ad, egui::FontId::new(14.5, tema::yari()), renk);
    }
    let cevap = if dar { cevap.on_hover_text(ad) } else { cevap };
    cevap.clicked()
}

fn satir(app: &mut Uygulama, ui: &mut egui::Ui, s: &Satir, dar: bool) -> egui::Response {
    let yukseklik = if dar { 48.0 } else { 46.0 };
    let (rect, cevap) = ui.allocate_exact_size(egui::vec2(ui.available_width(), yukseklik), egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return cevap;
    }
    let secili = app.secili.as_ref().is_some_and(|k| k.slug == s.kanal.slug);
    if cevap.hovered() || secili {
        ui.painter().rect_filled(rect, 8.0, YUZEY_UST());
    }
    let doku = s.kanal.avatar.clone().and_then(|u| app.resim(&u, ResimTuru::Avatar));
    let merkez = if dar { rect.center() } else { egui::pos2(rect.left() + 22.0, rect.center().y) };
    let soluk = !s.canli;
    tema::avatar_ciz(ui, merkez, 16.0, doku.as_ref(), &s.kanal.slug);
    if soluk {
        ui.painter().circle_filled(merkez, 16.5, egui::Color32::from_black_alpha(120));
    }
    if dar {
        if s.canli {
            let n = merkez + egui::vec2(12.0, 12.0);
            ui.painter().circle_filled(n, 5.5, ARKA_PLAN());
            ui.painter().circle_filled(n, 4.0, CANLI);
        }
        return cevap.on_hover_text(&s.kanal.slug);
    }
    let p = ui.painter();
    let x = rect.left() + 46.0;
    let sag = rect.right() - 8.0;
    // Sağda izleyici
    let mut metin_sag = sag;
    if s.canli {
        let gal = p.layout_no_wrap(tema::kisa_sayi(s.kanal.izleyici), egui::FontId::proportional(12.5), tema::METIN());
        let w = gal.size().x;
        p.galley(egui::pos2(sag - w, rect.top() + 8.0), gal, tema::METIN());
        p.circle_filled(egui::pos2(sag - w - 8.0, rect.top() + 15.5), 3.5, tema::VURGU());
        metin_sag = sag - w - 16.0;
    } else {
        let gal = p.layout_no_wrap(app.m(M::CevrimdisiKucuk).to_string(), egui::FontId::proportional(11.5), SOLUK());
        let w = gal.size().x;
        p.galley(egui::pos2(sag - w, rect.top() + 9.0), gal, SOLUK());
        metin_sag = metin_sag.min(sag - w - 8.0);
    }
    // Uzun adlar sağdaki izleyici sayısına değmeden "…" ile kısaltılır
    let kisalt = |metin: String, font: egui::FontId, renk: egui::Color32, genislik: f32| {
        let mut is = egui::text::LayoutJob::simple_singleline(metin, font, renk);
        is.wrap = egui::text::TextWrapping::truncate_at_width(genislik.max(10.0));
        p.layout_job(is)
    };
    let ad = kisalt(
        if s.kanal.ad.is_empty() { s.kanal.slug.clone() } else { s.kanal.ad.clone() },
        egui::FontId::new(13.5, tema::yari()),
        if soluk { SOLUK() } else { tema::METIN() },
        metin_sag - x - 4.0,
    );
    p.galley(egui::pos2(x, rect.top() + 6.0), ad, tema::METIN());
    if s.canli && !s.kanal.kategori.is_empty() {
        let kat = kisalt(s.kanal.kategori.clone(), egui::FontId::proportional(12.0), SOLUK(), sag - x);
        p.galley(egui::pos2(x, rect.top() + 25.0), kat, SOLUK());
    }
    // Sabitlenmiş: avatarın sağ altında küçük yıldız
    if s.sabit {
        let r = egui::Rect::from_center_size(merkez + egui::vec2(12.0, 12.0), egui::vec2(12.0, 12.0));
        p.circle_filled(r.center(), 7.0, ARKA_PLAN());
        crate::ui::ikon::ciz(p, r, crate::ui::ikon::Ikon::YildizDolu, tema::UYARI());
    }
    cevap
}
