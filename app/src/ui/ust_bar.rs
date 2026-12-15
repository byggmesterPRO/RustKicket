//! Üst çubuk: logo, kanal arama, Keşfet ve Ayarlar.

use crate::app::{Sayfa, Uygulama};
use crate::localization::M;
use crate::ui::ikon::{self, Ikon};
use crate::ui::tema::{self, CIZGI, PANEL, SOLUK, VURGU, YUZEY};
use eframe::egui;

pub fn goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    let cerceve = egui::Frame::new().fill(PANEL()).inner_margin(egui::Margin::symmetric(12, 0)).stroke(egui::Stroke::new(1.0, CIZGI()));
    egui::Panel::top("ust_bar").exact_size(56.0).frame(cerceve).show(ui, |ui| {
        let tam = ui.max_rect();
        ui.horizontal_centered(|ui| {
            let ipucu = if app.ayarlar.sol_panel_acik { app.m(M::PaneliDaralt) } else { app.m(M::PaneliGenislet) };
            if ikon::dugme(ui, Ikon::Menu, 34.0, ipucu).clicked() {
                app.ayarlar.sol_panel_acik = !app.ayarlar.sol_panel_acik;
                app.ayarlari_kaydet_sessiz();
            }
            ui.add_space(4.0);
            let logo = ui.add(egui::Label::new(tema::k("Rust", 21.0)).sense(egui::Sense::click()));
            ui.add_space(-ui.spacing().item_spacing.x);
            let logo2 = ui.add(egui::Label::new(tema::k("Kicket", 21.0).color(VURGU())).sense(egui::Sense::click()));
            if logo.clicked() || logo2.clicked() {
                app.sayfaya_git(Sayfa::Kesfet);
            }

            // Ortalanmış arama kutusu
            let genislik = (tam.width() * 0.36).clamp(240.0, 480.0);
            let kutu_rect = egui::Rect::from_center_size(egui::pos2(tam.center().x, tam.center().y), egui::vec2(genislik, 36.0));
            let mut kutu_ui = ui.new_child(egui::UiBuilder::new().max_rect(kutu_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
            egui::Frame::new().fill(YUZEY()).corner_radius(10.0).inner_margin(egui::Margin { left: 34, right: 10, top: 0, bottom: 0 }).show(
                &mut kutu_ui,
                |ui| {
                    ui.set_min_size(egui::vec2(genislik - 44.0, 36.0));
                    let ipucu = app.m(M::AramaIpucu);
                    let cevap = ui.add(
                        egui::TextEdit::singleline(&mut app.arama)
                            .hint_text(egui::RichText::new(ipucu).color(SOLUK()))
                            .frame(egui::Frame::NONE)
                            .desired_width(f32::INFINITY)
                            .align(egui::Align2::LEFT_CENTER),
                    );
                    if cevap.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        app.kanal_ara();
                    }
                    if cevap.has_focus() {
                        ui.painter().rect_stroke(kutu_rect, 10.0, egui::Stroke::new(1.0, VURGU().linear_multiply(0.7)), egui::StrokeKind::Inside);
                    }
                },
            );
            let ikon_r = egui::Rect::from_center_size(kutu_rect.left_center() + egui::vec2(18.0, 0.0), egui::vec2(16.0, 16.0));
            if app.araniyor {
                kutu_ui.put(ikon_r, egui::Spinner::new().size(14.0));
            } else {
                ikon::ciz(ui.painter(), ikon_r, Ikon::Ara, SOLUK());
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                match app.oturum_kullanici.clone() {
                    Some(ad) => {
                        let gal = ui.painter().layout_no_wrap(ad.clone(), egui::FontId::new(13.5, tema::yari()), tema::METIN());
                        let (r, cevap) = ui.allocate_exact_size(egui::vec2(gal.size().x + 46.0, 34.0), egui::Sense::click());
                        ui.painter().rect_filled(r, 17.0, if cevap.hovered() { tema::YUZEY_UST() } else { YUZEY() });
                        tema::avatar_ciz(ui, egui::pos2(r.left() + 17.0, r.center().y), 13.0, None, &ad);
                        ui.painter().galley(egui::pos2(r.left() + 36.0, r.center().y - gal.size().y / 2.0), gal, tema::METIN());
                        let cevap = cevap.on_hover_text(app.m(M::HesapKick));
                        hesap_menusu(app, &cevap);
                    }
                    None if !app.giris_bekleniyor && !app.ayarlar.hesaplar.is_empty() => {
                        // Oturum kapalı ama kayıtlı hesaplar var: giriş düğmesi hesap menüsünü açar
                        let cevap = tema::birincil(ui, app.m(M::GirisYapKisa));
                        hesap_menusu(app, &cevap);
                    }
                    None => {
                        if app.giris_bekleniyor {
                            let c = ui.add(egui::Spinner::new()).interact(egui::Sense::click()).on_hover_text(app.m(M::GirisTekrarAc));
                            if c.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if c.clicked() {
                                app.giris_yap();
                            }
                        } else if tema::birincil(ui, app.m(M::GirisYapKisa)).clicked() {
                            app.giris_yap();
                        }
                    }
                }
                if ikon::dugme(ui, Ikon::Ayar, 34.0, app.m(M::Ayarlar)).clicked() {
                    app.ayarlar_acik = true;
                }
                // Ana sayfanın (Gözat) yenile düğmesi: Ayarlar'ın hemen solunda
                if app.sayfa == Sayfa::Kesfet {
                    ui.add_space(2.0);
                    if ikon::yenile_dugmesi(ui, 34.0, app.gozat_yukleniyor(), false, app.m(M::Yenile)).clicked() {
                        app.yayinlari_yenile();
                    }
                } else if app.sayfa == Sayfa::Takip && (app.kick_listesi_var() || !app.yerel.liste.is_empty()) {
                    ui.add_space(2.0);
                    let yukleniyor = app.takip_yukleniyor || app.takip_cekiliyor || app.yerel_yukleniyor;
                    if ikon::yenile_dugmesi(ui, 34.0, yukleniyor, false, app.m(M::Yenile)).clicked() {
                        // Elle yenileme: Kick takipleri (girişliyse) ve yerel favoriler (tek toplu istek)
                        if app.kick_listesi_var() {
                            app.takip_yenile();
                        }
                        app.yerel_yenile();
                    }
                }
            });
        });
    });
}

