//! Sağ panel: canlı sohbet (okuma: resmî olmayan Centrifugo; yazma: giriş ile).

use crate::app::Uygulama;
use crate::kick::sohbet::{Parca, Rozet, SohbetDurumu};
use crate::kick::sohbet_kurali::{dakika_metni, saniye_metni, Kilit};
use crate::localization::M;
use crate::ui::ikon::{self, Ikon};
use crate::ui::tema::{self, CANLI, CIZGI, PANEL, SOLUK, UYARI, VURGU, YUZEY, YUZEY_UST};
use eframe::egui::{self, Color32};

/// Video oynarken her karede yeniden çizildiği için yalnızca son mesajlar çizilir
const CIZILEN_MESAJ: usize = 100;
/// Görünür alanın bu kadar dışına kadar olan mesajlar yine çizilir (kaydırırken kenarda boşluk görünmesin)
const EKRAN_DISI_PAYI: f32 = 120.0;

fn rozet(app: &Uygulama, tur: &str) -> Option<(&'static str, Color32)> {
    let (m, renk) = match tur {
        "broadcaster" => (M::RozetYayinci, CANLI),
        "moderator" => (M::RozetMod, Color32::from_rgb(0x00, 0xA8, 0xE8)),
        "vip" => (M::RozetVip, Color32::from_rgb(0xE8, 0x9F, 0x00)),
        "og" => (M::RozetOg, Color32::from_rgb(0x8A, 0x5C, 0xF6)),
        "subscriber" => (M::RozetAbone, tema::VURGU_KOYU()),
        "founder" => (M::RozetKurucu, Color32::from_rgb(0xE8, 0x6A, 0x00)),
        "verified" => (M::RozetOnayli, Color32::from_rgb(0x1E, 0xB8, 0x5A)),
        "sub_gifter" => (M::RozetHediye, Color32::from_rgb(0xD9, 0x46, 0x8E)),
        "staff" => (M::RozetKick, tema::VURGU_KOYU()),
        _ => return None,
    };
    Some((app.m(m), renk))
}

