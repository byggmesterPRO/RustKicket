# Üçüncü taraf lisansları

Lisans metinleri son kullanıcı paketinde `lisanslar\` klasöründedir.

| Bileşen | Lisans | Kullanım |
|---|---|---|
| [GStreamer](https://gstreamer.freedesktop.org) 1.28 ve eklentileri | LGPL-2.1+ / LGPL-2.0+ | Değiştirilmemiş DLL'ler, dinamik bağlı |
| [FFmpeg](https://ffmpeg.org) (gst-libav) | LGPL-2.1+ | Değiştirilmemiş DLL'ler, dinamik bağlı |
| GLib, glib-networking, libsoup, libintl | LGPL-2.1+ / LGPL-2.0+ | Değiştirilmemiş DLL'ler, dinamik bağlı |
| OpenSSL | Apache-2.0 | DLL |
| libxml2, libffi, nghttp2, libpsl | MIT | DLL |
| PCRE2, Orc | BSD | DLL |
| zlib, bzip2 | zlib / bzip2 | DLL |
| SQLite | Kamu malı | DLL ve gömülü |
| Microsoft Visual C++ çalışma zamanı | Microsoft yeniden dağıtım koşulları | DLL |
| [Inter](https://rsms.me/inter) | SIL OFL 1.1 | Gömülü yazı tipi |
| [DejaVu Sans](https://dejavu-fonts.github.io) | DejaVu / Bitstream Vera | Gömülü yazı tipi |

LGPL kapsamındaki DLL'ler paketteki dosyaların yerine uyumlu sürümleri konarak değiştirilebilir. GStreamer ve birlikte
gelen kitaplıkların kaynak kodu: <https://gstreamer.freedesktop.org/src/>.

Rust bağımlılıkları izin verici lisanslıdır (MIT, Apache-2.0, BSD, ISC, Zlib vb.); liste: `cargo tree --format "{p} {l}"`.
