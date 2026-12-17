//! Gözat: Kick'in web sitesindeki gözat deneyimine benzer.
//! Sekmeler: Canlı Yayınlar ve Kategoriler (klipler bilinçli olarak yok).
//! Canlı Yayınlar: dil filtresi (çoklu, aramalı), sıralama, kart ızgarası.
//! Kategoriler: Kick'in kendi kategori listesi (sayfa sayfa, aramalı); tıklayınca kategori sayfası (dil filtresi orada).

use crate::app::{GozatSekme, KategoriListesi, Liste, SeciliKanal, Uygulama};
use crate::arkaplan::ResimTuru;
use crate::kick::resmi::{Hata, KategoriOzet, Siralama, Yayin};
use crate::localization::{self, M};
use crate::ui::ikon::{self, Ikon};
use crate::ui::tema::{self, ARKA_PLAN, SOLUK, VURGU, YUZEY};
use eframe::egui;

pub fn goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    egui::CentralPanel::default().frame(egui::Frame::new().fill(ARKA_PLAN()).inner_margin(egui::Margin { left: 28, right: 20, top: 20, bottom: 0 })).show(
        ui,
        |ui| {
            if app.kategori_secili.is_some() {
                kategori_basligi(app, ui);
            } else {
                baslik_ve_sekmeler(app, ui);
            }
            ui.add_space(14.0);
            if app.sekme == GozatSekme::Kategoriler && app.kategori_secili.is_none() {
                kategoriler(app, ui);
            } else {
                filtre_satiri(app, ui, true);
                ui.add_space(14.0);
                yayinlar(app, ui);
            }
        },
    );
}

fn baslik_ve_sekmeler(app: &mut Uygulama, ui: &mut egui::Ui) {
    ui.label(tema::k(app.m(M::Gozat), 28.0));
    ui.add_space(10.0);
    let mut secim = None;
    let alt = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 22.0;
            for (s, ad) in [(GozatSekme::Canli, M::CanliYayinlar), (GozatSekme::Kategoriler, M::Kategoriler)] {
                let secili = app.sekme == s;
                let yazi = tema::y(app.m(ad), 16.0).color(if secili { VURGU() } else { tema::METIN() });
                let c = ui.add(egui::Label::new(yazi).sense(egui::Sense::click()));
                if c.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if secili {
                    let r = c.rect;
                    ui.painter().rect_filled(
                        egui::Rect::from_min_max(egui::pos2(r.left() - 4.0, r.bottom() + 6.0), egui::pos2(r.right() + 4.0, r.bottom() + 8.5)),
                        1.0,
                        VURGU(),
                    );
                }
                if c.clicked() {
                    secim = Some(s);
                }
            }
        })
        .response
        .rect;
    let cizgi_y = alt.bottom() + 8.5;
    ui.painter().hline(ui.max_rect().x_range(), cizgi_y, egui::Stroke::new(1.0, tema::CIZGI()));
    ui.add_space(6.0);
    if let Some(s) = secim {
        app.sekme_sec(s);
    }
}

/// Kategori sayfasının başlığı (Kick'teki gibi): kapak, ad, "375,9 B kişi izliyor  4,1 Mn takipçi", etiketler.
/// Takipçi ve etiketler sayfa açılınca Kick'ten gelir (`Komut::KategoriAyrintisi`).
fn kategori_basligi(app: &mut Uygulama, ui: &mut egui::Ui) {
    let Some(k) = app.kategori_secili.clone() else { return };
    let mut geri = false;
    ui.horizontal_top(|ui| {
        if ikon::dugme(ui, Ikon::SolOk, 34.0, app.m(M::Geri)).clicked() {
            geri = true;
        }
        ui.add_space(6.0);
        let (r, _) = ui.allocate_exact_size(egui::vec2(120.0, 160.0), egui::Sense::hover());
        match k.resim.as_deref().and_then(|u| app.resim(u, ResimTuru::Kapak)) {
            Some(d) => {
                egui::Image::from_texture(egui::load::SizedTexture::from_handle(&d)).corner_radius(6.0).paint_at(ui, r);
            }
            None => {
                ui.painter().rect_filled(r, 6.0, YUZEY());
            }
        }
        ui.add_space(14.0);
        ui.vertical(|ui| {
            ui.add_space(30.0);
            ui.label(tema::k(&k.ad, 30.0));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(tema::k(tema::kisa_sayi(k.izleyici), 16.0));
                ui.label(tema::y(app.m(M::KisiIzliyor), 16.0).color(SOLUK()));
                if let Some(t) = k.takipci {
                    ui.add_space(8.0);
                    ui.label(tema::k(tema::kisa_sayi(t), 16.0));
                    ui.label(tema::y(app.m(M::TakipciSayisi), 16.0).color(SOLUK()));
                }
            });
            if !k.etiketler.is_empty() {
                ui.add_space(8.0);
                let sol_ust = ui.cursor().min;
                let y = etiket_haplari(ui.painter(), sol_ust, ui.max_rect().right(), &k.etiketler, 14.0);
                ui.add_space(y);
            }
        });
    });
    if geri {
        app.kategori_secili = None;
        app.sekme = GozatSekme::Kategoriler;
        app.gozat_iste();
    }
}