fn rozet_ciz(ui: &mut egui::Ui, ad: &str, renk: Color32) {
    let gal = ui.painter().layout_no_wrap(ad.to_string(), egui::FontId::new(9.5, tema::kalin()), Color32::WHITE);
    let (r, _) = ui.allocate_exact_size(gal.size() + egui::vec2(8.0, 4.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 4.0, renk);
    ui.painter().galley(r.min + egui::vec2(4.0, 2.0), gal, Color32::WHITE);
}

/// Resimli rozetin ekrandaki yüksekliği (Kick sohbetindeki gibi metin boyunda)
const ROZET_H: f32 = 16.0;

/// Resimli rozet: bellekteki resim hazırsa çizilir (dönüş true); değilse yer ayrılmaz (dönüş false)
fn resim_rozeti(ui: &mut egui::Ui, a: &Uygulama, url: &str, ipucu: &str) -> bool {
    let Some(crate::app::Resim { durum: crate::app::ResimDurumu::Hazir(d), .. }) = a.resimler.get(url) else { return false };
    let [w, h] = d.resolution();
    let boyut = egui::vec2(w as f32 * ROZET_H / h.max(1) as f32, ROZET_H);
    let c = ui.add(egui::Image::from_texture(egui::load::SizedTexture::new(d.id(), boyut)));
    if !ipucu.is_empty() {
        c.on_hover_text(ipucu);
    }
    true
}

pub fn goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    let cerceve = egui::Frame::new().fill(PANEL()).inner_margin(egui::Margin::symmetric(0, 0)).stroke(egui::Stroke::new(1.0, CIZGI()));
    egui::Panel::right("sohbet").resizable(true).default_size(340.0).size_range(280.0..=520.0).frame(cerceve).show(ui, |ui| {
        // Başlık: solda daraltma düğmesi (sohbeti gizler) ve "Sohbet"; bağlantı durumu yalnızca bağlı değilken
        // görünür (bağlıyken yazı yok); sağda sohbet kuralları düğmesi
        egui::Panel::top("sohbet_baslik")
            .exact_size(44.0)
            .frame(egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 10, top: 0, bottom: 0 }).stroke(egui::Stroke::new(1.0, CIZGI())))
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if ikon::dugme(ui, Ikon::PaneliDaralt, 28.0, app.m(M::SohbetiGizle)).clicked() {
                        app.ayarlar.sohbet_paneli_acik = false;
                        app.ayarlari_kaydet_sessiz();
                    }
                    ui.label(tema::k(app.m(M::SohbetBasligi), 14.0));
                    let durum = match app.sohbet_durumu {
                        Some(SohbetDurumu::Bagli) => None,
                        Some(SohbetDurumu::Koptu) => Some((app.m(M::SohbetKoptu), UYARI())),
                        Some(SohbetDurumu::Engellendi) => Some((app.m(M::SohbetEngellendi), CANLI)),
                        _ => Some((app.m(M::SohbetBaglaniyor), SOLUK())),
                    };
                    if let Some((durum, renk)) = durum {
                        ui.add_space(2.0);
                        let (r, _) = ui.allocate_exact_size(egui::vec2(6.0, 6.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 3.0, renk);
                        ui.add(egui::Label::new(egui::RichText::new(durum).size(11.5).color(renk)).truncate());
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        bilgi_dugmesi(app, ui);
                    });
                });
            });
        // Mesaj yazma alanı: yuvarlatılmış kutu (odakta vurgu çizgisi), içinde metin ve sağ altta gönder
        // düğmesi. Uzun mesaj en çok 4 satıra kadar büyür; Enter gönderir (Kick sohbeti tek satırlıdır,
        // satır sonları boşluğa çevrilir). Giriş yokken kutu kilitli, altında tek satır açıklama + giriş.
        egui::Panel::bottom("mesaj_alani")
            .frame(
                egui::Frame::new()
                    .fill(PANEL())
                    .inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 12 })
                    .stroke(egui::Stroke::new(1.0, CIZGI())),
            )
            .show(ui, |ui| {
                mesaj_alani(app, ui);
            });

        tema::kaydirma(ui, egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]), |ui| {
            ui.add_space(6.0);
            if app.sohbet.is_empty() {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_space(14.0);
                    ui.label(tema::s(app.m(M::SohbetBos), 13.0));
                });
            }
            let bas = app.sohbet.len().saturating_sub(CIZILEN_MESAJ);
            let mut istenen: Vec<u64> = Vec::new();
            // Bu karede çizilen ya da beklenen rozet resimleri: kare sonunda istenir / "kullanıldı" diye işaretlenir
            // (çizilmeyen rozet birkaç dakika sonra bellekten atılır; diske hiç yazılmaz)
            let mut rozet_resimleri: Vec<String> = Vec::new();
            // Kopyalamadan oku (her video karesinde yeniden çizilir)
            let a: &Uygulama = app;
            let kanal = a.v2.clone();
            let genislik = ui.available_width();
            for m in a.sohbet.iter().skip(bas) {
                // Ekran dışındaki mesaj (bu genişlikte daha önce çizildiyse): yerleştirilmez, yalnızca yüksekliği kadar
                // yer ayrılır. Sohbet her video karesinde çizildiği için görünmeyen ~80 mesajın metin/rozet/emote
                // yerleşimi her karede boşuna yapılıyordu. Görünür olunca yeniden çizilir ve ölçüsü güncellenir.
                let [olculen_g, olculen_h] = m.cizim_olcusu.get();
                if olculen_h > 0.0 && (olculen_g - genislik).abs() < 0.5 {
                    let yer = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(genislik, olculen_h));
                    if !ui.is_rect_visible(yer.expand(EKRAN_DISI_PAYI)) {
                        ui.allocate_space(egui::vec2(1.0, olculen_h));
                        continue;
                    }
                }
                let cizilen = egui::Frame::new().inner_margin(egui::Margin { left: 14, right: 10, top: 2, bottom: 2 }).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 1.0);
                    // Satır yüksekliği metin kadar olsun (varsayılan 32 px etkileşim yüksekliği değil)
                    ui.spacing_mut().interact_size.y = 18.0;
                    ui.horizontal_wrapped(|ui| {
                        for r in &m.rozetler {
                            match r {
                                Rozet::Tur(t) => {
                                    if let Some((ad, renk)) = rozet(a, t) {
                                        rozet_ciz(ui, ad, renk);
                                    }
                                }
                                // Kanalın kendi abone rozeti (süreye göre); kanalın rozeti yoksa ya da resim henüz
                                // gelmediyse yazılı "Abone" etiketi
                                Rozet::Abone { ay } => {
                                    let ipucu = format!("{} · {ay}", a.m(M::RozetAbone));
                                    let url = kanal.as_deref().and_then(|k| k.abone_rozeti(*ay));
                                    let cizildi = url.is_some_and(|u| resim_rozeti(ui, a, u, &ipucu));
                                    if let Some(u) = url {
                                        rozet_resimleri.push(u.to_string());
                                    }
                                    if !cizildi {
                                        if let Some((ad, renk)) = rozet(a, "subscriber") {
                                            rozet_ciz(ui, ad, renk);
                                        }
                                    }
                                }
                                Rozet::Resim { url, ad } => {
                                    resim_rozeti(ui, a, url, ad);
                                    rozet_resimleri.push(url.clone());
                                }
                            }
                        }
                        let renk = tema::okunur(m.renk.map(|[r, g, b]| Color32::from_rgb(r, g, b)).unwrap_or(VURGU()));
                        ui.label(tema::y(format!("{}:", m.kullanici), 13.5).color(renk));
                        for p in &m.parcalar {
                            match p {
                                Parca::Metin(t) => {
                                    let t = t.trim();
                                    if !t.is_empty() {
                                        ui.label(egui::RichText::new(t).size(13.5));
                                    }
                                }
                                Parca::Emote { id, ad } => match a.emoteler.get(id) {
                                    Some(crate::app::ResimDurumu::Hazir(d)) => {
                                        let [w, h] = d.resolution();
                                        let olcek = 26.0 / h.max(1) as f32;
                                        ui.add(egui::Image::from_texture(egui::load::SizedTexture::new(d.id(), egui::vec2(w as f32 * olcek, 26.0))))
                                            .on_hover_text(ad);
                                    }
                                    durum => {
                                        if durum.is_none() {
                                            istenen.push(*id);
                                        }
                                        ui.label(egui::RichText::new(ad).size(13.0).italics().color(SOLUK()));
                                    }
                                },
                            }
                        }
                    });
                });
                m.cizim_olcusu.set([genislik, cizilen.response.rect.height()]);
            }
            for id in istenen {
                let _ = app.emote(id);
            }
            rozet_resimleri.sort_unstable();
            rozet_resimleri.dedup();
            for url in rozet_resimleri {
                let _ = app.resim(&url, crate::arkaplan::ResimTuru::Rozet);
            }
            ui.add_space(6.0);
        });
    });
}

