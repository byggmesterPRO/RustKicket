//! İzle sayfası: video, video üstü kontrol çubuğu (otomatik gizlenir), kanal bilgisi.

use crate::app::{SeciliKanal, Uygulama, VideoDurumu};
use crate::arkaplan::ResimTuru;
use crate::localization::M;
use crate::ui::ikon::{self, Ikon};
use crate::ui::tema::{self, ARKA_PLAN, CANLI, SOLUK, VURGU, YUZEY, YUZEY_UST};
use eframe::egui::{self, Color32};

pub fn goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    // Çevrimdışı kanalda oynatıcı yok: tam ekran / tiyatro anlamsız, normal sayfaya dönülür
    if app.video_durumu == VideoDurumu::Cevrimdisi {
        if app.tam_ekran {
            app.tam_ekran_ayarla(&ctx, false);
        }
        app.tiyatro = false;
    }
    let tam = app.tam_ekran;
    let kenar = if tam || app.tiyatro { 0 } else { 20 };
    // Kaydırılabilir sayfada sağ kenar daha dar: kaydırma çubuğu kenara yakın durur, içerikle çubuk
    // arasındaki boşluk `kaydirilabilir_sayfa` içinde verilir
    let mut cerceve = egui::Margin::same(kenar);
    if kenar > 0 {
        cerceve.right = 8;
    }
    egui::CentralPanel::default().frame(egui::Frame::new().fill(if tam { Color32::BLACK } else { ARKA_PLAN() }).inner_margin(cerceve)).show(ui, |ui| {
        if !tam {
            // Normal görünüm ve tiyatro: sayfa kaydırılır (tiyatroda da "Hakkında"ya inilebilir)
            kaydirilabilir_sayfa(app, ui, &ctx);
            return;
        }
        // Tam ekran: tüm alanı doldur (görüntü içinde oranı korunur)
        let alan = ui.available_rect_before_wrap();
        let video = egui::Rect::from_min_size(alan.min, egui::vec2(alan.width(), alan.height().max(120.0)));
        video_alani(app, ui, &ctx, video);
        ui.allocate_rect(alan, egui::Sense::hover());
    });
}

fn video_alani(app: &mut Uygulama, ui: &mut egui::Ui, ctx: &egui::Context, video: egui::Rect) {
    let koseler = if app.tam_ekran || app.tiyatro { 0.0 } else { 12.0 };
    // Önce tüm alanı tıklanabilir yap; kontroller üstte çizildiği için öncelikli
    let cevap = ui.interact(video, ui.scope_id().with("video"), egui::Sense::click());
    // Kontrol düğmeleri video alanını örttüğünde de "üzerinde" sayılmalı: dikdörtgen kontrolü kullanılır
    let ustunde = ui.rect_contains_pointer(video);
    if ustunde && ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO || i.pointer.any_pressed()) {
        app.son_hareket = std::time::Instant::now();
    }
    if cevap.double_clicked() {
        let yeni = !app.tam_ekran;
        app.tam_ekran_ayarla(ctx, yeni);
    } else if cevap.clicked() && app.secili.is_some() {
        // Kontrol çubuğu bölgesine yapılan tıklama (ör. çok hızlı tıklamada düğme kaçarsa)
        // videoyu duraklatmasın
        let cubuk = egui::Rect::from_min_max(egui::pos2(video.left(), video.bottom() - 84.0), video.right_bottom());
        let cubukta = app.kontroller_gorunur(ctx) && cevap.interact_pointer_pos().is_some_and(|p| cubuk.contains(p));
        if !cubukta {
            app.oynat_duraklat(ctx);
        }
    }
    // Ekrandaki fiziksel piksel genişliğine göre çözme boyutunu ayarla
    app.video_alani(video.width() * ctx.pixels_per_point());

    let p = ui.painter().clone();
    p.rect_filled(video, koseler, Color32::BLACK);
    let mut cizildi = false;
    if app.ayarlar.ses_modu && matches!(app.video_durumu, VideoDurumu::Oynuyor | VideoDurumu::Duraklatildi | VideoDurumu::Tampon(_)) {
        // Ses modu: görüntü yok; sabit (canlandırmasız, ek çizim yükü yok) bilgi ekranı
        ses_modu_ekrani(app, ui, &p, video, koseler);
        cizildi = true;
    } else if let Some(doku) = &app.video_doku {
        let [w, h] = doku.resolution();
        let ko = w as f32 / h.max(1) as f32;
        let (gw, gh) = if video.width() / video.height() > ko { (video.height() * ko, video.height()) } else { (video.width(), video.width() / ko) };
        let r = egui::Rect::from_center_size(video.center(), egui::vec2(gw, gh));
        egui::Image::from_texture(egui::load::SizedTexture::from_handle(doku)).corner_radius(koseler).paint_at(ui, r);
        cizildi = true;
    }

    // Durum mesajı
    // Düşük gecikme modunda ilk yükleme (henüz kare yokken): bilgi + ayardan değiştirilebileceği
    let dusuk_yukleme = !cizildi && app.ayarlar.dusuk_gecikme && !app.dusuk_gecici_kapali && !app.ayarlar.ses_modu;
    let (b, a, donen) = match (&app.secili, &app.video_durumu) {
        (None, _) => (app.m(M::YayinSecilmedi).to_string(), app.m(M::YayinSecilmediAciklama).to_string(), false),
        // Video bileşeni (ilk açılışta) uzun hazırlanıyor: kullanıcı donma sanmasın
        (_, VideoDurumu::Hazirlaniyor) if app.video_bekliyor.is_some_and(|t| t.elapsed() > std::time::Duration::from_secs(2)) => {
            (app.m(M::VideoBileseniHazirlaniyor).to_string(), app.m(M::VideoBileseniHazirlaniyorAciklama).to_string(), true)
        }
        (_, VideoDurumu::Hazirlaniyor | VideoDurumu::Yok | VideoDurumu::Tampon(_)) if dusuk_yukleme => {
            (app.m(M::DusukGecikmeYukleniyor).to_string(), app.m(M::DusukGecikmeYukleniyorAciklama).to_string(), true)
        }
        (_, VideoDurumu::Oynuyor | VideoDurumu::Duraklatildi) => (String::new(), String::new(), false),
        (_, VideoDurumu::Hazirlaniyor | VideoDurumu::Yok) => (String::new(), String::new(), true),
        (_, VideoDurumu::Tampon(_)) => (String::new(), String::new(), true),
        (_, VideoDurumu::YenidenDeneniyor) => (app.m(M::VideoYenidenDeneniyor).to_string(), String::new(), true),
        (_, VideoDurumu::Cevrimdisi) => (app.m(M::KanalCevrimdisi).to_string(), String::new(), false),
        (_, VideoDurumu::Hata(e)) => (app.m(M::VideoKullanilamiyor).to_string(), e.clone(), false),
    };
    let mesaj_var = !b.is_empty();
    if mesaj_var || donen {
        if cizildi && mesaj_var {
            p.rect_filled(video, koseler, Color32::from_black_alpha(150));
        }
        if mesaj_var {
            p.text(video.center() - egui::vec2(0.0, 12.0), egui::Align2::CENTER_CENTER, b, egui::FontId::new(18.0, tema::yari()), tema::METIN());
            p.text(video.center() + egui::vec2(0.0, 14.0), egui::Align2::CENTER_CENTER, a, egui::FontId::proportional(13.0), SOLUK());
        }
        if donen {
            let r = egui::Rect::from_center_size(video.center() + egui::vec2(0.0, if mesaj_var { 46.0 } else { 0.0 }), egui::vec2(34.0, 34.0));
            // paint_at: yerleşimde yer KAPLAMAZ. (Önceden `ui.put` imleci videonun ortasına taşıyordu; yayın
            // yüklenirken kanal başlığı ve "Hakkında" videonun üstüne biniyordu.)
            egui::Spinner::new().size(34.0).color(VURGU()).paint_at(ui, r);
        }
    }
    if app.video_durumu == VideoDurumu::Duraklatildi {
        let r = egui::Rect::from_center_size(video.center(), egui::vec2(72.0, 72.0));
        p.circle_filled(r.center(), 36.0, Color32::from_black_alpha(150));
        ikon::ciz(&p, r.shrink(20.0), Ikon::Oynat, Color32::WHITE);
    }

    if app.secili.is_some() && app.kontroller_gorunur(ctx) && (ustunde || app.kalite_menusu || cubuk_odakta(ctx) || app.video_durumu != VideoDurumu::Oynuyor) {
        kontrol_cubugu(app, ui, ctx, video);
    } else if ustunde && app.tam_ekran {
        ctx.set_cursor_icon(egui::CursorIcon::None);
    }
}