/// "Filtrele: Dil ▾" ve (istenirse) "Sırala ▾"
fn filtre_satiri(app: &mut Uygulama, ui: &mut egui::Ui, siralama: bool) {
    let mut dil_dugmesi = egui::Rect::NOTHING;
    ui.horizontal(|ui| {
        ui.label(tema::y(app.m(M::Filtrele), 14.0));
        let n = app.ayarlar.gozat_diller.len();
        let ad = if n == 0 { app.m(M::Dil).to_string() } else { format!("{} ({n})", app.m(M::Dil)) };
        let c = ui.add(egui::Button::new(tema::y(format!("{ad}      "), 14.0)).fill(if n > 0 || app.dil_menusu { tema::YUZEY_UST() } else { YUZEY() }));
        dil_dugmesi = c.rect;
        // Açılır ok (yazı tipinde ▾ yok: çizilir)
        let m = egui::pos2(c.rect.right() - 16.0, c.rect.center().y);
        let y = if app.dil_menusu { -1.0 } else { 1.0 };
        ui.painter()
            .line(vec![m + egui::vec2(-4.5, -2.2 * y), m + egui::vec2(0.0, 2.3 * y), m + egui::vec2(4.5, -2.2 * y)], egui::Stroke::new(1.6, tema::METIN()));
        if c.clicked() {
            app.dil_menusu = !app.dil_menusu;
            app.dil_arama.clear();
        }
        if !siralama {
            return;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let ad = |s: Siralama| match s {
                Siralama::Populer => M::SiralaPopuler,
                Siralama::AzIzlenen => M::SiralaAz,
                Siralama::Yeni => M::SiralaYeni,
            };
            let mut secim = app.siralama;
            egui::ComboBox::from_id_salt("sirala").selected_text(tema::y(app.m(ad(app.siralama)), 14.0)).width(190.0).show_ui(ui, |ui| {
                for s in [Siralama::Populer, Siralama::AzIzlenen, Siralama::Yeni] {
                    ui.selectable_value(&mut secim, s, app.m(ad(s)));
                }
            });
            if secim != app.siralama {
                app.siralama_sec(secim);
            }
            ui.label(tema::y(app.m(M::Sirala), 14.0));
        });
    });
    if app.dil_menusu {
        dil_menusu(app, ui.ctx(), dil_dugmesi);
    }
}

/// Aramalı, çok seçimli dil listesi (Kick'teki gibi)
fn dil_menusu(app: &mut Uygulama, ctx: &egui::Context, dugme: egui::Rect) {
    let arayuz = app.ayarlar.dil;
    // Seçililer önce, sonra yaygın diller ve listede görülen diğer diller
    let mut kodlar: Vec<String> = app.ayarlar.gozat_diller.clone();
    for k in localization::YAYGIN_DILLER {
        if !kodlar.iter().any(|x| x == k) {
            kodlar.push(k.to_string());
        }
    }
    if let Liste::Hazir(l) = &app.liste {
        for y in l {
            let k = y.dil.to_lowercase();
            if !k.is_empty() && !kodlar.contains(&k) {
                kodlar.push(k);
            }
        }
    }
    let arama = app.dil_arama.to_lowercase();
    let mut degisen: Option<String> = None;
    let mut temizle = false;
    let alan =
        egui::Area::new(egui::Id::unique("dil_menusu")).order(egui::Order::Foreground).fixed_pos(dugme.left_bottom() + egui::vec2(0.0, 6.0)).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
                ui.set_width(280.0);
                ui.add(egui::TextEdit::singleline(&mut app.dil_arama).hint_text(localization::m(M::Ara)).desired_width(f32::INFINITY));
                ui.add_space(6.0);
                tema::kaydirma(ui, egui::ScrollArea::vertical().max_height(300.0), |ui| {
                    for k in &kodlar {
                        let ad = localization::dil_adi(arayuz, k);
                        if !arama.is_empty() && !ad.to_lowercase().contains(&arama) && !k.contains(&arama) {
                            continue;
                        }
                        let mut secili = app.ayarlar.gozat_diller.contains(k);
                        if ui.checkbox(&mut secili, ad).changed() {
                            degisen = Some(k.clone());
                        }
                    }
                });
                ui.separator();
                ui.vertical_centered(|ui| {
                    if ui.add_enabled(!app.ayarlar.gozat_diller.is_empty(), egui::Button::new(app.m(M::TumunuTemizle)).frame(false)).clicked() {
                        temizle = true;
                    }
                });
            });
        });
    if let Some(k) = degisen {
        app.dil_degistir(&k);
    }
    if temizle {
        app.diller_temizle();
    }
    // Dışarı tıklayınca kapan
    let tik = ctx.input(|i| i.pointer.any_click().then(|| i.pointer.interact_pos()).flatten());
    if let Some(p) = tik {
        if !alan.response.rect.contains(p) && !dugme.contains(p) {
            app.dil_menusu = false;
        }
    }
}

