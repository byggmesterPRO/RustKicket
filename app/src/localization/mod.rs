//! Merkezi yerelleştirme sistemi (i18n).
//!
//! Kullanıcıya gösterilen HER metin burada tanımlanır; kodun başka yerlerine metin yazılmaz.
//! - Türkçe ve İngilizce: aşağıdaki `metinler!` tablosu (anahtarların kaynağı).
//! - İspanyolca, Portekizce, Rusça, Arapça: `es.rs`, `pt.rs`, `ru.rs`, `ar.rs` (her biri bütün anahtarları
//!   kapsayan bir eşleşme; eksik çeviri derleme hatasıdır).
//! - Arapça görüntüleme (harf birleştirme + sağdan sola): `rtl.rs`.
//!
//! Yeni dil: `Dil`'e varyant, yeni bir `xx.rs` dosyası, `t()` ve `Dil::ad()` içinde eşleme.

mod ar;
mod es;
mod pt;
pub mod rtl;
mod ru;

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dil {
    #[default]
    Turkce,
    English,
    Espanol,
    Portugues,
    Rusca,
    Arapca,
}

impl Dil {
    /// Dil menüsündeki sıra (İngilizce ilk)
    pub const TUMU: &'static [Dil] = &[Dil::English, Dil::Turkce, Dil::Espanol, Dil::Portugues, Dil::Rusca, Dil::Arapca];

    /// Dilin kendi dilindeki adı (dil seçim menüsünde gösterilir).
    pub fn ad(self) -> &'static str {
        match self {
            Dil::Turkce => "Türkçe",
            Dil::English => "English",
            Dil::Espanol => "Español",
            Dil::Portugues => "Português",
            Dil::Rusca => "Русский",
            Dil::Arapca => rtl::arapca_adi(),
        }
    }

    /// Sayılarda binlik ayracı (81.712 / 81,712 / 81 712)
    pub fn binlik(self) -> char {
        match self {
            Dil::Turkce | Dil::Espanol | Dil::Portugues => '.',
            Dil::Rusca => '\u{a0}',
            Dil::English | Dil::Arapca => ',',
        }
    }

    /// Ondalık ayracı virgül mü (1,3 / 1.3)
    pub fn ondalik_virgul(self) -> bool {
        !matches!(self, Dil::English | Dil::Arapca)
    }
}

/// Etkin arayüz dili (arka plan iş parçacıklarındaki ve yardımcı fonksiyonlardaki metinler için)
static AKTIF: AtomicU8 = AtomicU8::new(0);

pub fn dil_ayarla(d: Dil) {
    AKTIF.store(d as u8, Ordering::Relaxed);
}

pub fn aktif_dil() -> Dil {
    match AKTIF.load(Ordering::Relaxed) {
        1 => Dil::English,
        2 => Dil::Espanol,
        3 => Dil::Portugues,
        4 => Dil::Rusca,
        5 => Dil::Arapca,
        _ => Dil::Turkce,
    }
}

/// Etkin dilde metin
pub fn m(m: M) -> &'static str {
    t(aktif_dil(), m)
}

macro_rules! metinler {
    ($($anahtar:ident => ($tr:expr, $en:expr)),* $(,)?) => {
        /// Arayüz metin anahtarları.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum M { $($anahtar),* }

        impl M {
            #[cfg(test)]
            pub const TUMU: &'static [M] = &[$(M::$anahtar),*];
        }

        fn turkce(m: M) -> &'static str {
            match m { $(M::$anahtar => $tr),* }
        }

        fn ingilizce(m: M) -> &'static str {
            match m { $(M::$anahtar => $en),* }
        }
    };
}