fn ses_modu_ekrani(app: &mut Uygulama, ui: &mut egui::Ui, p: &egui::Painter, video: egui::Rect, koseler: f32) {
    p.rect_filled(video, koseler, tema::YUZEY());
    tema::dikey_gecis(&p.with_clip_rect(video), video, Color32::TRANSPARENT, Color32::from_black_alpha(90));
    let m = video.center() - egui::vec2(0.0, 26.0);
    let k = app.secili.clone();
    if let Some(k) = &k {
        let doku = k.avatar.clone().or_else(|| app.v2.as_ref().and_then(|v| v.avatar.clone())).and_then(|u| app.resim(&u, ResimTuru::Avatar));
        p.circle_stroke(m, 42.0, egui::Stroke::new(2.0, VURGU()));
        tema::avatar_ciz(ui, m, 38.0, doku.as_ref(), &k.slug);
    }
    // Avatarın sağ altında kulaklık rozeti
    let rozet = egui::Rect::from_center_size(m + egui::vec2(30.0, 30.0), egui::vec2(26.0, 26.0));
    p.circle_filled(rozet.center(), 15.0, VURGU());
    ikon::ciz(p, rozet.shrink(4.0), Ikon::Kulaklik, Color32::BLACK);
    p.text(m + egui::vec2(0.0, 62.0), egui::Align2::CENTER_CENTER, app.m(M::SesModuBaslik), egui::FontId::new(17.0, tema::kalin()), tema::METIN());
    p.text(m + egui::vec2(0.0, 86.0), egui::Align2::CENTER_CENTER, app.m(M::SesModuAciklamaKisa), egui::FontId::proportional(13.0), SOLUK());
    // "Görüntüyü aç": ses modundan tek tıkla çıkış (giriş çark menüsünde). Kontrol çubuğuyla çakışacak kadar
    // alçak videoda çizilmez (çıkış yine çark menüsünden).
    let metin = app.m(M::VideoModunaGec);
    let gal = p.layout_no_wrap(metin.to_string(), egui::FontId::new(13.5, tema::yari()), tema::METIN());
    let dugme = egui::Rect::from_center_size(m + egui::vec2(0.0, 124.0), egui::vec2(gal.size().x + 50.0, 36.0));
    if dugme.bottom() > video.bottom() - CUBUK_KENAR_ALT - ikon::VIDEO_DUGME - 12.0 {
        return;
    }
    let cevap = ui.interact(dugme, ui.scope_id().with("ses_modu_cikis"), egui::Sense::click());
    cevap.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, metin));
    p.rect_filled(dugme, 9.0, if cevap.hovered() { tema::CIZGI() } else { YUZEY_UST() });
    if cevap.has_focus() {
        p.rect_stroke(dugme, 9.0, egui::Stroke::new(2.0, VURGU()), egui::StrokeKind::Inside);
    }
    let ikon_r = egui::Rect::from_center_size(egui::pos2(dugme.left() + 20.0, dugme.center().y), egui::vec2(16.0, 16.0));
    ikon::ciz(p, ikon_r, Ikon::Ekran, tema::METIN());
    p.galley(egui::pos2(dugme.left() + 34.0, dugme.center().y - gal.size().y / 2.0), gal, tema::METIN());
    if cevap.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if cevap.clicked() {
        app.ses_modu_ayarla(ui.ctx(), false);
        app.son_hareket = std::time::Instant::now();
    }
}

/// Kontrol çubuğu ölçüleri: tüm düğmeler `ikon::VIDEO_DUGME` (36), ikonlar 20; grup içi 4, gruplar arası 10;
/// sağ/sol kenar 12, alt kenar 8 (köşedeki tam ekran düğmesi kenara yapışmaz). Düğmelerin kendi iç boşluğu (ikon
/// çevresinde 8) da göze boşluk olarak görünür: gruplar arası görünen mesafe ≈ 8 + 10 + 8 = 26.
const GRUP_ICI: f32 = 4.0;
const GRUP_ARASI: f32 = 10.0;
const CUBUK_KENAR_X: f32 = 12.0;
const CUBUK_KENAR_ALT: f32 = 8.0;

/// Klavye odağı kontrol çubuğundayken çubuk gizlenmez (fare videonun dışında olsa da)
fn cubuk_odak_id() -> egui::Id {
    egui::Id::unique("oynatici_cubuk_odakta")
}

fn cubuk_odakta(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(cubuk_odak_id())).unwrap_or(false)
}