fn yayinlar(app: &mut Uygulama, ui: &mut egui::Ui) {
    let mut ac: Option<SeciliKanal> = None;
    let mut kategoriye: Option<u64> = None;
    match &app.liste {
        Liste::Hata(Hata::KimlikYok) => kimlik_gerekli(app, ui),
        Liste::Hata(h) => hata_kutusu(app, ui, h.clone()),
        Liste::Bos | Liste::Yukleniyor => iskelet(ui, 16.0 / 9.0, 70.0),
        Liste::Hazir(l) if l.is_empty() => {
            ortada(ui, |ui| {
                ui.label(app.m(M::YayinYok));
            });
        }
        Liste::Hazir(_) => {
            // Liste her karede kopyalanmaz: çizim süresince geçici olarak alınır, sonra geri konur
            if let Liste::Hazir(l) = std::mem::replace(&mut app.liste, Liste::Bos) {
                let (a, k) = izgara(app, ui, &l);
                ac = a;
                kategoriye = k;
                if matches!(app.liste, Liste::Bos) {
                    app.liste = Liste::Hazir(l);
                }
            }
        }
    }
    if let Some(k) = ac {
        app.yayini_ac(k);
    }
    if let Some(id) = kategoriye {
        let ozet = match &app.liste {
            Liste::Hazir(l) => {
                let ilgili: Vec<Yayin> = l.iter().filter(|y| y.kategori_id == id).cloned().collect();
                crate::kick::resmi::kategori_ozetleri(&ilgili).into_iter().next()
            }
            _ => None,
        };
        if let Some(o) = ozet {
            app.kategori_sec(Some(o));
        }
    }
}

fn hata_kutusu(app: &mut Uygulama, ui: &mut egui::Ui, h: Hata) {
    let m = app.hata_metni(&h);
    ortada(ui, |ui| {
        ui.label(egui::RichText::new(m).size(15.0));
        ui.add_space(8.0);
        if tema::birincil(ui, app.m(M::Yenile)).clicked() {
            app.gozat_iste();
        }
    });
}

fn ortada(ui: &mut egui::Ui, icerik: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(ui.available_height() * 0.28);
    ui.vertical_centered(icerik);
}

/// Yüklenirken soluk kart iskeletleri
fn iskelet(ui: &mut egui::Ui, oran: f32, alt: f32) {
    let (sutun, kart_g) = olcu(ui.available_width(), if oran > 1.0 { 260.0 } else { 150.0 });
    let resim_y = kart_g / oran;
    let t = ui.input(|i| i.time) as f32;
    let alfa = 0.55 + 0.25 * (t * 3.0).sin();
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    for _ in 0..2 {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = ARALIK;
            for _ in 0..sutun {
                let (r, _) = ui.allocate_exact_size(egui::vec2(kart_g, resim_y + alt), egui::Sense::hover());
                let renk = YUZEY().linear_multiply(alfa);
                ui.painter().rect_filled(egui::Rect::from_min_size(r.min, egui::vec2(kart_g, resim_y)), 10.0, renk);
                ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(r.left(), r.top() + resim_y + 12.0), egui::vec2(kart_g * 0.6, 12.0)), 4.0, renk);
                ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(r.left(), r.top() + resim_y + 32.0), egui::vec2(kart_g * 0.35, 10.0)), 4.0, renk);
            }
        });
        ui.add_space(ARALIK);
    }
}