const MESAJ_SINIRI: usize = 500;

/// Kilidin kullanıcıya gösterilen sebebi
fn kilit_metni(app: &Uygulama, k: &Kilit) -> String {
    match k {
        Kilit::Acik => String::new(),
        Kilit::KaliciYasak => app.m(M::SohbetKilitYasak).to_string(),
        Kilit::Susturuldu { kalan_sn } => app.m(M::SohbetKilitSusturma).replace("{}", &saniye_metni(*kalan_sn)),
        Kilit::SadeceAbone => app.m(M::SohbetKilitAbone).to_string(),
        Kilit::TakipGerekli => app.m(M::SohbetKilitTakip).to_string(),
        Kilit::TakipSuresi { kalan_dk } => app.m(M::SohbetKilitTakipSure).replace("{}", &dakika_metni(*kalan_dk)),
    }
}

/// Sohbetin etkin modları (takipçi / abone / emote / yavaş). Boşsa sohbet herkese açık.
fn etkin_modlar(app: &Uygulama) -> Vec<String> {
    let Some(a) = app.sohbet_ayar.as_ref() else { return Vec::new() };
    let mut m = Vec::new();
    if a.abone_modu {
        m.push(app.m(M::SohbetAboneModu).to_string());
    }
    if a.takipci_modu {
        let mut h = app.m(M::SohbetTakipciModu).to_string();
        if a.takip_dk > 0 {
            h.push_str(&format!(" · {}", dakika_metni(a.takip_dk)));
        }
        m.push(h);
    }
    if a.emote_modu {
        m.push(app.m(M::SohbetEmoteModu).to_string());
    }
    if a.yavas_sn > 0 {
        m.push(app.m(M::SohbetYavasMod).replace("{}", &saniye_metni(a.yavas_sn as i64)));
    }
    m
}