/// Düzen: [oynat · ses · kaydırıcı] | [süre · ● CANLI · gecikme] ……… [yenile] | [⚙ kalite] | [sohbet · tiyatro · tam ekran]
fn kontrol_cubugu(app: &mut Uygulama, ui: &mut egui::Ui, ctx: &egui::Context, video: egui::Rect) {
    let cubuk = egui::Rect::from_min_max(
        egui::pos2(video.left() + CUBUK_KENAR_X, video.bottom() - CUBUK_KENAR_ALT - ikon::VIDEO_DUGME),
        egui::pos2(video.right() - CUBUK_KENAR_X, video.bottom() - CUBUK_KENAR_ALT),
    );
    // Geçiş iki parça: düğme satırının üstünde şeffaftan %59'a, satır boyunca %59'dan %86'ya. Böylece açık
    // sahnelerde de satırın üst kenarındaki ikonlar okunur (önceden orada ~%40 siyahtı).
    let p = ui.painter().with_clip_rect(video);
    let ust = egui::Rect::from_min_max(egui::pos2(video.left(), cubuk.top() - 56.0), egui::pos2(video.right(), cubuk.top()));
    tema::dikey_gecis(&p, ust, Color32::TRANSPARENT, Color32::from_black_alpha(150));
    let alt = egui::Rect::from_min_max(egui::pos2(video.left(), cubuk.top()), video.right_bottom());
    tema::dikey_gecis(&p, alt, Color32::from_black_alpha(150), Color32::from_black_alpha(220));
    let mut cui = ui.new_child(egui::UiBuilder::new().max_rect(cubuk).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let cui = &mut cui;
    cui.spacing_mut().item_spacing.x = GRUP_ICI;
    let mut hareket = false;
    let mut odak = false;

    // ── Oynatma grubu ──
    let duraklatildi = app.video_durumu == VideoDurumu::Duraklatildi;
    let (ik, ip) = if duraklatildi { (Ikon::Oynat, app.m(M::Oynat)) } else { (Ikon::Duraklat, app.m(M::Duraklat)) };
    let c = ikon::video_dugme(cui, ik, ip);
    odak |= c.has_focus();
    if c.clicked() {
        app.oynat_duraklat(ctx);
        hareket = true;
    }
    let (ik, ip) = if app.ayarlar.sessiz || app.ayarlar.ses <= 0.001 { (Ikon::SesKapali, app.m(M::SesiAc)) } else { (Ikon::Ses, app.m(M::SesiKapat)) };
    let c = ikon::video_dugme(cui, ik, ip);
    odak |= c.has_focus();
    if c.clicked() {
        app.ayarlar.sessiz = !app.ayarlar.sessiz;
        app.ses_uygula();
        app.ayarlari_kaydet_sessiz();
        hareket = true;
    }
    let ses_adi = app.m(M::SesSeviyesi);
    cui.scope(|ui| {
        ui.spacing_mut().slider_width = 88.0;
        ui.spacing_mut().interact_size.y = 14.0;
        // egui'nin kendi çizimi burada bozuk görünüyordu: topuz, ray ile aynı yarı saydam rengi kullandığı için
        // içinden beyaz dolgu görünüyordu; dolgu da köşe yuvarlaklığı kadar topuzun ötesine taşıyordu. Bu yüzden
        // egui yalnızca etkileşimi (sürükleme, tıklama, klavye) yapar; ray, dolgu ve topuzu aşağıda biz çizeriz.
        {
            let v = ui.visuals_mut();
            v.selection.bg_fill = Color32::TRANSPARENT;
            for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
                w.bg_fill = Color32::TRANSPARENT;
                w.weak_bg_fill = Color32::TRANSPARENT;
                w.fg_stroke = egui::Stroke::NONE;
                w.bg_stroke = egui::Stroke::NONE;
            }
        }
        let ses = ui.add(egui::Slider::new(&mut app.ayarlar.ses, 0.0..=1.0).show_value(false));
        {
            let r = ses.rect;
            let yaricap = 6.0;
            let y = r.center().y;
            // egui fareyi rayın iki ucundan `yükseklik / 2.5` içeride eşler; topuz imlecin tam altında kalsın
            let pay = r.height() / 2.5;
            let (sol, sag) = (r.left() + pay, r.right() - pay);
            let x = egui::lerp(sol..=sag, app.ayarlar.ses.clamp(0.0, 1.0));
            let ray = egui::Rect::from_min_max(egui::pos2(sol, y - 2.0), egui::pos2(sag, y + 2.0));
            let p = ui.painter();
            p.rect_filled(ray, 2.0, Color32::from_white_alpha(60));
            p.rect_filled(egui::Rect::from_min_max(ray.min, egui::pos2(x, ray.max.y)), 2.0, Color32::WHITE);
            let buyut = if ses.hovered() || ses.dragged() { 1.0 } else { 0.0 };
            p.circle_filled(egui::pos2(x, y), yaricap + buyut, Color32::WHITE);
            if ses.has_focus() {
                p.circle_stroke(egui::pos2(x, y), yaricap + 3.0, egui::Stroke::new(1.5, VURGU()));
            }
        }
        // Ekran okuyucu: kaydırıcının adı ve değeri
        let deger = app.ayarlar.ses;
        ses.widget_info(|| {
            let mut bilgi = egui::WidgetInfo::labeled(egui::Role::Slider, true, ses_adi);
            bilgi.value = Some(f64::from(deger) * 100.0);
            bilgi
        });
        odak |= ses.has_focus();
        if ses.changed() {
            if app.ayarlar.sessiz && app.ayarlar.ses > 0.0 {
                app.ayarlar.sessiz = false;
            }
            app.ses_uygula();
            hareket = true;
        }
        if ses.drag_stopped() || (ses.changed() && !ses.dragged()) {
            app.ayarlari_kaydet_sessiz();
        }
    });
    // ── Bilgi grubu ──
    cui.add_space(GRUP_ARASI - GRUP_ICI);
    // Dar çubukta (sohbet açık, küçük pencere) yazılar sağdaki düğmelerle çakışmasın: önce kalite adı,
    // daha da darsa yayın süresi gizlenir
    let genislik = cubuk.width();
    let sure_goster = genislik >= 500.0;
    let kalite_adi_goster = genislik >= 640.0;
    // Yayın süresi
    if let Some(b) = app.secili.as_ref().and_then(|k| k.baslangic).filter(|_| sure_goster) {
        cui.label(tema::y(crate::zaman::sure_bicimle(crate::zaman::simdi() - b), 14.0).color(Color32::WHITE));
        cui.add_space(GRUP_ARASI / 2.0 - GRUP_ICI);
    }
    ctx.request_repaint_after(std::time::Duration::from_millis(1000));
    // ● CANLI
    let gal = cui.painter().layout_no_wrap(app.m(M::Canli).to_string(), egui::FontId::new(13.0, tema::kalin()), Color32::WHITE);
    let (r, canli_cevap) = cui.allocate_exact_size(egui::vec2(gal.size().x + 22.0, 28.0), egui::Sense::hover());
    cui.painter().circle_filled(egui::pos2(r.left() + 8.0, r.center().y), 4.0, VURGU());
    cui.painter().galley(egui::pos2(r.left() + 18.0, r.center().y - gal.size().y / 2.0), gal, Color32::WHITE);
    // Ölçülen canlı gecikme (iki modda da, Kick listesi yayın saati içeriyorsa). Geniş çubukta CANLI'nın
    // yanında, dar çubukta CANLI'nın ipucunda (sağdaki düğmelerin üstüne binmesin).
    if let Some(g) = app.olculen_gecikme {
        let metin = if app.ayarlar.dil == crate::localization::Dil::Turkce { format!("{g:.1} sn").replace('.', ",") } else { format!("{g:.1} s") };
        if genislik >= 640.0 {
            cui.label(tema::y(&metin, 13.0).color(ikon::VIDEO_METIN)).on_hover_text(app.m(M::GecikmeIpucu));
        } else {
            canli_cevap.on_hover_text(format!("{metin} — {}", app.m(M::GecikmeIpucu)));
        }
    }

    // Sağ taraf
    let mut ayar_dugmesi: Option<egui::Rect> = None;
    cui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = GRUP_ICI;
        // ── Görünüm grubu (sağdan sola: tam ekran, tiyatro, sohbet) ──
        let (ik, ip) = if app.tam_ekran { (Ikon::TamEkrandanCik, app.m(M::TamEkrandanCik)) } else { (Ikon::TamEkran, app.m(M::TamEkran)) };
        let c = ikon::video_dugme(ui, ik, ip);
        odak |= c.has_focus();
        if c.clicked() {
            let yeni = !app.tam_ekran;
            app.tam_ekran_ayarla(ctx, yeni);
            hareket = true;
        }
        if !app.tam_ekran {
            let c = ikon::video_dugme(ui, Ikon::Tiyatro, app.m(M::Tiyatro));
            odak |= c.has_focus();
            if c.clicked() {
                app.tiyatro = !app.tiyatro;
                hareket = true;
            }
        }
        if !app.ayarlar.sohbet_paneli_acik && !app.tam_ekran {
            let c = ikon::video_dugme(ui, Ikon::Sohbet, app.m(M::SohbetiGoster));
            odak |= c.has_focus();
            if c.clicked() {
                app.ayarlar.sohbet_paneli_acik = true;
                app.ayarlari_kaydet_sessiz();
            }
        }
        ui.add_space(GRUP_ARASI - GRUP_ICI);
        // ── Oynatma ayarları: çark + seçili kalite TEK düğme, ses modunda da yerinde kalır (düzen kaymaz).
        // Menüde: Ses modu anahtarı + Kalite listesi.
        let ad = if app.ayarlar.ses_modu {
            app.m(M::ModSes).to_string()
        } else if let Some(v) = app.secili_varyant() {
            v.gorunen_ad()
        } else if app.ayarlar.kalite.is_empty() {
            app.m(M::KaliteEnYuksek).to_string()
        } else {
            app.kaliteler.iter().find(|v| v.ad == app.ayarlar.kalite).map(|v| v.gorunen_ad()).unwrap_or_else(|| app.ayarlar.kalite.clone())
        };
        let etiket = if kalite_adi_goster { ad.as_str() } else { "" };
        let ayar = ikon::video_metinli_dugme(ui, Ikon::Ayar, etiket, app.m(M::OynatmaAyarlari));
        odak |= ayar.has_focus();
        if ayar.clicked() {
            app.kalite_menusu = !app.kalite_menusu;
            hareket = true;
        }
        ayar_dugmesi = Some(ayar.rect);
        ui.add_space(GRUP_ARASI - GRUP_ICI);
        // ── Araç: yayını yenile (oynatıcı, yayın adresi ve sohbet baştan kurulur). Görüntü gelmezken kontrol
        // çubuğu hep görünür, düğme de onunla birlikte.
        let yukleniyor = matches!(app.video_durumu, VideoDurumu::Hazirlaniyor | VideoDurumu::YenidenDeneniyor | VideoDurumu::Yok);
        let c = ikon::video_yenile(ui, yukleniyor, app.m(M::YayiniYenile));
        odak |= c.has_focus();
        if c.clicked() {
            app.yayini_yenile();
            hareket = true;
        }
    });
    if hareket || odak {
        app.son_hareket = std::time::Instant::now();
    }
    ctx.data_mut(|d| d.insert_temp(cubuk_odak_id(), odak));
    if let (true, Some(r)) = (app.kalite_menusu, ayar_dugmesi) {
        ayar_menusu(app, ctx, r);
    }
}

