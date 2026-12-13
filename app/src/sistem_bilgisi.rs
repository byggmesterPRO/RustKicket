//! Ayarlar → Hakkında → "Sistem bilgisini kopyala": sorun bildirirken eklenecek kısa tanılama metni.
//! Yalnızca uygulama sürümü, Windows sürümü, mimari, video bileşeni sürümü ve birkaç ayar; hesap, kullanıcı adı,
//! bilgisayar adı ya da klasör yolu GİRMEZ. Metin yalnızca panoya kopyalanır, hiçbir yere gönderilmez.
//! Geliştiriciye gideceği için anahtarlar İngilizcedir (arayüz metni değildir).

/// Panoya kopyalanacak metin
pub fn metin(ayarlar: &crate::config::Ayarlar) -> String {
    let gst = crate::video::gst_surumu().unwrap_or_else(|| "not loaded".into());
    let dil = format!("{:?}", ayarlar.dil);
    let gecikme = if ayarlar.dusuk_gecikme { "low latency" } else { "stable" };
    format!(
        "RustKicket {}\nOS: {} ({})\nGStreamer: {}\nRenderer: egui/glow\nLanguage: {}\nScale: {}%\nLatency mode: {}\nAudio only: {}",
        env!("CARGO_PKG_VERSION"),
        isletim_sistemi(),
        std::env::consts::ARCH,
        gst,
        dil,
        (ayarlar.arayuz_boyutu * 100.0).round() as i32,
        gecikme,
        if ayarlar.ses_modu { "yes" } else { "no" },
    )
}

/// "Windows 11 Pro 24H2 (build 26100.4061)" — kayıt defterinden (GetVersionEx bildirim dosyası olmadan yanlış sürüm verir)
#[cfg(windows)]
fn isletim_sistemi() -> String {
    let anahtar = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let urun = kayit_metni(anahtar, "ProductName").unwrap_or_else(|| "Windows".into());
    let yapi = kayit_metni(anahtar, "CurrentBuild").unwrap_or_default();
    let ubr = kayit_sayisi(anahtar, "UBR");
    let goruntu = kayit_metni(anahtar, "DisplayVersion");
    // Windows 11 kayıt defterinde hâlâ "Windows 10" yazar; 22000 ve üstü yapılar Windows 11'dir
    let urun = match yapi.parse::<u32>() {
        Ok(n) if n >= 22000 => urun.replacen("Windows 10", "Windows 11", 1),
        _ => urun,
    };
    let mut s = urun;
    if let Some(g) = goruntu {
        s.push(' ');
        s.push_str(&g);
    }
    if !yapi.is_empty() {
        match ubr {
            Some(u) => s.push_str(&format!(" (build {yapi}.{u})")),
            None => s.push_str(&format!(" (build {yapi})")),
        }
    }
    s
}

#[cfg(not(windows))]
fn isletim_sistemi() -> String {
    std::env::consts::OS.to_string()
}

#[cfg(windows)]
fn genis(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn kayit_metni(anahtar: &str, deger: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    let (a, d) = (genis(anahtar), genis(deger));
    let mut tampon = [0u16; 256];
    let mut boyut = (tampon.len() * 2) as u32;
    // SAFETY: tampon ve boyut geçerli; RegGetValueW en çok `boyut` bayt yazar ve metni sıfırla bitirir
    let r = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, a.as_ptr(), d.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), tampon.as_mut_ptr().cast(), &mut boyut) };
    if r != 0 {
        return None;
    }
    let n = tampon.iter().position(|&c| c == 0).unwrap_or(tampon.len());
    let s = String::from_utf16_lossy(&tampon[..n]).trim().to_string();
    (!s.is_empty()).then_some(s)
}

#[cfg(windows)]
fn kayit_sayisi(anahtar: &str, deger: &str) -> Option<u32> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD};
    let (a, d) = (genis(anahtar), genis(deger));
    let mut sayi = 0u32;
    let mut boyut = 4u32;
    // SAFETY: 4 baytlık hedef ve boyutu geçerli
    let r = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, a.as_ptr(), d.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&mut sayi as *mut u32).cast(), &mut boyut) };
    (r == 0).then_some(sayi)
}

#[cfg(test)]
mod testler {
    #[test]
    fn kisisel_bilgi_yok() {
        let a = crate::config::Ayarlar::default();
        let m = super::metin(&a);
        assert!(m.starts_with(&format!("RustKicket {}", env!("CARGO_PKG_VERSION"))));
        assert!(m.contains("OS: "));
        for ad in ["USERNAME", "COMPUTERNAME"] {
            if let Ok(v) = std::env::var(ad) {
                if v.len() > 2 {
                    assert!(!m.contains(&v), "{ad} metne girmemeli");
                }
            }
        }
    }
}
