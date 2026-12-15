//! Ayarlar penceresi.

use crate::app::Uygulama;
use crate::localization::{Dil, M};
use crate::ui::ikon::{self, Ikon};
use crate::ui::tema::{k, kalin, y, yari, CIZGI, ETIKET_METIN, METIN, SOLUK, UYARI, VURGU, YUZEY, YUZEY_UST};
use eframe::egui;

// Ayarlar penceresinin ortak ölçüleri: bütün sekmelerde aynı köşe, iç boşluk ve bölüm aralıkları
/// Kartların köşe yuvarlaklığı
const KART_R: u8 = 10;
/// Kartların iç boşluğu
const KART_IC: i8 = 14;
/// Bölüm başlığının üstündeki / altındaki boşluk
const BOLUM_UST: f32 = 18.0;
const BOLUM_ALT: f32 = 8.0;

/// Ayarlar kartı: yüzey dolgusu, ince kenarlık, ortak köşe ve iç boşluk
fn kart() -> egui::Frame {
    egui::Frame::new().fill(YUZEY()).stroke(egui::Stroke::new(1.0, CIZGI())).corner_radius(KART_R).inner_margin(egui::Margin::same(KART_IC))
}

/// İkincil (açıklama) metin rengi: SOLUK'tan biraz daha okunaklı, ama ana metinden belirgin biçimde geri planda.
/// Üç temada da çalışır (koyu temada açılır, açık temada koyulaşır).
fn ikincil_renk() -> egui::Color32 {
    SOLUK().lerp_to_gamma(METIN(), 0.22)
}

/// Sekmenin en üstünde miyiz (ilk bölüm başlığının üstüne boşluk konmaz)
fn en_ustte(ui: &egui::Ui) -> bool {
    ui.cursor().min.y - ui.max_rect().min.y < 1.0
}

/// Bölüm başlığı: solda ayarı anlatan simge
fn bolum(ui: &mut egui::Ui, simge: Ikon, baslik: &str) {
    if !en_ustte(ui) {
        ui.add_space(BOLUM_UST);
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (r, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
        ikon::ciz(ui.painter(), r, simge, VURGU());
        ui.label(crate::ui::tema::y(baslik, 14.0));
    });
    ui.add_space(BOLUM_ALT - ui.spacing().item_spacing.y);
}

/// Sol menüdeki sekme düğmesi: simge + ad
fn sekme_dugmesi(ui: &mut egui::Ui, simge: Ikon, ad: &str, secili: bool) -> bool {
    let (r, cevap) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 34.0), egui::Sense::click());
    let p = ui.painter();
    if secili {
        p.rect_filled(r, 8.0, crate::ui::tema::YUZEY_UST());
    } else if cevap.hovered() {
        p.rect_filled(r, 8.0, crate::ui::tema::YUZEY_UST().linear_multiply(0.6));
    }
    let renk = if secili { VURGU() } else { crate::ui::tema::METIN() };
    ikon::ciz(p, egui::Rect::from_center_size(egui::pos2(r.left() + 17.0, r.center().y), egui::vec2(17.0, 17.0)), simge, renk);
    p.text(egui::pos2(r.left() + 34.0, r.center().y), egui::Align2::LEFT_CENTER, ad, egui::FontId::new(13.5, crate::ui::tema::yari()), renk);
    if cevap.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    cevap.clicked()
}

/// Eşit genişlikli seçim hapları sırası (tema, oynatma modu, gecikme): seçili olan yeşil dolgulu, ötekiler ince
/// kenarlıklı. Sıra, altındaki kartlarla aynı hizada tam genişliği kaplar. Dönüş: tıklanan seçeneğin sırası.
fn secim_sirasi(ui: &mut egui::Ui, secenekler: &[(&str, bool)]) -> Option<usize> {
    const ARA: f32 = 8.0;
    let n = secenekler.len().max(1) as f32;
    let w = ((ui.available_width() - ARA * (n - 1.0)) / n).floor().max(60.0);
    let mut tiklanan = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = ARA;
        for (i, (metin, secili)) in secenekler.iter().enumerate() {
            let yazi = y(*metin, 13.0).color(if *secili { egui::Color32::BLACK } else { METIN() });
            let d = egui::Button::new(yazi)
                .fill(if *secili { VURGU() } else { YUZEY() })
                .stroke(if *secili { egui::Stroke::NONE } else { egui::Stroke::new(1.0, CIZGI()) })
                .corner_radius(16.0)
                .min_size(egui::vec2(w, 32.0));
            let c = ui.add_sized(egui::vec2(w, 32.0), d);
            if c.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if c.clicked() {
                tiklanan = Some(i);
            }
        }
    });
    tiklanan
}

/// Ayarlar kategorileri
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum AyarSekmesi {
    #[default]
    Genel,
    Gorunum,
    Video,
    Hesap,
    Hakkinda,
}

/// Açıklama metni: her zaman sütun genişliğinde satır kırar (yatay düzen içinde bile pencereyi genişletmez)
fn aciklama(ui: &mut egui::Ui, metin: &str) {
    ui.add(egui::Label::new(egui::RichText::new(metin).color(ikincil_renk()).size(12.5)).wrap());
}

/// Küçük etiket hapı (durum/özellik rozeti)
fn cip(ui: &mut egui::Ui, metin: &str, vurgulu: bool) {
    let (zemin, renk) = if vurgulu { (VURGU().gamma_multiply(0.16), VURGU()) } else { (YUZEY_UST(), ETIKET_METIN()) };
    egui::Frame::new().fill(zemin).corner_radius(10).inner_margin(egui::Margin::symmetric(9, 3)).show(ui, |ui| {
        ui.add(egui::Label::new(y(metin, 11.5).color(renk)).extend());
    });
}

