//! Client Secret'ın güvenli saklanması: Windows Kimlik Bilgisi Yöneticisi.
//!
//! Secret uygulamaya gömülmez, ayarlar dosyasına ve günlüklere yazılmaz.
//! Windows dışındaki sistemlerde (yalnızca geliştirme ortamı) secret yalnızca bellekte tutulur.

const HEDEF: &str = "RustKicket/KickClientSecret";
/// Kick hesabıyla giriş sonrası alınan yenileme token'ı (erişim token'ı yalnızca bellekte tutulur)
const HEDEF_YENILEME: &str = "RustKicket/KickRefreshToken";

#[cfg(windows)]
mod platform {
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_NOT_FOUND};
    use windows_sys::Win32::Security::Credentials::{CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC};

    fn genis(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn kaydet(hedef_adi: &str, secret: &str) -> Result<(), String> {
        let mut hedef = genis(hedef_adi);
        let mut kullanici = genis("RustKicket");
        let mut veri = secret.as_bytes().to_vec();
        let kimlik = CREDENTIALW {
            Flags: 0,
            Type: CRED_TYPE_GENERIC,
            TargetName: hedef.as_mut_ptr(),
            Comment: std::ptr::null_mut(),
            LastWritten: unsafe { std::mem::zeroed() },
            CredentialBlobSize: veri.len() as u32,
            CredentialBlob: veri.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            AttributeCount: 0,
            Attributes: std::ptr::null_mut(),
            TargetAlias: std::ptr::null_mut(),
            UserName: kullanici.as_mut_ptr(),
        };
        // SAFETY: tüm işaretçiler çağrı süresince geçerli yerel arabelleklere işaret eder.
        let ok = unsafe { CredWriteW(&kimlik, 0) };
        veri.iter_mut().for_each(|b| *b = 0);
        if ok != 0 {
            Ok(())
        } else {
            Err(format!("CredWriteW hata kodu {}", unsafe { GetLastError() }))
        }
    }

    pub fn oku(hedef_adi: &str) -> Option<String> {
        let hedef = genis(hedef_adi);
        let mut p: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY: başarılı çağrıda p, CredFree ile serbest bırakılması gereken geçerli bir yapıdır.
        let ok = unsafe { CredReadW(hedef.as_ptr(), CRED_TYPE_GENERIC, 0, &mut p) };
        if ok == 0 || p.is_null() {
            return None;
        }
        let sonuc = unsafe {
            let k = &*p;
            // Boş kayıtta blob işaretçisi null olabilir: from_raw_parts'a null verilmez
            if k.CredentialBlob.is_null() || k.CredentialBlobSize == 0 {
                None
            } else {
                let dilim = std::slice::from_raw_parts(k.CredentialBlob, k.CredentialBlobSize as usize);
                String::from_utf8(dilim.to_vec()).ok()
            }
        };
        unsafe { CredFree(p as *const _) };
        sonuc.filter(|s| !s.is_empty())
    }

    pub fn sil(hedef_adi: &str) -> Result<(), String> {
        let hedef = genis(hedef_adi);
        let ok = unsafe { CredDeleteW(hedef.as_ptr(), CRED_TYPE_GENERIC, 0) };
        let hata = unsafe { GetLastError() };
        if ok != 0 || hata == ERROR_NOT_FOUND {
            Ok(())
        } else {
            Err(format!("CredDeleteW hata kodu {hata}"))
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use std::collections::HashMap;
    use std::sync::Mutex;
    static BELLEK: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
    pub fn kaydet(hedef: &str, secret: &str) -> Result<(), String> {
        BELLEK.lock().unwrap().get_or_insert_with(HashMap::new).insert(hedef.into(), secret.into());
        Ok(())
    }
    pub fn oku(hedef: &str) -> Option<String> {
        BELLEK.lock().unwrap().as_ref().and_then(|m| m.get(hedef).cloned())
    }
    pub fn sil(hedef: &str) -> Result<(), String> {
        if let Some(m) = BELLEK.lock().unwrap().as_mut() {
            m.remove(hedef);
        }
        Ok(())
    }
}

/// Uygulamanın eski adındaki ("RustKick/…") karşılık gelen kayıt adı
fn eski_hedef(hedef: &str) -> String {
    hedef.replacen("RustKicket/", "RustKick/", 1)
}

/// Kaydı okur; yalnızca eski adla varsa yeni ada taşır
fn oku(hedef: &str) -> Option<String> {
    platform::oku(hedef).or_else(|| {
        let eski = eski_hedef(hedef);
        let deger = platform::oku(&eski)?;
        if platform::kaydet(hedef, &deger).is_ok() {
            let _ = platform::sil(&eski);
        }
        Some(deger)
    })
}

/// Kaydı siler (eski adla kalmış olanı da: çıkış yapılınca geri gelmesin)
fn sil(hedef: &str) -> Result<(), String> {
    platform::sil(&eski_hedef(hedef))?;
    platform::sil(hedef)
}

pub fn secret_kaydet(secret: &str) -> Result<(), String> {
    platform::kaydet(HEDEF, secret.trim())
}

pub fn secret_oku() -> Option<String> {
    // Yalnızca geliştirme testleri için: sahte sunucuya karşı ortam değişkeninden okunabilir.
    std::env::var("RUSTKICKET_TEST_SECRET").ok().or_else(|| oku(HEDEF))
}

pub fn secret_sil() -> Result<(), String> {
    sil(HEDEF)
}

// Kick WEB oturum anahtarı (kullanıcının kendi tarayıcısından kendisinin yapıştırdığı "session_token" çerez
// değeri; RESMÎ OLMAYAN takip listesi özelliği için, isteğe bağlı). Hesap başına ayrı kayıt. Uygulama bu değeri
// tarayıcıdan kendiliğinden OKUMAZ; günlüğe yazılmaz.
const HEDEF_WEB_OTURUM: &str = "RustKicket/KickWebSession";

fn web_hedefi(hesap: &str) -> String {
    format!("{HEDEF_WEB_OTURUM}/{}", if hesap.is_empty() { "yerel" } else { hesap })
}

pub fn web_oturum_kaydet(hesap: &str, anahtar: &str) -> Result<(), String> {
    platform::kaydet(&web_hedefi(hesap), anahtar)
}

pub fn web_oturum_oku(hesap: &str) -> Option<String> {
    oku(&web_hedefi(hesap))
}

pub fn web_oturum_sil(hesap: &str) -> Result<(), String> {
    sil(&web_hedefi(hesap))
}

/// Yapıştırılan değeri temizle: "Bearer …", "session_token=…;" ve URL kodlaması (%7C → |) kabul edilir.
/// Boşluk/kontrol karakteri içeren ya da çok uzun değer reddedilir.
pub fn web_oturum_duzelt(girdi: &str) -> Option<String> {
    let mut s = girdi.trim();
    for on in ["Bearer ", "bearer ", "session_token=", "Authorization: Bearer "] {
        s = s.strip_prefix(on).unwrap_or(s).trim();
    }
    let s = s.trim_end_matches(';').trim_matches('"').trim();
    // %XX çöz (yalnızca ASCII)
    let b = s.as_bytes();
    let mut cikti = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Some(k) = s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) {
                if k.is_ascii() {
                    cikti.push(k as char);
                    i += 3;
                    continue;
                }
            }
        }
        cikti.push(b[i] as char);
        i += 1;
    }
    let gecerli = !cikti.is_empty() && cikti.len() <= 4096 && cikti.is_ascii() && cikti.chars().all(|c| c.is_ascii_graphic() && c != '"' && c != ';');
    gecerli.then_some(cikti)
}

