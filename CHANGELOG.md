# Değişiklik Notları

RustKicket'teki önemli değişiklikler bu dosyada tutulur. Biçim [Keep a Changelog](https://keepachangelog.com/tr-TR/1.1.0/)
düzenine, sürüm numaraları [Anlamsal Sürümleme (SemVer)](https://semver.org/lang/tr/) kurallarına uyar. Her sürümün
bölümü, GitHub'daki sürüm (Release) notlarına olduğu gibi aktarılır.

Yeni değişiklik `## [Yayımlanmamış]` altına, uygun başlığa yazılır: **Eklenenler**, **Değişenler**, **Düzeltilenler**,
**Kaldırılanlar**, **Güvenlik**. Eski davranışı bozan bir değişikliğin satırı `**BOZUCU:**` ile başlar. Sürüm çıkarma:
[docs/GELISTIRME.md](docs/GELISTIRME.md#sürüm-çıkarma).

## [Yayımlanmamış]

## [0.2.2] — 2026-12-13

### Düzeltilenler

- İnternetten yeni indirilen pakette ilk açılışta yayın seçilince pencere donuyordu: Windows yeni video dosyalarını
  tararken video bileşeninin hazırlanması bir dakika kadar sürebiliyor, arayüz de bu sırada bekliyordu. Artık pencere
  donmaz; "Video bileşeni hazırlanıyor…" yazar ve yayın hazır olunca kendiliğinden başlar.

## [0.2.1] — 2026-12-13

### Düzeltilenler

- Güncelleme denetimi GitHub'ın saatlik istek sınırına takılınca ("Sunucu 403") artık durmuyor: son sürüm GitHub'daki
  sürüm sayfasından öğrenilip paket yine SHA-256 ile doğrulanarak kurulur. Bu yolda sürüm notları gösterilmez.

## [0.2.0] — 2026-12-13

### Değişenler

- **BOZUCU:** Uygulama klasörü sadeleşti: giriş penceresinin programı `lib` klasörüne taşındı, ana klasörde açılacak
  tek exe `rustkicket.exe`. 0.1.0 bu yeni düzeni tanımadığı için 0.1.0'dan bu sürüme uygulama içinden güncellenemez;
  bir kez GitHub'daki Sürümler sayfasından indirip kurmak gerekir. Sonraki güncellemeler yine uygulama içinden yapılır.
- Giriş penceresinin tarayıcı verisi uygulama klasörü yerine `%LOCALAPPDATA%\RustKicket\giris-penceresi` klasöründe
  tutulur; eski veri ilk açılışta oraya taşınır, Kick oturumu korunur.

## [0.1.0] — 2026-12-13

İlk sürüm: Gözat, yayın izleme, sohbet, Kick hesabıyla giriş, takip edilenler, 3 tema, 6 dil.

### Eklenenler

- Kurulum gerektirmeyen Windows paketi; GStreamer pakete dahil.
- Exe simgesi ve sürüm bilgisi.
- Günlük ve çökme kaydı: `%APPDATA%\RustKicket\gunlukler`.
- Güncelleme denetimi (Ayarlar → Hakkında → Güncellemeler): yeni sürüm GitHub'dan denetlenir, sürüm notları
  uygulamada gösterilir; paket indirilip doğrulandıktan sonra tek tıkla kurulur. Ayarlar ve oturum korunur.
  Otomatik denetim günde en çok bir kez yapılır ve kapatılabilir.
