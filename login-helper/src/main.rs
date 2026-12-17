//! RustKicket oturum açma yardımcısı — AYRI SÜREÇ.
//!
//! Ana uygulama (rustkicket) WebView içermez. "Kick hesabınla giriş yap" dendiğinde ana uygulama BU küçük
//! programı çalıştırır. Bu program Kick'in GERÇEK giriş sayfasını gömülü bir tarayıcıda (Windows'ta
//! WebView2, Linux'ta WebKitGTK) açar. Kullanıcı şifresini Kick'in kendi sayfasına yazar; iki adımlı
//! doğrulama ve Kick'in bot koruması (Kasada) o gerçek tarayıcı motorunda normal şekilde çalışır — HİÇBİR
//! koruma AŞILMAZ, şifre bu programa HİÇ girilmez.
//!
//! Giriş tamamlanınca `session_token` çerezi okunur, standart çıktıya (stdout) tek satır olarak yazılır ve
//! program TAMAMEN KAPANIR. Süreç bittiği için WebView'in açtığı tüm alt süreçler ve servisler de işletim
//! sistemi tarafından sonlandırılır: giriş sonrası ana uygulamanın RAM/CPU kullanımına hiçbir katkısı kalmaz.
//!
//! Güvenlik: anahtar yalnızca stdout borusundan (bellekte) ana sürece geçer; diske, argümana ya da ortam
//! değişkenine yazılmaz.

// Sürümde konsol penceresi açılmasın (yalnızca giriş penceresi görünür). Hata ayıklamada konsol açık kalır.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::io::Write;
use std::time::{Duration, Instant};
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

/// Gömülü tarayıcıda açılacak giriş adresi (testte RUSTKICKET_TEST_WEB / RUSTKICKET_GIRIS_URL ile değiştirilir)
fn giris_adresi() -> String {
    std::env::var("RUSTKICKET_GIRIS_URL")
        .or_else(|_| std::env::var("RUSTKICKET_TEST_WEB"))
        // Oynatıcısı OLMAYAN hafif bir Kick sayfası: ana sayfadaki öne çıkan yayın oynamaz (daha hızlı açılış,
        // daha az ağ/işlemci). Sitenin "Giriş Yap" düğmesi bu sayfada da var (doğrulandı, 4 Aralık).
        .unwrap_or_else(|_| "https://kick.com/privacy-policy".into())
}

/// Kick'te giriş ayrı bir sayfa değil, ana sayfadaki bir penceredir (`/login` da ana sayfayı açar).
/// Bu betik sayfa her yüklendiğinde çalışır ve yalnızca kick.com'un ana çerçevesinde, giriş penceresi
/// (şifre kutusu) görünene kadar sitenin kendi "Giriş Yap" düğmesine basar; görünce durur.
/// Kullanıcı pencereyi kendisi kapatırsa yeniden açılmaz. Hiçbir alanı doldurmaz, hiçbir korumayı atlatmaz.
const GIRIS_PENCERESINI_AC: &str = r#"
(() => {
  try {
    if (window.top !== window || !/(^|\.)kick\.com$/.test(location.hostname)) return;
  } catch (_) { return; }
  const bitis = Date.now() + 20000;
  let sonTik = 0;
  const dene = () => {
    if (document.querySelector('input[type="password"]')) return; // giriş penceresi açık → dur
    if (Date.now() > bitis) return;
    const hepsi = [...document.querySelectorAll('[data-testid="login"]')];
    const dugme = hepsi.find(e => e.offsetParent !== null) || hepsi[0];
    if (dugme && Date.now() - sonTik > 1500) { sonTik = Date.now(); dugme.click(); }
    setTimeout(dene, 500);
  };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', dene); else dene();
})();
"#;