const CIKIS_RENGI: egui::Color32 = egui::Color32::from_rgb(240, 90, 90);
const MENU_GENISLIK: f32 = 230.0;

/// Hesap menüsü. Oturum açıkken: hesap kartı (avatar, ad, "Kick hesabı") ve Çıkış yap
/// (Ayarlar yalnızca üst çubuktaki çark simgesinde; oturum kapalıyken de erişilebilmesi için).
/// Oturum kapalıyken: kayıtlı hesapla tek tıkla devam (tarayıcısız) ve Giriş yap.
/// Aynı anda tek hesap açık olduğu için "Hesap değiştir" başlığı ve hesap listesi oturum açıkken gösterilmez.
fn hesap_menusu(app: &mut Uygulama, cevap: &egui::Response) {
    let mut gec: Option<u64> = None;
    let mut kaldir: Option<u64> = None;
    let mut giris = false;
    let mut cikis = false;
    let menu = egui::Popup::menu(cevap)
        .frame(egui::Frame::new().fill(PANEL()).stroke(egui::Stroke::new(1.0, CIZGI())).corner_radius(12.0).inner_margin(egui::Margin::same(6)));
    menu.show(|ui| {
        ui.set_width(MENU_GENISLIK);
        ui.spacing_mut().item_spacing.y = 2.0;
        match app.oturum_kullanici.clone() {
            Some(ad) => {
                // Hesap kartı
                let (r, _) = ui.allocate_exact_size(egui::vec2(MENU_GENISLIK, 56.0), egui::Sense::hover());
                tema::avatar_ciz(ui, egui::pos2(r.left() + 26.0, r.center().y), 18.0, None, &ad);
                let p = ui.painter();
                let ad_gal = p.layout(ad, egui::FontId::new(14.5, tema::yari()), tema::METIN(), MENU_GENISLIK - 64.0);
                let alt_gal = p.layout_no_wrap(app.m(M::HesapKick).to_string(), egui::FontId::proportional(12.0), SOLUK());
                let toplam = ad_gal.size().y + 2.0 + alt_gal.size().y;
                let x = r.left() + 54.0;
                let ust = r.center().y - toplam / 2.0;
                let alt_y = ust + ad_gal.size().y + 2.0;
                p.galley(egui::pos2(x, ust), ad_gal, tema::METIN());
                p.galley(egui::pos2(x, alt_y), alt_gal, SOLUK());
                ayirici(ui);
                if menu_ogesi(ui, Ikon::SolOk, app.m(M::CikisYap), Some(CIKIS_RENGI)).clicked() {
                    cikis = true;
                }
            }
            None => {
                // Kayıtlı hesaplar: tıklayınca tarayıcı açmadan o hesapla devam edilir
                for h in app.ayarlar.hesaplar.clone() {
                    let (r, c) = ui.allocate_exact_size(egui::vec2(MENU_GENISLIK, 44.0), egui::Sense::click());
                    let kaldir_r = egui::Rect::from_center_size(egui::pos2(r.right() - 18.0, r.center().y), egui::vec2(24.0, 24.0));
                    let kaldir_c = ui.interact(kaldir_r, c.id.with("kaldir"), egui::Sense::click()).on_hover_text(app.m(M::HesabiKaldir));
                    let ustunde = c.hovered() || kaldir_c.hovered();
                    if ustunde {
                        ui.painter().rect_filled(r, 8.0, tema::YUZEY_UST());
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    tema::avatar_ciz(ui, egui::pos2(r.left() + 22.0, r.center().y), 14.0, None, &h.ad);
                    let gal = ui.painter().layout(h.ad.clone(), egui::FontId::new(13.5, tema::yari()), tema::METIN(), MENU_GENISLIK - 84.0);
                    ui.painter().galley(egui::pos2(r.left() + 44.0, r.center().y - gal.size().y / 2.0), gal, tema::METIN());
                    if ustunde {
                        let renk = if kaldir_c.hovered() { tema::METIN() } else { SOLUK() };
                        ikon::ciz(ui.painter(), kaldir_r.shrink(6.0), Ikon::Kapat, renk);
                    }
                    if kaldir_c.clicked() {
                        kaldir = Some(h.id);
                    } else if c.clicked() {
                        gec = Some(h.id);
                    }
                }
                ayirici(ui);
                if menu_ogesi(ui, Ikon::Kisi, app.m(M::GirisYapKisa), None).clicked() {
                    giris = true;
                }
            }
        }
    });
    if let Some(id) = gec {
        app.hesap_degistir(id);
    } else if let Some(id) = kaldir {
        app.hesabi_kaldir(id);
    } else if giris {
        app.giris_yap();
    } else if cikis {
        app.cikis_yap();
    }
}

/// Menüde ince yatay çizgi (egui separator'ından daha sade, kenarlardan içeride)
fn ayirici(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(MENU_GENISLIK, 9.0), egui::Sense::hover());
    ui.painter().hline(r.left() + 6.0..=r.right() - 6.0, r.center().y, egui::Stroke::new(1.0, CIZGI()));
}