/// Başlıktaki (i) düğmesi: tıklanınca sohbet kurallarını küçük bir pencerede gösterir (alanı kalabalıklaştırmaz)
fn bilgi_dugmesi(app: &Uygulama, ui: &mut egui::Ui) {
    if app.sohbet_ayar.is_none() {
        return;
    }
    let modlar = etkin_modlar(app);
    let renk = if modlar.is_empty() { SOLUK() } else { tema::METIN() };
    let (r, cevap) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::click());
    if cevap.hovered() {
        ui.painter().rect_filled(r, 7.0, YUZEY_UST());
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ikon::ciz(ui.painter(), r.shrink(6.0), Ikon::Bilgi, renk);
    let cevap = cevap.on_hover_text(app.m(M::SohbetKurallari));
    egui::Popup::menu(&cevap).show(|ui| {
        ui.set_min_width(200.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(tema::y(app.m(M::SohbetKurallari), 13.0));
        ui.add_space(4.0);
        if modlar.is_empty() {
            ui.label(egui::RichText::new(app.m(M::SohbetHerkeseAcik)).size(12.5).color(SOLUK()));
        }
        for m in modlar {
            ui.horizontal(|ui| {
                let (d, _) = ui.allocate_exact_size(egui::vec2(6.0, 14.0), egui::Sense::hover());
                ui.painter().circle_filled(d.center(), 2.5, VURGU());
                ui.label(egui::RichText::new(m).size(12.5));
            });
        }
    });
}

/// Kilitliyken giriş alanının altındaki açıklama kartı: sebep + (varsa) tek tıkla Kick'te takip/abone
fn kilit_karti(app: &mut Uygulama, ui: &mut egui::Ui, kilit: &Kilit) {
    let metin = kilit_metni(app, kilit);
    let eylem = match kilit {
        Kilit::TakipGerekli => Some(M::KickteTakipEt),
        Kilit::SadeceAbone => Some(M::KickteAboneOl),
        _ => None,
    };
    ui.add_space(8.0);
    egui::Frame::new()
        .fill(YUZEY())
        .corner_radius(10.0)
        .stroke(egui::Stroke::new(1.0, UYARI().linear_multiply(0.6)))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                ikon::ciz(ui.painter(), r, Ikon::Kilit, UYARI());
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(egui::RichText::new(&metin).size(12.5).color(tema::METIN())).wrap());
                    if app.kanal_sayfasi_acik {
                        ui.add_space(4.0);
                        ui.horizontal_top(|ui| {
                            ui.add(egui::Spinner::new().size(12.0).color(VURGU()));
                            ui.add(egui::Label::new(egui::RichText::new(app.m(M::KanalSayfasiAcik)).size(11.5).color(SOLUK())).wrap());
                        });
                    } else if let Some(e) = eylem {
                        ui.add_space(6.0);
                        let d =
                            egui::Button::new(tema::y(app.m(e), 13.0).color(Color32::BLACK)).fill(VURGU()).corner_radius(8.0).min_size(egui::vec2(0.0, 28.0));
                        if ui.add(d).clicked() {
                            if e == M::KickteTakipEt {
                                // Uygulamadaki "Takip Et" düğmesiyle aynı yol (Kick hesabı yoksa giriş kartı)
                                app.takip_dugmesi();
                            } else {
                                app.kanal_sayfasini_ac(None);
                            }
                        }
                    } else if matches!(kilit, Kilit::TakipSuresi { .. }) && ui.link(egui::RichText::new(app.m(M::YenidenKontrol)).size(12.0)).clicked() {
                        app.sohbet_kurali_yenile();
                    }
                });
            });
        });
}

