//! Özel başlık çubuğu: Windows'un çubuğu kapalı (`main.rs`, `with_decorations(false)`); pencereyi taşıma, küçültme,
//! ekranı kaplama, kapatma ve kenardan boyutlandırma burada. Tiyatro modunda da görünür, F11 tam ekranda gizlidir.

use crate::app::{Sayfa, Uygulama};
use crate::localization::M;
use crate::ui::tema::{self, CIZGI, METIN, PANEL, SOLUK, VURGU, YUZEY_UST};
use eframe::egui::{self, pos2, vec2, Color32, CursorIcon, Rect, ResizeDirection, Sense, Stroke, ViewportCommand};

const YUKSEKLIK: f32 = 30.0;
const DUGME_GENISLIK: f32 = 44.0;
/// Windows'un kapatma düğmesi kırmızısı
const KAPAT_RENGI: Color32 = Color32::from_rgb(0xC4, 0x2B, 0x1C);

#[derive(Clone, Copy)]
enum Dugme {
    Kucult,
    Kapla,
    GeriAl,
    Kapat,
}

fn kapli(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

pub fn goster(app: &Uygulama, ui: &mut egui::Ui) {
    egui::Panel::top("baslik_cubugu").exact_size(YUKSEKLIK).frame(egui::Frame::new().fill(PANEL())).show(ui, |ui| {
        let ctx = ui.ctx().clone();
        let r = ui.max_rect();
        let kapli = kapli(&ctx);

        // Boş alan: sürükleyince pencere taşınır, çift tıklayınca ekranı kaplar / eski boyuta döner
        let alan = ui.interact(r, ui.scope_id().with("tasi"), Sense::click_and_drag());
        if alan.double_clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!kapli));
        } else if alan.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }

        // Düğmeler sağ kenara ve köşeye tam yaslanır (ekranı kaplarken köşeye gidince de basılabilsin)
        let dugme_r = |sira: f32| Rect::from_min_size(pos2(r.right() - DUGME_GENISLIK * sira, r.top()), vec2(DUGME_GENISLIK, r.height()));
        if dugme(ui, dugme_r(3.0), Dugme::Kucult, app.m(M::PencereKucult)).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
        let (tur, ad) = if kapli { (Dugme::GeriAl, app.m(M::PencereGeriAl)) } else { (Dugme::Kapla, app.m(M::PencereKapla)) };
        if dugme(ui, dugme_r(2.0), tur, ad).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!kapli));
        }
        if dugme(ui, dugme_r(1.0), Dugme::Kapat, app.m(M::Kapat)).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }

        // Sol: yeşil işaret + uygulama adı + bulunulan yer
        let sol = r.left() + 14.0;
        let isaret = Rect::from_center_size(pos2(sol + 1.5, r.center().y), vec2(3.0, 12.0));
        let yazi = egui::FontId::new(12.0, tema::yari());
        let sinir = Rect::from_min_max(r.min, pos2(r.right() - DUGME_GENISLIK * 3.0 - 12.0, r.bottom()));
        let p = ui.painter().with_clip_rect(sinir);
        p.rect_filled(isaret, 1.5, VURGU());
        let ad_r = p.text(pos2(sol + 11.0, r.center().y), egui::Align2::LEFT_CENTER, app.m(M::UygulamaAdi), yazi.clone(), METIN());
        let yer = match app.sayfa {
            Sayfa::Kesfet => app.m(M::Kesfet),
            Sayfa::Takip => app.m(M::TakipEdilenler),
            Sayfa::Izle => app.secili.as_ref().map(|k| if k.ad.is_empty() { k.slug.as_str() } else { k.ad.as_str() }).unwrap_or(""),
        };
        if !yer.is_empty() {
            p.vline(ad_r.right() + 10.0, r.center().y - 6.0..=r.center().y + 6.0, Stroke::new(1.0, CIZGI()));
            p.text(pos2(ad_r.right() + 20.0, r.center().y), egui::Align2::LEFT_CENTER, yer, yazi, SOLUK());
        }
    });
}