/// Çark menüsü: üstte "Ses modu" anahtarı, altında Kalite listesi (ses modunda soluk ve devre dışı; gizlenmez,
/// menü zıplamaz). Esc ile kapanır (`Uygulama::kisayollar`), dışarı tıklayınca kapanır.
fn ayar_menusu(app: &mut Uygulama, ctx: &egui::Context, dugme: egui::Rect) {
    let mut secim: Option<String> = None;
    let mut ses_modu = app.ayarlar.ses_modu;
    let mut mod_degisti = false;
    let alan = egui::Area::new(egui::Id::unique("oynatici_ayar_menusu"))
        .order(egui::Order::Foreground)
        .pivot(egui::Align2::RIGHT_BOTTOM)
        .fixed_pos(egui::pos2(dugme.right(), dugme.top() - 8.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(18, 20, 23, 245))
                .corner_radius(10.0)
                .stroke(egui::Stroke::new(1.0, tema::CIZGI()))
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    // Sabit genişlik: satırlar `available_width` kullandığı için alan sınırsız genişlemesin
                    ui.set_width(220.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    // 1) Ses modu
                    if anahtar_satiri(ui, Ikon::Kulaklik, app.m(M::SesModuBaslik), &mut ses_modu).changed() {
                        mod_degisti = true;
                    }
                    // Ayırıcı (egui separator yerine elle: tam genişlik, ince)
                    ui.add_space(4.0);
                    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 0.0, tema::CIZGI());
                    ui.add_space(6.0);
                    // 2) Kalite
                    ui.label(tema::y(app.m(M::KaliteMenusu), 12.0).color(SOLUK()));
                    ui.add_space(2.0);
                    let gecerli = app.secili_varyant().map(|v| v.ad.clone());
                    let kaliteler = app.kaliteler.clone();
                    ui.add_enabled_ui(!app.ayarlar.ses_modu, |ui| {
                        for v in &kaliteler {
                            let secili = !app.ayarlar.ses_modu && gecerli.as_deref() == Some(v.ad.as_str());
                            let ad = v.gorunen_ad();
                            let yazi = if secili { tema::y(ad, 13.5).color(VURGU()) } else { egui::RichText::new(ad).size(13.5) };
                            let c = ui.add_sized(
                                [ui.available_width(), 30.0],
                                egui::Button::new(yazi).selected(secili).fill(if secili { YUZEY_UST() } else { Color32::TRANSPARENT }),
                            );
                            if c.clicked() {
                                secim = Some(v.ad.clone());
                            }
                        }
                    });
                    if app.ayarlar.ses_modu {
                        ui.add_space(2.0);
                        ui.add(egui::Label::new(tema::y(app.m(M::SesModundaKaliteYok), 12.0).color(SOLUK())).wrap());
                    }
                });
        });
    if mod_degisti {
        app.ses_modu_ayarla(ctx, ses_modu);
    }
    if let Some(s) = secim {
        app.kalite_sec(ctx, s);
    } else if ctx.input(|i| i.pointer.any_click())
        && !alan.response.contains_pointer()
        && !dugme.contains(ctx.input(|i| i.pointer.interact_pos()).unwrap_or_default())
    {
        app.kalite_menusu = false;
    }
}