metinler! {
    UygulamaAdi => ("RustKicket", "RustKicket"),
    AramaIpucu => ("Tam kanal adı (ör. xqc)", "Exact channel name (e.g. xqc)"),
    Kesfet => ("Gözat", "Browse"),
    Onerilen => ("Önerilen Kanallar", "Recommended Channels"),
    Tiyatro => ("Tiyatro modu (T)", "Theater mode (T)"),
    Oynat => ("Oynat (Boşluk)", "Play (Space)"),
    Duraklat => ("Duraklat (Boşluk)", "Pause (Space)"),
    CevrimdisiKucuk => ("Çevrimdışı", "Offline"),
    KaliteMenusu => ("Kalite", "Quality"),
    SohbetBasligi => ("Yayın sohbeti", "Stream chat"),
    TemaBaslik => ("Tema", "Theme"),
    TemaAmoled => ("AMOLED Siyah", "AMOLED Black"),
    TemaSiyah => ("Siyah", "Dark"),
    TemaBeyaz => ("Beyaz", "Light"),
    TemaAmoledAciklama => ("Tamamen siyah arka plan; AMOLED/OLED ekranlarda enerji tasarrufu sağlar ve karanlık odada en az ışığı verir.", "Pure black background; saves power on AMOLED/OLED screens and gives off the least light in a dark room."),
    TemaSiyahAciklama => ("Dengeli koyu gri tonlar; uzun süre izlerken gözü yormayan varsayılan tema.", "Balanced dark grey tones; the default theme, easy on the eyes for long sessions."),
    TemaBeyazAciklama => ("Açık ve sade görünüm; aydınlık ortamlarda daha okunaklı.", "Clean light look; easier to read in bright rooms."),
    HesapKick => ("Kick hesabı", "Kick account"),
    GirisYap => ("Kick hesabınla giriş yap", "Sign in with your Kick account"),
    GirisYapKisa => ("Giriş yap", "Sign in"),
    CikisYap => ("Çıkış yap", "Sign out"),
    HesabiKaldir => ("Bu bilgisayardan kaldır", "Remove from this computer"),
    GirisBekleniyor => ("Tarayıcıda Kick girişi bekleniyor…", "Waiting for Kick sign-in in your browser…"),
    GirisTekrarAc => ("Tarayıcıda Kick girişi bekleniyor… Sayfayı kapattıysanız yeniden açmak için tıklayın.", "Waiting for Kick sign-in in your browser… Click to open the page again if you closed it."),
    GirisYapildi => ("Giriş yapıldı", "Signed in"),
    GirisAciklama => ("Sohbete yazmak ve takip ettiğin kanalları otomatik almak için Kick hesabınla giriş yap. Geliştirici uygulaması, Client ID ya da Secret gerekmez.", "Sign in with your Kick account to chat and to fetch the channels you follow automatically. No developer app, Client ID or Secret is needed."),
    GirisOnce => ("Önce Client ID ve Client Secret'ı kaydedin.", "Save your Client ID and Client Secret first."),
    GirisYetkiHatasi => ("Kick girişi kabul etmedi. Geliştirici uygulamanızdaki Redirect URL tam olarak http://localhost:53682/callback olmalı.", "Kick rejected the sign-in. The Redirect URL in your developer app must be exactly http://localhost:53682/callback."),
    GirisPortHatasi => ("Giriş için gereken yerel bağlantı noktası (53682) başka bir program tarafından kullanılıyor.", "The local port needed for sign-in (53682) is used by another program."),
    GirisZamanAsimi => ("Giriş zaman aşımına uğradı. Tekrar deneyin.", "Sign-in timed out. Please try again."),
    GirisReddedildi => ("Giriş iptal edildi veya reddedildi.", "Sign-in was cancelled or denied."),
    MesajGonderilemedi => ("Mesaj gönderilemedi", "Message could not be sent"),
    MesajYavas => ("Çok hızlı mesaj gönderiyorsunuz. Birkaç saniye bekleyin.", "You are sending messages too fast. Wait a few seconds."),
    MesajYetkisiz => ("Bu sohbete mesaj gönderme izniniz yok (takipçi/abone modu veya yasak olabilir).", "You are not allowed to send messages in this chat (followers/subscribers mode or a ban may apply)."),
    Favoriler => ("Takip Edilen Kanallar", "Followed Channels"),
    FavoriYok => ("Bu hesap için takip listesi boş.", "The followed list for this account is empty."),
    PaneliDaralt => ("Paneli daralt", "Collapse panel"),
    PaneliGenislet => ("Paneli genişlet", "Expand panel"),
    CanliYayinlar => ("Canlı Yayınlar", "Live Channels"),
    Yenile => ("Yenile", "Refresh"),
    OturumTuruWeb => ("Kick hesabıyla giriş yapıldı: sohbete yazabilir, takip listeni otomatik alabilirsin.", "Signed in with your Kick account: you can chat, and your follow list is fetched automatically."),
    OturumTuruOauth => ("Geliştirici uygulamasıyla giriş yapıldı (resmî API).", "Signed in with your developer app (official API)."),
    GelismisBaslik => ("Gelişmiş: kendi Kick geliştirici uygulaman (isteğe bağlı)", "Advanced: your own Kick developer app (optional)"),
    OauthGiris => ("Geliştirici uygulamasıyla giriş", "Sign in with developer app"),
    OynatmaModu => ("Video / Ses modu", "Video / Audio mode"),
    ModVideo => ("Video", "Video"),
    ModSes => ("Yalnızca ses", "Audio only"),
    OynatmaModuAciklama => ("Ses modunda görüntü indirilmez, çözülmez ve çizilmez; yalnızca ses çalar. İşlemci ve bellek kullanımı belirgin şekilde düşer; arka planda dinlerken idealdir. Oynatıcıdaki ayarlar (çark) menüsünden de değiştirilebilir.", "In audio mode the picture is not downloaded, decoded or drawn; only the sound plays. CPU and memory use drop noticeably, which is ideal for listening in the background. You can also switch it from the settings (gear) menu on the player."),
    SesModuBaslik => ("Ses modu", "Audio mode"),
    SesModuAciklamaKisa => ("Görüntü kapalı, yalnızca ses çalıyor.", "Video is off; only audio is playing."),
    VideoModunaGec => ("Görüntüyü aç", "Turn video on"),
    OynatmaAyarlari => ("Oynatma ayarları", "Playback settings"),
    SesModundaKaliteYok => ("Ses modunda görüntü kalitesi seçilmez.", "Video quality is not used in audio mode."),
    SesSeviyesi => ("Ses seviyesi", "Volume"),
    Temizle => ("Temizle", "Clear"),
    GirisYardimciHatasi => ("Giriş penceresi açılamadı. Uygulamayı yeniden kurmayı deneyin.", "The login window could not be opened. Try reinstalling the app."),
    GirisKartBaslik => ("Şifreniz Kick ile sizin aranızda", "Your password stays between you and Kick"),
    GirisKartMetin => ("Açılan pencere Kick'in kendi giriş sayfasıdır. RustKicket şifrenizi okumaz, kaydetmez.", "The window that opened is Kick's own sign-in page. RustKicket never reads or saves your password."),
    GirisKartAyrinti => ("Ayrıntılar", "Details"),
    GirisKartAyrintiMetin => ("Ayrı pencere: Giriş sayfası, RustKicket'ten ayrı bir süreçte, Microsoft WebView2 ile açılır. Giriş bitince bu süreç tamamen kapatılır.\n\nŞifre değil, anahtar: RustKicket yalnızca Kick'in giriş sonrası verdiği oturum anahtarını alır. Anahtar, Windows Kimlik Bilgisi Yöneticisi'nde şifreli saklanır.\n\nVeri toplanmaz: Telemetri yoktur. Oturum anahtarınız yalnızca Kick'e gönderilir, çıkış yaptığınızda bu bilgisayardan silinir.", "Separate window: The sign-in page opens with Microsoft WebView2, in a process separate from RustKicket. That process is shut down completely when you're done.\n\nA key, not your password: RustKicket only receives the session key Kick issues after you sign in. The key is stored encrypted in Windows Credential Manager.\n\nNo data collection: There is no telemetry. Your session key is sent only to Kick and is deleted from this computer when you sign out."),
    GirisKartGizle => ("Ayrıntıları gizle", "Hide details"),
    Iptal => ("İptal", "Cancel"),
    GirisPencereBasligi => ("Kick'e giriş — kick.com (güvenli bağlantı)", "Sign in to Kick — kick.com (secure connection)"),
    DusukGecikmeKapandi => ("Bağlantı düşük gecikme için yetersiz; bu yayında kararlı moda geçildi.", "Connection too unstable for low latency; switched to stable mode for this stream."),
    GecikmeBaslik => ("Canlı gecikme", "Live latency"),
    GecikmeDusuk => ("Düşük gecikme", "Low latency"),
    GecikmeKararli => ("Kararlı", "Stable"),
    GecikmeAciklama => ("Düşük gecikme: yayını canlı uca en yakın noktadan oynatır (Kick'in önceden yüklenen parçalarıyla, Streamlink'in yöntemi); geride kalınca canlıya kendiliğinden yaklaşır, bağlantı yetersizse bu yayında kararlı moda geçer. Kararlı: daha büyük tampon, takılmaya karşı daha dayanıklı, birkaç saniye daha geride. Kalite iki modda da aynıdır.", "Low latency: plays as close to the live edge as possible (using Kick's prefetched segments, the Streamlink method); catches up automatically when it falls behind and switches to stable for this stream if the connection can't keep up. Stable: larger buffer, more resistant to stalls, a few seconds further behind. Quality is the same in both modes."),
    GecikmeIpucu => ("Canlıdan gecikme: oynayan karenin yayın saatine göre ölçülür (Kick'in kendi oynatıcısıyla karşılaştırılabilir).", "Delay from live: measured from the broadcast time of the frame on screen (comparable with Kick's own player)."),
    DusukGecikmeYukleniyor => ("Düşük gecikme modunda yayının yüklenmesi biraz zaman alabilir.", "Loading may take a little longer in low latency mode."),
    DusukGecikmeYukleniyorAciklama => ("Bu tercihi Ayarlar → Video → Canlı gecikme bölümünden değiştirebilirsiniz.", "You can change this in Settings → Video → Live latency."),
    VideoBileseniHazirlaniyor => ("Video bileşeni hazırlanıyor…", "Preparing the video component…"),
    VideoBileseniHazirlaniyorAciklama => ("İlk açılışta Windows yeni dosyaları taradığı için bu bir dakika kadar sürebilir. Yayın hazır olunca kendiliğinden başlar.", "On first launch this can take up to a minute while Windows scans the new files. The stream will start on its own when ready."),
    KickteTakipEdildi => ("Kick'te takip edildi", "Followed on Kick"),
    KickteTakipEdilemedi => ("Kick'te takip edilemedi, Kick sayfasındaki takip düğmesiyle tekrar deneyin", "Could not follow on Kick, try again with the follow button on the Kick page"),
    KickteTakipBirakildi => ("Kick'te takipten çıkıldı", "Unfollowed on Kick"),
    KickteTakipBirakilamadi => ("Kick'te takipten çıkılamadı, Kick sayfasındaki takip düğmesiyle tekrar deneyin", "Could not unfollow on Kick, try again with the follow button on the Kick page"),
    TakipEt => ("Takip Et", "Follow"),
    TakipEdiliyor => ("Takip Ediliyor", "Following"),
    TakiptenCik => ("Takipten Çık", "Unfollow"),
    TakipGirisBaslik => ("Takip etmek için giriş yapın", "Sign in to follow"),
    TakipGirisMetin => ("Kanallar doğrudan Kick hesabınızda takip edilir. Bunun için önce Kick hesabınızla giriş yapın; giriş tamamlanınca bu kanal takip edilir.", "Channels are followed directly on your Kick account. Sign in with your Kick account first; this channel is followed once you are signed in."),
    TakipListesiGuncellendi => ("Kick'teki takip listesi alındı", "Kick follow list loaded"),
    SohbetKurallari => ("Sohbet kuralları", "Chat rules"),
    SohbetHerkeseAcik => ("Sohbet herkese açık.", "Chat is open to everyone."),
    SohbetKilitliIpucu => ("Bu sohbete şu an yazamazsınız", "You can't chat here right now"),
    BirimGun => ("gün", "d"),
    BirimSaat => ("sa", "h"),
    BirimDakika => ("dk", "min"),
    BirimSaniye => ("sn", "s"),
    SohbetKilitAbone => ("Bu sohbet yalnızca abonelere açık.", "This chat is open to subscribers only."),
    SohbetKilitTakip => ("Bu sohbete yazabilmek için kanalı takip etmelisiniz.", "You need to follow this channel to chat."),
    SohbetKilitTakipSure => ("Takipçi modu: yazabilmek için {} daha beklemelisiniz.", "Followers-only mode: you can chat in {}."),
    SohbetKilitYasak => ("Bu kanalın sohbetinden yasaklandınız.", "You are banned from this channel's chat."),
    SohbetKilitSusturma => ("Bu sohbette geçici olarak susturuldunuz. Kalan süre: {}", "You are timed out in this chat. Time left: {}"),
    KickteTakipEt => ("Kick'te takip et", "Follow on Kick"),
    KickteAboneOl => ("Kick'te abone ol", "Subscribe on Kick"),
    KanalSayfasiAcik => ("Kick'in kanal sayfası açık. İşlemi orada yapıp pencereyi kapatın; durum kendiliğinden güncellenir.", "Kick's channel page is open. Do it there and close the window; the status updates automatically."),
    KanalSayfasiBaslik => ("Kick kanal sayfası (güvenli bağlantı)", "Kick channel page (secure connection)"),
    SohbetYavasMod => ("Yavaş mod: {}", "Slow mode: {}"),
    SohbetYavasBekle => ("{} sonra yazabilirsiniz", "You can chat in {}"),
    SohbetEmoteModu => ("Yalnızca emote modu", "Emote-only mode"),
    SohbetTakipciModu => ("Takipçi modu", "Followers-only mode"),
    SohbetAboneModu => ("Abone modu", "Subscribers-only mode"),
    HesapsizBilgi => ("Gerekli değil: izleme, Gözat ve Kick hesabıyla giriş bunlar olmadan çalışır. Kendi geliştirici uygulamanı girersen listeler Kick'in resmî API'sinden alınır ve resmî yolla da giriş yapabilirsin.", "Not required: watching, browsing and signing in with your Kick account all work without these. If you enter your own developer app, lists come from Kick's official API and you can also sign in the official way."),
    CevrimdisiBaslik => ("şu anda çevrimdışı", "is offline"),
    CevrimdisiAciklama => ("Yayına başladığında burada kendiliğinden açılır. Sohbet ve kanal bilgileri aşağıda.", "The stream opens here automatically when it goes live. Chat and channel info are below."),
    YenidenKontrol => ("Yeniden kontrol et", "Check again"),
    MesajIcinGiris => ("Mesaj yazmak için giriş yapın", "Sign in to chat"),
    GeriAl => ("Geri al", "Undo"),
    SonIzlenenlerTemizlendi => ("Son izlenenler temizlendi", "Recently watched cleared"),
    Gizle => ("Gizle", "Hide"),
    Goster => ("Göster", "Show"),
    YayiniYenile => ("Yayını yenile", "Reload stream"),
    OnbellekBaslik => ("Önbellek", "Cache"),
    OnbellekAciklama => ("Profil resimleri, kategori kapakları ve emoteler bu bilgisayarda saklanır; her açılışta yeniden indirilmez. 30 gündür kullanılmayanlar ve 40 MB'ı aşan kısım kendiliğinden silinir.", "Profile pictures, category covers and emotes are kept on this computer instead of being downloaded on every start. Items unused for 30 days and anything beyond 40 MB are removed automatically."),
    OnbellekTemizle => ("Önbelleği temizle", "Clear cache"),
    OnbellekTemizlendi => ("Önbellek temizlendi", "Cache cleared"),
    Canli => ("CANLI", "LIVE"),
    Izleyici => ("izleyici", "viewers"),
    YayinYok => ("Şu an listelenecek canlı yayın yok.", "No live streams to show right now."),
    KimlikGerekliBaslik => ("Canlı yayınları görmek için Kick bilgileriniz gerekiyor", "Your Kick credentials are needed to see live streams"),
    KimlikGerekliAciklama => ("Ayarlar'a Kick geliştirici uygulamanızın Client ID ve Client Secret değerlerini bir kez girin. Secret, Windows Kimlik Bilgisi Yöneticisi'nde güvenle saklanır.", "Enter your Kick developer app's Client ID and Client Secret in Settings once. The secret is stored securely in Windows Credential Manager."),
    AyarlariAc => ("Ayarları aç", "Open settings"),
    HataYetki => ("Kick bilgileri kabul edilmedi. Ayarlar'daki Client ID ve Client Secret'ı kontrol edin.", "Kick did not accept the credentials. Check the Client ID and Client Secret in Settings."),
    HataEngellendi => ("Kick bu isteği engelledi. Engel aşılmaya çalışılmaz; daha sonra tekrar deneyin.", "Kick blocked this request. No attempt is made to bypass it; try again later."),
    HataCokIstek => ("Çok sık istek gönderildi. Biraz bekleyip tekrar deneyin.", "Too many requests. Wait a bit and try again."),
    HataSunucu => ("Kick sunucusu bir hata döndürdü. Daha sonra tekrar deneyin.", "The Kick server returned an error. Try again later."),
    HataAg => ("İnternet bağlantısı kurulamadı.", "Could not connect to the internet."),
    KanalBulunamadi => ("Bu adla bir kanal bulunamadı. Kanal adını tam yazın (ör. xqc).", "No channel with this name. Type the exact channel name (e.g. xqc)."),
    YayinSecilmedi => ("Yayın seçilmedi", "No stream selected"),
    YayinSecilmediAciklama => ("Gözat'tan bir yayın seçin veya üstten tam kanal adıyla arayın.", "Pick a stream from Browse or search by the exact channel name at the top."),
    VideoYenidenDeneniyor => ("Bağlantı koptu, yeniden deneniyor…", "Connection lost, retrying…"),
    KanalCevrimdisi => ("Bu kanal şu an yayında değil.", "This channel is not live right now."),
    VideoKullanilamiyor => ("Video oynatılamıyor", "Video cannot be played"),
    GstreamerYok => ("Video bileşeni (GStreamer) bulunamadı. RustKicket'i yeniden kurun.", "The video component (GStreamer) was not found. Reinstall RustKicket."),
    ResmiOlmayanEngel => ("Kick yayın bilgisini engelledi (resmî olmayan kaynak). Engel aşılmaya çalışılmaz.", "Kick blocked the stream information (unofficial source). No attempt is made to bypass it."),
    SohbetBaglaniyor => ("Sohbete bağlanılıyor…", "Connecting to chat…"),
    SohbetBagli => ("Canlı", "Live"),
    SohbetKoptu => ("Bağlantı koptu, yeniden bağlanılıyor…", "Connection lost, reconnecting…"),
    SohbetEngellendi => ("Kick sohbet bağlantısını reddetti. Engel aşılmaya çalışılmaz.", "Kick refused the chat connection. No attempt is made to bypass it."),
    RozetYayinci => ("YAYINCI", "STREAMER"),
    RozetMod => ("MOD", "MOD"),
    RozetVip => ("VIP", "VIP"),
    RozetOg => ("OG", "OG"),
    RozetAbone => ("ABONE", "SUB"),
    RozetKurucu => ("KURUCU", "FOUNDER"),
    RozetOnayli => ("ONAYLI", "VERIFIED"),
    RozetHediye => ("HEDİYE", "GIFTER"),
    RozetKick => ("KICK", "KICK"),
    KaliteEnYuksek => ("En yüksek", "Highest"),
    SesiKapat => ("Sesi kapat", "Mute"),
    SesiAc => ("Sesi aç", "Unmute"),
    TamEkran => ("Tam ekran (F11)", "Full screen (F11)"),
    TamEkrandanCik => ("Tam ekrandan çık (Esc)", "Exit full screen (Esc)"),
    SohbetiGizle => ("Sohbeti gizle", "Hide chat"),
    SohbetiGoster => ("Sohbeti göster", "Show chat"),
    SohbetBos => ("Mesajlar bekleniyor…", "Waiting for messages…"),
    MesajIpucu => ("Mesaj yaz…", "Send a message…"),
    Gonder => ("Gönder", "Send"),
    GirisGerekli => ("Mesaj göndermek için Kick hesabınızla giriş yapın.", "Sign in with your Kick account to send messages."),
    HesapsizIzleme => ("Hesapsız izliyorsunuz.", "Watching without an account."),
    Ayarlar => ("Ayarlar", "Settings"),
    AyarlarBaslik => ("Ayarlar", "Settings"),
    DilEtiketi => ("Dil", "Language"),
    ResmiOlmayanBaslik => ("Resmî olmayan özellikler", "Unofficial features"),
    ResmiOlmayanAciklama => ("Bu özellikler Kick'in resmî API'sinde bulunmayan, herkese açık uç noktaları kullanır. Kick bunları haber vermeden değiştirebilir. Engellenirlerse aşılmaya çalışılmaz; özellik devre dışı kalır.", "These features use public endpoints that are not part of Kick's official API. Kick may change them without notice. If they are blocked, no attempt is made to bypass it; the feature is disabled."),
    WebOturumSimdi => ("Listeyi şimdi al", "Fetch list now"),
    TakipBos => ("Kick'teki takip listeniz boş görünüyor.", "Your Kick follow list appears to be empty."),
    WebOturumAliniyor => ("Takip listesi Kick'ten alınıyor…", "Fetching follow list from Kick…"),
    WebOturumYetki => ("Kick oturumu geçersiz ya da süresi dolmuş. Lütfen yeniden giriş yap.", "Your Kick session is invalid or has expired. Please sign in again."),
    WebOturumEngel => ("Kick bu isteği engelledi; aşılmayacak. Biraz sonra yeniden deneyin.", "Kick blocked this request; it will not be bypassed. Try again later."),
    ClientIdEtiket => ("Client ID", "Client ID"),
    ClientIdIpucu => ("Client ID değerini yapıştırın", "Paste your Client ID"),
    ClientSecretEtiket => ("Client Secret", "Client Secret"),
    SecretIpucu => ("Yeni secret yapıştırın (görünmez)", "Paste a new secret (hidden)"),
    SecretKayitli => ("Secret kayıtlı (Windows Kimlik Bilgisi Yöneticisi).", "Secret saved (Windows Credential Manager)."),
    SecretYok => ("Secret kayıtlı değil.", "No secret saved."),
    SecretSil => ("Secret'ı sil", "Delete secret"),
    SecretKaydedilemedi => ("Secret kaydedilemedi. Ayrıntılar günlük dosyasında.", "The secret could not be saved. Details are in the log file."),
    SecretBilgi => ("Secret uygulamaya gömülmez, ayar dosyasına ve günlüklere yazılmaz.", "The secret is not embedded in the app and is never written to the settings file or logs."),
    Kaydet => ("Kaydet", "Save"),
    Kapat => ("Kapat", "Close"),
    PencereKucult => ("Küçült", "Minimize"),
    PencereKapla => ("Ekranı kapla", "Maximize"),
    PencereGeriAl => ("Önceki boyuta dön", "Restore"),
    AyarlarKaydedildi => ("Ayarlar kaydedildi.", "Settings saved."),
    AyarlarKaydedilemedi => ("Ayarlar kaydedilemedi. Ayrıntılar günlük dosyasında.", "Settings could not be saved. Details are in the log file."),
    Surum => ("Sürüm", "Version"),
    Gozat => ("Gözat", "Browse"),
    Kategoriler => ("Kategoriler", "Categories"),
    Geri => ("Geri", "Back"),
    Filtrele => ("Filtrele:", "Filter:"),
    Dil => ("Dil", "Language"),
    Sirala => ("Sırala", "Sort by"),
    SiralaPopuler => ("Önerilen (en çok izlenen)", "Recommended (most viewers)"),
    SiralaAz => ("İzleyici (azdan çoğa)", "Viewers (low to high)"),
    SiralaYeni => ("Yeni başlayanlar", "Recently started"),
    Ara => ("Ara", "Search"),
    TumunuTemizle => ("Tümünü temizle", "Clear all"),
    KategoriAra => ("Kategori ara", "Search categories"),
    KategoriYok => ("Bu ölçütlere uyan kategori yok.", "No categories match."),
    DahaFazla => ("Daha Fazla Göster", "Show More"),
    DahaAz => ("Daha Az Göster", "Show Less"),
    TakipBilgi => ("Bir yayının sayfasındaki \"Takip Et\" düğmesiyle Kick'te takip ettiğiniz kanallar burada görünür.", "Channels you follow on Kick with the \"Follow\" button on a stream page appear here."),
    TakipGirisBilgi => ("Kick'te takip ettiğiniz kanalları burada görmek için Kick hesabınızla giriş yapın.", "Sign in with your Kick account to see the channels you follow on Kick here."),
    TakipEdilenler => ("Takip Edilenler", "Following"),
    TakipCanliYok => ("Takip ettiğiniz kanalların hiçbiri şu anda yayında değil.", "None of the channels you follow are live right now."),
    AyarGenel => ("Genel", "General"),
    AyarGorunum => ("Görünüm", "Appearance"),
    AyarVideo => ("Video", "Video"),
    AyarHesap => ("Hesap", "Account"),
    DilAciklama => ("Arayüz dili. Seçim hemen uygulanır ve hatırlanır.", "Interface language. Applied immediately and remembered."),
    ArayuzOlcegi => ("Arayüz ölçeği", "Interface scale"),
    ArayuzOlcegiAciklama => ("%100 standart boyuttur. Yazılar, düğmeler, simgeler, kanal kartları, sohbet ve menüler birlikte büyür ya da küçülür. Seçim hemen uygulanır ve hatırlanır; ekrana sığmayacak kadar büyük boyutlar ekran sınırında durur.", "100% is the standard size. Text, buttons, icons, channel cards, chat and menus grow or shrink together. Applied immediately and remembered; sizes too large for the screen stop at the screen limit."),
    Kucult => ("Küçült", "Smaller"),
    Buyut => ("Büyüt", "Larger"),
    AyarHakkinda => ("Hakkında", "About"),
    OlcekStandart => ("Standart", "Standard"),
    OlcekKompakt => ("Kompakt", "Compact"),
    OlcekGenis => ("Büyük", "Large"),
    OlcekSifirla => ("Standarda dön", "Reset to standard"),
    HakkindaSlogan => ("Kick için hafif ve hızlı masaüstü istemcisi", "A lightweight, fast desktop client for Kick"),
    CipTelemetriYok => ("Telemetri yok", "No telemetry"),
    CipReklamYok => ("Reklam yok", "No ads"),
    CipYerel => ("Windows için yerel", "Native for Windows"),
    HakkindaGenelBakis => ("Genel bakış", "Overview"),
    HakkindaGiris => ("RustKicket, Kick yayınlarını tarayıcı gerektirmeden izlemek için Rust ile geliştirilmiş bağımsız ve yerel bir masaüstü istemcisidir. Tüm oturum verileri ve ayarlar yalnızca yerel cihazınızda saklanır.", "RustKicket is an independent, native desktop client built with Rust for watching Kick streams without a browser. All session data and settings are stored only on your local device."),
    HakkindaOzellikler => ("Öne çıkan özellikler", "Highlights"),
    OzHafifBaslik => ("Hafif ve hızlı", "Light and fast"),
    OzHafif => ("Yerel kodla çalışır; Electron ya da gömülü tarayıcı yoktur. Saniyenin altında açılır, az bellek ve işlemci kullanır.", "Runs as native code, with no Electron or embedded browser. Opens in under a second and uses little memory and CPU."),
    OzGizlilikBaslik => ("Önce gizlilik", "Privacy first"),
    OzGizlilik => ("Hiçbir kullanım verisi gönderilmez. Oturum anahtarları Windows Kimlik Bilgisi Yöneticisi'nde güvenle saklanır, ayar dosyasına yazılmaz.", "No usage data is ever sent. Session keys are stored safely in Windows Credential Manager, never in the settings file."),
    OzOynaticiBaslik => ("Güçlü oynatıcı", "Powerful player"),
    OzOynatici => ("GStreamer tabanlı, donanım hızlandırmalı video çözme; tiyatro ve tam ekran modu, isteğe bağlı düşük gecikme.", "GStreamer-based, hardware-accelerated video decoding; theater and fullscreen modes, optional low latency."),
    OzKaliteBaslik => ("Kesintisiz kalite", "Seamless quality"),
    OzKalite => ("Kaliteyi değiştirdiğinizde görüntü kararmaz ya da atlamaz. Seçiminiz bir sonraki yayında da hatırlanır.", "Changing quality never blacks out or skips the picture. Your choice is remembered for the next stream too."),
    OzSohbetBaslik => ("Canlı sohbet", "Live chat"),
    OzSohbet => ("Emoteler, rozetler ve sohbet kuralları; Kick hesabınızla doğrudan mesaj gönderin.", "Emotes, badges and chat rules; send messages directly with your Kick account."),
    OzTakipBaslik => ("Takip ettiklerin", "Your follows"),
    OzTakip => ("Kick'te takip ettiğiniz kanallar, canlı durumları ve izleyici sayılarıyla sol panelde.", "The channels you follow on Kick, with live status and viewer counts, in the side panel."),
    OzGirisBaslik => ("Güvenli giriş", "Safe sign-in"),
    OzGiris => ("Giriş Kick'in kendi sayfasında yapılır; şifreniz uygulamaya hiç girmez. Giriş penceresi işi bitince tamamen kapanır.", "You sign in on Kick's own page; your password never enters the app. The sign-in window closes completely when it is done."),
    OzSesBaslik => ("Ses modu", "Audio mode"),
    OzSes => ("Yalnızca sesi dinleyin: görüntü indirilmez, işlemci ve internet kotası korunur.", "Listen to audio only: no video is downloaded, saving CPU and data."),
    OzKisiselBaslik => ("Size göre", "Made for you"),
    OzKisisel => ("Üç tema, ayarlanabilir arayüz ölçeği ve altı arayüz dili.", "Three themes, adjustable interface scale and six interface languages."),
    HakkindaTeknoloji => ("Teknoloji", "Technology"),
    HakkindaTeknolojiAciklama => ("Arayüz egui ile çizilir, video GStreamer ile oynatılır, takip listesi yerel SQLite veritabanında tutulur. WebView2 yalnızca giriş sırasında, ayrı bir pencerede çalışır.", "The interface is drawn with egui, video is played with GStreamer and your follow list is kept in a local SQLite database. WebView2 runs only during sign-in, in a separate window."),
    HakkindaBaglantilar => ("Bağlantılar ve destek", "Links and support"),
    BaglantiDepo => ("GitHub Deposu", "GitHub Repository"),
    BaglantiSurumNotlari => ("Sürüm Notları", "Release Notes"),
    BaglantiSorunBildir => ("Sorun Bildir", "Report an Issue"),
    SistemBilgisiKopyala => ("Sistem Bilgisini Kopyala", "Copy System Info"),
    SistemBilgisiAciklama => ("Sorun bildirirken eklemeniz için uygulama sürümünü, Windows sürümünü ve video bileşeni bilgisini panoya kopyalar. Hesap ya da kişisel bilgi içermez.", "Copies the app version, Windows version and video component details to the clipboard, to include when reporting an issue. Contains no account or personal information."),
    SistemBilgisiKopyalandi => ("Sistem bilgisi panoya kopyalandı", "System info copied to clipboard"),
    HakkindaBagimsiz => ("RustKicket bağımsız bir projedir; Kick ile bağlantılı değildir ve Kick tarafından onaylanmamıştır. Kick, sahibinin ticari markasıdır.", "RustKicket is an independent project; it is not affiliated with or endorsed by Kick. Kick is a trademark of its owner."),
    TemaAciklama => ("Seçim hemen uygulanır ve hatırlanır.", "Applied immediately and remembered."),
    Kaynak => ("Kaynak", "Source"),
    Sabitle => ("Başa sabitle", "Pin to top"),
    SabitlemeyiKaldir => ("Sabitlemeyi kaldır", "Unpin"),
    SonIzlenenler => ("Son İzlenenler", "Recently Watched"),
    KisiIzliyor => ("kişi izliyor", "watching"),
    Hakkinda => ("Hakkında", "About"),
    Takipciler => ("Takipçiler", "Followers"),
    TakipYukleniyor => ("Canlı durumlar yükleniyor…", "Loading live status…"),
    Bin => ("B", "K"),
    Milyon => ("Mn", "M"),
    OauthTamamBaslik => ("Giriş tamamlandı", "Signed in"),
    OauthTamamMetin => ("Bu sekmeyi kapatıp RustKicket'e dönebilirsiniz.", "You can close this tab and return to RustKicket."),
    OauthHataBaslik => ("Giriş tamamlanamadı", "Sign-in failed"),
    OauthHataMetin => ("RustKicket'e dönüp tekrar deneyin.", "Return to RustKicket and try again."),
    YerelFavoriler => ("Yerel Favoriler", "Local Favorites"),
    YerelFavoriNot => ("Bu bilgisayarda saklanır · giriş gerekmez", "Saved on this computer · no sign-in needed"),
    FavoriBos => ("Henüz favori kanalın yok", "No favorite channels yet"),
    FavoriBosBilgi => ("Bir kanalın sayfasındaki ya da kartındaki yıldız düğmesiyle favorilere ekleyin. Kick hesabıyla giriş yapmanız gerekmez.", "Add channels with the star button on a channel page or card. No Kick sign-in needed."),
    FavoriyeEkle => ("Favorilere ekle", "Add to favorites"),
    FavoriyeEkleIpucu => ("Favorilere ekle (giriş gerekmez)", "Add to favorites (no sign-in needed)"),
    FavoridenCikar => ("Favorilerden çıkar", "Remove from favorites"),
    FavoriyeEklendi => ("Favorilere eklendi", "Added to favorites"),
    FavoridenCikarildi => ("Favorilerden çıkarıldı", "Removed from favorites"),
    FavoriKaydedilemedi => ("Favoriler kaydedilemedi", "Could not save favorites"),
    GuncellemeBaslik => ("Güncellemeler", "Updates"),
    GuncellemeDenetle => ("Güncellemeleri denetle", "Check for updates"),
    GuncellemeDenetleniyor => ("Güncellemeler denetleniyor…", "Checking for updates…"),
    GuncellemeGuncel => ("En son sürümü kullanıyorsunuz.", "You're using the latest version."),
    GuncellemeYeni => ("Yeni sürüm hazır:", "New version available:"),
    GuncellemeNotlar => ("Bu sürümde neler var", "What's new"),
    GuncellemeSimdi => ("İndir ve kur", "Download and install"),
    GuncellemeSayfa => ("Sürüm sayfasını aç", "Open release page"),
    GuncellemeAtla => ("Bu sürümü atla", "Skip this version"),
    GuncellemeSonra => ("Sonra", "Later"),
    GuncellemeAyrinti => ("Ayrıntılar", "Details"),
    GuncellemeKartBaslik => ("Güncelleme var", "Update available"),
    GuncellemeIndiriliyor => ("İndiriliyor", "Downloading"),
    GuncellemeHazir => ("Güncelleme indirildi ve doğrulandı. Uygulama kapanıp yeni sürümle birkaç saniye içinde yeniden açılacak; ayarlarınız ve oturumunuz korunur.", "The update has been downloaded and verified. The app will close and reopen with the new version in a few seconds; your settings and session are kept."),
    GuncellemeYenidenBaslat => ("Yeniden başlat ve güncelle", "Restart and update"),
    GuncellemeOtomatik => ("Güncellemeleri otomatik denetle (günde en çok bir kez)", "Check for updates automatically (at most once a day)"),
    GuncellemeGizlilik => ("Denetim yalnızca GitHub'dan son sürümün numarasını ve notlarını alır; hakkınızda hiçbir bilgi gönderilmez. İndirilen paket kurulmadan önce doğrulanır.", "The check only fetches the latest version number and notes from GitHub; nothing about you is sent. Downloaded packages are verified before they are installed."),
    GuncellemeElle => ("Bu kopya kendini güncelleyemiyor (geliştirme sürümü ya da yazma izni olmayan bir klasör). Yeni sürümü sürüm sayfasından indirebilirsiniz.", "This copy can't update itself (a development build or a folder without write access). You can download the new version from the release page."),
    GuncellemePaketYok => ("Bu sürüm için Windows paketi bulunamadı. Sürüm sayfasından indirebilirsiniz.", "No Windows package was found for this version. You can download it from the release page."),
    GuncellemeHataAg => ("Güncellemeler denetlenemedi: GitHub'a bağlanılamadı.", "Could not check for updates: GitHub could not be reached."),
    GuncellemeHataSunucu => ("Güncellemeler denetlenemedi: GitHub beklenmeyen bir yanıt verdi. Biraz sonra yeniden deneyin.", "Could not check for updates: GitHub gave an unexpected response. Try again a little later."),
    GuncellemeHataDogrulama => ("İndirilen paket doğrulanamadı; güvenliğiniz için kurulmadı.", "The downloaded package could not be verified, so it was not installed for your safety."),
    GuncellemeHataKurulum => ("Güncelleme hazırlanamadı. Ayrıntılar günlük dosyasında.", "The update could not be prepared. Details are in the log file."),
    GuncellemeYapildi => ("RustKicket güncellendi:", "RustKicket was updated:"),
}