/// Kick'in çerez uyarısı (OneTrust, "Tune your KICK experience") gizlenir: sayfa oluşurken eklenen bir stil kuralı
/// uyarıyı ve arkasındaki karartmayı hiç göstermez. Hiçbir düğmeye BASILMAZ: "Tümünü kabul et" ya da kapatma
/// düğmesi tıklanmadığı için çerezlere onay verilmiş sayılmaz; sitenin onaysız varsayılanı geçerli kalır. Giriş,
/// takip ve Kasada bu uyarıya bağlı değildir. Yalnızca kick.com'da çalışır.
const CEREZ_UYARISINI_GIZLE: &str = r#"
(() => {
  try {
    if (!/(^|\.)kick\.com$/.test(location.hostname)) return;
  } catch (_) { return; }
  const KURAL = '#onetrust-consent-sdk,#onetrust-banner-sdk,.onetrust-pc-dark-filter{display:none!important}';
  const ekle = () => {
    if (document.getElementById('rustkicket-cerez-gizle')) return true;
    const kok = document.head || document.documentElement;
    if (!kok) return false;
    const s = document.createElement('style');
    s.id = 'rustkicket-cerez-gizle';
    s.textContent = KURAL;
    kok.appendChild(s);
    return true;
  };
  if (!ekle()) new MutationObserver((_, g) => { if (ekle()) g.disconnect(); }).observe(document, { childList: true, subtree: true });
  // Sayfa başlığı yeniden kurulursa (tek sayfa uygulaması) kural geri eklenir
  document.addEventListener('DOMContentLoaded', ekle);
  window.addEventListener('load', ekle);
})();
"#;