/// Yuvarlak −/+ düğmesi
fn yuvarlak_dugme(ui: &mut egui::Ui, metin: &str, etkin: bool) -> egui::Response {
    let d = egui::Button::new(k(metin, 16.0)).min_size(egui::vec2(32.0, 32.0)).corner_radius(16.0).fill(YUZEY_UST()).stroke(egui::Stroke::new(1.0, CIZGI()));
    let c = ui.add_enabled(etkin, d);
    if etkin && c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    c
}

/// Arayüz ölçeği kartı: büyük yüzde göstergesi, −/+ , %5 adımlı kaydırıcı ve hazır değer etiketleri.
/// Kaydırıcı sürüklenirken ölçek UYGULANMAZ (yakınlaştırma değişince imleç altındaki yerleşim kayardı);
/// bırakınca uygulanır, sürükleme sırasında yalnızca gösterge değişir.
fn olcek_karti(ui: &mut egui::Ui, app: &mut Uygulama) {
    use crate::app::{olcek_sinirla, OLCEK_EN_AZ, OLCEK_EN_COK};
    let simdiki = olcek_sinirla(app.ayarlar.arayuz_boyutu);
    let taslak_id = egui::Id::unique("ayarlar_olcek_taslak");
    let taslak = |ui: &egui::Ui| ui.data(|d| d.get_temp::<f32>(taslak_id));
    let mut yeni: Option<f32> = None;
    kart().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let gosterilen = taslak(ui).unwrap_or(simdiki);
        let yuzde = (gosterilen * 100.0).round() as i32;
        // Üst satır: yüzde + durum hapı | standarda dön, −, +  (hepsi 34 px'lik satırın dikey ortasında)
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 34.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_height(34.0);
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.label(k(format!("%{yuzde}"), 26.0));
            let ad = match yuzde {
                100 => M::OlcekStandart,
                n if n < 100 => M::OlcekKompakt,
                _ => M::OlcekGenis,
            };
            cip(ui, app.m(ad), yuzde == 100);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if yuvarlak_dugme(ui, "+", simdiki < OLCEK_EN_COK - 0.001).on_hover_text(app.m(M::Buyut)).clicked() {
                    yeni = Some(simdiki + 0.05);
                }
                if yuvarlak_dugme(ui, "−", simdiki > OLCEK_EN_AZ + 0.001).on_hover_text(app.m(M::Kucult)).clicked() {
                    yeni = Some(simdiki - 0.05);
                }
                if (simdiki - 1.0).abs() > 0.001 {
                    let s = ui.add(egui::Button::new(y(app.m(M::OlcekSifirla), 12.5).color(VURGU())).frame(false));
                    if s.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if s.clicked() {
                        yeni = Some(1.0);
                    }
                }
            });
        });
        ui.add_space(8.0);

        // Kaydırıcı
        let w = ui.available_width();
        let (r, cevap) = ui.allocate_exact_size(egui::vec2(w, 26.0), egui::Sense::click_and_drag());
        let (sol, sag) = (r.left() + 16.0, r.right() - 16.0);
        let aralik = OLCEK_EN_COK - OLCEK_EN_AZ;
        let x_bul = |v: f32| sol + (v - OLCEK_EN_AZ) / aralik * (sag - sol);
        let deger_bul = |x: f32| olcek_sinirla(OLCEK_EN_AZ + ((x - sol) / (sag - sol)).clamp(0.0, 1.0) * aralik);
        if cevap.dragged() {
            if let Some(p) = cevap.interact_pointer_pos() {
                let v = deger_bul(p.x);
                ui.data_mut(|d| d.insert_temp(taslak_id, v));
            }
        }
        if cevap.drag_stopped() {
            yeni = taslak(ui).or(yeni);
            ui.data_mut(|d| d.remove::<f32>(taslak_id));
        } else if cevap.clicked() {
            if let Some(p) = cevap.interact_pointer_pos() {
                yeni = Some(deger_bul(p.x));
            }
        }
        let goster = yeni.or_else(|| taslak(ui)).unwrap_or(simdiki);
        let aktif = cevap.hovered() || cevap.dragged();
        if aktif {
            ui.ctx().set_cursor_icon(if cevap.dragged() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
        }
        let p = ui.painter();
        let cy = r.center().y;
        let kx = x_bul(goster);
        // İnce ray: dolu kısım yeşil, kalan kısım yüzeyin bir ton üstü
        p.rect_filled(egui::Rect::from_min_max(egui::pos2(sol, cy - 2.0), egui::pos2(sag, cy + 2.0)), 2.0, YUZEY_UST());
        p.rect_filled(egui::Rect::from_min_max(egui::pos2(sol, cy - 2.0), egui::pos2(kx, cy + 2.0)), 2.0, VURGU());
        // Yalnızca etiketli (%10) adımlarda küçük işaret; altındaki etiketle aynı x'te
        for i in (0..=12).step_by(2) {
            let x = x_bul(OLCEK_EN_AZ + i as f32 * 0.05);
            if (x - kx).abs() < 3.0 {
                continue;
            }
            let renk = if x < kx { egui::Color32::BLACK.gamma_multiply(0.30) } else { ikincil_renk().gamma_multiply(0.6) };
            p.circle_filled(egui::pos2(x, cy), 1.5, renk);
        }
        // Tutamaç: yeşil dolgu, kart renginde ince halka (raydan ayrışsın); üzerindeyken hafif yeşil hale
        let yaricap = if aktif { 9.0 } else { 8.0 };
        if aktif {
            p.circle_filled(egui::pos2(kx, cy), yaricap + 6.0, VURGU().gamma_multiply(0.16));
        }
        p.circle_filled(egui::pos2(kx, cy + 1.0), yaricap + 1.0, egui::Color32::from_black_alpha(45));
        p.circle_filled(egui::pos2(kx, cy), yaricap, VURGU());
        p.circle_stroke(egui::pos2(kx, cy), yaricap, egui::Stroke::new(2.0, YUZEY()));

        // Hazır değer etiketleri (tıklanabilir): her biri kaydırıcıdaki büyük noktanın tam altında, rayın yakınında
        ui.spacing_mut().item_spacing.y = 2.0;
        let (lr, _) = ui.allocate_exact_size(egui::vec2(w, 18.0), egui::Sense::hover());
        for yz in (70..=130).step_by(10) {
            let v = yz as f32 / 100.0;
            let x = x_bul(v);
            let alan = egui::Rect::from_center_size(egui::pos2(x, lr.center().y), egui::vec2(40.0, 20.0));
            let c = ui.interact(alan, taslak_id.with(yz), egui::Sense::click());
            let secili = (goster - v).abs() < 0.001;
            let renk = if secili {
                VURGU()
            } else if c.hovered() || yz == 100 {
                METIN()
            } else {
                ikincil_renk()
            };
            if c.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if c.clicked() {
                yeni = Some(v);
            }
            let yazi = egui::FontId::new(11.5, if secili { kalin() } else { yari() });
            ui.painter().text(egui::pos2(x, lr.center().y), egui::Align2::CENTER_CENTER, format!("%{yz}"), yazi, renk);
        }
    });
    if let Some(o) = yeni {
        app.olcek_sec(ui.ctx(), o);
    }
}