fn kimlik_gerekli(app: &mut Uygulama, ui: &mut egui::Ui) {
    bilgi_karti(ui, |ui| {
        ui.label(tema::k(app.m(M::KimlikGerekliBaslik), 18.0));
        ui.add_space(8.0);
        ui.label(tema::s(app.m(M::KimlikGerekliAciklama), 13.5));
        ui.add_space(16.0);
        if tema::birincil(ui, app.m(M::AyarlariAc)).clicked() {
            app.ayarlar_acik = true;
        }
    });
}

const ARALIK: f32 = 18.0;

fn olcu(genislik: f32, min_genislik: f32) -> (usize, f32) {
    let sutun = (((genislik + ARALIK) / (min_genislik + ARALIK)).floor() as usize).clamp(1, 8);
    (sutun, (genislik - ARALIK * (sutun as f32 - 1.0)) / sutun as f32)
}

/// Duyarlı kart ızgarası. Tıklanan yayını veya kategori etiketini döndürür.
fn izgara(app: &mut Uygulama, ui: &mut egui::Ui, liste: &[Yayin]) -> (Option<SeciliKanal>, Option<u64>) {
    let mut secilen = None;
    let mut kategori = None;
    tema::kaydirma(ui, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
        let (sutun, kart_g) = olcu(ui.available_width() - 2.0, 260.0);
        for satir in liste.chunks(sutun) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = ARALIK;
                for y in satir {
                    match kart(app, ui, y, kart_g) {
                        KartTiklama::Yayin => secilen = Some(SeciliKanal::from(y)),
                        KartTiklama::Kategori => kategori = Some(y.kategori_id),
                        KartTiklama::Yok => {}
                    }
                }
            });
            ui.add_space(ARALIK + 4.0);
        }
    });
    (secilen, kategori)
}

enum KartTiklama {
    Yok,
    Yayin,
    Kategori,
}

/// Resmin sol üstünde "● 374 B" (Kick'teki gibi)
fn izleyici_rozeti(p: &egui::Painter, sol_ust: egui::Pos2, izleyici: u64) {
    let gal = p.layout_no_wrap(tema::kisa_sayi(izleyici), egui::FontId::new(13.0, tema::kalin()), egui::Color32::WHITE);
    let r = egui::Rect::from_min_size(sol_ust, gal.size() + egui::vec2(24.0, 6.0));
    p.rect_filled(r, 5.0, egui::Color32::from_black_alpha(190));
    p.circle_filled(egui::pos2(r.left() + 9.0, r.center().y), 3.8, egui::Color32::from_rgb(0x53, 0xFC, 0x18));
    p.galley(r.min + egui::vec2(18.0, 3.0), gal, egui::Color32::WHITE);
}

/// Kategori etiketleri (IRL, Casual…) tek satırda hap olarak; sığmayan atlanır. Döndürülen: kullanılan yükseklik.
fn etiket_haplari(p: &egui::Painter, sol_ust: egui::Pos2, en_sag: f32, etiketler: &[String], boyut: f32) -> f32 {
    let mut x = sol_ust.x;
    let mut y = 0.0f32;
    for e in etiketler {
        let gal = p.layout_no_wrap(e.clone(), egui::FontId::new(boyut, tema::yari()), tema::ETIKET_METIN());
        let r = egui::Rect::from_min_size(egui::pos2(x, sol_ust.y), gal.size() + egui::vec2(18.0, 7.0));
        if r.right() > en_sag {
            break;
        }
        p.rect_filled(r, r.height() / 2.0, tema::YUZEY_UST());
        p.galley(r.min + egui::vec2(9.0, 3.5), gal, tema::ETIKET_METIN());
        x = r.right() + 6.0;
        y = r.height();
    }
    y
}

/// Yuvarlak köşeli küçük etiket (kategori, dil). Tıklanabilir.
fn hap_etiket(ui: &mut egui::Ui, metin: &str) -> egui::Response {
    let c = egui::Frame::new()
        .fill(tema::YUZEY_UST())
        .corner_radius(12.0)
        .inner_margin(egui::Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(egui::RichText::new(metin).size(12.0).color(tema::ETIKET_METIN()))
                    .truncate()
                    .show_tooltip_when_elided(false)
                    .selectable(false),
            );
        })
        .response;
    ui.interact(c.rect, c.id.with("tik"), egui::Sense::click())
}

