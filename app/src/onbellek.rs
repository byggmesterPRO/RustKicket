//! Küçük resimler için disk önbelleği: profil resimleri, kategori kapakları ve emoteler.
//!
//! Bunlar sık değişmez (Kick yeni bir resim yüklendiğinde adresi değiştirir), her açılışta yeniden
//! indirmek gereksiz ağ trafiği ve gecikmedir. Canlı yayın küçük resimleri birkaç dakikada bir
//! değiştiği için önbelleğe ALINMAZ.
//!
//! Çöp birikmesin diye: dosyalar zaten küçültülmüş hâlde (avatar 64×64) saklanır, 30 gündür
//! kullanılmayanlar ve toplam 40 MB'ı aşan en eski dosyalar her açılışta arkada silinir.
//! Konum: Windows'ta %LOCALAPPDATA%\RustKicket\onbellek (Windows'un "geçici dosyalar" temizliğiyle uyumlu).

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// Toplam boyut sınırı; aşılırsa en eski dosyalar bu sınırın %75'ine inene kadar silinir
const SINIR: u64 = 40 * 1024 * 1024;
/// Bu süredir kullanılmayan dosyalar silinir
const OMUR: Duration = Duration::from_secs(30 * 24 * 3600);
/// Dosya başlığı: "RKO1" + genişlik + yükseklik (u16, LE) ardından RGBA baytları
const IMZA: &[u8; 4] = b"RKO1";

pub fn klasor() -> PathBuf {
    if let Ok(k) = std::env::var("RUSTKICKET_ONBELLEK") {
        return PathBuf::from(k);
    }
    if let Some(a) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(a).join("RustKicket").join("onbellek");
    }
    if let Some(x) = std::env::var_os("XDG_CACHE_HOME") {
        return PathBuf::from(x).join("rustkicket");
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache").join("rustkicket")).unwrap_or_else(|| std::env::temp_dir().join("rustkicket-onbellek"))
}