/// Erişilebilir anahtar satırı: tüm satır tıklanır (fare, Boşluk/Enter), ekran okuyucuya "onay kutusu + seçili"
/// olarak bildirilir; sağda kapsül anahtar.
fn anahtar_satiri(ui: &mut egui::Ui, ikon_turu: Ikon, metin: &str, acik: &mut bool) -> egui::Response {
    let (r, mut c) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 34.0), egui::Sense::click());
    if c.clicked() {
        *acik = !*acik;
        c.mark_changed();
    }
    let durum = *acik;
    c.widget_info(|| egui::WidgetInfo::selected(egui::Role::Switch, true, durum, metin));
    if ui.is_rect_visible(r) {
        // Menü her temada koyu: renkler temadan bağımsız (açık temada da okunur)
        let p = ui.painter();
        if c.hovered() || c.has_focus() {
            p.rect_filled(r, 6.0, Color32::from_white_alpha(16));
        }
        if c.has_focus() {
            p.rect_stroke(r, 6.0, egui::Stroke::new(2.0, VURGU()), egui::StrokeKind::Inside);
        }
        ikon::ciz(p, egui::Rect::from_center_size(egui::pos2(r.left() + 18.0, r.center().y), egui::vec2(18.0, 18.0)), ikon_turu, ikon::VIDEO_METIN);
        p.text(egui::pos2(r.left() + 36.0, r.center().y), egui::Align2::LEFT_CENTER, metin, egui::FontId::new(13.5, tema::yari()), ikon::VIDEO_METIN);
        let k = egui::Rect::from_center_size(egui::pos2(r.right() - 26.0, r.center().y), egui::vec2(34.0, 20.0));
        let t = ui.ctx().animate_bool(c.id, durum);
        // Kapalıyken de iz belirgin (önceki koyu çizgi rengi menü zemininde kayboluyordu)
        p.rect_filled(k, 10.0, Color32::from_white_alpha(70).lerp_to_gamma(VURGU(), t));
        p.circle_filled(egui::pos2(egui::lerp(k.left() + 10.0..=k.right() - 10.0, t), k.center().y), 7.0, Color32::WHITE);
    }
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    c
}