/// Büyük harfe çevirir (Türkçede i → İ)
fn buyuk_harf(metin: &str) -> String {
    if crate::localization::aktif_dil() == Dil::Turkce {
        metin.replace('i', "İ").to_uppercase()
    } else {
        metin.to_uppercase()
    }
}

/// Hakkında: büyük harfli küçük bölüm etiketi (kurumsal "overline" stili)
fn ust_baslik(ui: &mut egui::Ui, metin: &str) {
    if !en_ustte(ui) {
        ui.add_space(BOLUM_UST);
    }
    ui.label(y(buyuk_harf(metin), 11.0).color(SOLUK()).extra_letter_spacing(0.8));
    ui.add_space(BOLUM_ALT - ui.spacing().item_spacing.y);
}

/// Hakkında sekmesindeki özellik kutusu: simge, başlık ve açıklama (ızgara hücresi)
/// `hedef_h`: kutunun en az iç yüksekliği; dönüş: içeriğin doğal (uzatılmamış) iç yüksekliği.
fn ozellik(ui: &mut egui::Ui, genislik: f32, hedef_h: f32, simge: Ikon, baslik: &str, metin: &str) -> f32 {
    kart()
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(genislik - 26.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (r, _) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 7.0, VURGU().gamma_multiply(0.13));
                    ikon::ciz(ui.painter(), r.shrink(5.5), simge, VURGU());
                    ui.add(egui::Label::new(y(baslik, 13.0)).truncate());
                });
                ui.add(egui::Label::new(egui::RichText::new(metin).color(ikincil_renk()).size(12.0)).wrap());
                let dogal = ui.min_rect().height();
                if hedef_h > dogal {
                    ui.add_space(hedef_h - dogal);
                }
                dogal
            })
            .inner
        })
        .inner
}

