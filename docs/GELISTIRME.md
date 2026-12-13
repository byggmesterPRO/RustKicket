# Geliştirme

## Ortam

```powershell
.\araclar\gelistirme-ortami-kur.ps1
```

Visual Studio Build Tools (C++), Rust (stable-msvc) ve GStreamer geliştirme dosyalarını winget ile kurar; kurulu olanı
atlar. GStreamer'ın `bin` klasörünü kullanıcı PATH'ine ekler (kaynak koddan çalıştırmak için gerekir).

## Komutlar

| Komut | Ne yapar |
|---|---|
| `cargo run` | Geliştirme sürümü; günlük konsolda da görünür |
| `cargo test` | Birim testleri ve gizlilik denetimi |
| `cargo build --release` | Optimize, konsolsuz `target\release\rustkicket.exe` |
| `cargo build --release --no-default-features` | Videosuz (GStreamer gerekmez) |
| `.\araclar\derle.ps1 -Test -Paket` | Test + derleme + `dagitim\RustKicket-<sürüm>-windows-x64.zip` |
| `.\araclar\derle.ps1 -Paket -Kur` | `uygulama\` klasörünü günceller, kısayolları oluşturur |
| `.\araclar\performans-olc.ps1 -Exe <exe>` | Bellek/işlemci ölçümü |

Derleyici çıktıları `raporlar\derleme\`, ölçümler `raporlar\olcumler\` klasörüne yazılır.

## Son kullanıcı paketi

`derle.ps1 -Paket` yalnızca gerekenleri toplar: iki exe, kullanılan GStreamer eklentileri, bunların bağımlı DLL'leri
(`dumpbin` ile bulunur), VC++ çalışma zamanı ve lisanslar. Koda yeni bir GStreamer öğesi eklenirse betikteki
`$Eklentiler` listesine de eklenmelidir.

## Sürüm çıkarma

1. Kök `Cargo.toml` içindeki `version` ve `CHANGELOG.md` güncellenir.
2. `.\araclar\derle.ps1 -Test -Paket` çalıştırılır.
3. Zip, GitHub Releases'e yüklenir.

## Test kancaları

Yalnızca geliştirme içindir; ortam değişkeniyle açılır.

| Değişken | Etki |
|---|---|
| `RUSTKICKET_TEST_PERF=1` | 10 sn'de bir kare hızı günlüğü; oynatıcı sessiz |
| `RUSTKICKET_TEST_KANAL=<ad>` ya da `ilk` | Açılışta kanalı açar |
| `RUSTKICKET_TEST_AYAR=gorunum` | Ayarları o sekmede açar |
| `RUSTKICKET_TEST_CPU_DONUSTUR=1` | Görüntü dönüşümünü işlemcide yapar |
| `RUSTKICKET_TEST_COKME=panik` ya da `yerel` | Çökme kaydını denemek için bilerek çöker |