/// Normal görünüm: video üstte, altında kanal başlığı ve "Hakkında" kartı; sayfa kaydırılır (Kick gibi).
fn kaydirilabilir_sayfa(app: &mut Uygulama, ui: &mut egui::Ui, ctx: &egui::Context) {
    let alan = ui.available_rect_before_wrap();
    let tiyatro = app.tiyatro;
    if tiyatro {
        // Tiyatro: video kenardan kenara; kaydırma çubuğu yer ayırmaz (yalnızca fare yaklaşınca belirir),
        // bilgi sütunu zaten kenarlardan içeride olduğu için hiçbir şeyi örtmez
        ui.spacing_mut().scroll = egui::style::ScrollStyle::floating();
    } else {
        // Sağdaki takip düğmesi / izleyici sayısı / kartlar kaydırma çubuğuna yapışmasın
        ui.spacing_mut().scroll.bar_inner_margin = 12.0;
    }
    tema::kaydirma(ui, egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt("izle_sayfasi"), |ui| {
        let w = ui.available_width();
        // Başlık ve "Hakkında" videonun sütununa hizalanır (video yükseklikten dolayı daraldığında
        // bilgi satırı kenarlara/kaydırma çubuğuna taşmaz)
        let mut sutun = w;
        if app.video_durumu == VideoDurumu::Cevrimdisi {
            // Yayında değil: oynatıcı yerine çevrimdışı kartı
            cevrimdisi_karti(app, ui, w);
        } else if tiyatro {
            // Tiyatro: video tüm genişliği kaplar; altta başlık satırının üst kısmı görünür kalır ki
            // aşağıda içerik olduğu belli olsun (görüntü video alanı içinde oranını korur)
            let h = (alan.height() - 96.0).max(160.0);
            let (video, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
            video_alani(app, ui, ctx, video);
            // Bilgi sütunu kenarlara yapışmaz; çok geniş ekranda da okunabilir genişlikte kalır
            sutun = (w - 2.0 * 28.0).min(1400.0).max(w.min(420.0));
        } else {
            // Video, başlık satırı görünür kalacak şekilde ekrana sığar
            let h = (w * 9.0 / 16.0).min((alan.height() - 118.0).max(160.0));
            let vw = h * 16.0 / 9.0;
            let (satir, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
            let video = egui::Rect::from_min_size(egui::pos2(satir.center().x - vw / 2.0, satir.top()), egui::vec2(vw, h));
            video_alani(app, ui, ctx, video);
            // Çok dar videoda bilgi sütunu yine okunabilir genişlikte kalır
            sutun = vw.max(w.min(420.0)).min(w);
        }
        ui.add_space(16.0);
        let bosluk = ((w - sutun) / 2.0).max(0.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(bosluk);
            ui.vertical(|ui| {
                ui.set_width(sutun);
                ui.spacing_mut().item_spacing.x = 8.0;
                kanal_bilgisi(app, ui);
                ui.add_space(18.0);
                hakkinda(app, ui);
                ui.add_space(24.0);
            });
        });
    });
}

/// Çevrimdışı kanal: oynatıcı yerine sabit yükseklikte, ortalanmış bir durum kartı
fn cevrimdisi_karti(app: &mut Uygulama, ui: &mut egui::Ui, w: f32) {
    let Some(k) = app.secili.clone() else { return };
    // Yükseklik içeriğe göre (dar pencerede açıklama iki-üç satıra iner, düğme kesilmesin)
    let aciklama_h = ui.painter().layout(app.m(M::CevrimdisiAciklama).to_string(), egui::FontId::proportional(13.0), SOLUK(), (w - 80.0).min(520.0)).size().y;
    let gereken = 196.0 + aciklama_h;
    let h = (w * 0.28).clamp(200.0, 300.0).max(gereken);
    let (r, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 12.0, YUZEY());
    tema::dikey_gecis(
        &p.with_clip_rect(r.shrink(1.0)),
        egui::Rect::from_min_max(egui::pos2(r.left(), r.center().y), r.right_bottom()),
        Color32::TRANSPARENT,
        Color32::from_black_alpha(40),
    );
    let v2 = app.v2.clone();
    let ad = v2.as_ref().map(|v| v.ad.clone()).filter(|a| !a.is_empty()).unwrap_or_else(|| if k.ad.is_empty() { k.slug.clone() } else { k.ad.clone() });
    let doku = k.avatar.clone().or_else(|| v2.as_ref().and_then(|v| v.avatar.clone())).and_then(|u| app.resim(&u, ResimTuru::Avatar));
    let ust_bosluk = ((h - gereken) / 2.0).max(0.0);
    let merkez = egui::pos2(r.center().x, r.top() + 24.0 + 35.0 + ust_bosluk);
    // Soluk halka + avatar
    ui.painter().circle_stroke(merkez, 35.0, egui::Stroke::new(2.0, tema::CIZGI()));
    tema::avatar_ciz(ui, merkez, 31.0, doku.as_ref(), &k.slug);
    let p = ui.painter();
    let baslik_y = merkez.y + 52.0;
    // Uzun adlar kartın dışına taşmasın
    let mut is = egui::text::LayoutJob::default();
    is.append(&ad, 0.0, egui::TextFormat::simple(egui::FontId::new(18.0, tema::kalin()), tema::METIN()));
    is.append(&format!(" {}", app.m(M::CevrimdisiBaslik)), 0.0, egui::TextFormat::simple(egui::FontId::new(18.0, tema::yari()), SOLUK()));
    is.wrap = egui::text::TextWrapping::truncate_at_width(w - 48.0);
    is.halign = egui::Align::Center;
    let gal = ui.fonts_mut(|f| f.layout_job(is));
    p.galley(egui::pos2(r.center().x, baslik_y - gal.size().y / 2.0), gal, tema::METIN());
    let aciklama = p.layout(app.m(M::CevrimdisiAciklama).to_string(), egui::FontId::proportional(13.0), SOLUK(), (w - 80.0).min(520.0));
    let ay = baslik_y + 18.0;
    p.galley(egui::pos2(r.center().x - aciklama.size().x / 2.0, ay), aciklama.clone(), SOLUK());
    // "Yeniden kontrol et" düğmesi
    let metin = app.m(M::YenidenKontrol);
    let gal = p.layout_no_wrap(metin.to_string(), egui::FontId::new(13.5, tema::yari()), tema::METIN());
    let dugme = egui::Rect::from_center_size(egui::pos2(r.center().x, ay + aciklama.size().y + 26.0), egui::vec2(gal.size().x + 50.0, 34.0));
    {
        let cevap = ui.interact(dugme, ui.scope_id().with("cevrimdisi_yenile"), egui::Sense::click());
        let p = ui.painter();
        p.rect_filled(dugme, 9.0, if cevap.hovered() { tema::CIZGI() } else { YUZEY_UST() });
        let ikon_r = egui::Rect::from_center_size(egui::pos2(dugme.left() + 20.0, dugme.center().y), egui::vec2(16.0, 16.0));
        ikon::yenile_simgesi(ui.painter(), ikon_r, tema::METIN());
        ui.painter().galley(egui::pos2(dugme.left() + 34.0, dugme.center().y - gal.size().y / 2.0), gal, tema::METIN());
        if cevap.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if cevap.clicked() {
            app.yayini_yenile();
        }
    }
}

/// Kanal başlığı: avatar · ad (+onay) · yayın başlığı · yeşil kategori + dil/18+/etiketler | Takip düğmesi · izleyici
/// Kanal bilgisi (v2) henüz gelmedi ve gelmesi bekleniyor: iskelet gösterilir
fn kanal_yukleniyor(app: &Uygulama) -> bool {
    app.v2.is_none() && !matches!(app.video_durumu, VideoDurumu::Hata(_))
}

fn kanal_bilgisi(app: &mut Uygulama, ui: &mut egui::Ui) {
    let Some(k) = app.secili.clone() else { return };
    let v2 = app.v2.clone();
    let yukleniyor = kanal_yukleniyor(app);
    // Dar pencerede (ör. sohbet açıkken 960 px) düğme ve izleyici sayısı başlığın altına iner;
    // yan yana sığdırmaya çalışmak öğeleri üst üste bindirir ve sayfayı sohbet panelinin altına taşırır
    // Takip düğmesi + favori (yıldız) düğmesi + izleyici
    let sag_g = 282.0;
    let dar = ui.available_width() < 78.0 + sag_g + 12.0 + 220.0;
    ui.horizontal_top(|ui| {
        // Avatar (canlıysa yeşil halka + CANLI)
        let (r, _) = ui.allocate_exact_size(egui::vec2(68.0, 68.0), egui::Sense::hover());
        let doku = k.avatar.clone().or_else(|| v2.as_ref().and_then(|v| v.avatar.clone())).and_then(|u| app.resim(&u, ResimTuru::Avatar));
        if k.canli {
            ui.painter().circle_stroke(r.center(), 32.0, egui::Stroke::new(2.5, VURGU()));
        }
        tema::avatar_ciz(ui, r.center(), 28.5, doku.as_ref(), &k.slug);
        if k.canli {
            let boyut = tema::rozet_boyutu(ui.painter(), app.m(M::Canli));
            let konum = egui::pos2(r.center().x - boyut.x / 2.0, r.bottom() - 10.0);
            ui.painter().rect_filled(egui::Rect::from_min_size(konum, boyut).expand(2.0), 5.0, ARKA_PLAN());
            tema::rozet(ui.painter(), konum, app.m(M::Canli), CANLI);
        }
        ui.add_space(10.0);
        // Sağ sütun genişliği (düğme + izleyici) ayrılır, kalan alan başlık bilgisine
        let sol_g = if dar { ui.available_width().max(120.0) } else { (ui.available_width() - sag_g - 12.0).max(160.0) };
        ui.vertical(|ui| {
            ui.set_width(sol_g);
            ui.spacing_mut().item_spacing.y = 4.0;
            let ad = v2
                .as_ref()
                .map(|v| v.ad.clone())
                .filter(|a| !a.is_empty())
                .or_else(|| (!k.ad.is_empty()).then(|| k.ad.clone()))
                .unwrap_or_else(|| k.slug.clone());
            ui.horizontal(|ui| {
                ui.label(tema::k(&ad, 20.0));
                if v2.as_ref().is_some_and(|v| v.onayli) {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                    ikon::ciz(ui.painter(), r, Ikon::Onay, VURGU());
                }
            });
            if !k.baslik.is_empty() {
                ui.add(egui::Label::new(tema::y(&k.baslik, 15.0)).truncate());
            } else if yukleniyor {
                // Başlık gelene kadar aynı yükseklikte yer tutucu (sonradan içerik aşağı kaymaz)
                ui.add_space(2.0);
                tema::iskelet_cubuk(ui, sol_g * 0.55, 15.0);
                ui.add_space(2.0);
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if yukleniyor {
                    for g in [96.0, 62.0, 44.0] {
                        tema::iskelet_cubuk(ui, g, 25.0);
                    }
                    return;
                }
                if !k.kategori.is_empty() {
                    let c = ui.add(egui::Label::new(tema::y(&k.kategori, 14.0).color(VURGU())).sense(egui::Sense::click()));
                    if c.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if c.clicked() {
                        app.kategoriye_git_ad(&k.kategori);
                    }
                }
                if let Some(v) = &v2 {
                    let dil = (!v.dil.is_empty()).then(|| crate::localization::dil_adi(app.ayarlar.dil, &dil_kodu(&v.dil)));
                    if let Some(d) = &dil {
                        hap(ui, d);
                    }
                    if v.yetiskin {
                        hap(ui, "18+");
                    }
                    // Dil adını tekrar eden etiketler gösterilmez
                    for e in
                        v.etiketler.iter().filter(|e| dil.as_ref().is_none_or(|d| !e.eq_ignore_ascii_case(d) && e.to_lowercase() != d.to_lowercase())).take(3)
                    {
                        hap(ui, e);
                    }
                }
            });
        });
        if !dar {
            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        takip_dugmesi(app, ui, &k);
                        ui.spacing_mut().item_spacing.x = 6.0;
                        favori_dugmesi(app, ui, &k);
                    });
                });
                if k.canli {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| izleyici_sayisi(app, ui, &k));
                    });
                }
            });
        }
    });
    if dar {
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            takip_dugmesi(app, ui, &k);
            ui.add_space(6.0);
            favori_dugmesi(app, ui, &k);
            if k.canli {
                ui.add_space(6.0);
                // İç içe grubun genişliği önceden ölçülür: sığmıyorsa alt satıra (kesilmesin)
                let sayi = crate::app::sayi_bicimle(k.izleyici);
                let olc = |m: &str, f: egui::FontId| ui.painter().layout_no_wrap(m.to_string(), f, Color32::WHITE).size().x;
                let g = 18.0 + 10.0 + olc(&sayi, egui::FontId::new(14.0, tema::kalin())) + olc(app.m(M::KisiIzliyor), egui::FontId::new(14.0, tema::yari()));
                if ui.available_size_before_wrap().x < g {
                    ui.end_row();
                }
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                    ikon::ciz(ui.painter(), r, Ikon::Izleyici, tema::METIN());
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.label(tema::k(crate::app::sayi_bicimle(k.izleyici), 14.0).color(izleyici_rengi(app)));
                    ui.label(tema::y(app.m(M::KisiIzliyor), 14.0));
                });
            }
        });
    }
}

