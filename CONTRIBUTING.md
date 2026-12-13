# Katkıda bulunma

1. Ortamı kurun: [docs/GELISTIRME.md](docs/GELISTIRME.md).
2. Değişiklikten sonra `cargo test` çalıştırın; tüm testler geçmeli.
3. Kullanıcının fark edeceği her değişikliği `CHANGELOG.md` → `## [Yayımlanmamış]` altına sade bir cümleyle yazın.
   Sürüm numarasını değiştirmeyin; sürüm çıkarılırken `araclar/surum.ps1` değiştirir.
4. Pull request'te neyi neden değiştirdiğinizi kısaca yazın.

İlkeler:

- Telemetri, analitik, reklam ve izleme kodu eklenmez. Yeni bir sunucuya istek `app/tests/gizlilik.rs` listesine
  gerekçesiyle eklenir.
- Şifre, token ve kullanıcı mesajı günlüğe yazılmaz.
- Cloudflare veya benzeri erişim denetimlerini aşan kod kabul edilmez.
- Yeni arayüz metni 6 dilde de eklenir (eksik çeviri derleme hatasıdır).

Hata bildirirken `%APPDATA%\RustKicket\gunlukler` klasöründeki ilgili günlüğü ekleyebilirsiniz; paylaşmadan önce göz
atın: izlediğiniz kanalların adları yazılıdır.
