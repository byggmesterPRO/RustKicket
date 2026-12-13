# Değişiklik Notları

RustKicket'teki önemli değişiklikler bu dosyada tutulur. Biçim [Keep a Changelog](https://keepachangelog.com/tr-TR/1.1.0/)
düzenine, sürüm numaraları [Anlamsal Sürümleme (SemVer)](https://semver.org/lang/tr/) kurallarına uyar. Her sürümün
bölümü, GitHub'daki sürüm (Release) notlarına olduğu gibi aktarılır.

Yeni değişiklik `## [Yayımlanmamış]` altına, uygun başlığa yazılır: **Eklenenler**, **Değişenler**, **Düzeltilenler**,
**Kaldırılanlar**, **Güvenlik**. Eski davranışı bozan bir değişikliğin satırı `**BOZUCU:**` ile başlar. Sürüm çıkarma:
[docs/GELISTIRME.md](docs/GELISTIRME.md#sürüm-çıkarma).

## [Yayımlanmamış]

## [0.1.0] — 2026-12-13

İlk sürüm: Gözat, yayın izleme, sohbet, Kick hesabıyla giriş, takip edilenler, 3 tema, 6 dil.

### Eklenenler

- Kurulum gerektirmeyen Windows paketi; GStreamer pakete dahil.
- Exe simgesi ve sürüm bilgisi.
- Günlük ve çökme kaydı: `%APPDATA%\RustKicket\gunlukler`.
- Güncelleme denetimi (Ayarlar → Hakkında → Güncellemeler): yeni sürüm GitHub'dan denetlenir, sürüm notları
  uygulamada gösterilir; paket indirilip doğrulandıktan sonra tek tıkla kurulur. Ayarlar ve oturum korunur.
  Otomatik denetim günde en çok bir kez yapılır ve kapatılabilir.