/// Kanal sayfası + takip eylemi (`RUSTKICKET_SAYFA_EYLEM=takip` ya da `birak`): kullanıcı uygulamadaki "Takip Et" /
/// "Takip Ediliyor" düğmesine bastığında Kick'in KENDİ takip düğmesine bir kez basılır. Kick'in bot koruması bu
/// gerçek tarayıcıda normal çalışır; hiçbir istek taklit edilmez, hiçbir koruma atlanmaz.
/// Kick'te aynı düğme hem takip eder hem takibi bırakır; bu yüzden yalnızca düğme istenenin TERSİ hâlindeyken
/// (takip için boş kalp `HeartOutline`, bırakmak için dolu kalp) ve sayfa oturumu boyunca yalnızca BİR KEZ
/// tıklanır. Zaten istenen hâldeyse dokunulmaz.
/// Sonuç `window.ipc` ile bildirilir: "tamam" (yapıldı) / "zaten" (zaten öyleydi) / "hata" (Kick reddetti ya da
/// onay istedi). Giriş penceresi çıkarsa (WebView'de oturum yok) betik durur, kullanıcı kendisi devam eder.
/// Betiğin başına Rust tarafında `const EYLEM = 'takip' | 'birak';` eklenir.
///
/// ÖNEMLİ: Kick düğmeye basılır basılmaz kalbi DEĞİŞTİRİR (iyimser arayüz), asıl istek (Kasada belirteci
/// alındıktan sonra) daha sonra gider ve reddedilirse kalp geri döner. Bu yüzden simgeye bakıp hemen "tamam"
/// denmez: Kick'in KENDİ `/channels/<ad>/follow` isteğinin yanıtı, sayfanın kaynak zamanlama kayıtlarından
/// (PerformanceObserver, `responseStatus`) okunur. Ağ işlevlerine (fetch/XHR) DOKUNULMAZ: Kasada bunları denetler.
/// Ana uygulama sonucu ayrıca Kick'e (`/me`) sorarak doğrular.
const TAKIP_ET: &str = r#"
(() => {
  try {
    if (window.top !== window || !/(^|\.)kick\.com$|^127\.0\.0\.1$/.test(location.hostname)) return;
  } catch (_) { return; }
  const HEDEF_DOLU = EYLEM === 'takip'; // istenen son hâl: takip → dolu kalp, bırak → boş kalp
  const ANAHTAR = 'rustkicket_takip_tiklandi_' + EYLEM;
  const bitis = Date.now() + 25000;
  // Sayfa tıklamadan sonra yenilendiyse tekrar tıklanmaz (aynı düğme takibi bırakır)
  let tiklandi = sessionStorage.getItem(ANAHTAR) === '1';
  let tikAni = tiklandi ? 0 : Infinity;   // performance.now() cinsinden; öncesindeki istekler sayılmaz
  let sonuSure = tiklandi ? Date.now() + 8000 : 0;
  let istekGoruldu = false, durumBilinmiyor = false, basarili = false;
  let hedefAni = 0, tersAni = 0, hicHedef = false;
  const bildir = (m) => { try { window.ipc.postMessage(m); } catch (_) {} };
  // Kick'in takip isteğinin sonucu (yalnızca okunur)
  try {
    new PerformanceObserver((liste) => {
      for (const e of liste.getEntries()) {
        if (e.startTime < tikAni) continue;
        if (e.initiatorType !== 'fetch' && e.initiatorType !== 'xmlhttprequest') continue;
        if (!/\/channels\/[^/?#]+\/follow(?:[?#]|$)/.test(e.name)) continue;
        istekGoruldu = true;
        const d = typeof e.responseStatus === 'number' ? e.responseStatus : 0;
        if (d >= 200 && d < 300) basarili = true;
        else if (d === 0) durumBilinmiyor = true;
      }
    }).observe({ type: 'resource', buffered: true });
  } catch (_) {}
  const dugme = () => {
    const hepsi = [...document.querySelectorAll('[data-testid="follow-button"]')];
    return hepsi.find(e => e.offsetParent !== null) || null;
  };
  const simge = (d) => (d.querySelector('svg[data-ds-icon]') || {}).getAttribute?.('data-ds-icon') || '';
  const dene = () => {
    if (document.querySelector('input[type="password"]')) return; // Kick giriş istiyor: kullanıcıya bırak
    const d = dugme();
    const s = d ? simge(d) : '';
    if (!tiklandi) {
      if (Date.now() > bitis) return;
      if (d && !d.disabled && s) {
        if ((s !== 'HeartOutline') === HEDEF_DOLU) { bildir('zaten'); return; }
        tiklandi = true;
        sessionStorage.setItem(ANAHTAR, '1');
        tikAni = performance.now() - 50;
        sonuSure = Date.now() + 20000;
        d.click();
      }
      setTimeout(dene, 400);
      return;
    }
    // Tıklandı: Kick'in isteği sonuçlanana kadar bekle
    if (basarili) { bildir('tamam'); return; }
    const simdi = Date.now();
    const hedefte = !!s && (s !== 'HeartOutline') === HEDEF_DOLU;
    if (hedefte) { hicHedef = true; tersAni = 0; if (!hedefAni) hedefAni = simdi; }
    else { hedefAni = 0; if (s && !tersAni) tersAni = simdi; }
    // Motor yanıt durumunu vermiyorsa: istek gitti ve kalp 3 sn istenen hâlde kaldı → tamam (uygulama yine doğrular)
    if (istekGoruldu && durumBilinmiyor && hedefAni && simdi - hedefAni > 3000) { bildir('tamam'); return; }
    // Kalp istenen hâle geçtikten sonra geri döndü ve öyle kaldı → Kick isteği reddetti
    if (hicHedef && tersAni && simdi - tersAni > 2000) { bildir('hata'); return; }
    if (simdi > sonuSure) { bildir(hedefte ? 'tamam' : 'hata'); return; }
    setTimeout(dene, 300);
  };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', dene); else dene();
})();
"#;

/// Giriş penceresinde ÇÖZÜLEMEZ yapılan üçüncü taraf analitik / izleme / hata raporlama sunucuları.
/// Her alan adı hem kendisi hem alt alan adlarıyla engellenir. (Kick'in kendi alan adları ve video
/// sunucusundaki yayın içi reklamlar burada YOK: yardımcı zaten yayın oynatmaz.)
#[cfg(windows)]
macro_rules! takipci_engeli {
    () => {
        concat!(
            ", MAP google-analytics.com ~NOTFOUND, MAP *.google-analytics.com ~NOTFOUND",
            ", MAP googletagmanager.com ~NOTFOUND, MAP *.googletagmanager.com ~NOTFOUND",
            ", MAP doubleclick.net ~NOTFOUND, MAP *.doubleclick.net ~NOTFOUND",
            ", MAP connect.facebook.net ~NOTFOUND",
            ", MAP analytics.tiktok.com ~NOTFOUND, MAP analytics.twitter.com ~NOTFOUND, MAP static.ads-twitter.com ~NOTFOUND",
            ", MAP bat.bing.com ~NOTFOUND, MAP *.clarity.ms ~NOTFOUND",
            ", MAP sentry.io ~NOTFOUND, MAP *.sentry.io ~NOTFOUND",
            ", MAP *.datadoghq.com ~NOTFOUND, MAP *.datadoghq.eu ~NOTFOUND",
            ", MAP *.hotjar.com ~NOTFOUND, MAP *.hotjar.io ~NOTFOUND",
            ", MAP *.segment.com ~NOTFOUND, MAP *.segment.io ~NOTFOUND",
            ", MAP *.amplitude.com ~NOTFOUND, MAP *.mixpanel.com ~NOTFOUND, MAP *.posthog.com ~NOTFOUND",
        )
    };
}

/// WebView2 (Windows) başlatma ayarları — açılışı hızlandırır, işlem sırasında gereksiz yükü keser:
/// - wry'nin varsayılanları korunur (`msWebOOUI,msPdfOOUI,msSmartScreenProtection` kapalı).
/// - Kick'in video sunucusu (Amazon IVS, `*.live-video.net`) ÇÖZÜLEMEZ yapılır: kanal sayfasındaki oynatıcı hiç video
///   indirmez/çözmez (oynatıcının arka plan işleminin istekleri de dahil). Giriş/takip/Kasada başka alan adlarında
///   çalıştığı için etkilenmez.
/// - Kendiliğinden oynatma kapalı; arka plan ağ trafiği, bileşen güncelleme, eşitleme, ilk çalıştırma işleri kapalı.
/// - GİZLİLİK: sitenin yüklediği üçüncü taraf analitik/izleme/hata raporlama sunucuları ÇÖZÜLEMEZ yapılır
///   (`takipci_engeli!`). Giriş (Kick, Kasada, Cloudflare doğrulaması, Google/Apple ile giriş) bunlara bağlı değildir.
///   Tarayıcı motorunun kendi raporları da kapalı: alan adı güvenilirlik raporu, çökme raporu, bağlantı
///   "ping"leri, form otomatik doldurma sunucu iletişimi, optimizasyon ipuçları.
///
/// Not: aynı veri klasörünü kullanan WebView'ler aynı ayarları kullanmalı; yardımcı hep bu ayarlarla açılır.
#[cfg(windows)]
const TARAYICI_AYARLARI: &str = concat!(
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,AutofillServerCommunication,OptimizationHints,MediaRouter",
    " --host-resolver-rules=\"MAP *.live-video.net ~NOTFOUND, MAP live-video.net ~NOTFOUND",
    takipci_engeli!(),
    "\"",
    " --autoplay-policy=user-gesture-required",
    " --disable-background-networking",
    " --disable-component-update",
    " --disable-sync",
    " --disable-default-apps",
    " --disable-domain-reliability",
    " --disable-breakpad",
    " --no-pings",
    " --no-first-run",
);

/// Oturum çerezini oku (HttpOnly olsa da çerez yöneticisinden okunur). Giriş yapılmamışsa None.
/// Çerez yöneticisi host'a göre eşleştirir; sorgu/parametre fark etmez.
fn oturum_anahtari(webview: &wry::WebView, adres: &str) -> Option<String> {
    let cerezler = webview.cookies_for_url(adres).ok()?;
    let c = cerezler.into_iter().find(|c| c.name() == "session_token")?;
    let deger = c.value().trim().to_string();
    // Misafir/boş değerleri ele: gerçek anahtar yeterince uzundur
    (deger.len() >= 5).then_some(deger)
}

/// Kanal sayfası modu (`RUSTKICKET_SAYFA=<kanal adı>`): Kick'in kanal sayfasını açar; kullanıcı takip/abone
/// işlemini Kick'in KENDİ düğmeleriyle yapar. Bu modda çerez okunmaz, hiçbir şeye otomatik tıklanmaz, standart
/// çıktıya hiçbir şey yazılmaz; pencere kapatılınca program biter.
fn kanal_sayfasi() -> Option<String> {
    let ad = std::env::var("RUSTKICKET_SAYFA").ok()?;
    let gecerli = !ad.is_empty() && ad.len() <= 40 && ad.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if !gecerli {
        return None;
    }
    let kok = std::env::var("RUSTKICKET_TEST_WEB").unwrap_or_else(|_| "https://kick.com".into());
    Some(format!("{}/{}", kok.trim_end_matches('/'), ad))
}

/// Çerez silme modu (`RUSTKICKET_CEREZ_SIL=1`, ana uygulama çıkışta çalıştırır): görünmez pencerede boş sayfa açılır,
/// bu WebView profilindeki kick.com (ve alt alan adları) çerezleri silinir, ardından Kick için oturum çerezi kalmadığı
/// yeniden okunarak doğrulanır. Sayfa önbelleğine ve diğer site verilerine dokunulmaz. Çıktı: "cerez-silindi" ya da
/// "cerez-kaldi" (çerez değerleri hiçbir yere yazılmaz).
/// Silinecek çerez mi: kick.com (ve alt alan adları) çerezleri; ancak hesaba bağlı OLMAYAN Cloudflare doğrulama
/// çerezleri korunur (silinirse sonraki girişte Cloudflare doğrulaması baştan yapılır → yavaş açılış; ayrıca
/// cf_clearance bölümlenmiş olduğundan WebView2'de silinemiyor, denendi).
fn silinecek_mi(c: &wry::cookie::Cookie<'_>) -> bool {
    const KORUNAN: [&str; 3] = ["cf_clearance", "__cf_bm", "_cfuvid"];
    let alan = c.domain().unwrap_or("").trim_start_matches('.').to_ascii_lowercase();
    (alan == "kick.com" || alan.ends_with(".kick.com")) && !KORUNAN.contains(&c.name())
}

/// Tek çerezi sil. Windows'ta WebView2'nin `DeleteCookies(ad, adres)` işlevi: adrese uyan hem "kick.com" (yalnız
/// ana makine) hem ".kick.com" (alan çapında) çerezleri siler. wry'nin `delete_cookie`'si alan adındaki baştaki
/// noktayı düşürdüğü için alan çapındaki çerezleri (kick_session, cf_clearance…) silemiyordu (denendi).
#[cfg(windows)]
fn cerez_sil(webview: &wry::WebView, c: &wry::cookie::Cookie<'_>) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_2;
    use windows_core::{Interface, HSTRING};
    use wry::WebViewExtWindows;
    let alan = c.domain().unwrap_or("kick.com").trim_start_matches('.');
    let yol = c.path().filter(|y| y.starts_with('/')).unwrap_or("/");
    let adres = HSTRING::from(format!("https://{alan}{yol}"));
    let ad = HSTRING::from(c.name());
    unsafe {
        let yonetici = webview.controller().CoreWebView2().and_then(|w| w.cast::<ICoreWebView2_2>()).and_then(|w| w.CookieManager());
        if let Ok(y) = yonetici {
            let _ = y.DeleteCookies(&ad, &adres);
            // Alan çapındaki çerez (".kick.com") tam alan adıyla da silinir
            let yol_h = HSTRING::from(yol);
            let _ = y.DeleteCookiesWithDomainAndPath(&ad, &HSTRING::from(format!(".{alan}")), &yol_h);
            let _ = y.DeleteCookiesWithDomainAndPath(&ad, &HSTRING::from(alan), &yol_h);
        }
    }
    let _ = webview.delete_cookie(c);
}

#[cfg(not(windows))]
fn cerez_sil(webview: &wry::WebView, c: &wry::cookie::Cookie<'_>) {
    let _ = webview.delete_cookie(c);
}

fn cerezleri_sil(webview: &wry::WebView) -> bool {
    // Silme ağ sürecine iletilir; yeniden okuma onun ardından sıralanır → kick.com çerezi kalmadıysa silme tamamdır
    for _ in 0..10 {
        match webview.cookies() {
            Ok(kalan) if !kalan.iter().any(silinecek_mi) => return true,
            Ok(kalan) => {
                for c in kalan.iter().filter(|c| silinecek_mi(c)) {
                    cerez_sil(webview, c);
                }
            }
            Err(_) => return false,
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    // Tanı (stderr; ana uygulama okumaz): yalnızca ad ve alan — değer ASLA yazılmaz
    if let Ok(kalan) = webview.cookies() {
        for c in kalan.iter().filter(|c| silinecek_mi(c)) {
            eprintln!("silinemeyen çerez: {} alan={:?}", c.name(), c.domain());
        }
    }
    false
}

/// Tarayıcı veri klasörü: `RUSTKICKET_WEBVIEW_VERI`, yoksa `%LOCALAPPDATA%\RustKicket\giris-penceresi` (ana
/// uygulamanın verdiğiyle aynı yer). İkisi de yoksa None (WebView kendi varsayılanını kullanır).
fn tarayici_veri_klasoru() -> Option<std::path::PathBuf> {
    if let Some(k) = std::env::var_os("RUSTKICKET_WEBVIEW_VERI").filter(|k| !k.is_empty()) {
        return Some(k.into());
    }
    if !cfg!(windows) {
        return None;
    }
    std::env::var_os("LOCALAPPDATA").map(|a| std::path::PathBuf::from(a).join("RustKicket").join("giris-penceresi"))
}

fn main() {
    let cerez_sil = std::env::var("RUSTKICKET_CEREZ_SIL").as_deref() == Ok("1");
    let sayfa = if cerez_sil { None } else { kanal_sayfasi() };
    let sayfa_modu = sayfa.is_some();
    // Takip eylemi: "takip" (takip et) ya da "birak" (takibi bırak); başka değer kabul edilmez
    let eylem: Option<&'static str> = match std::env::var("RUSTKICKET_SAYFA_EYLEM").as_deref() {
        Ok("takip") if sayfa_modu => Some("takip"),
        Ok("birak") if sayfa_modu => Some("birak"),
        _ => None,
    };
    let takip_modu = eylem.is_some();
    // Betikten gelen sonuç ("tamam" / "zaten" / "hata") ve geldiği an (pencere kısa bir süre sonra kapanır)
    let sonuc: std::rc::Rc<std::cell::RefCell<Option<(String, Instant)>>> = Default::default();
    let adres = if cerez_sil { "about:blank".to_string() } else { sayfa.unwrap_or_else(giris_adresi) };

    let event_loop = EventLoopBuilder::new().build();
    let window = match WindowBuilder::new()
        .with_title(
            std::env::var("RUSTKICKET_GIRIS_BASLIK")
                .ok()
                .filter(|b| !b.trim().is_empty())
                .unwrap_or_else(|| "Kick'e giriş — kick.com (güvenli bağlantı)".into()),
        )
        .with_inner_size(if sayfa_modu { tao::dpi::LogicalSize::new(1100.0, 760.0) } else { tao::dpi::LogicalSize::new(480.0, 720.0) })
        .with_min_inner_size(tao::dpi::LogicalSize::new(360.0, 480.0))
        // Çerez silme modunda pencere hiç görünmez
        .with_visible(!cerez_sil)
        .build(&event_loop)
    {
        Ok(w) => w,
        Err(e) => {
            eprintln!("pencere açılamadı: {e}");
            std::process::exit(2);
        }
    };

    // Tarayıcı verisi uygulama klasörüne değil kullanıcı klasörüne (ana uygulama RUSTKICKET_WEBVIEW_VERI ile verir).
    // `event_loop.run` dönmediği için bağlam süreç boyunca yaşar.
    let mut baglam = wry::WebContext::new(tarayici_veri_klasoru());
    let mut kurucu = WebViewBuilder::new_with_web_context(&mut baglam);
    #[cfg(windows)]
    {
        use wry::WebViewBuilderExtWindows;
        kurucu = kurucu.with_additional_browser_args(TARAYICI_AYARLARI);
    }
    // Kendiliğinden oynatma kapalı (Linux/WebKitGTK için de)
    kurucu = kurucu.with_autoplay(false);
    if !cerez_sil {
        // Giriş penceresinde ve kanal sayfasında çerez uyarısı görünmesin
        kurucu = kurucu.with_initialization_script(CEREZ_UYARISINI_GIZLE);
    }
    if cerez_sil {
        // betik yok: yalnızca çerez yöneticisi kullanılır
    } else if !sayfa_modu {
        kurucu = kurucu.with_initialization_script(GIRIS_PENCERESINI_AC);
    } else if let Some(e) = eylem {
        let s2 = sonuc.clone();
        // EYLEM sayfanın genel alanına sızmasın diye işlev parametresi olarak verilir
        let betik = format!("((EYLEM) => {{{TAKIP_ET}}})('{e}');");
        kurucu = kurucu.with_initialization_script(&betik).with_ipc_handler(move |istek| {
            let m = istek.body().trim().to_string();
            if (m == "tamam" || m == "zaten" || m == "hata") && s2.borrow().is_none() {
                *s2.borrow_mut() = Some((m, Instant::now()));
            }
        });
    }
    let webview = match kurucu.with_url(&adres).build(&window) {
        Ok(w) => w,
        Err(e) => {
            // WebView2 çalışma zamanı yoksa (çok eski Windows) ya da başka bir hata
            eprintln!("tarayıcı bileşeni başlatılamadı: {e}");
            std::process::exit(3);
        }
    };

    let baslangic = Instant::now();
    let zaman_asimi = Duration::from_secs(300); // kullanıcı 5 dk içinde giriş yapmazsa kendiliğinden kapanır
    let poll = Duration::from_millis(700);

    event_loop.run(move |event, _, control_flow| {
        match event {
            Event::NewEvents(StartCause::Init) if cerez_sil => {
                let sonuc = if cerezleri_sil(&webview) { "cerez-silindi" } else { "cerez-kaldi" };
                let mut cikti = std::io::stdout().lock();
                let _ = writeln!(cikti, "{sonuc}");
                let _ = cikti.flush();
                *control_flow = ControlFlow::Exit;
            }
            Event::NewEvents(StartCause::Init) => {
                *control_flow = ControlFlow::WaitUntil(Instant::now() + poll);
            }
            // Zamanlayıcı uyandı: çerezi yokla
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) if sayfa_modu => {
                // Takip edildiyse kullanıcı değişikliği görsün diye kısa bekleyip kapan; sonucu ana uygulamaya bildir.
                // "hata"da pencere AÇIK kalır: kullanıcı Kick'in düğmesiyle kendisi deneyebilir (sonuç kapanınca yazılır).
                if let Some((m, an)) = sonuc.borrow().clone() {
                    if m != "hata" && an.elapsed() > Duration::from_millis(1200) {
                        let mut cikti = std::io::stdout().lock();
                        let _ = writeln!(cikti, "{}-{m}", eylem.unwrap_or("takip"));
                        let _ = cikti.flush();
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                }
                // Kanal sayfası: yalnızca uzun süre açık unutulursa kapanır (15 dk)
                if baslangic.elapsed() > Duration::from_secs(900) {
                    *control_flow = ControlFlow::Exit;
                } else {
                    *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(if takip_modu { 300 } else { 30_000 }));
                }
            }
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                if let Some(anahtar) = oturum_anahtari(&webview, &adres) {
                    // Anahtarı ana sürece ver ve çık (WebView ve tüm alt süreçleri bu çıkışla yok olur)
                    let mut cikti = std::io::stdout().lock();
                    let _ = writeln!(cikti, "{anahtar}");
                    let _ = cikti.flush();
                    *control_flow = ControlFlow::Exit;
                } else if baslangic.elapsed() > zaman_asimi {
                    *control_flow = ControlFlow::Exit; // anahtar yok: ana süreç "iptal" sayar
                } else {
                    *control_flow = ControlFlow::WaitUntil(Instant::now() + poll);
                }
            }
            // Kullanıcı pencereyi kapattı: anahtar yok, iptal
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                // Takip denendiyse (ör. Kick reddetti) sonucu yine bildir: ana uygulama Kick'e sorup doğrular
                if sayfa_modu {
                    if let Some((m, _)) = sonuc.borrow().as_ref() {
                        let mut cikti = std::io::stdout().lock();
                        let _ = writeln!(cikti, "{}-{m}", eylem.unwrap_or("takip"));
                        let _ = cikti.flush();
                    }
                }
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}
