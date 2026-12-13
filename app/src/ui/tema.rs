//! Tasarım sistemi: Kick'in koyu paletinden ilham alan, daha sakin ve modern yüzeyler.
//! Yazı tipi: Inter (küçültülmüş, gömülü). Kalınlıklar için ayrı aileler: "yari" ve "kalin".

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, RichText, Stroke};
use std::sync::{Arc, OnceLock};

/// Canlı rozeti kırmızısı (tüm temalarda aynı)
pub const CANLI: Color32 = Color32::from_rgb(0xEB, 0x04, 0x00);

/// Tema seçenekleri (ayarlarda saklanır)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum TemaTuru {
    /// Gerçek siyah (AMOLED ekranlarda enerji tasarrufu)
    Amoled,
    /// Dengeli koyu tema
    #[default]
    Siyah,
    /// Açık tema
    Beyaz,
}

struct Palet {
    acik: bool,
    vurgu: Color32,
    vurgu_koyu: Color32,
    arka_plan: Color32,
    panel: Color32,
    yuzey: Color32,
    yuzey_ust: Color32,
    cizgi: Color32,
    soluk: Color32,
    metin: Color32,
    uyari: Color32,
    etiket_metin: Color32,
    golge: u8,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

static AMOLED: Palet = Palet {
    acik: false,
    vurgu: rgb(0x53, 0xFC, 0x18),
    vurgu_koyu: rgb(0x2E, 0x8F, 0x0C),
    arka_plan: rgb(0x00, 0x00, 0x00),
    panel: rgb(0x00, 0x00, 0x00),
    yuzey: rgb(0x0F, 0x10, 0x12),
    yuzey_ust: rgb(0x1B, 0x1D, 0x21),
    cizgi: rgb(0x1E, 0x21, 0x25),
    soluk: rgb(0x8B, 0x93, 0x9C),
    metin: rgb(0xEE, 0xF0, 0xF2),
    uyari: rgb(0xE8, 0xB3, 0x3A),
    etiket_metin: rgb(0xC8, 0xCD, 0xD3),
    golge: 160,
};

static SIYAH: Palet = Palet {
    acik: false,
    vurgu: rgb(0x53, 0xFC, 0x18),
    vurgu_koyu: rgb(0x2E, 0x8F, 0x0C),
    arka_plan: rgb(0x0B, 0x0D, 0x0F),
    panel: rgb(0x10, 0x12, 0x15),
    yuzey: rgb(0x17, 0x1A, 0x1E),
    yuzey_ust: rgb(0x20, 0x24, 0x29),
    cizgi: rgb(0x24, 0x28, 0x2E),
    soluk: rgb(0x8B, 0x93, 0x9C),
    metin: rgb(0xEE, 0xF0, 0xF2),
    uyari: rgb(0xE8, 0xB3, 0x3A),
    etiket_metin: rgb(0xC8, 0xCD, 0xD3),
    golge: 140,
};

// Açık temada Kick yeşili beyaz üzerinde okunmaz: koyulaştırılmış yeşil (siyah yazıyla dolgu kontrastı ~6:1)
static BEYAZ: Palet = Palet {
    acik: true,
    vurgu: rgb(0x1F, 0xA8, 0x0A),
    vurgu_koyu: rgb(0x17, 0x7D, 0x08),
    arka_plan: rgb(0xF3, 0xF4, 0xF6),
    panel: rgb(0xFF, 0xFF, 0xFF),
    yuzey: rgb(0xEC, 0xEE, 0xF1),
    yuzey_ust: rgb(0xE1, 0xE4, 0xE8),
    cizgi: rgb(0xDA, 0xDD, 0xE2),
    soluk: rgb(0x5C, 0x64, 0x70),
    metin: rgb(0x14, 0x17, 0x1A),
    uyari: rgb(0x9A, 0x62, 0x00),
    etiket_metin: rgb(0x3D, 0x44, 0x4D),
    golge: 40,
};

static TEMA: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);

fn palet() -> &'static Palet {
    match TEMA.load(std::sync::atomic::Ordering::Relaxed) {
        0 => &AMOLED,
        2 => &BEYAZ,
        _ => &SIYAH,
    }
}