/// Adres + tür için kararlı dosya adı (FNV-1a 64; std'nin karması sürümler arası kararlı değil)
fn dosya(tur: &str, url: &str) -> PathBuf {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in tur.bytes().chain([0u8]).chain(url.bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    klasor().join(format!("{tur}-{h:016x}.rgba"))
}

/// Önbellekte varsa resmi döndürür (son kullanım zamanı güncellenir)
pub fn oku(tur: &str, url: &str) -> Option<eframe::egui::ColorImage> {
    let yol = dosya(tur, url);
    let veri = std::fs::read(&yol).ok()?;
    let img = coz(&veri);
    if img.is_none() {
        let _ = std::fs::remove_file(&yol); // bozuk dosya
    } else if let Ok(f) = std::fs::File::options().write(true).open(&yol) {
        let _ = f.set_modified(SystemTime::now());
    }
    img
}

/// Resmi önbelleğe yaz (yarım yazılmış dosya kalmasın diye geçici dosya + yeniden adlandırma)
pub fn yaz(tur: &str, url: &str, img: &eframe::egui::ColorImage) {
    let [w, h] = img.resolution();
    if w == 0 || h == 0 || w > u16::MAX as usize || h > u16::MAX as usize {
        return;
    }
    let yol = dosya(tur, url);
    if let Some(k) = yol.parent() {
        if std::fs::create_dir_all(k).is_err() {
            return;
        }
    }
    let mut veri = Vec::with_capacity(8 + w * h * 4);
    veri.extend_from_slice(IMZA);
    veri.extend_from_slice(&(w as u16).to_le_bytes());
    veri.extend_from_slice(&(h as u16).to_le_bytes());
    for p in img.pixels() {
        veri.extend_from_slice(&p.to_array());
    }
    let gecici = yol.with_extension("tmp");
    if std::fs::write(&gecici, &veri).is_ok() && std::fs::rename(&gecici, &yol).is_err() {
        let _ = std::fs::remove_file(&gecici);
    }
}

fn coz(veri: &[u8]) -> Option<eframe::egui::ColorImage> {
    if veri.len() < 8 || &veri[..4] != IMZA {
        return None;
    }
    let w = u16::from_le_bytes([veri[4], veri[5]]) as usize;
    let h = u16::from_le_bytes([veri[6], veri[7]]) as usize;
    let govde = &veri[8..];
    if w == 0 || h == 0 || govde.len() != w * h * 4 {
        return None;
    }
    // Saklanan pikseller zaten ön-çarpımlı (egui'nin iç biçimi)
    Some(eframe::egui::ColorImage::from_rgba_premultiplied([w, h], govde))
}

/// Eski ve fazla dosyaları sil. Açılışta ayrı iş parçacığında bir kez çağrılır.
pub fn temizle() {
    let Ok(girdiler) = std::fs::read_dir(klasor()) else { return };
    let simdi = SystemTime::now();
    let mut dosyalar: Vec<(PathBuf, u64, SystemTime)> = Vec::new();
    let mut silinen = 0usize;
    for g in girdiler.flatten() {
        let Ok(m) = g.metadata() else { continue };
        if !m.is_file() {
            continue;
        }
        let yol = g.path();
        let zaman = m.modified().unwrap_or(simdi);
        let eski = simdi.duration_since(zaman).unwrap_or_default() > OMUR;
        // Yarım kalmış geçici dosyalar ve bilinmeyen dosyalar da gider
        let bilinmeyen = yol.extension().and_then(|e| e.to_str()) != Some("rgba");
        if eski || bilinmeyen {
            if std::fs::remove_file(&yol).is_ok() {
                silinen += 1;
            }
        } else {
            dosyalar.push((yol, m.len(), zaman));
        }
    }
    let mut toplam: u64 = dosyalar.iter().map(|d| d.1).sum();
    if toplam > SINIR {
        dosyalar.sort_by_key(|d| d.2);
        for (yol, boyut, _) in dosyalar {
            if toplam <= SINIR / 4 * 3 {
                break;
            }
            if std::fs::remove_file(&yol).is_ok() {
                toplam -= boyut;
                silinen += 1;
            }
        }
    }
    tracing::info!("önbellek: {} KB, {silinen} eski dosya silindi", toplam / 1024);
}

/// Tüm önbelleği sil (Ayarlar → "Önbelleği temizle")
pub fn hepsini_sil() -> std::io::Result<()> {
    match std::fs::remove_dir_all(klasor()) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn yaz_oku_ve_temizle() {
        let k = std::env::temp_dir().join(format!("rustkicket-onbellek-test-{}", std::process::id()));
        // Ortam değişkeni yalnızca bu testte kullanılır
        std::env::set_var("RUSTKICKET_ONBELLEK", &k);
        let img = eframe::egui::ColorImage::from_rgba_unmultiplied([2, 1], &[255, 0, 0, 255, 0, 255, 0, 255]);
        yaz("avatar", "https://x/a.png", &img);
        assert_eq!(oku("avatar", "https://x/a.png").map(|i| i.pixels().to_vec()), Some(img.pixels().to_vec()));
        assert!(oku("kapak", "https://x/a.png").is_none());
        // Bozuk dosya okunmaz ve silinir
        std::fs::write(dosya("avatar", "https://x/b.png"), b"RKO1\x05\0\x05\0abc").unwrap();
        assert!(oku("avatar", "https://x/b.png").is_none());
        assert!(!dosya("avatar", "https://x/b.png").exists());
        // Bilinmeyen dosya temizlikte silinir, geçerli olan kalır
        std::fs::write(k.join("cop.tmp"), b"x").unwrap();
        temizle();
        assert!(!k.join("cop.tmp").exists());
        assert!(dosya("avatar", "https://x/a.png").exists());
        hepsini_sil().unwrap();
        assert!(!k.exists());
    }
}