/// Seçili dile göre metni döndürür.
pub fn t(dil: Dil, m: M) -> &'static str {
    match dil {
        Dil::Turkce => turkce(m),
        Dil::English => ingilizce(m),
        Dil::Espanol => es::ceviri(m),
        Dil::Portugues => pt::ceviri(m),
        Dil::Rusca => ru::ceviri(m),
        Dil::Arapca => rtl::arayuz(m),
    }
}

/// İşletim sistemine verilecek (egui dışı, ör. pencere başlığı) metin: Arapça şekillendirilmeden, mantıksal sırada.
pub fn sistem_metni(m: M) -> &'static str {
    match aktif_dil() {
        Dil::Arapca => ar::ceviri(m),
        d => t(d, m),
    }
}

/// Gözat dil filtresinde önce gösterilen diller
pub const YAYGIN_DILLER: &[&str] = &["tr", "en", "es", "de", "fr", "pt", "ar", "ru", "it", "pl", "nl", "az"];

/// Dil kodunun (BCP 47, ör. "tr", "pt-BR") arayüz dilindeki adı. Bilinmeyen kod olduğu gibi gösterilir.
pub fn dil_adi(arayuz: Dil, kod: &str) -> String {
    // Bazı Kick uçları (kanal/canlı durum) kod yerine İngilizce ad verir ("Turkish"): önce koda çevrilir
    let k = ingilizce_addan_kod(kod).map(str::to_string).unwrap_or_else(|| kod.to_ascii_lowercase());
    let kok = k.split(['-', '_']).next().unwrap_or("");
    let (tr, en) = match kok {
        "tr" => ("Türkçe", "Turkish"),
        "en" => ("İngilizce", "English"),
        "es" => ("İspanyolca", "Spanish"),
        "de" => ("Almanca", "German"),
        "fr" => ("Fransızca", "French"),
        "pt" => ("Portekizce", "Portuguese"),
        "ar" => ("Arapça", "Arabic"),
        "ru" => ("Rusça", "Russian"),
        "it" => ("İtalyanca", "Italian"),
        "pl" => ("Lehçe", "Polish"),
        "nl" => ("Felemenkçe", "Dutch"),
        "az" => ("Azerbaycan dili", "Azerbaijani"),
        "ja" => ("Japonca", "Japanese"),
        "ko" => ("Korece", "Korean"),
        "zh" => ("Çince", "Chinese"),
        "sv" => ("İsveççe", "Swedish"),
        "no" | "nb" => ("Norveççe", "Norwegian"),
        "da" => ("Danca", "Danish"),
        "fi" => ("Fince", "Finnish"),
        "el" => ("Yunanca", "Greek"),
        "cs" => ("Çekçe", "Czech"),
        "ro" => ("Romence", "Romanian"),
        "hu" => ("Macarca", "Hungarian"),
        "uk" => ("Ukraynaca", "Ukrainian"),
        "hi" => ("Hintçe", "Hindi"),
        "id" => ("Endonezce", "Indonesian"),
        "th" => ("Tayca", "Thai"),
        "vi" => ("Vietnamca", "Vietnamese"),
        "he" => ("İbranice", "Hebrew"),
        "fa" => ("Farsça", "Persian"),
        "bg" => ("Bulgarca", "Bulgarian"),
        "sr" => ("Sırpça", "Serbian"),
        "hr" => ("Hırvatça", "Croatian"),
        "ka" => ("Gürcüce", "Georgian"),
        "ku" => ("Kürtçe", "Kurdish"),
        _ => return kod.to_string(),
    };
    match arayuz {
        Dil::Turkce => tr.to_string(),
        Dil::English => en.to_string(),
        // Diğer arayüz dillerinde yaygın diller kendi dillerinde; geri kalanı İngilizce
        d => match yaygin_dil_adi(d, kok) {
            Some(a) if d == Dil::Arapca => rtl::gorsel(a),
            Some(a) => a.to_string(),
            None => en.to_string(),
        },
    }
}