/// Kullanıcı adı rengi gibi dışarıdan gelen renkleri zemin üzerinde okunur yap
/// (açık temada çok açık renkler koyulaştırılır, koyu temada çok koyular açılır).
pub fn okunur(renk: Color32) -> Color32 {
    let [r, g, b, _] = renk.to_array();
    let parlaklik = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0;
    if palet().acik && parlaklik > 0.55 {
        let k = 0.55 / parlaklik;
        Color32::from_rgb((r as f32 * k) as u8, (g as f32 * k) as u8, (b as f32 * k) as u8)
    } else if !palet().acik && parlaklik < 0.35 {
        renk.lerp_to_gamma(Color32::WHITE, 0.45)
    } else {
        renk
    }
}

/// Açık tema mı (bazı çizimler buna göre ayarlanır)
pub fn acik_tema() -> bool {
    palet().acik
}

macro_rules! renkler {
    ($($ad:ident => $alan:ident),* $(,)?) => {$(
        #[allow(non_snake_case)]
        #[inline]
        pub fn $ad() -> Color32 { palet().$alan }
    )*};
}
renkler! {
    VURGU => vurgu, VURGU_KOYU => vurgu_koyu, ARKA_PLAN => arka_plan, PANEL => panel, YUZEY => yuzey,
    YUZEY_UST => yuzey_ust, CIZGI => cizgi, SOLUK => soluk, METIN => metin, UYARI => uyari, ETIKET_METIN => etiket_metin,
}

static INTER_NORMAL: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
static INTER_YARI: &[u8] = include_bytes!("../../assets/fonts/Inter-SemiBold.ttf");
static INTER_KALIN: &[u8] = include_bytes!("../../assets/fonts/Inter-Bold.ttf");
/// Arapça harfler (Inter'de yok): DejaVu Sans'ın yalnızca Arapça blokları (~24 KB)
static ARAPCA_NORMAL: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans-Arabic.ttf");
static ARAPCA_KALIN: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans-Bold-Arabic.ttf");

// Yazı tipi adları bir kez oluşturulur: her karede yüzlerce kez çağrılıyorlar (her seferinde bellek ayrılmasın)
pub fn yari() -> FontFamily {
    static AD: OnceLock<Arc<str>> = OnceLock::new();
    FontFamily::Name(AD.get_or_init(|| "yari".into()).clone())
}
pub fn kalin() -> FontFamily {
    static AD: OnceLock<Arc<str>> = OnceLock::new();
    FontFamily::Name(AD.get_or_init(|| "kalin".into()).clone())
}

/// Yarı kalın metin
pub fn y(metin: impl Into<String>, boyut: f32) -> RichText {
    RichText::new(metin).family(yari()).size(boyut)
}
/// Kalın metin
pub fn k(metin: impl Into<String>, boyut: f32) -> RichText {
    RichText::new(metin).family(kalin()).size(boyut)
}
/// Soluk, küçük metin
pub fn s(metin: impl Into<String>, boyut: f32) -> RichText {
    RichText::new(metin).size(boyut).color(SOLUK())
}

fn yazi_tipleri(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::empty();
    for (ad, veri) in [("inter", INTER_NORMAL), ("inter-yari", INTER_YARI), ("inter-kalin", INTER_KALIN), ("arapca", ARAPCA_NORMAL), ("arapca-kalin", ARAPCA_KALIN)] {
        f.font_data.insert(ad.into(), Arc::new(egui::FontData::from_static(veri)));
    }
    // Inter'de olmayan Arapça harfler için yedek yazı tipi
    f.families.insert(FontFamily::Proportional, vec!["inter".into(), "arapca".into()]);
    f.families.insert(FontFamily::Monospace, vec!["inter".into(), "arapca".into()]);
    f.families.insert(yari(), vec!["inter-yari".into(), "inter".into(), "arapca-kalin".into()]);
    f.families.insert(kalin(), vec!["inter-kalin".into(), "inter".into(), "arapca-kalin".into()]);
    ctx.set_fonts(f);
}

pub fn uygula(ctx: &egui::Context, tema: TemaTuru) {
    yazi_tipleri(ctx);
    tema_uygula(ctx, tema);
}