fn dugme(ui: &egui::Ui, r: Rect, tur: Dugme, ad: &str) -> egui::Response {
    let sira = match tur {
        Dugme::Kucult => 0,
        Dugme::Kapla | Dugme::GeriAl => 1,
        Dugme::Kapat => 2,
    };
    let cevap = ui.interact(r, ui.scope_id().with(("pencere_dugmesi", sira)), Sense::click());
    cevap.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, ad));
    let p = ui.painter();
    let basili = cevap.is_pointer_button_down_on();
    let ustunde = cevap.hovered() || basili || cevap.has_focus();
    let renk = match tur {
        Dugme::Kapat if ustunde => Color32::WHITE,
        _ if ustunde => METIN(),
        _ => SOLUK(),
    };
    if ustunde {
        let zemin = if matches!(tur, Dugme::Kapat) { KAPAT_RENGI } else { YUZEY_UST() };
        p.rect_filled(r, 0.0, if basili { zemin.gamma_multiply(0.8) } else { zemin });
    }
    let st = Stroke::new(1.2, renk);
    let k = Rect::from_center_size(r.center(), vec2(9.0, 9.0));
    match tur {
        Dugme::Kucult => {
            p.hline(k.x_range(), k.center().y, st);
        }
        Dugme::Kapla => {
            p.rect_stroke(k, 1.5, st, egui::StrokeKind::Middle);
        }
        Dugme::GeriAl => {
            // Önde kare, arkasında sağ üste kaymış ikinci karenin görünen kenarları
            let on = Rect::from_min_max(k.min + vec2(0.0, 2.5), k.max - vec2(2.5, 0.0));
            p.rect_stroke(on, 1.5, st, egui::StrokeKind::Middle);
            p.add(egui::Shape::line(
                vec![
                    pos2(k.left() + 2.5, on.top()),
                    pos2(k.left() + 2.5, k.top()),
                    k.right_top(),
                    pos2(k.right(), k.bottom() - 2.5),
                    pos2(on.right(), k.bottom() - 2.5),
                ],
                st,
            ));
        }
        Dugme::Kapat => {
            p.line_segment([k.left_top(), k.right_bottom()], st);
            p.line_segment([k.right_top(), k.left_bottom()], st);
        }
    }
    cevap.on_hover_text(ad)
}

/// Pencerenin kenar ve köşelerinden boyutlandırma (Windows çerçevesi olmadığı için). Karenin SONUNDA çağrılır:
/// kenar şeritleri altlarındaki panellerden önce tıklama alır. Ekranı kaplarken ve tam ekranda kapalıdır.
pub fn kenarlar(app: &Uygulama, ui: &egui::Ui) {
    let ctx = ui.ctx();
    if app.tam_ekran || kapli(ctx) {
        return;
    }
    const K: f32 = 4.0; // kenar şeridi
    const KOSE: f32 = 10.0;
    let r = ctx.content_rect();
    let kose = |x: f32, y: f32| Rect::from_min_max(pos2(x, y), pos2(x, y)).expand(KOSE).intersect(r);
    // Köşeler en sonda: kenarlarla çakıştığı yerde köşe kazanır
    let bolgeler = [
        (Rect::from_min_max(r.min, pos2(r.right(), r.top() + K)), ResizeDirection::North, CursorIcon::ResizeVertical),
        (Rect::from_min_max(pos2(r.left(), r.bottom() - K), r.max), ResizeDirection::South, CursorIcon::ResizeVertical),
        (Rect::from_min_max(r.min, pos2(r.left() + K, r.bottom())), ResizeDirection::West, CursorIcon::ResizeHorizontal),
        (Rect::from_min_max(pos2(r.right() - K, r.top()), r.max), ResizeDirection::East, CursorIcon::ResizeHorizontal),
        (kose(r.left(), r.top()), ResizeDirection::NorthWest, CursorIcon::ResizeNwSe),
        // Sağ üst köşe küçük: kapatma düğmesinin alanını yemesin
        (Rect::from_min_max(pos2(r.right() - K, r.top()), pos2(r.right(), r.top() + K)), ResizeDirection::NorthEast, CursorIcon::ResizeNeSw),
        (kose(r.left(), r.bottom()), ResizeDirection::SouthWest, CursorIcon::ResizeNeSw),
        (kose(r.right(), r.bottom()), ResizeDirection::SouthEast, CursorIcon::ResizeNwSe),
    ];
    for (i, (bolge, yon, imlec)) in bolgeler.into_iter().enumerate() {
        let c = ui.interact(bolge, egui::Id::unique(("pencere_kenari", i)), Sense::drag());
        if c.hovered() || c.dragged() {
            ctx.set_cursor_icon(imlec);
        }
        if c.is_pointer_button_down_on() && ctx.input(|g| g.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(yon));
        }
    }
}
