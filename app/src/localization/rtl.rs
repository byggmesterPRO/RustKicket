//! Arapça metin görüntüleme. egui harfleri birbirine bağlamaz (şekillendirme yok) ve sağdan sola yazımı
//! bilmez. Bu yüzden Arapça metin çizilmeden önce:
//! 1. `ar-reshaper` ile harflerin bağlı biçimleri (Arapça Sunum Biçimleri) seçilir,
//! 2. Unicode çift yönlü algoritmasıyla (`unicode-bidi`) satır görsel sıraya (soldan sağa çizilecek
//!    sıraya) çevrilir. Arapça içindeki Latin sözcükler ve sayılar kendi yönlerinde kalır.
//!
//! Sınırlama: egui uzun bir metni satırlara bölerken soldan başlar; çok satıra bölünen Arapça
//! paragraflarda satırların sırası ters görünebilir (kısa etiketler, düğmeler, başlıklar doğru görünür).

use super::M;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Metinde Arapça harf var mı (şekillendirme yalnızca o zaman yapılır)
pub fn arapca_var(s: &str) -> bool {
    s.chars().any(|c| matches!(c as u32, 0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF))
}

/// Mantıksal sıradaki metni çizilecek görsel sıraya çevir (her satır ayrı)
pub fn gorsel(s: &str) -> String {
    if !arapca_var(s) {
        return s.to_string();
    }
    let sekilli = ar_reshaper::reshape_line(s);
    sekilli.split('\n').map(gorsel_satir).collect::<Vec<_>>().join("\n")
}

/// Tek satırı görsel sıraya çevir: sağdan sola parçalar ters çevrilir ve içlerindeki ayna karakterler
/// (parantez vb.) çevrilir; soldan sağa parçalar (Latin, sayılar) olduğu gibi kalır.
fn gorsel_satir(satir: &str) -> String {
    let bilgi = unicode_bidi::BidiInfo::new(satir, None);
    let Some(p) = bilgi.paragraphs.first() else { return satir.to_string() };
    let (seviyeler, parcalar) = bilgi.visual_runs(p, p.range.clone());
    let mut cikti = String::with_capacity(satir.len());
    for parca in parcalar {
        let metin = &satir[parca.clone()];
        if seviyeler.get(parca.start).is_some_and(|l| l.is_rtl()) {
            cikti.extend(metin.chars().rev().map(ayna));
        } else {
            cikti.push_str(metin);
        }
    }
    cikti
}

/// Sağdan sola akışta yönü ters çizilmesi gereken karakterler
fn ayna(c: char) -> char {
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '«' => '»',
        '»' => '«',
        c => c,
    }
}

/// Dışarıdan gelen metin (sohbet, yayın başlığı): Arapça varsa görsel sıraya çevrilir
pub fn duzelt(s: String) -> String {
    if arapca_var(&s) {
        gorsel(&s)
    } else {
        s
    }
}

/// Arayüz metinleri: her anahtar bir kez şekillendirilip saklanır (en fazla anahtar sayısı kadar, ~200)
pub fn arayuz(m: M) -> &'static str {
    static ONBELLEK: OnceLock<Mutex<HashMap<M, &'static str>>> = OnceLock::new();
    let harita = ONBELLEK.get_or_init(Default::default);
    let mut h = harita.lock().unwrap_or_else(|e| e.into_inner());
    h.entry(m).or_insert_with(|| Box::leak(gorsel(super::ar::ceviri(m)).into_boxed_str()))
}

/// Dil menüsünde Arapçanın kendi adı
pub fn arapca_adi() -> &'static str {
    static AD: OnceLock<String> = OnceLock::new();
    AD.get_or_init(|| gorsel("العربية"))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn sekillendirme_ve_siralama() {
        // "سلام" → bağlı biçimler, ters sırada (soldan sağa çizilince doğru okunur)
        let g = gorsel("سلام");
        assert!(!g.contains('س'), "bağlanmamış harf kaldı: {g}");
        assert_eq!(g.chars().count(), 3); // lam-elif bitişik yazılır
                                          // Latin metne dokunulmaz
        assert_eq!(gorsel("Kick 123"), "Kick 123");
        // Karışık: Latin sözcük kendi yönünde kalır
        assert!(gorsel("حساب Kick").contains("Kick"));
        // Parantezler sağdan sola akışta aynalanır: "(مثال: xqc)" görsel olarak "(xqc :...)" biçiminde
        let g = gorsel("اسم القناة (مثال: xqc)");
        assert!(g.starts_with('('), "{g}");
    }
}