/// Temayı değiştir (anında; yazı tiplerine dokunmaz)
pub fn tema_uygula(ctx: &egui::Context, tema: TemaTuru) {
    TEMA.store(tema as u8, std::sync::atomic::Ordering::Relaxed);
    let pl = palet();
    let mut v = if pl.acik { egui::Visuals::light() } else { egui::Visuals::dark() };
    v.panel_fill = PANEL();
    v.window_fill = PANEL();
    v.extreme_bg_color = YUZEY_UST(); // metin kutuları
    v.faint_bg_color = YUZEY();
    v.override_text_color = Some(METIN());
    v.selection.bg_fill = VURGU().linear_multiply(0.30);
    v.selection.stroke = Stroke::new(1.0, VURGU());
    v.hyperlink_color = VURGU();
    v.window_corner_radius = CornerRadius::same(14);
    v.window_stroke = Stroke::new(1.0, CIZGI());
    v.window_shadow = egui::epaint::Shadow { offset: [0, 10], blur: 28, spread: 0, color: Color32::from_black_alpha(pl.golge) };
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(pl.golge.saturating_sub(20)) };
    v.menu_corner_radius = CornerRadius::same(10);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
        w.corner_radius = CornerRadius::same(8);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, CIZGI());
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, METIN());
    v.widgets.inactive.weak_bg_fill = YUZEY();
    v.widgets.inactive.bg_fill = YUZEY_UST();
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, METIN());
    v.widgets.hovered.weak_bg_fill = YUZEY_UST();
    v.widgets.hovered.bg_fill = YUZEY_UST();
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.hovered.fg_stroke = Stroke::new(1.5, METIN());
    v.widgets.active.weak_bg_fill = pl.cizgi;
    v.widgets.active.bg_fill = VURGU();
    v.widgets.active.fg_stroke = Stroke::new(1.5, METIN());
    v.widgets.open.weak_bg_fill = YUZEY_UST();
    v.slider_trailing_fill = true;
    ctx.set_visuals(v);
    ctx.global_style_mut(|st| {
        st.animation_time = 0.08;
        st.spacing.item_spacing = egui::vec2(8.0, 8.0);
        st.spacing.button_padding = egui::vec2(12.0, 7.0);
        st.spacing.interact_size.y = 32.0;
        st.spacing.slider_rail_height = 4.0;
        // Kaydırma çubuğu kendi yerini ayırır: yüzen çubuk sağ kenardaki düğme/izleyici sayısı/kartların
        // üstüne biniyordu (Windows ekran görüntüsü, 3 Aralık)
        let mut kaydirma = egui::style::ScrollStyle::solid();
        kaydirma.bar_width = 8.0;
        kaydirma.bar_inner_margin = 2.0;
        kaydirma.bar_outer_margin = 2.0;
        st.spacing.scroll = kaydirma;
        st.interaction.selectable_labels = false;
        st.text_styles.insert(egui::TextStyle::Body, FontId::proportional(14.0));
        st.text_styles.insert(egui::TextStyle::Button, FontId::new(14.0, yari()));
        st.text_styles.insert(egui::TextStyle::Small, FontId::proportional(12.0));
        st.text_styles.insert(egui::TextStyle::Heading, FontId::new(22.0, kalin()));
    });
}