fn kart(app: &mut Uygulama, ui: &mut egui::Ui, y: &Yayin, g: f32) -> KartTiklama {
    let resim_y = g * 9.0 / 16.0;
    let (rect, cevap) = ui.allocate_exact_size(egui::vec2(g, resim_y + 86.0), egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return KartTiklama::Yok;
    }
    let resim_rect = egui::Rect::from_min_size(rect.min, egui::vec2(g, resim_y));
    let ustunde = ui.rect_contains_pointer(resim_rect) || cevap.hovered();
    if ustunde {
        // Canlı önizleme (YouTube benzeri): kare kartın fiziksel genişliğinde çözülür (64'ün katı: GPU'dan indirilen
        // satırlar dolgusuz)
        let px = ((g * ui.ctx().pixels_per_point()) as u32).div_ceil(64) * 64;
        app.onizleme.kart_ustunde(&y.slug, px.clamp(320, 896));
    }
    let onizleme = app.onizleme.doku(&y.slug);
    let doku = if onizleme.is_some() { None } else { y.kucuk_resim.as_deref().and_then(|u| app.resim(u, ResimTuru::Kart)) };
    if let Some(d) = &onizleme {
        // Kare oranı korunur (16:9 dışı yayında kenarlar siyah)
        ui.painter().rect_filled(resim_rect, 10.0, egui::Color32::BLACK);
        let [w, h] = d.resolution();
        let olcek = (resim_rect.width() / w as f32).min(resim_rect.height() / h as f32);
        let r = egui::Rect::from_center_size(resim_rect.center(), egui::vec2(w as f32, h as f32) * olcek);
        egui::Image::from_texture(egui::load::SizedTexture::from_handle(d)).corner_radius(10.0).paint_at(ui, r);
    } else if let Some(d) = &doku {
        egui::Image::from_texture(egui::load::SizedTexture::from_handle(d)).corner_radius(10.0).paint_at(ui, resim_rect);
    } else {
        ui.painter().rect_filled(resim_rect, 10.0, YUZEY());
        // Küçük resim yoksa/yüklenemezse yayıncının profil resmi ortada gösterilir
        let yukleniyor = y.kucuk_resim.as_deref().is_some_and(|u| matches!(app.resimler.get(u).map(|r| &r.durum), Some(crate::app::ResimDurumu::Yukleniyor)));
        if !yukleniyor {
            let a = y.avatar.as_deref().and_then(|u| app.resim(u, ResimTuru::Avatar));
            tema::avatar_ciz(ui, resim_rect.center(), (resim_y * 0.22).min(40.0), a.as_ref(), &y.slug);
        }
    }
    if onizleme.is_none() && ustunde && app.onizleme.yukleniyor(&y.slug) {
        // Önizleme hazırlanıyor: küçük resmin altında ince, kayan yeşil çizgi
        let t = ui.input(|i| i.time) as f32;
        let iz = egui::Rect::from_min_max(
            egui::pos2(resim_rect.left() + 10.0, resim_rect.bottom() - 4.0),
            egui::pos2(resim_rect.right() - 10.0, resim_rect.bottom() - 1.5),
        );
        let parca = iz.width() * 0.3;
        let x = iz.left() + (t * 0.9).fract() * (iz.width() + parca) - parca;
        let r = egui::Rect::from_min_max(egui::pos2(x.max(iz.left()), iz.top()), egui::pos2((x + parca).min(iz.right()), iz.bottom()));
        if r.width() > 0.0 {
            ui.painter().rect_filled(r, 1.5, VURGU());
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }
    let p = ui.painter();
    if ustunde {
        p.rect_stroke(resim_rect, 10.0, egui::Stroke::new(2.0, VURGU()), egui::StrokeKind::Inside);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    izleyici_rozeti(p, resim_rect.min + egui::vec2(8.0, 8.0), y.izleyici);

    // Sağ üst: yerel favori yıldızı (kart üzerindeyken ya da favorideyse görünür). Tıklama kartı açmaz.
    let favoride = app.yerel_favori_mi(y.yayinci_id, &y.slug);
    let mut favori_tik = false;
    if ustunde || favoride {
        let yr = egui::Rect::from_min_size(egui::pos2(resim_rect.right() - 36.0, resim_rect.top() + 6.0), egui::vec2(30.0, 30.0));
        let yc = ui.interact(yr, ui.scope_id().with(("yerel_favori", &y.slug)), egui::Sense::click());
        let p = ui.painter();
        p.circle_filled(yr.center(), 15.0, egui::Color32::from_black_alpha(if yc.hovered() { 235 } else { 170 }));
        let (ik, renk) =
            if favoride { (Ikon::YildizDolu, tema::UYARI()) } else { (Ikon::Yildiz, if yc.hovered() { tema::UYARI() } else { egui::Color32::WHITE }) };
        ikon::ciz(p, yr.shrink(7.0), ik, renk);
        let ipucu = if favoride { app.m(M::FavoridenCikar) } else { app.m(M::FavoriyeEkleIpucu) };
        favori_tik = yc.on_hover_text(ipucu).clicked();
    }

    // Alt bilgi: avatar + ad + başlık + etiketler (kategori, dil)
    let ust = resim_rect.max.y + 10.0;
    let avatar = y.avatar.as_deref().and_then(|u| app.resim(u, ResimTuru::Avatar));
    tema::avatar_ciz(ui, egui::pos2(rect.left() + 18.0, ust + 18.0), 18.0, avatar.as_ref(), &y.slug);
    let metin_rect = egui::Rect::from_min_max(egui::pos2(rect.left() + 46.0, ust - 1.0), egui::pos2(rect.right(), rect.bottom()));
    let mut alt = ui.new_child(egui::UiBuilder::new().max_rect(metin_rect).layout(egui::Layout::top_down(egui::Align::Min)));
    alt.spacing_mut().item_spacing.y = 2.0;
    let ad_renk = if ustunde { VURGU() } else { tema::METIN() };
    alt.add(egui::Label::new(tema::k(&y.ad, 14.5).color(ad_renk)).truncate().show_tooltip_when_elided(false).selectable(false));
    let baslik = if y.baslik.is_empty() { y.slug.as_str() } else { y.baslik.as_str() };
    alt.add(egui::Label::new(egui::RichText::new(baslik).size(13.5).color(SOLUK())).truncate().show_tooltip_when_elided(false).selectable(false));
    alt.add_space(3.0);
    let mut sonuc = if cevap.clicked() { KartTiklama::Yayin } else { KartTiklama::Yok };
    alt.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if !y.kategori.is_empty() {
            let c = hap_etiket(ui, &y.kategori);
            if c.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if c.clicked() && y.kategori_id != 0 && app.kategori_secili.is_none() {
                sonuc = KartTiklama::Kategori;
            }
        }
        if !y.dil.is_empty() {
            hap_etiket(ui, &localization::dil_adi(app.ayarlar.dil, &y.dil));
        }
    });
    if favori_tik {
        app.yerel_favori_degistir(&SeciliKanal::from(y));
        // Kartın yayın bilgisi eksiksiz: favorinin canlı kaydına aynen yazılır (yeni istek yok)
        if let Some(c) = app.yerel_canli.get_mut(&y.slug) {
            *c = y.clone();
        }
        return KartTiklama::Yok;
    }
    sonuc
}