/// "👤 90.000 kişi izliyor" (sağdan sola düzende çağrılır)
fn izleyici_sayisi(app: &Uygulama, ui: &mut egui::Ui, k: &SeciliKanal) {
    ui.spacing_mut().item_spacing.x = 5.0;
    ui.label(tema::y(app.m(M::KisiIzliyor), 14.0));
    ui.label(tema::k(crate::app::sayi_bicimle(k.izleyici), 14.0).color(izleyici_rengi(app)));
    let (r, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
    ikon::ciz(ui.painter(), r, Ikon::Izleyici, tema::METIN());
}

/// Sayı 3 dakikadır güncellenemediyse (bağlantı yok / uç bozuk) soluk: eski değer güncelmiş gibi durmasın
fn izleyici_rengi(app: &Uygulama) -> Color32 {
    if app.izleyici_bayat() {
        VURGU().gamma_multiply(0.45)
    } else {
        VURGU()
    }
}

/// Kick'in verdiği dil adını ("Turkish") koda çevir; kod geldiyse olduğu gibi
fn dil_kodu(dil: &str) -> String {
    match dil.to_ascii_lowercase().as_str() {
        "turkish" => "tr".into(),
        "english" => "en".into(),
        "spanish" => "es".into(),
        "german" => "de".into(),
        "french" => "fr".into(),
        "portuguese" => "pt".into(),
        "arabic" => "ar".into(),
        "russian" => "ru".into(),
        "italian" => "it".into(),
        "polish" => "pl".into(),
        k => k.to_string(),
    }
}

/// Gri yuvarlak etiket
fn hap(ui: &mut egui::Ui, metin: &str) {
    // Çerçeve genişliğini sarmalayıcı önceden bilemez: sığmayacaksa yeni satıra geç
    if ui.layout().main_wrap {
        let g = ui.painter().layout_no_wrap(metin.to_string(), egui::FontId::new(13.0, tema::yari()), Color32::WHITE).size().x + 20.0;
        if ui.available_size_before_wrap().x < g && ui.cursor().left() > ui.max_rect().left() + 1.0 {
            ui.end_row();
        }
    }
    egui::Frame::new().fill(tema::YUZEY_UST()).corner_radius(13.0).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
        ui.add(egui::Label::new(tema::y(metin, 13.0).color(tema::ETIKET_METIN())).wrap_mode(egui::TextWrapMode::Extend));
    });
}

/// "Hakkında" kartı: onay, takipçi sayısı, sosyal bağlantılar, biyografi (veri yoksa gösterilmez)
fn hakkinda(app: &mut Uygulama, ui: &mut egui::Ui) {
    let Some(v) = app.v2.clone() else {
        if app.secili.is_some() && kanal_yukleniyor(app) {
            hakkinda_iskeleti(app, ui);
        }
        return;
    };
    if v.takipci.is_none() && v.biyografi.is_empty() && v.sosyal.is_empty() {
        return;
    }
    egui::Frame::new().fill(YUZEY()).corner_radius(12.0).inner_margin(egui::Margin::symmetric(22, 18)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 12.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(tema::k(app.m(M::Hakkinda), 18.0));
            if v.onayli {
                let (r, _) = ui.allocate_exact_size(egui::vec2(17.0, 17.0), egui::Sense::hover());
                ikon::ciz(ui.painter(), r, Ikon::Onay, VURGU());
            }
            if let Some(t) = v.takipci {
                ui.add_space(6.0);
                ui.label(tema::k(tema::kisa_sayi(t), 18.0).color(VURGU()));
                ui.label(tema::y(app.m(M::Takipciler), 17.0).color(SOLUK()));
            }
        });
        if !v.sosyal.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 26.0;
                for (platform, deger) in &v.sosyal {
                    let ad = match platform.as_str() {
                        "instagram" => "Instagram",
                        "twitter" => "X",
                        "youtube" => "YouTube",
                        "discord" => "Discord",
                        "tiktok" => "TikTok",
                        "facebook" => "Facebook",
                        d => d,
                    };
                    // Her bağlantı sabit genişlikte bir kutu olarak yerleştirilir (uzun değerler "…" ile
                    // kısalır): iç içe yatay gruplar sarmalayıcıya genişliğini bildiremediği için önceden ölçülür
                    let deger_metni = deger.trim_start_matches('@').trim_start_matches("https://").trim_start_matches("http://");
                    let olc = |m: &str, f: egui::FontId| ui.painter().layout_no_wrap(m.to_string(), f, Color32::WHITE).size().x;
                    let ad_g = olc(ad, egui::FontId::new(13.0, tema::yari()));
                    let deger_g = olc(deger_metni, egui::FontId::new(14.5, tema::kalin())).min(220.0);
                    let tavan = ui.max_rect().width();
                    let genislik = (15.0 + 12.0 + ad_g + deger_g + 2.0).min(tavan);
                    if ui.available_size_before_wrap().x < genislik && ui.cursor().left() > ui.max_rect().left() + 1.0 {
                        ui.end_row();
                    }
                    let (kutu, _) = ui.allocate_exact_size(egui::vec2(genislik, 22.0), egui::Sense::hover());
                    {
                        let p = ui.painter().with_clip_rect(kutu);
                        let r = egui::Rect::from_center_size(egui::pos2(kutu.left() + 7.5, kutu.center().y), egui::vec2(15.0, 15.0));
                        ikon::ciz(&p, r, Ikon::Baglanti, SOLUK());
                        p.text(egui::pos2(kutu.left() + 21.0, kutu.center().y), egui::Align2::LEFT_CENTER, ad, egui::FontId::new(13.0, tema::yari()), SOLUK());
                        let mut is = egui::text::LayoutJob::simple_singleline(deger_metni.to_string(), egui::FontId::new(14.5, tema::kalin()), tema::METIN());
                        is.wrap = egui::text::TextWrapping::truncate_at_width((kutu.width() - 27.0 - ad_g).max(20.0));
                        let gal = ui.fonts_mut(|f| f.layout_job(is));
                        p.galley(egui::pos2(kutu.left() + 27.0 + ad_g, kutu.center().y - gal.size().y / 2.0), gal, tema::METIN());
                    }
                    let c = ui
                        .interact(kutu, ui.scope_id().with(("sosyal", platform)), egui::Sense::click())
                        .on_hover_text(crate::kick::resmi_olmayan::sosyal_adres(platform, deger));
                    if c.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if c.clicked() {
                        crate::kick::oauth::tarayicida_ac(&crate::kick::resmi_olmayan::sosyal_adres(platform, deger));
                    }
                }
            });
        }
        if !v.biyografi.is_empty() {
            ui.label(egui::RichText::new(&v.biyografi).size(14.5).color(tema::METIN()));
        }
    });
}