/// Kaydırma alanı; tutamaç kaydırılırken (tekerlek, dokunmatik yüzey ya da sürükleme) yeşil olur, durunca griye
/// döner. egui tutamacı yalnızca üzerine basılıyken "etkin" (yeşil) boyuyor, tekerlekle kaydırırken gri kalıyordu.
/// Renk yalnızca alanın dış `ui`'sinde (tutamacın çizildiği yer) değişir; içerik özgün stille çizilir. Kimlikler
/// değişmez (kaydırma konumları korunur).
pub fn kaydirma<R>(ui: &mut egui::Ui, alan: egui::ScrollArea, icerik: impl FnOnce(&mut egui::Ui) -> R) -> egui::scroll_area::ScrollAreaOutput<R> {
    const SURE: f64 = 0.7;
    let anahtar = ui.next_auto_id().with("kaydirma_yesil");
    let simdi = ui.input(|i| i.time);
    let son: Option<(egui::Vec2, f64)> = ui.data(|d| d.get_temp(anahtar));
    let aktif = son.is_some_and(|(_, t)| simdi - t < SURE);
    let t = ui.ctx().animate_bool_with_time(anahtar.with("t"), aktif, 0.15);
    let ozgun = ui.style().clone();
    if t > 0.0 {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.bg_fill = w.inactive.bg_fill.lerp_to_gamma(VURGU(), t);
        w.hovered.bg_fill = w.hovered.bg_fill.lerp_to_gamma(VURGU(), t);
    }
    let ic_stil = ozgun.clone();
    let cikti = alan.show(ui, move |ui| {
        ui.set_style(ic_stil);
        icerik(ui)
    });
    ui.set_style(ozgun);
    // Konum değiştiyse ve imleç alanın üzerindeyse kullanıcı kaydırıyor (sohbetin kendiliğinden aşağı kayması sayılmaz)
    let ofs = cikti.state.clamped_offset();
    let imlec_ustunde = ui.ctx().pointer_hover_pos().is_some_and(|p| cikti.inner_rect.expand2(egui::vec2(16.0, 0.0)).contains(p));
    let yeni = match son {
        Some((o, z)) if (o - ofs).length() < 0.5 || !imlec_ustunde => (ofs, z),
        Some(_) => (ofs, simdi),
        None => (ofs, f64::NEG_INFINITY),
    };
    ui.data_mut(|d| d.insert_temp(anahtar, yeni));
    if simdi - yeni.1 < SURE {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64((SURE - (simdi - yeni.1)).max(0.0) + 0.01));
    }
    cikti
}

/// Birincil (yeşil) düğme
pub fn birincil(ui: &mut egui::Ui, metin: &str) -> egui::Response {
    ui.add(egui::Button::new(y(metin, 14.0).color(Color32::BLACK)).fill(VURGU()).corner_radius(8.0))
}

/// İkincil düğme: kart zemininde de görünen dolgu + ince kenarlık (kenarı, üstündeki/altındaki yazıyla aynı hizada)
pub fn ikincil(ui: &mut egui::Ui, metin: &str) -> egui::Response {
    let c = ui.add(egui::Button::new(y(metin, 13.0)).fill(YUZEY_UST()).stroke(Stroke::new(1.0, CIZGI())).corner_radius(8.0));
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    c
}

/// Hap biçimli seçim düğmesi (filtreler)
pub fn hap(ui: &mut egui::Ui, metin: &str, secili: bool) -> egui::Response {
    hap_genislikli(ui, metin, secili, 0.0)
}

/// `hap`, en az `genislik` genişliğinde (bir sıradaki seçenekler eşit boyda dursun diye)
pub fn hap_genislikli(ui: &mut egui::Ui, metin: &str, secili: bool, genislik: f32) -> egui::Response {
    let yazi = y(metin, 13.0).color(if secili { Color32::BLACK } else { METIN() });
    ui.add(egui::Button::new(yazi).fill(if secili { VURGU() } else { YUZEY() }).corner_radius(16.0).min_size(egui::vec2(genislik, 30.0)))
}

/// `hap` yazısının genişliği (çizmeden; eşit genişlikli hap sırası için)
pub fn hap_yazi_genisligi(ui: &egui::Ui, metin: &str) -> f32 {
    ui.painter().layout_no_wrap(metin.to_owned(), FontId::new(13.0, yari()), Color32::WHITE).size().x
}

/// Rozetin boyutu (çizmeden)
pub fn rozet_boyutu(painter: &egui::Painter, metin: &str) -> egui::Vec2 {
    painter.layout_no_wrap(metin.to_string(), FontId::new(11.0, kalin()), Color32::WHITE).size() + egui::vec2(10.0, 4.0)
}

/// Küçük renkli rozet (CANLI vb.); kalın, büyük harf
pub fn rozet(painter: &egui::Painter, sol_ust: egui::Pos2, metin: &str, renk: Color32) -> egui::Rect {
    let gal = painter.layout_no_wrap(metin.to_string(), FontId::new(11.0, kalin()), Color32::WHITE);
    let rect = egui::Rect::from_min_size(sol_ust, gal.size() + egui::vec2(10.0, 4.0));
    painter.rect_filled(rect, 4.0, renk);
    painter.galley(rect.min + egui::vec2(5.0, 2.0), gal, Color32::WHITE);
    rect
}