// ------------------------------------------------------------ Takip Edilenler

/// Takip Edilenler sayfası (Kick'teki gibi): takip edilen kanallardan yalnızca şu an canlı olanlar, Gözat'la aynı
/// kart ızgarasında (önizleme dahil), izleyiciye göre. Veri sol paneldeki takip listesiyle aynı (`favori_canli`).
pub fn takip_goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    egui::CentralPanel::default().frame(egui::Frame::new().fill(ARKA_PLAN()).inner_margin(egui::Margin { left: 28, right: 20, top: 20, bottom: 0 })).show(
        ui,
        |ui| {
            // Yalnızca liste gerçekten çizilecekse kopyalanır (girişsizken her karede boşuna kopyalanmasın)
            let mut canli: Vec<Yayin> = if !app.kick_listesi_var() {
                Vec::new()
            } else {
                app.favoriler
                    .iter()
                    .filter_map(|f| {
                        let mut y = app.favori_canli.get(&f.slug)?.clone();
                        // Hesapsız canlı durum yanıtında profil resmi yok: kayıtlı resim kullanılır
                        if y.avatar.is_none() {
                            y.avatar = f.avatar.clone();
                        }
                        Some(y)
                    })
                    .collect()
            };
            // Yerel favorilerden (girişsiz) canlı olanlar; Kick listesinde zaten olan kanal iki kez gösterilmez
            for f in &app.yerel.liste {
                if let Some(y) = app.yerel_canli.get(&f.slug) {
                    if !canli.iter().any(|c| c.slug == y.slug) {
                        let mut y = y.clone();
                        if y.avatar.is_none() {
                            y.avatar = f.avatar.clone();
                        }
                        canli.push(y);
                    }
                }
            }
            canli.sort_by_key(|y| std::cmp::Reverse(y.izleyici));

            ui.horizontal(|ui| {
                ui.label(tema::k(app.m(M::TakipEdilenler), 28.0));
                if !canli.is_empty() {
                    ui.add_space(6.0);
                    ui.label(tema::s(format!("{} {}", canli.len(), app.m(M::CanliYayinlar).to_lowercase()), 14.0));
                }
            });
            ui.add_space(18.0);

            let kick = app.kick_listesi_var();
            if !kick && app.yerel.liste.is_empty() {
                // Girişsiz ve yerel favori yok: favorilerin giriş gerektirmediği ve Kick takipleri için giriş anlatılır
                bilgi_karti(ui, |ui| {
                    ui.label(tema::k(app.m(M::FavoriBos), 18.0));
                    ui.add_space(8.0);
                    ui.label(tema::s(app.m(M::FavoriBosBilgi), 13.5));
                    ui.add_space(12.0);
                    ui.label(tema::s(app.m(M::TakipGirisBilgi), 13.5));
                    ui.add_space(16.0);
                    if app.giris_bekleniyor {
                        ui.spinner();
                    } else if tema::birincil(ui, app.m(M::GirisYap)).clicked() {
                        app.giris_yap();
                    }
                });
                return;
            }
            if canli.is_empty() {
                let kick_yukleniyor = kick && (app.takip_yukleniyor || app.takip_cekiliyor) && app.favori_canli.is_empty();
                let yerel_yukleniyor = app.yerel_yukleniyor && !app.yerel_durum_alindi;
                let hata = if kick { app.takip_hatasi.clone() } else { None }.or_else(|| app.yerel_hatasi.clone());
                if kick_yukleniyor || yerel_yukleniyor {
                    iskelet(ui, 16.0 / 9.0, 70.0);
                } else if let Some(h) = hata {
                    ortada(ui, |ui| {
                        ui.label(egui::RichText::new(h).size(15.0));
                        ui.add_space(8.0);
                        if tema::birincil(ui, app.m(M::Yenile)).clicked() {
                            if kick {
                                app.takip_yenile();
                            }
                            app.yerel_yenile();
                        }
                    });
                } else if app.favoriler.is_empty() && app.yerel.liste.is_empty() {
                    ortada(ui, |ui| {
                        ui.label(egui::RichText::new(app.m(M::FavoriYok)).size(15.0));
                        ui.add_space(6.0);
                        ui.label(tema::s(app.m(M::TakipBilgi), 13.0));
                    });
                } else {
                    ortada(ui, |ui| {
                        ui.label(egui::RichText::new(app.m(M::TakipCanliYok)).size(15.0));
                    });
                }
                return;
            }

            let (ac, kategoriye) = izgara(app, ui, &canli);
            if let Some(k) = ac {
                app.yayini_ac(k);
            } else if let Some(id) = kategoriye {
                let ilgili: Vec<Yayin> = canli.iter().filter(|y| y.kategori_id == id).cloned().collect();
                if let Some(o) = crate::kick::resmi::kategori_ozetleri(&ilgili).into_iter().next() {
                    app.sekme = GozatSekme::Kategoriler;
                    app.kategori_sec(Some(o));
                }
            }
        },
    );
}