fn mesaj_alani(app: &mut Uygulama, ui: &mut egui::Ui) {
    let girisli = app.oturum_kullanici.is_some();
    let kilit = app.sohbet_kilidi();
    let yavas = app.yavas_kalan();
    if yavas > 0 {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
    }
    let etkin = girisli && !app.mesaj_gonderiliyor && kilit == Kilit::Acik && yavas == 0;
    let kutu_id = ui.make_persistent_id("mesaj_kutusu");
    let odakta = ui.memory(|m| m.has_focus(kutu_id));
    // Enter: gönder (TextEdit'e satır sonu olarak gitmeden önce yakalanır); Shift+Enter yok sayılır
    let mut gonder = false;
    if odakta && etkin {
        gonder = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        ui.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, egui::Key::Enter));
    }
    let cizgi = if odakta && etkin { VURGU().linear_multiply(0.85) } else { CIZGI() };
    let cerceve = egui::Frame::new()
        .fill(YUZEY())
        .corner_radius(12.0)
        .stroke(egui::Stroke::new(if odakta && etkin { 1.5 } else { 1.0 }, cizgi))
        .inner_margin(egui::Margin { left: 12, right: 6, top: 6, bottom: 6 });
    cerceve.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let dugme_g = 34.0;
            let ipucu_metni;
            let ipucu: &str = if !girisli {
                app.m(M::MesajIcinGiris)
            } else if kilit != Kilit::Acik {
                // Sebebin tamamı alttaki kartta; kutuda kısa ipucu (tek satıra sığsın)
                app.m(M::SohbetKilitliIpucu)
            } else if yavas > 0 {
                ipucu_metni = app.m(M::SohbetYavasBekle).replace("{}", &saniye_metni(yavas as i64));
                &ipucu_metni
            } else {
                app.m(M::MesajIpucu)
            };
            // Görünen satır sayısı (1–4): metin bu genişlikte kaç satıra sarılıyorsa; fazlası kutu içinde kayar
            let yazi = egui::FontId::proportional(14.0);
            let metin_g = ui.available_width() - dugme_g - 8.0;
            let satir_h = ui.fonts_mut(|f| f.row_height(&yazi));
            let satir = if app.mesaj.is_empty() {
                1
            } else {
                ui.fonts_mut(|f| f.layout(app.mesaj.clone(), yazi.clone(), Color32::WHITE, metin_g)).rows.len().clamp(1, 4)
            };
            let kutu_h = satir as f32 * satir_h + 14.0;
            let metin_h = ui
                .add_enabled_ui(etkin, |ui| {
                    let kutu = egui::TextEdit::multiline(&mut app.mesaj)
                        .id(kutu_id)
                        .hint_text(egui::RichText::new(ipucu).color(SOLUK()))
                        .char_limit(MESAJ_SINIRI)
                        .frame(egui::Frame::NONE)
                        .desired_rows(1)
                        .desired_width(metin_g)
                        .font(yazi.clone())
                        .margin(egui::Margin { left: 0, right: 0, top: 8, bottom: 6 });
                    // En çok 4 satır; daha uzunsa kutu içinde kaydırılır
                    egui::ScrollArea::vertical()
                        .max_height(kutu_h)
                        .min_scrolled_height(kutu_h)
                        .id_salt("mesaj_kaydir")
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| ui.add(kutu))
                        .inner_rect
                        .height()
                })
                .inner;
            // Gönder düğmesi metin kutusunun yüksekliğinde bir sütunda, alta hizalı (kutu büyüyünce aşağıda
            // kalır). Sütun yüksekliği sabitlenir; yoksa alt düzen panelin tüm yüksekliğini kaplar.
            ui.allocate_ui_with_layout(egui::vec2(dugme_g, metin_h.max(dugme_g)), egui::Layout::bottom_up(egui::Align::Center), |ui| {
                let bos = app.mesaj.trim().is_empty();
                let (r, cevap) = ui.allocate_exact_size(egui::vec2(dugme_g, dugme_g), if etkin && !bos { egui::Sense::click() } else { egui::Sense::hover() });
                let p = ui.painter();
                if app.mesaj_gonderiliyor {
                    p.rect_filled(r, 9.0, YUZEY_UST());
                    egui::Spinner::new().size(16.0).color(VURGU()).paint_at(ui, r.shrink(8.0));
                } else {
                    let (zemin, renk) = if etkin && !bos {
                        (if cevap.hovered() { tema::VURGU_KOYU().lerp_to_gamma(VURGU(), 0.7) } else { VURGU() }, Color32::BLACK)
                    } else {
                        (YUZEY_UST(), SOLUK())
                    };
                    p.rect_filled(r, 9.0, zemin);
                    ikon::ciz(p, r.shrink(9.0), Ikon::Gonder, renk);
                }
                if cevap.hovered() && etkin && !bos {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if cevap.on_hover_text(app.m(M::Gonder)).clicked() {
                    gonder = true;
                }
            });
        });
    });
    // Alt satır: sınıra yaklaşınca karakter sayacı; giriş yoksa açıklama + giriş bağlantısı
    let n = app.mesaj.chars().count();
    if girisli && n > MESAJ_SINIRI - 100 {
        ui.add_space(3.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let renk = if n >= MESAJ_SINIRI { CANLI } else { SOLUK() };
            ui.label(egui::RichText::new(format!("{n}/{MESAJ_SINIRI}")).size(11.0).color(renk));
        });
    }
    if girisli && kilit != Kilit::Acik {
        kilit_karti(app, ui, &kilit);
    }
    if !girisli {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if app.giris_bekleniyor {
                let c = ui
                    .horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(14.0));
                        ui.label(egui::RichText::new(app.m(M::GirisBekleniyor)).size(12.0).color(SOLUK()));
                    })
                    .response
                    .interact(egui::Sense::click())
                    .on_hover_text(app.m(M::GirisTekrarAc));
                if c.clicked() {
                    app.giris_yap();
                }
            } else {
                ui.label(egui::RichText::new(app.m(M::HesapsizIzleme)).size(12.0).color(SOLUK()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(tema::y(app.m(M::GirisYapKisa), 13.0).color(Color32::BLACK))
                                .fill(VURGU())
                                .corner_radius(8.0)
                                .min_size(egui::vec2(0.0, 30.0)),
                        )
                        .clicked()
                    {
                        app.giris_yap();
                    }
                });
            }
        });
    }
    if gonder {
        // Kick sohbeti tek satır: satır sonları boşluğa çevrilir
        if app.mesaj.contains('\n') {
            app.mesaj = app.mesaj.split_whitespace().collect::<Vec<_>>().join(" ");
        }
        app.mesaj_gonder();
        ui.memory_mut(|m| m.request_focus(kutu_id));
    }
}