/// Simgeli hap düğme (Hakkında eylemleri, güncelleme denetimi): ince kenarlık, solda simge, yanında yazı.
/// `dis`: dış sayfa açar → yazının sağında küçük "dışarı" oku. Devre dışıyken soluk çizilir, tıklanmaz.
fn ikonlu_dugme(ui: &mut egui::Ui, simge: Ikon, metin: &str, dis: bool, etkin: bool) -> egui::Response {
    const H: f32 = 30.0;
    let galley = ui.painter().layout_no_wrap(metin.to_owned(), egui::FontId::new(12.5, yari()), METIN());
    let ek = if dis { 16.0 } else { 0.0 };
    let boyut = egui::vec2(12.0 + 15.0 + 7.0 + galley.size().x + ek + 13.0, H);
    let (r, cevap) = ui.allocate_exact_size(boyut, if etkin { egui::Sense::click() } else { egui::Sense::hover() });
    let ustte = etkin && cevap.hovered();
    let renk = if !etkin { SOLUK() } else { METIN() };
    let simge_renk = if !etkin {
        SOLUK()
    } else if ustte {
        VURGU()
    } else {
        ikincil_renk().lerp_to_gamma(METIN(), 0.4)
    };
    let p = ui.painter();
    p.rect(
        r,
        H / 2.0,
        if ustte { YUZEY_UST().lerp_to_gamma(CIZGI(), 0.35) } else { YUZEY_UST() },
        egui::Stroke::new(1.0, if ustte { CIZGI().lerp_to_gamma(SOLUK(), 0.5) } else { CIZGI() }),
        egui::StrokeKind::Inside,
    );
    ikon::ciz(p, egui::Rect::from_center_size(egui::pos2(r.left() + 12.0 + 7.5, r.center().y), egui::vec2(15.0, 15.0)), simge, simge_renk);
    let x = r.left() + 12.0 + 15.0 + 7.0;
    let yazi_w = galley.size().x;
    p.galley(egui::pos2(x, r.center().y - galley.size().y / 2.0), galley, renk);
    if dis {
        // Küçük çapraz ok (↗): "tarayıcıda açılır"
        let m = egui::pos2(x + yazi_w + 10.0, r.center().y);
        let st = egui::Stroke::new(1.3, simge_renk);
        let d = 3.2;
        p.line_segment([m + egui::vec2(-d, d), m + egui::vec2(d, -d)], st);
        p.add(egui::Shape::line(vec![m + egui::vec2(-d * 0.6, -d), m + egui::vec2(d, -d), m + egui::vec2(d, d * 0.6)], st));
    }
    if ustte {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    cevap
}

/// Ayarlar → Hakkında: kimlik kartı, güncellemeler, ilkeler, genel bakış, özellik ızgarası,
/// bağlantılar ve yasal not
fn hakkinda(ui: &mut egui::Ui, app: &mut Uygulama) {
    let tam = ui.available_width();
    // Kimlik kartı: simge, ad, sürüm rozeti, slogan (sade kenarlık)
    kart().inner_margin(egui::Margin::same(16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let (r, _) = ui.allocate_exact_size(egui::vec2(52.0, 52.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 12.0, VURGU());
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "RK", egui::FontId::new(20.0, kalin()), egui::Color32::BLACK);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(k("Rust", 22.0));
                    ui.label(k("Kicket", 22.0).color(VURGU()));
                    ui.add_space(10.0);
                    cip(ui, &format!("v{}", env!("CARGO_PKG_VERSION")), true);
                });
                ui.add(egui::Label::new(egui::RichText::new(app.m(M::HakkindaSlogan)).color(ikincil_renk()).size(12.5)).wrap());
            });
        });
        // Eylemler: kaynak kodu, sürüm notları, sorun bildirme (tarayıcıda açılır) ve tanılama raporu.
        // Dar pencerede alt satıra geçer; pencereyi yana genişletmez.
        ui.add_space(14.0);
        let surum_notlari = format!("{}/tag/v{}", crate::guncelleme::SURUMLER_SAYFASI, env!("CARGO_PKG_VERSION"));
        let sorun = format!("{}/issues/new", crate::guncelleme::DEPO_SAYFASI);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            for (simge, ad, adres) in [
                (Ikon::Belge, M::BaglantiSurumNotlari, surum_notlari.as_str()),
                (Ikon::Kod, M::BaglantiDepo, crate::guncelleme::DEPO_SAYFASI),
                (Ikon::Bayrak, M::BaglantiSorunBildir, sorun.as_str()),
            ] {
                if ikonlu_dugme(ui, simge, app.m(ad), true, true).on_hover_text(adres).clicked() {
                    crate::kick::oauth::tarayicida_ac(adres);
                }
            }
            if ikonlu_dugme(ui, Ikon::Kopyala, app.m(M::SistemBilgisiKopyala), false, true).on_hover_text(app.m(M::SistemBilgisiAciklama)).clicked() {
                let rapor = crate::sistem_bilgisi::metin(app, ui.ctx());
                ui.ctx().copy_text(rapor);
                app.bildir(app.m(M::SistemBilgisiKopyalandi));
            }
        });
    });

    guncelleme_bolumu(ui, app);

    // İlkeler: eşit genişlikte üç kutu
    ui.add_space(10.0);
    let bosluk = 8.0;
    let kutu_w = ((tam - 2.0 * bosluk) / 3.0).floor();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = bosluk;
        for (simge, metin) in [(Ikon::Kilit, M::CipTelemetriYok), (Ikon::Onay, M::CipReklamYok), (Ikon::Ekran, M::CipYerel)] {
            let (r, _) = ui.allocate_exact_size(egui::vec2(kutu_w, 62.0), egui::Sense::hover());
            let p = ui.painter();
            p.rect(r, 10.0, YUZEY(), egui::Stroke::new(1.0, CIZGI()), egui::StrokeKind::Inside);
            ikon::ciz(p, egui::Rect::from_center_size(egui::pos2(r.center().x, r.top() + 20.0), egui::vec2(18.0, 18.0)), simge, VURGU());
            let yazi = egui::FontId::new(11.5, yari());
            let galley = p.layout(app.m(metin).to_owned(), yazi, METIN(), r.width() - 12.0);
            let pos = egui::pos2(r.center().x - galley.size().x / 2.0, r.top() + 34.0);
            p.galley(pos, galley, METIN());
        }
    });

    // Genel bakış (sol menüde "Hakkında" zaten seçili olduğundan başlık tekrar edilmez)
    ust_baslik(ui, app.m(M::HakkindaGenelBakis));
    ui.add(egui::Label::new(egui::RichText::new(app.m(M::HakkindaGiris)).size(12.5).color(METIN())).wrap());

    // Özellikler: 4×2 simetrik ızgara (satırdaki kutular aynı yükseklikte) + tam genişlikte yatay son kart
    ust_baslik(ui, app.m(M::HakkindaOzellikler));
    {
        let ozellikler = [
            (Ikon::Ekran, M::OzHafifBaslik, M::OzHafif),
            (Ikon::Kilit, M::OzGizlilikBaslik, M::OzGizlilik),
            (Ikon::Oynat, M::OzOynaticiBaslik, M::OzOynatici),
            (Ikon::Ayar, M::OzKaliteBaslik, M::OzKalite),
            (Ikon::Sohbet, M::OzSohbetBaslik, M::OzSohbet),
            (Ikon::Kalp, M::OzTakipBaslik, M::OzTakip),
            (Ikon::Anahtar, M::OzGirisBaslik, M::OzGiris),
            (Ikon::Kulaklik, M::OzSesBaslik, M::OzSes),
        ];
        let hucre_w = ((tam - bosluk) / 2.0).floor();
        for (satir, cift) in ozellikler.chunks(2).enumerate() {
            // Satır yüksekliği bir önceki kareden hatırlanır → iki kutu eşit boyda
            let id = egui::Id::unique("hakkinda_satir").with(satir);
            let onceki: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
            let mut en_yuksek: f32 = 0.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = bosluk;
                for (simge, baslik, metin) in cift {
                    en_yuksek = en_yuksek.max(ozellik(ui, hucre_w, onceki, *simge, app.m(*baslik), app.m(*metin)));
                }
            });
            ui.data_mut(|d| d.insert_temp(id, en_yuksek));
            ui.add_space(bosluk);
        }
        // Kişiselleştirme: iki sütun genişliğinde (ızgaranın sağ kenarıyla aynı hizada)
        ozellik(ui, 2.0 * hucre_w + bosluk, 0.0, Ikon::Palet, app.m(M::OzKisiselBaslik), app.m(M::OzKisisel));
    }

    // Yasal not: soluk kutu içinde bilgi simgesiyle
    ui.add_space(BOLUM_UST);
    egui::Frame::new().fill(YUZEY_UST().gamma_multiply(0.5)).corner_radius(KART_R).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
            ikon::ciz(ui.painter(), r, Ikon::Bilgi, SOLUK());
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                aciklama(ui, app.m(M::HakkindaBagimsiz));
                ui.label(egui::RichText::new("© 2026 RustKicket").color(SOLUK()).size(11.0));
            });
        });
    });
    ui.add_space(6.0);
}

