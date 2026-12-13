# RustKicket

Kick için tamamen Rust ile yazılmış, hafif, **reklamsız** ve **telemetrisiz** Windows masaüstü istemcisi.

> RustKicket resmî bir Kick ürünü değildir; Kick ile bağlantısı yoktur.

## Özellikler

- **Gözat:** canlı yayınlar ve kategoriler, dil filtresi, sıralama, kartın üstünde canlı önizleme. Hesap gerekmez.
- **İzle:** kalite seçimi, tiyatro modu, tam ekran, düşük gecikme seçeneği, yalnızca ses modu.
- **Sohbet:** rozetler, emoteler, sohbet kuralları; giriş yapınca mesaj gönderme. Kapatılınca bağlantı tamamen kesilir.
- **Takip edilenler:** Kick hesabıyla girişte takip listesi ve canlı durumları.
- **Görünüm:** üç tema (AMOLED Siyah, Siyah, Beyaz), %70–%130 arayüz boyutu.
- **Diller:** English, Türkçe, Español, Português, Русский, العربية.

## Kullanım

Windows 10/11 (64 bit) gerekir. Kurulum yoktur:

1. `RustKicket-<sürüm>-windows-x64.zip` dosyasını bir klasöre çıkarın.
2. `rustkicket.exe` dosyasına çift tıklayın.

Video için gereken GStreamer dosyaları paketin içindedir. Kick hesabıyla giriş için Microsoft Edge WebView2
gerekir (Windows 11'de hazır gelir).

## Gizlilik

- Telemetri, analitik, reklam veya izleme kodu yoktur; `cargo test` bunu her seferinde denetler
  ([app/tests/gizlilik.rs](app/tests/gizlilik.rs)).
- Uygulama yalnızca Kick'in sunucularıyla (görsel ve video sunucuları dahil) konuşur.
- Şifre uygulamaya girilmez: giriş, Kick'in kendi sayfasında ayrı bir pencerede yapılır. Oturum anahtarı
  Windows Kimlik Bilgisi Yöneticisi'nde saklanır; ayar dosyasına ve günlüklere yazılmaz.

| Konum | İçerik |
|---|---|
| `%APPDATA%\RustKicket` | ayarlar ve yerel veritabanı |
| `%APPDATA%\RustKicket\gunlukler` | günlükler (son 7 gün) ve `cokme.log` |
| `%LOCALAPPDATA%\RustKicket` | resim önbelleği (en çok 40 MB) |

## Derleme

Rust (MSVC), Visual Studio Build Tools (C++) ve GStreamer geliştirme dosyaları gerekir;
`araclar\gelistirme-ortami-kur.ps1` eksik olanları kurar.

```powershell
cargo build --release              # target\release\rustkicket.exe
cargo test                         # testler
.\araclar\derle.ps1 -Test -Paket   # son kullanıcı paketi: dagitim\*.zip
```

Ayrıntılar: [docs/GELISTIRME.md](docs/GELISTIRME.md) · Kod yapısı: [docs/MIMARI.md](docs/MIMARI.md) ·
Değişiklikler: [CHANGELOG.md](CHANGELOG.md)

## Klasörler

```
app/        ana uygulama (kaynak: src, testler: tests, yazı tipleri ve simge: assets)
giris/      giriş penceresi yardımcısı (ayrı program, yalnızca giriş sırasında çalışır)
araclar/    derleme, paketleme ve ölçüm betikleri
docs/       belgeler ve test sonuçları
```

`target/` (derleme), `dagitim/` (paket), `uygulama/` (bu bilgisayarda çalışan sürüm) ve `raporlar/` (derleme günlükleri, ölçümler) kendiliğinden oluşur ve
depoya eklenmez.

## Lisans

Kaynak kod: [MIT](LICENSE). Birlikte dağıtılan bileşenler (GStreamer, FFmpeg, yazı tipleri…) kendi lisanslarına
tabidir: [docs/UCUNCU-TARAF-LISANSLAR.md](docs/UCUNCU-TARAF-LISANSLAR.md).