/// Ortada, yuvarlak köşeli bilgi kartı
fn bilgi_karti(ui: &mut egui::Ui, icerik: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(ui.available_height() * 0.18);
    ui.vertical_centered(|ui| {
        egui::Frame::new().fill(YUZEY()).corner_radius(16.0).inner_margin(egui::Margin::same(28)).show(ui, |ui| {
            ui.set_max_width(460.0);
            ui.vertical_centered(icerik);
        });
    });
}

// ------------------------------------------------------------ Kategoriler

/// Kick'teki gibi: dil filtresi YOK (Kick'in sayıları tüm dillerin toplamı; dil filtresi kategori sayfasında).
/// Liste Kick'in kendi sırası; aşağı kaydırdıkça sonraki sayfa gelir. Arama Kick'e sorulur (yazmayı bitirince).
fn kategoriler(app: &mut Uygulama, ui: &mut egui::Ui) {
    let c = ui.add(egui::TextEdit::singleline(&mut app.kat_arama).hint_text(localization::m(M::KategoriAra)).desired_width(280.0));
    if c.changed() {
        app.kat_arama_zamani = Some(std::time::Instant::now());
    }
    if let Some(t) = app.kat_arama_zamani {
        let bekle = std::time::Duration::from_millis(400);
        if t.elapsed() >= bekle || (c.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
            app.gozat_iste();
        } else {
            ui.ctx().request_repaint_after(bekle - t.elapsed());
        }
    }
    ui.add_space(16.0);
    let mut secilen: Option<KategoriOzet> = None;
    let mut sona_gelindi = false;
    match &app.kategoriler {
        KategoriListesi::Hata(Hata::KimlikYok) => kimlik_gerekli(app, ui),
        KategoriListesi::Hata(h) => hata_kutusu(app, ui, h.clone()),
        KategoriListesi::Bos | KategoriListesi::Yukleniyor => iskelet(ui, 3.0 / 4.0, KART_ALTI),
        KategoriListesi::Hazir(l) if l.is_empty() => {
            ortada(ui, |ui| {
                ui.label(app.m(M::KategoriYok));
            });
        }
        KategoriListesi::Hazir(_) => {
            // Liste her karede kopyalanmaz: çizim süresince geçici olarak alınır, sonra geri konur
            let KategoriListesi::Hazir(l) = std::mem::replace(&mut app.kategoriler, KategoriListesi::Bos) else { return };
            tema::kaydirma(ui, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                let (sutun, g) = olcu(ui.available_width() - 2.0, 150.0);
                for satir in l.chunks(sutun) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = ARALIK;
                        for k in satir {
                            if kategori_karti(app, ui, k, g) {
                                secilen = Some(k.clone());
                            }
                        }
                    });
                    ui.add_space(ARALIK + 4.0);
                }
                if app.kat_devam {
                    // Liste sonu görününce sonraki sayfa istenir
                    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 48.0), egui::Sense::hover());
                    if ui.is_rect_visible(r) {
                        sona_gelindi = true;
                        ui.put(egui::Rect::from_center_size(r.center(), egui::vec2(24.0, 24.0)), egui::Spinner::new().color(SOLUK()));
                    }
                }
            });
            if matches!(app.kategoriler, KategoriListesi::Bos) {
                app.kategoriler = KategoriListesi::Hazir(l);
            }
        }
    }
    if sona_gelindi {
        app.kategoriler_devam();
    }
    if let Some(k) = secilen {
        app.kategori_sec(Some(k));
    }
}