/// Hakkında → Güncellemeler: durum, sürüm notları, indir/kur, otomatik denetim seçeneği
fn guncelleme_bolumu(ui: &mut egui::Ui, app: &mut Uygulama) {
    use crate::guncelleme::{Durum, Hata};
    let ctx = ui.ctx().clone();
    ust_baslik(ui, app.m(M::GuncellemeBaslik));
    let durum = app.guncelleme.durum.clone();
    let kurulabilir = app.guncelleme.kurulum.is_some();
    let (mut denetle, mut indir, mut uygula, mut atla, mut sayfa) = (false, false, false, false, None::<String>);
    kart().show(ui, |ui| {
        ui.set_width(ui.available_width());
        // Durum satırı, düğme, onay kutusu ve not birbirine yapışmasın
        ui.spacing_mut().item_spacing.y = 10.0;
        match &durum {
            Durum::Bos => aciklama(ui, &format!("{} v{}", app.m(M::Surum), env!("CARGO_PKG_VERSION"))),
            Durum::Denetleniyor => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(app.m(M::GuncellemeDenetleniyor));
                });
            }
            Durum::Guncel => {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                    ikon::ciz(ui.painter(), r, Ikon::Onay, VURGU());
                    ui.label(app.m(M::GuncellemeGuncel));
                });
            }
            Durum::Hata(h) => {
                let m = match h {
                    Hata::Ag => M::GuncellemeHataAg,
                    Hata::Sunucu(_) | Hata::Bozuk => M::GuncellemeHataSunucu,
                    Hata::PaketYok => M::GuncellemePaketYok,
                    Hata::Dogrulama => M::GuncellemeHataDogrulama,
                    Hata::Kurulum(_) => M::GuncellemeHataKurulum,
                };
                ui.add(egui::Label::new(egui::RichText::new(app.m(m)).color(UYARI()).size(12.5)).wrap());
            }
            Durum::Yeni(ys) | Durum::Indiriliyor { yeni: ys, .. } | Durum::Hazir { yeni: ys, .. } => {
                ui.horizontal(|ui| {
                    ui.label(y(app.m(M::GuncellemeYeni), 13.5));
                    cip(ui, &format!("v{}", ys.surum), true);
                });
                let satirlar = crate::guncelleme::notlari_sadele(&ys.notlar);
                if !satirlar.is_empty() {
                    egui::CollapsingHeader::new(egui::RichText::new(app.m(M::GuncellemeNotlar)).size(12.5))
                        .id_salt("guncelleme_notlari")
                        .default_open(true)
                        .show(ui, |ui| {
                            crate::ui::tema::kaydirma(ui, egui::ScrollArea::vertical().max_height(150.0).auto_shrink([false, true]), |ui| {
                                for (baslik, metin) in &satirlar {
                                    if *baslik {
                                        ui.label(y(metin, 12.5));
                                    } else {
                                        aciklama(ui, metin);
                                    }
                                }
                            });
                        });
                }
                match &durum {
                    Durum::Indiriliyor { alinan, toplam, .. } => {
                        let oran = if *toplam > 0 { *alinan as f32 / *toplam as f32 } else { 0.0 };
                        ui.add(egui::ProgressBar::new(oran.clamp(0.0, 1.0)).show_percentage().text(app.m(M::GuncellemeIndiriliyor)));
                    }
                    Durum::Hazir { .. } => {
                        aciklama(ui, app.m(M::GuncellemeHazir));
                        if crate::ui::tema::birincil(ui, app.m(M::GuncellemeYenidenBaslat)).clicked() {
                            uygula = true;
                        }
                    }
                    _ => {
                        if !kurulabilir {
                            aciklama(ui, app.m(M::GuncellemeElle));
                        } else if ys.paket.is_none() {
                            aciklama(ui, app.m(M::GuncellemePaketYok));
                        }
                        ui.horizontal_wrapped(|ui| {
                            if kurulabilir && ys.paket.is_some() && crate::ui::tema::birincil(ui, app.m(M::GuncellemeSimdi)).clicked() {
                                indir = true;
                            }
                            if crate::ui::tema::ikincil(ui, app.m(M::GuncellemeSayfa)).clicked() {
                                sayfa = Some(ys.sayfa.clone());
                            }
                            if app.ayarlar.atlanan_surum != ys.surum.to_string() && crate::ui::tema::ikincil(ui, app.m(M::GuncellemeAtla)).clicked() {
                                atla = true;
                            }
                        });
                    }
                }
            }
        }
        ui.add_space(2.0);
        // İkincil düğme: kenarı yukarıdaki sürüm yazısı ve aşağıdaki onay kutusuyla aynı sol hizada
        ui.horizontal(|ui| {
            let etkin = !app.guncelleme.mesgul() && !matches!(durum, Durum::Hazir { .. });
            if ikonlu_dugme(ui, Ikon::Yenile, app.m(M::GuncellemeDenetle), false, etkin).clicked() {
                denetle = true;
            }
            if matches!(durum, Durum::Hata(_)) && ui.link(egui::RichText::new(app.m(M::GuncellemeSayfa)).size(12.0)).clicked() {
                sayfa = Some(crate::guncelleme::SURUMLER_SAYFASI.to_string());
            }
        });
        let mut otomatik = app.ayarlar.guncelleme_denetle;
        if ui.checkbox(&mut otomatik, app.m(M::GuncellemeOtomatik)).changed() {
            app.ayarlar.guncelleme_denetle = otomatik;
            app.ayarlari_kaydet_sessiz();
        }
        aciklama(ui, app.m(M::GuncellemeGizlilik));
    });
    if denetle {
        app.guncellemeyi_denetle(&ctx);
    }
    if indir {
        app.guncelleme.indir(&ctx);
    }
    if uygula {
        app.guncellemeyi_uygula(&ctx);
    }
    if atla {
        app.guncellemeyi_atla();
    }
    if let Some(s) = sayfa {
        crate::kick::oauth::tarayicida_ac(&s);
    }
}