/// Simgeli, tam genişlikte menü satırı; üstüne gelince yuvarlatılmış zemin. `renk` verilirse (ör. çıkış) simge ve yazı o renkte.
fn menu_ogesi(ui: &mut egui::Ui, simge: Ikon, metin: &str, renk: Option<egui::Color32>) -> egui::Response {
    let (r, c) = ui.allocate_exact_size(egui::vec2(MENU_GENISLIK, 36.0), egui::Sense::click());
    let ustunde = c.hovered() || c.has_focus();
    if ustunde {
        let zemin = match renk {
            Some(k) => k.linear_multiply(0.12),
            None => tema::YUZEY_UST(),
        };
        ui.painter().rect_filled(r, 8.0, zemin);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let yazi_rengi = renk.unwrap_or(tema::METIN());
    let simge_rengi = renk.unwrap_or(if ustunde { tema::METIN() } else { SOLUK() });
    let ikon_r = egui::Rect::from_center_size(egui::pos2(r.left() + 20.0, r.center().y), egui::vec2(16.0, 16.0));
    ikon::ciz(ui.painter(), ikon_r, simge, simge_rengi);
    let gal = ui.painter().layout_no_wrap(metin.to_string(), egui::FontId::new(13.5, tema::yari()), yazi_rengi);
    ui.painter().galley(egui::pos2(r.left() + 40.0, r.center().y - gal.size().y / 2.0), gal, yazi_rengi);
    c.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, metin));
    c
}
