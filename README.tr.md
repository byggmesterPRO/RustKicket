<div align="center">

# RustKicket

**Kick için hafif, hızlı ve gizliliğe saygılı Windows masaüstü istemcisi.**

[English](README.md) · **Türkçe** · [Español](README.es.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows)
![Dil](https://img.shields.io/badge/dil-Rust-B7410E?logo=rust)
![Lisans](https://img.shields.io/badge/lisans-MIT-green)
![Telemetri](https://img.shields.io/badge/telemetri-yok-brightgreen)

[Özellikler](#özellikler) · [Kurulum](#kurulum) · [Hesap seçenekleri](#hesap-seçenekleri-isteğe-bağlı) ·
[Gizlilik ve güvenlik](#gizlilik-ve-güvenlik) · [Derleme](#kaynaktan-derleme)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/vitrin-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/vitrin-acik.png">
  <img alt="RustKicket: Kick için hafif, hızlı ve gizliliğe saygılı masaüstü istemcisi. Hesap gerekmez, telemetri yok, tamamen Rust, açık kaynak." src="docs/gorseller/vitrin-koyu.png" width="100%">
</picture>

> [!NOTE]
> RustKicket bağımsız bir projedir; resmî bir Kick ürünü değildir ve Kick ile bağlantısı yoktur.

## Neden RustKicket?

- **Hesap gerekmez.** Yayınları açın ve izleyin; kayıt, giriş ya da ayar zorunlu değildir.
- **Hafif.** Tamamen Rust ile yazıldı; tarayıcı motoru ana uygulamada çalışmaz.
- **Reklamsız ve telemetrisiz.** Uygulama yalnızca Kick'in sunucularıyla (ve isteğe bağlı güncelleme denetimi için GitHub'la) konuşur. Bunu her test çalıştırması otomatik denetler.
- **Şifreniz uygulamaya girmez.** İsterseniz giriş, Kick'in kendi sayfasında, ayrı bir pencerede yapılır.

## Özellikler

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/ozellikler-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/ozellikler-acik.png">
  <img alt="Özellikler: gözat, izle, sohbet okuma, yerel favoriler, temalar ve altı dil hesap gerektirmez; sohbete yazma ve Kick takip listesi isteğe bağlı giriş ister." src="docs/gorseller/ozellikler-koyu.png" width="100%">
</picture>

| Alan | Neler var | Hesap gerekir mi? |
|---|---|---|
| **Gözat** | Canlı yayınlar ve kategoriler, kanal arama, dil filtresi, sıralama, kart üzerinde canlı önizleme | Hayır |
| **İzle** | Kalite seçimi, tiyatro modu, tam ekran, Kararlı / Düşük gecikme modu, yalnızca ses modu | Hayır |
| **Sohbet okuma** | Rozetler, emote'lar, sohbet kuralları; sohbet kapatılınca bağlantı tamamen kesilir | Hayır |
| **Yerel favoriler** | Kanalları yıldızla kaydedin; liste yalnızca bu bilgisayarda tutulur | Hayır |
| **Sohbete yazma** | Kick hesabınızla mesaj gönderme | Evet ([isteğe bağlı](#hesap-seçenekleri-isteğe-bağlı)) |
| **Kick takip listesi** | Kick'te takip ettiğiniz kanallar ve canlı durumları; Kick'in kendi düğmesiyle takip et / bırak | Evet ([isteğe bağlı](#hesap-seçenekleri-isteğe-bağlı)) |
| **Görünüm** | Üç tema (AMOLED Siyah, Siyah, Beyaz), %70–%130 arayüz boyutu | Hayır |
| **Diller** | English, Türkçe, Español, Português, Русский, العربية | Hayır |

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/temalar-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/temalar-acik.png">
  <img alt="Temalar ve diller: AMOLED Siyah, Siyah ve Beyaz tema, %70–%130 arayüz boyutu, altı dil." src="docs/gorseller/temalar-koyu.png" width="100%">
</picture>

## Kurulum

**Gereksinimler:** Windows 10 veya 11 (64 bit). Kick hesabıyla giriş için ayrıca Microsoft Edge WebView2 gerekir;
Windows 11'de hazır gelir.

1. [Releases](../../releases) sayfasından `RustKicket-<sürüm>-windows-x64.zip` dosyasını indirin.
2. Zip'i istediğiniz bir klasöre çıkarın.
3. `rustkicket.exe` dosyasını çalıştırın.

Kurulum sihirbazı yoktur. Video için gereken GStreamer bileşenleri paketin içindedir. Kaldırmak için klasörü
silmeniz yeterlidir. Kişisel verilerinizi de silmek isterseniz [Veriler nerede saklanır?](#veriler-nerede-saklanır)
bölümüne bakın.

## Hesap seçenekleri (isteğe bağlı)

RustKicket'in üç kullanım düzeyi vardır. Varsayılan düzey hesapsızdır; diğer ikisi tamamen isteğe bağlıdır ve
istediğiniz zaman açılıp kapatılabilir.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/hesap-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/hesap-acik.png">
  <img alt="Hesap seçenekleri: misafir (varsayılan), Kick hesabı (isteğe bağlı) ve kendi geliştirici uygulamanız (gelişmiş); ayrıca Kick girişinin ayrı pencerede nasıl yapıldığı." src="docs/gorseller/hesap-koyu.png" width="100%">
</picture>

### 1. Hesapsız kullanım (varsayılan)

Hiçbir şey yapmanız gerekmez. Gözat, arama, izleme, sohbet okuma, yerel favoriler ve tüm ayarlar hesap olmadan
çalışır. Bu düzeyde bilgisayarınızda hiçbir oturum bilgisi saklanmaz.

### 2. Kick hesabıyla giriş

**Ne kazandırır:** sohbete yazma, Kick'teki takip listeniz, Kick'te takip etme / takibi bırakma.

**Nasıl çalışır:**

- **Giriş Yap**'a bastığınızda Kick'in gerçek giriş sayfası ayrı bir pencerede açılır. Şifrenizi ve iki adımlı
  doğrulama kodunuzu doğrudan Kick'e yazarsınız.
- Giriş bitince bu pencere ve arkasında çalışan tarayıcı süreci tamamen kapanır.
- Uygulama yalnızca Kick'in verdiği oturum anahtarını alır. Anahtar Windows Kimlik Bilgisi Yöneticisi'nde şifreli
  olarak saklanır.
- **Çıkış Yap** dediğinizde oturum anahtarı, giriş penceresinin çerezleri ve takip listesinin yerel kopyası silinir.

### 3. Kendi geliştirici uygulamanız (gelişmiş)

Çoğu kullanıcı için gerekli değildir. Kick'te kendi geliştirici uygulamanızı oluşturduysanız, onun bilgilerini
girerek listeleri Kick'in resmî API'sinden alabilir ve resmî OAuth yoluyla giriş yapabilirsiniz.

1. Kick'te bir geliştirici uygulaması oluşturun ve yönlendirme adresi olarak şunu girin:
   `http://localhost:53682/callback`
2. RustKicket'te **Ayarlar → Hesap** sekmesindeki **Gelişmiş** bölümüne **Client ID** ve **Client Secret** değerlerini girin.

| Ayrıntı | Değer |
|---|---|
| Giriş yöntemi | OAuth 2.1 (Authorization Code + PKCE) |
| İstenen izinler | `user:read`, `chat:write` |
| Client Secret | Windows Kimlik Bilgisi Yöneticisi'nde; ayar dosyasına ve günlüklere yazılmaz |
| Erişim anahtarı | Yalnızca bellekte; yenileme anahtarı Kimlik Bilgisi Yöneticisi'nde |

Bu bilgileri **Ayarlar → Hesap** sekmesinden istediğiniz zaman silebilirsiniz; uygulama hesapsız kullanıma döner.

## Gizlilik ve güvenlik

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/gorseller/gizlilik-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/gorseller/gizlilik-acik.png">
  <img alt="Gizlilik ve güvenlik: RustKicket yalnızca Kick'in sunucularına bağlanır; analitik, reklam, hata raporlama ve izleme yoktur, gizlilik testleri bunu her çalıştırmada denetler." src="docs/gorseller/gizlilik-koyu.png" width="100%">
</picture>

- **Telemetri yok.** Analitik, hata raporlama, reklam ya da izleme kodu yoktur. `cargo test` her çalıştığında
  bağımlılıkları ve kaynak koddaki tüm ağ adreslerini denetler ([app/tests/gizlilik.rs](app/tests/gizlilik.rs)).
- **Tek muhatap Kick.** Uygulama yalnızca Kick'in sunucularına (video ve görsel sunucuları dahil) bağlanır. Tek istisna güncelleme denetimidir: GitHub'dan son sürümün numarasını ve notlarını alır, hakkınızda hiçbir şey göndermez, günde en çok bir kez çalışır ve Ayarlar → Hakkında'dan kapatılabilir.
- **Şifre alınmaz.** Giriş, Kick'in kendi sayfasında ve ayrı bir süreçte yapılır.
- **Gizli bilgiler korunur.** Oturum anahtarları ve Client Secret yalnızca Windows Kimlik Bilgisi Yöneticisi'nde
  saklanır; ayar dosyasına, günlüklere ve hata iletilerine yazılmaz.
- **Erişim korumalarına dokunulmaz.** Kick'in bot ve erişim korumaları (Cloudflare, Kasada) aşılmaya çalışılmaz.
  Korumalı işlemler, Kick'in kendi sayfasında yapılır.
- **Kaynak kodda gömülü anahtar yoktur.** Kendi geliştirici uygulamanızın bilgileri de yalnızca sizin bilgisayarınızda
  kalır.

Bir güvenlik açığı bulursanız lütfen herkese açık bir konu (issue) açmak yerine depo sahibine özel olarak bildirin.

### Veriler nerede saklanır?

| Konum | İçerik |
|---|---|
| `%APPDATA%\RustKicket` | Ayarlar ve yerel veritabanı (favoriler, takip listesinin yerel kopyası) |
| `%APPDATA%\RustKicket\gunlukler` | Günlükler (son 7 gün) ve `cokme.log` |
| `%LOCALAPPDATA%\RustKicket` | Resim önbelleği (en fazla 40 MB) |
| Windows Kimlik Bilgisi Yöneticisi | `RustKicket/…` adlı kayıtlar: oturum anahtarı, Client Secret (yalnızca kullanıldıysa) |

> [!TIP]
> Hata bildirirken günlük dosyasını ekleyebilirsiniz. Paylaşmadan önce göz atın: izlediğiniz kanalların adları
> günlükte yazılıdır.

### Gelişmiş yapılandırma

Kick'in web sitesindeki bazı iç adresler haber verilmeden değişebilir. Böyle bir durumda uygulamayı yeniden
derlemeden `%APPDATA%\RustKicket\uclar.json` dosyasıyla bu adresler güncellenebilir. Dosya isteğe bağlıdır;
yalnızca değişen alanlar yazılır, Kick dışındaki adresler yok sayılır:

```json
{ "mesaj_gonder": "/api/v3/messages/send/{oda}" }
```

## Kaynaktan derleme

**Gerekenler:** Rust (MSVC), Visual Studio Build Tools (C++) ve GStreamer geliştirme dosyaları.
Eksik olanları şu betik kurar:

```powershell
.\araclar\gelistirme-ortami-kur.ps1
```

| Komut | Ne yapar |
|---|---|
| `cargo run` | Geliştirme sürümünü çalıştırır |
| `cargo test` | Birim testleri ve gizlilik denetimi |
| `cargo build --release` | `target\release\rustkicket.exe` |
| `cargo build --release --no-default-features` | Videosuz sürüm (GStreamer gerekmez) |
| `.\araclar\derle.ps1 -Test -Paket` | Test + derleme + dağıtım paketi (`dagitim\*.zip`) |

Ayrıntılar: [docs/GELISTIRME.md](docs/GELISTIRME.md) · Kod yapısı: [docs/MIMARI.md](docs/MIMARI.md) ·
Katkı: [CONTRIBUTING.md](CONTRIBUTING.md) · Değişiklikler: [CHANGELOG.md](CHANGELOG.md)

### Proje yapısı

```
app/        Ana uygulama (src: kaynak, tests: testler, assets: yazı tipleri ve simge)
giris/      Giriş penceresi yardımcısı (ayrı program; yalnızca giriş sırasında çalışır)
araclar/    Derleme, paketleme ve ölçüm betikleri
docs/       Belgeler ve test sonuçları
```

## Lisans

Kaynak kod [MIT](LICENSE) lisanslıdır. Birlikte dağıtılan bileşenler (GStreamer, FFmpeg, yazı tipleri ve diğerleri)
kendi lisanslarına tabidir: [docs/UCUNCU-TARAF-LISANSLAR.md](docs/UCUNCU-TARAF-LISANSLAR.md).