/// İngilizce dil adının ("Turkish", "english") kodu; ad değilse None
fn ingilizce_addan_kod(ad: &str) -> Option<&'static str> {
    const KODLAR: &[&str] = &[
        "tr", "en", "es", "de", "fr", "pt", "ar", "ru", "it", "pl", "nl", "az", "ja", "ko", "zh", "sv", "no", "da", "fi", "el", "cs", "ro", "hu", "uk", "hi", "id",
        "th", "vi", "he", "fa", "bg", "sr", "hr", "ka", "ku",
    ];
    if ad.len() <= 3 {
        return None;
    }
    KODLAR.iter().copied().find(|k| dil_adi(Dil::English, k).eq_ignore_ascii_case(ad.trim()))
}

/// Gözat filtresinde en sık görülen dillerin İspanyolca/Portekizce/Rusça/Arapça adları
fn yaygin_dil_adi(arayuz: Dil, kok: &str) -> Option<&'static str> {
    const KODLAR: [&str; 10] = ["tr", "en", "es", "de", "fr", "pt", "ar", "ru", "it", "pl"];
    let i = KODLAR.iter().position(|k| *k == kok)?;
    let tablo: [&str; 10] = match arayuz {
        Dil::Espanol => ["Turco", "Inglés", "Español", "Alemán", "Francés", "Portugués", "Árabe", "Ruso", "Italiano", "Polaco"],
        Dil::Portugues => ["Turco", "Inglês", "Espanhol", "Alemão", "Francês", "Português", "Árabe", "Russo", "Italiano", "Polonês"],
        Dil::Rusca => ["Турецкий", "Английский", "Испанский", "Немецкий", "Французский", "Португальский", "Арабский", "Русский", "Итальянский", "Польский"],
        Dil::Arapca => ["التركية", "الإنجليزية", "الإسبانية", "الألمانية", "الفرنسية", "البرتغالية", "العربية", "الروسية", "الإيطالية", "البولندية"],
        _ => return None,
    };
    Some(tablo[i])
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn tum_metinler_dolu() {
        for d in Dil::TUMU {
            for m in M::TUMU {
                assert!(!t(*d, *m).trim().is_empty(), "{d:?} dilinde {m:?} boş");
            }
        }
    }

    #[test]
    fn ingilizce_turkce_karakter_icermez() {
        for m in M::TUMU {
            let e = t(Dil::English, *m);
            assert!(!e.chars().any(|c| "çğıöşüÇĞİÖŞÜ".contains(c)), "İngilizce metinde Türkçe karakter: {m:?} = {e}");
        }
    }

    #[test]
    fn turkce_karakterler_korunuyor() {
        assert_eq!(t(Dil::Turkce, M::TamEkrandanCik), "Tam ekrandan çık (Esc)");
        assert!(t(Dil::Turkce, M::ResmiOlmayanBaslik).contains('î'));
        assert_eq!(t(Dil::English, M::Gozat), "Browse");
    }

    #[test]
    fn ingilizce_dil_adi_cevrilir() {
        assert_eq!(dil_adi(Dil::Turkce, "Turkish"), "Türkçe");
        assert_eq!(dil_adi(Dil::Turkce, "english"), "İngilizce");
        assert_eq!(dil_adi(Dil::Turkce, "tr"), "Türkçe");
        assert_eq!(dil_adi(Dil::Espanol, "Turkish"), "Turco");
        assert_eq!(dil_adi(Dil::Turkce, "Klingon"), "Klingon");
    }

    #[test]
    fn dil_adlari() {
        assert_eq!(dil_adi(Dil::Turkce, "tr"), "Türkçe");
        assert_eq!(dil_adi(Dil::English, "pt-BR"), "Portuguese");
        assert_eq!(dil_adi(Dil::English, "xx"), "xx");
    }
}