/// Kanal bilgisi gelene kadar "Hakkında" kartının sabit boyutlu yer tutucusu
fn hakkinda_iskeleti(app: &Uygulama, ui: &mut egui::Ui) {
    egui::Frame::new().fill(YUZEY()).corner_radius(12.0).inner_margin(egui::Margin::symmetric(22, 18)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 12.0;
        let w = ui.available_width();
        ui.horizontal(|ui| {
            ui.label(tema::k(app.m(M::Hakkinda), 18.0));
            ui.add_space(6.0);
            tema::iskelet_cubuk(ui, 110.0, 18.0);
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 26.0;
            for g in [150.0f32, 120.0, 140.0] {
                tema::iskelet_cubuk(ui, g.min(w / 3.5), 16.0);
            }
        });
        tema::iskelet_cubuk(ui, w * 0.9, 13.0);
        tema::iskelet_cubuk(ui, w * 0.6, 13.0);
    });
}

/// Yerel favori düğmesi (girişsiz): boş yıldız = favorilere ekle, dolu sarı yıldız = favoride (üstüne gelince
/// "Favorilerden çıkar"). Tıklama anında uygulanır ve diske yazılır; Kick'e istek gönderilmez.
fn favori_dugmesi(app: &mut Uygulama, ui: &mut egui::Ui, k: &SeciliKanal) {
    let id = if k.yayinci_id > 0 { k.yayinci_id } else { app.v2.as_ref().filter(|v| v.slug.eq_ignore_ascii_case(&k.slug)).map_or(0, |v| v.yayinci_id) };
    let favoride = app.yerel_favori_mi(id, &k.slug);
    let (r, cevap) = ui.allocate_exact_size(egui::vec2(38.0, 38.0), egui::Sense::click());
    let ustunde = cevap.hovered();
    ui.painter().rect_filled(r, 10.0, if ustunde { YUZEY_UST() } else { YUZEY() });
    let ikon_r = egui::Rect::from_center_size(r.center(), egui::vec2(20.0, 20.0));
    let (ik, renk) = if favoride { (Ikon::YildizDolu, tema::UYARI()) } else { (Ikon::Yildiz, if ustunde { tema::UYARI() } else { tema::METIN() }) };
    ikon::ciz(ui.painter(), ikon_r, ik, renk);
    if ustunde {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ipucu = if favoride { app.m(M::FavoridenCikar) } else { app.m(M::FavoriyeEkleIpucu) };
    if cevap.on_hover_text(ipucu).clicked() {
        let mut kanal = k.clone();
        kanal.yayinci_id = id;
        app.yerel_favori_degistir(&kanal);
    }
}

/// Kick'teki takip düğmesi: "Takip Et" (yeşil, boş kalp) / "Takip Ediliyor" (dolu kalp; üstüne gelince
/// "Takipten Çık"). İşlem doğrudan Kick hesabında yapılır; sürerken bekleme göstergesi çizilir.
fn takip_dugmesi(app: &mut Uygulama, ui: &mut egui::Ui, k: &SeciliKanal) {
    let takipte = app.takip_ediliyor(&k.slug);
    let isleniyor = app.takip_islemi.is_some() && app.kanal_sayfasi_acik;
    // Genişlik iki metnin uzununa göre: üstüne gelince yazı değişse de düğme zıplamasın
    let font = egui::FontId::new(14.0, tema::yari());
    let olc = |m: &str| ui.painter().layout_no_wrap(m.to_string(), font.clone(), Color32::WHITE).size().x;
    let genislik = if takipte { olc(app.m(M::TakipEdiliyor)).max(olc(app.m(M::TakiptenCik))) } else { olc(app.m(M::TakipEt)) };
    let (r, cevap) = ui.allocate_exact_size(egui::vec2(genislik + 48.0, 38.0), if isleniyor { egui::Sense::hover() } else { egui::Sense::click() });
    let ustunde = cevap.hovered() && !isleniyor;
    let (metin, arka, yazi, ik, ikon_renk) = if takipte {
        if ustunde {
            (app.m(M::TakiptenCik), YUZEY(), tema::METIN(), Ikon::Kalp, tema::METIN())
        } else {
            (app.m(M::TakipEdiliyor), YUZEY_UST(), tema::METIN(), Ikon::KalpDolu, VURGU())
        }
    } else {
        let arka = if ustunde { tema::VURGU_KOYU().lerp_to_gamma(VURGU(), 0.7) } else { VURGU() };
        (app.m(M::TakipEt), arka, Color32::BLACK, Ikon::Kalp, Color32::BLACK)
    };
    let p = ui.painter();
    p.rect_filled(r, 10.0, arka);
    let ikon_r = egui::Rect::from_center_size(egui::pos2(r.left() + 20.0, r.center().y), egui::vec2(18.0, 18.0));
    if isleniyor {
        egui::Spinner::new().size(15.0).color(yazi).paint_at(ui, ikon_r);
    } else {
        ikon::ciz(p, ikon_r, ik, ikon_renk);
    }
    let gal = ui.painter().layout_no_wrap(metin.to_string(), font, yazi);
    ui.painter().galley(egui::pos2(r.left() + 36.0, r.center().y - gal.size().y / 2.0), gal, yazi);
    if ustunde {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let cevap = if isleniyor { cevap.on_hover_text(app.m(M::KanalSayfasiAcik)) } else { cevap };
    if cevap.clicked() {
        app.takip_dugmesi();
    }
}