/// Yuvarlak avatar (doku yoksa baş harfli renkli daire)
pub fn avatar_ciz(ui: &egui::Ui, merkez: egui::Pos2, yaricap: f32, doku: Option<&egui::TextureHandle>, ad: &str) {
    let r = egui::Rect::from_center_size(merkez, egui::vec2(yaricap * 2.0, yaricap * 2.0));
    match doku {
        Some(d) => {
            egui::Image::from_texture(egui::load::SizedTexture::from_handle(d)).corner_radius(yaricap).paint_at(ui, r);
        }
        None => {
            let h = ad.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
            let renk = Color32::from_rgb(40 + (h % 120) as u8, 40 + ((h / 7) % 120) as u8, 40 + ((h / 49) % 120) as u8);
            ui.painter().circle_filled(merkez, yaricap, renk);
            let harf: String = ad.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
            ui.painter().text(merkez, egui::Align2::CENTER_CENTER, harf, FontId::new(yaricap, kalin()), Color32::WHITE);
        }
    }
}

/// Yukarıdan aşağı saydamdan siyaha geçiş (video kontrol çubuğu arkası)
pub fn dikey_gecis(painter: &egui::Painter, rect: egui::Rect, ust: Color32, alt: Color32) {
    let mut m = egui::Mesh::default();
    m.colored_vertex(rect.left_top(), ust);
    m.colored_vertex(rect.right_top(), ust);
    m.colored_vertex(rect.left_bottom(), alt);
    m.colored_vertex(rect.right_bottom(), alt);
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 3, 2);
    painter.add(egui::Shape::mesh(m));
}

/// 81712 -> "81,7 B", 90000 -> "90 B", 950 -> "950"
pub fn kisa_sayi(n: u64) -> String {
    use crate::localization::{aktif_dil, m, Dil, M};
    let (deger, ek) = match n {
        0..=999 => return n.to_string(),
        1_000..=999_999 => (n as f64 / 1_000.0, m(M::Bin)),
        _ => (n as f64 / 1_000_000.0, m(M::Milyon)),
    };
    let s = format!("{deger:.1}");
    let s = s.strip_suffix(".0").unwrap_or(&s);
    let d = aktif_dil();
    let s = if d.ondalik_virgul() { s.replace('.', ",") } else { s.to_string() };
    // İngilizce: "1.3M", "90K"; diğerleri: "1,3 Mn", "90 B", "90 mil"
    match d {
        Dil::English => format!("{s}{ek}"),
        // Arapça metin görsel sırada çizilir: sağdan okununca "90 ألف" olsun diye birim solda
        Dil::Arapca => format!("{ek} {s}"),
        _ => format!("{s} {ek}"),
    }
}

/// Yükleme iskeleti rengi: hafifçe nabız atar (yükleme sürerken yeniden çizim istenir)
pub fn iskelet_rengi(ui: &egui::Ui) -> Color32 {
    let t = ui.input(|i| i.time) as f32;
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    YUZEY_UST().linear_multiply(0.75 + 0.25 * (t * 3.0).sin())
}

/// Sabit boyutlu iskelet çubuğu (yükleme sırasında yer tutar; içerik gelince yerleşim kaymaz)
pub fn iskelet_cubuk(ui: &mut egui::Ui, genislik: f32, yukseklik: f32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(genislik.max(8.0), yukseklik), egui::Sense::hover());
    let renk = iskelet_rengi(ui);
    ui.painter().rect_filled(r, yukseklik.min(8.0) / 2.0 + 2.0, renk);
}

#[cfg(test)]
mod testler {
    #[test]
    fn kisa_sayilar() {
        assert_eq!(super::kisa_sayi(950), "950");
        assert_eq!(super::kisa_sayi(81712), "81,7 B");
        assert_eq!(super::kisa_sayi(90000), "90 B");
        assert_eq!(super::kisa_sayi(1_260_000), "1,3 Mn");
    }
}