// Yenileme token'ları hesap başına ayrı kayıtta: "RustKicket/KickRefreshToken/<kullanıcı kimliği>".
// Eski sürümlerin tek kaydı ("RustKicket/KickRefreshToken") ilk girişte bu biçime taşınır.

fn hesap_hedefi(hesap: u64) -> String {
    format!("{HEDEF_YENILEME}/{hesap}")
}

pub fn yenileme_kaydet(hesap: u64, token: &str) -> Result<(), String> {
    let r = platform::kaydet(&hesap_hedefi(hesap), token);
    if r.is_ok() {
        let _ = sil(HEDEF_YENILEME);
    }
    r
}

/// Hesabın kayıtlı yenileme token'ı; yoksa (eski sürümden gelen) tek kayıt
pub fn yenileme_oku(hesap: Option<u64>) -> Option<String> {
    hesap.and_then(|h| oku(&hesap_hedefi(h))).or_else(|| oku(HEDEF_YENILEME))
}

pub fn yenileme_var(hesap: Option<u64>) -> bool {
    yenileme_oku(hesap).is_some()
}

pub fn yenileme_sil(hesap: Option<u64>) -> Result<(), String> {
    if let Some(h) = hesap {
        sil(&hesap_hedefi(h))?;
    }
    sil(HEDEF_YENILEME)
}

// Windows'ta test gerçek Kimlik Bilgisi Yöneticisi'ne yazardı (kullanıcının oturumunu silebilirdi): yalnızca
// bellek içi deponun kullanıldığı platformlarda çalışır
#[cfg(all(test, not(windows)))]
mod testler {
    use super::*;
    #[test]
    fn hesap_basina_token() {
        // Eski tek kayıt: kimliği bilinmeyen hesap için okunur, hesaba kaydedilince silinir
        platform::kaydet(HEDEF_YENILEME, "eski").unwrap();
        assert_eq!(yenileme_oku(Some(1)).as_deref(), Some("eski"));
        yenileme_kaydet(1, "bir").unwrap();
        yenileme_kaydet(2, "iki").unwrap();
        assert_eq!(yenileme_oku(Some(1)).as_deref(), Some("bir"));
        assert_eq!(yenileme_oku(Some(2)).as_deref(), Some("iki"));
        assert_eq!(yenileme_oku(None), None);
        yenileme_sil(Some(1)).unwrap();
        assert_eq!(yenileme_oku(Some(1)), None);
        assert_eq!(yenileme_oku(Some(2)).as_deref(), Some("iki"));
    }
}

pub fn secret_var_mi() -> bool {
    secret_oku().is_some()
}

#[cfg(test)]
mod web_oturum_testleri {
    use super::web_oturum_duzelt;
    #[test]
    fn yapistirilan_deger() {
        assert_eq!(web_oturum_duzelt("  123%7Cabc  ").as_deref(), Some("123|abc"));
        assert_eq!(web_oturum_duzelt("Bearer 123|abc").as_deref(), Some("123|abc"));
        assert_eq!(web_oturum_duzelt("session_token=123%7Cabc;").as_deref(), Some("123|abc"));
        assert_eq!(web_oturum_duzelt("iki kelime"), None);
        assert_eq!(web_oturum_duzelt(""), None);
        assert_eq!(web_oturum_duzelt("abc%"), Some("abc%".into()));
        assert_eq!(web_oturum_duzelt("a%ş€b"), None); // çökmeden reddedilir
        assert_eq!(web_oturum_duzelt(&"a".repeat(5000)), None);
    }
}