/// Kategori kartının resim altındaki yüksekliği (ad + etiketler) ve üstteki yığın katmanı
const KART_ALTI: f32 = 66.0;
const KATMAN: f32 = 7.0;

/// Kick'teki kategori kartı: arkada yığın katmanı, 3:4 kapak, sol üstte "● izleyici", altta ad ve etiketler
fn kategori_karti(app: &mut Uygulama, ui: &mut egui::Ui, k: &KategoriOzet, g: f32) -> bool {
    let resim_y = g * 4.0 / 3.0;
    let (rect, cevap) = ui.allocate_exact_size(egui::vec2(g, KATMAN + resim_y + KART_ALTI), egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return false;
    }
    let ustunde = cevap.hovered();
    let r = egui::Rect::from_min_size(rect.min + egui::vec2(0.0, KATMAN), egui::vec2(g, resim_y));
    let p = ui.painter();
    // Arkadaki iki ince katman (Kick'in yığın görünümü)
    p.rect_filled(egui::Rect::from_min_max(egui::pos2(r.left() + 12.0, rect.top()), egui::pos2(r.right() - 12.0, r.top() + 8.0)), 5.0, YUZEY());
    p.rect_filled(egui::Rect::from_min_max(egui::pos2(r.left() + 6.0, rect.top() + 3.5), egui::pos2(r.right() - 6.0, r.top() + 8.0)), 5.0, tema::YUZEY_UST());
    match k.resim.as_deref().and_then(|u| app.resim(u, ResimTuru::Kapak)) {
        Some(d) => {
            egui::Image::from_texture(egui::load::SizedTexture::from_handle(&d)).corner_radius(6.0).paint_at(ui, r);
        }
        None => {
            ui.painter().rect_filled(r, 6.0, YUZEY());
            ui.painter().text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                k.ad.chars().next().unwrap_or('?').to_string(),
                egui::FontId::new(36.0, tema::kalin()),
                SOLUK(),
            );
        }
    }
    let p = ui.painter();
    if ustunde {
        p.rect_stroke(r, 6.0, egui::Stroke::new(2.0, VURGU()), egui::StrokeKind::Inside);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    izleyici_rozeti(p, r.min + egui::vec2(7.0, 7.0), k.izleyici);
    let alt = egui::Rect::from_min_max(egui::pos2(rect.left(), r.bottom() + 7.0), rect.max);
    let mut a = ui.new_child(egui::UiBuilder::new().max_rect(alt).layout(egui::Layout::top_down(egui::Align::Min)));
    let ad = a.add(
        egui::Label::new(tema::k(&k.ad, 15.0).color(if ustunde { VURGU() } else { tema::METIN() }))
            .truncate()
            .show_tooltip_when_elided(false)
            .selectable(false),
    );
    etiket_haplari(ui.painter(), egui::pos2(alt.left(), ad.rect.bottom() + 6.0), alt.right(), &k.etiketler, 12.5);
    cevap.clicked()
}