/// Ayarlar penceresinin sabit iç genişliği: sol menü + ayırıcı + sağ içerik
const SOL_GENISLIK: f32 = 136.0;
const SAG_GENISLIK: f32 = 444.0;

pub fn goster(app: &mut Uygulama, ctx: &egui::Context) {
    if !app.ayarlar_acik {
        return;
    }
    let mut acik = true;
    let (mut kaydet, mut sil, mut giris, mut cikis, mut oauth) = (false, false, false, false, false);
    // Pencere ekrana sığsın: içerik sütunu dar ekranda / büyük ölçekte daralır (en az 320), yükseklik de öyle
    let ekran = ctx.content_rect();
    let sag_genislik = (ekran.width() - SOL_GENISLIK - 9.0 - 32.0 - 48.0).clamp(320.0, SAG_GENISLIK);
    // Başlık çubuğu daha kompakt: üst/alt iç boşluk 10 (yanlar 16), başlık yazısı 18 pt
    egui::Window::new(k(app.m(M::AyarlarBaslik), 18.0))
        .open(&mut acik)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .frame(egui::Frame::window(&ctx.global_style()).inner_margin(egui::Margin { left: 16, right: 16, top: 10, bottom: 12 }))
        .show(ctx, |ui| {
            // Alt çubuk kaldırıldı: onun yeri içeriğe verildi
            let yukseklik = (ekran.height() - 130.0).clamp(220.0, 520.0);
            ui.add_space(4.0);
            ui.horizontal_top(|ui| {
                // Sol: kategoriler
                ui.vertical(|ui| {
                    ui.set_width(SOL_GENISLIK);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    // İki grup: ayarlar (Genel → Hesap) ve uygulama bilgisi (Hakkında), aralarında ince çizgi
                    for (s, simge, ad) in [
                        (AyarSekmesi::Genel, Ikon::Ayar, M::AyarGenel),
                        (AyarSekmesi::Gorunum, Ikon::Palet, M::AyarGorunum),
                        (AyarSekmesi::Video, Ikon::Video, M::AyarVideo),
                        (AyarSekmesi::Hesap, Ikon::Kisi, M::AyarHesap),
                        (AyarSekmesi::Hakkinda, Ikon::Bilgi, M::AyarHakkinda),
                    ] {
                        if s == AyarSekmesi::Hakkinda {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(SOL_GENISLIK, 13.0), egui::Sense::hover());
                            ui.painter().hline(r.left() + 10.0..=r.right() - 10.0, r.center().y, egui::Stroke::new(1.0, CIZGI()));
                        }
                        if sekme_dugmesi(ui, simge, app.m(ad), app.ayar_sekmesi == s) {
                            app.ayar_sekmesi = s;
                        }
                    }
                });
                // Ayırıcı çizgi (egui'nin separator'ı yatay düzende tüm yüksekliği kaplar)
                let (r, _) = ui.allocate_exact_size(egui::vec2(9.0, yukseklik), egui::Sense::hover());
                ui.painter().vline(r.center().x, r.y_range(), egui::Stroke::new(1.0, crate::ui::tema::CIZGI()));
                // Sağ: seçili kategorinin ayarları
                ui.vertical(|ui| {
                    ui.set_width(sag_genislik);
                    ui.set_max_width(sag_genislik);
                    ui.set_min_height(yukseklik);
                    // İnce kaydırma çubuğu: yalnızca tutamaç görünür (ray zemini yok)
                    let kc = &mut ui.spacing_mut().scroll;
                    kc.bar_width = 5.0;
                    kc.bar_inner_margin = 6.0;
                    kc.dormant_background_opacity = 0.0;
                    kc.active_background_opacity = 0.0;
                    kc.interact_background_opacity = 0.0;
                    crate::ui::tema::kaydirma(ui, egui::ScrollArea::vertical().max_height(yukseklik).auto_shrink([false, true]), |ui| {
                        // Sağda kaydırma çubuğundan, altta pencere kenarından pay: kartlar çubuğa yapışmaz, en alttaki
                        // içerik kaydırınca pencere kenarına dayanmadan rahatça görünür
                        egui::Frame::new().inner_margin(egui::Margin { left: 0, right: 4, top: 4, bottom: 16 }).show(ui, |ui| {
                            // Onay kutusu, açılır liste ve metin alanları kart zemininde kaybolmasın: ince kenarlık
                            let kenar = egui::Stroke::new(1.0, CIZGI().lerp_to_gamma(SOLUK(), 0.35));
                            ui.visuals_mut().widgets.inactive.bg_stroke = kenar;
                            ui.visuals_mut().widgets.hovered.bg_stroke = egui::Stroke::new(1.0, SOLUK());
                            match app.ayar_sekmesi {
                                AyarSekmesi::Genel => {
                                    bolum(ui, Ikon::Dunya, app.m(M::DilEtiketi));
                                    let onceki = app.ayarlar.dil;
                                    egui::ComboBox::from_id_salt("dil").selected_text(app.ayarlar.dil.ad()).width(200.0).show_ui(ui, |ui| {
                                        for d in Dil::TUMU {
                                            ui.selectable_value(&mut app.ayarlar.dil, *d, d.ad());
                                        }
                                    });
                                    if app.ayarlar.dil != onceki {
                                        app.dil_sec(app.ayarlar.dil);
                                    }
                                    aciklama(ui, app.m(M::DilAciklama));
                                    bolum(ui, Ikon::Disk, app.m(M::OnbellekBaslik));
                                    aciklama(ui, app.m(M::OnbellekAciklama));
                                    ui.add_space(4.0);
                                    if crate::ui::tema::ikincil(ui, app.m(M::OnbellekTemizle)).clicked() {
                                        app.onbellegi_temizle();
                                    }
                                    bolum(ui, Ikon::Baglanti, app.m(M::ResmiOlmayanBaslik));
                                    aciklama(ui, app.m(M::ResmiOlmayanAciklama));
                                }
                                AyarSekmesi::Gorunum => {
                                    bolum(ui, Ikon::Palet, app.m(M::TemaBaslik));
                                    use crate::ui::tema::TemaTuru;
                                    let temalar = [
                                        (TemaTuru::Amoled, M::TemaAmoled, M::TemaAmoledAciklama),
                                        (TemaTuru::Siyah, M::TemaSiyah, M::TemaSiyahAciklama),
                                        (TemaTuru::Beyaz, M::TemaBeyaz, M::TemaBeyazAciklama),
                                    ];
                                    // Seçiciler: üçü de eşit genişlikte (dengeli sıra); seçili olan yeşil dolgulu
                                    let secenekler: Vec<(&str, bool)> = temalar.iter().map(|(t, ad, _)| (app.m(*ad), app.ayarlar.tema == *t)).collect();
                                    if let Some(i) = secim_sirasi(ui, &secenekler) {
                                        app.tema_sec(ui.ctx(), temalar[i].0);
                                    }
                                    // Üç temanın kısa özeti: kartta, ad sütunu sabit genişlikte → açıklamalar aynı hizadan başlar
                                    ui.add_space(4.0);
                                    let ad_w = temalar
                                        .iter()
                                        .map(|(_, ad, _)| ui.painter().layout_no_wrap(app.m(*ad).to_owned(), egui::FontId::new(12.5, yari()), METIN()).size().x)
                                        .fold(0.0_f32, f32::max)
                                        + 14.0;
                                    kart().inner_margin(egui::Margin::symmetric(KART_IC, 12)).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.spacing_mut().item_spacing.y = 8.0;
                                        for (t, ad, acik) in temalar {
                                            let secili = app.ayarlar.tema == t;
                                            ui.horizontal_top(|ui| {
                                                ui.spacing_mut().item_spacing.x = 0.0;
                                                ui.allocate_ui_with_layout(egui::vec2(ad_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                                                    ui.set_width(ad_w);
                                                    ui.label(y(app.m(ad), 12.5).color(if secili { VURGU() } else { METIN() }));
                                                });
                                                ui.vertical(|ui| {
                                                    ui.set_width(ui.available_width());
                                                    ui.add(egui::Label::new(egui::RichText::new(app.m(acik)).color(ikincil_renk()).size(12.5)).wrap());
                                                });
                                            });
                                        }
                                    });
                                    // Arayüz boyutu: standart (%100 = eski %140) etrafında %70–%130
                                    bolum(ui, Ikon::Buyut, app.m(M::ArayuzOlcegi));
                                    olcek_karti(ui, app);
                                    ui.add_space(6.0);
                                    aciklama(ui, app.m(M::ArayuzOlcegiAciklama));
                                }
                                AyarSekmesi::Hakkinda => hakkinda(ui, app),
                                AyarSekmesi::Video => {
                                    // Video her zaman açık (uygulamanın asıl işi); yalnızca görüntü/ses seçimi var
                                    bolum(ui, Ikon::Kulaklik, app.m(M::OynatmaModu));
                                    let mut ses = app.ayarlar.ses_modu;
                                    if let Some(i) = secim_sirasi(ui, &[(app.m(M::ModVideo), !ses), (app.m(M::ModSes), ses)]) {
                                        ses = i == 1;
                                    }
                                    ui.add_space(2.0);
                                    if ses != app.ayarlar.ses_modu {
                                        app.ses_modu_ayarla(ui.ctx(), ses);
                                    }
                                    aciklama(ui, app.m(M::OynatmaModuAciklama));
                                    // Canlı gecikme: düşük gecikme / kararlı
                                    bolum(ui, Ikon::Ekran, app.m(M::GecikmeBaslik));
                                    let mut dusuk = app.ayarlar.dusuk_gecikme;
                                    if let Some(i) = secim_sirasi(ui, &[(app.m(M::GecikmeDusuk), dusuk), (app.m(M::GecikmeKararli), !dusuk)]) {
                                        dusuk = i == 0;
                                    }
                                    ui.add_space(2.0);
                                    if dusuk != app.ayarlar.dusuk_gecikme {
                                        app.gecikme_modu_ayarla(ui.ctx(), dusuk);
                                    }
                                    aciklama(ui, app.m(M::GecikmeAciklama));
                                }
                                AyarSekmesi::Hesap => {
                                    // 1) Kick hesabı: standart giriş (geliştirici uygulaması gerekmez)
                                    bolum(ui, Ikon::Kisi, app.m(M::HesapKick));
                                    match (app.oturum_kullanici.clone(), app.giris_bekleniyor) {
                                        (Some(ad), _) => {
                                            ui.horizontal(|ui| {
                                                ui.label(egui::RichText::new(format!("{}: ", app.m(M::GirisYapildi))).color(ikincil_renk()));
                                                ui.label(crate::ui::tema::y(ad, 14.0).color(VURGU()));
                                                if crate::ui::tema::ikincil(ui, app.m(M::CikisYap)).clicked() {
                                                    cikis = true;
                                                }
                                            });
                                            let tur = if app.oturum_web { app.m(M::OturumTuruWeb) } else { app.m(M::OturumTuruOauth) };
                                            aciklama(ui, tur);
                                            if app.web_oturum_kayitli() {
                                                ui.add_space(4.0);
                                                ui.horizontal(|ui| {
                                                    if app.takip_cekiliyor {
                                                        ui.spinner();
                                                    } else if crate::ui::tema::ikincil(ui, app.m(M::WebOturumSimdi)).clicked() {
                                                        app.takip_cek();
                                                    }
                                                });
                                            }
                                        }
                                        (None, true) => {
                                            ui.horizontal(|ui| {
                                                ui.spinner();
                                                ui.label(app.m(M::GirisBekleniyor));
                                            });
                                        }
                                        (None, false) => {
                                            aciklama(ui, app.m(M::GirisAciklama));
                                            ui.add_space(4.0);
                                            if crate::ui::tema::birincil(ui, app.m(M::GirisYap)).clicked() {
                                                giris = true;
                                            }
                                        }
                                    }

                                    // 2) Gelişmiş, isteğe bağlı: kendi Kick geliştirici uygulaması (resmî API, OAuth)
                                    ui.add_space(BOLUM_UST);
                                    egui::CollapsingHeader::new(crate::ui::tema::y(app.m(M::GelismisBaslik), 13.5))
                                        .id_salt("gelismis_oauth")
                                        .default_open(app.secret_kayitli)
                                        .show(ui, |ui| {
                                            ui.horizontal_top(|ui| {
                                                let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                                                ikon::ciz(ui.painter(), r, Ikon::Anahtar, SOLUK());
                                                ui.vertical(|ui| aciklama(ui, app.m(M::HesapsizBilgi)));
                                            });
                                            ui.add_space(4.0);
                                            egui::Grid::new("kimlik").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                                                ui.label(app.m(M::ClientIdEtiket));
                                                let ipucu = app.m(M::ClientIdIpucu);
                                                ui.add(egui::TextEdit::singleline(&mut app.ayarlar.client_id).hint_text(ipucu).desired_width(250.0));
                                                ui.end_row();
                                                ui.label(app.m(M::ClientSecretEtiket));
                                                let ipucu = app.m(M::SecretIpucu);
                                                ui.add(
                                                    egui::TextEdit::singleline(&mut app.secret_girdisi).password(true).hint_text(ipucu).desired_width(250.0),
                                                );
                                                ui.end_row();
                                            });
                                            ui.horizontal(|ui| {
                                                if app.secret_kayitli {
                                                    ui.label(egui::RichText::new(app.m(M::SecretKayitli)).color(VURGU()).size(12.0));
                                                    if crate::ui::tema::ikincil(ui, app.m(M::SecretSil)).clicked() {
                                                        sil = true;
                                                    }
                                                } else {
                                                    ui.label(egui::RichText::new(app.m(M::SecretYok)).color(ikincil_renk()).size(12.0));
                                                }
                                            });
                                            aciklama(ui, app.m(M::SecretBilgi));
                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                if crate::ui::tema::birincil(ui, app.m(M::Kaydet)).clicked() {
                                                    kaydet = true;
                                                }
                                                if app.oturum_kullanici.is_none()
                                                    && ui
                                                        .add_enabled_ui(app.kimlik_hazir(), |ui| crate::ui::tema::ikincil(ui, app.m(M::OauthGiris)))
                                                        .inner
                                                        .clicked()
                                                {
                                                    oauth = true;
                                                }
                                            });
                                            if app.oturum_kullanici.is_none() && !app.kimlik_hazir() {
                                                ui.label(egui::RichText::new(app.m(M::GirisOnce)).color(UYARI()).size(12.0));
                                            }
                                        });
                                }
                            }
                        });
                    });
                });
            });
            // Alt çubuk yok: pencere sağ üstteki çarpıyla kapanır (ayrı "Kapat" düğmesi aynı işi yapıyordu)
        });
    if sil {
        app.secret_sil();
    }
    if giris {
        app.giris_yap();
    }
    if oauth {
        app.oauth_giris_yap();
    }
    if cikis {
        app.cikis_yap();
    }
    if kaydet {
        app.kimlik_kaydet();
    }
    if !acik {
        app.secret_girdisi.clear();
        app.ayarlar_acik = false;
    }
}
