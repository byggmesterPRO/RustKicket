# Mimari

RustKicket iki programdan oluşan bir Cargo çalışma alanıdır:

- **`app/` → `rustkicket.exe`**: arayüz (egui/eframe), ağ, sohbet ve video. Gömülü tarayıcı içermez.
- **`login-helper/` → `rustkicket-giris.exe`**: Kick'in giriş sayfasını gömülü tarayıcıda (WebView2) açan yardımcı. Ana uygulama
  onu yalnızca gerektiğinde ayrı süreç olarak başlatır; iş bitince tamamen kapanır, tarayıcı süreci arkada kalmaz.
  Pakette `lib\rustkicket-giris.exe` olarak durur (ana klasörde kullanıcının açacağı tek exe görünsün); tarayıcı verisi
  `%LOCALAPPDATA%\RustKicket\giris-penceresi` klasöründedir (`RUSTKICKET_WEBVIEW_VERI` ile verilir).

```
app/src/
  main.rs, app.rs      giriş noktası, uygulama durumu, sayfa akışı
  arkaplan.rs          ağ/sohbet/resim işçisi (tokio; arayüzden ayrı iş parçacığı)
  config.rs            ayarlar (%APPDATA%\RustKicket\ayarlar.json), veri klasörü
  guncelleme.rs        GitHub Releases ile güncelleme denetimi, doğrulanmış indirme ve kurulum
  logging.rs           günlük dosyası ve çökme kaydı
  onbellek.rs          disk resim önbelleği
  onizleme.rs          Gözat kartı canlı önizlemesi
  yardimci.rs          giriş yardımcısını çalıştırma
  yerel_favori.rs      girişsiz yerel favoriler (%APPDATA%\RustKicket\yerel_favoriler.json, atomik yazma)
  database/            yerel SQLite (takip listesi kopyası)
  kick/                Kick bağlantıları
    resmi.rs, oauth.rs   resmî API ve OAuth 2.1 + PKCE
    resmi_olmayan.rs, anonim.rs, web_oturum.rs   herkese açık ve hesapla çalışan resmî olmayan uçlar
    sohbet.rs, izleyici.rs   canlı sohbet ve izleyici sayısı (Centrifugo)
    uclar.rs             resmî olmayan tüm adresler tek yerde
    kimlik.rs            Windows Kimlik Bilgisi Yöneticisi
  video/               GStreamer playbin3 → appsink → egui dokusu; vekil.rs yerel HLS liste aracısı
  ui/                  arayüz parçaları
  localization/        6 dil (eksik çeviri derleme hatasıdır)
app/tests/gizlilik.rs  telemetri ve izinsiz sunucu denetimi
```

## Günlükler

`%APPDATA%\RustKicket\gunlukler\`

- `rustkicket.YYYY-MM-DD.log`: günlük kayıt; son 7 dosya tutulur. Giriş yardımcısının hataları da buraya yazılır.
- `cokme.log`: panik ve yerel çökmeler anında yazılır; temiz kapanmayan oturum sonraki açılışta günlüğe düşer.

Geliştirme derlemesinde (`cargo run`) aynı kayıtlar konsolda da görünür. Son kullanıcı sürümünde konsol açılmaz.

## Kick uç noktaları değişirse

Resmî olmayan adresler yeniden derlemeden `%APPDATA%\RustKicket\uclar.json` ile değiştirilebilir (yalnızca değişen
alanlar yazılır). Alanlar: `app/src/kick/uclar.rs`.

```json
{ "mesaj_gonder": "/api/v3/messages/send/{oda}" }
```

Kick bir bağlantıyı engellerse RustKicket bunu aşmaya çalışmaz; ilgili özellik devre dışı kalır.
