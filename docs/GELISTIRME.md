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

Sürüm numaraları [SemVer](https://semver.org/lang/tr/) kurallarına uyar: `BÜYÜK.KÜÇÜK.YAMA`. Tek kaynak kök
`Cargo.toml` → `[workspace.package] version`; uygulama bunu `env!("CARGO_PKG_VERSION")` ile okur.

**Her değişiklikte:** kullanıcının fark edeceği her değişiklik aynı commit'te `CHANGELOG.md` → `## [Unreleased]`
altına, sade bir **İngilizce** cümleyle yazılır (Added / Changed / Fixed / Removed / Security). Eski davranışı bozan
satır `**BREAKING:**` ile başlar. Sürümü elle değiştirmeyin; betik değiştirir.

**Sürüm çıkarırken:**

```powershell
.\araclar\surum.ps1 -Kuru      # ne olacağını gösterir
.\araclar\surum.ps1 -Gonder    # sürümü yükseltir, commit + vX.Y.Z etiketi, GitHub'a gönderir
```

| CHANGELOG'daki madde | Otomatik düzey |
|---|---|
| `**BREAKING:**` | BÜYÜK (1.0.0 öncesinde KÜÇÜK) |
| Added, Changed, Removed | KÜÇÜK |
| Yalnızca Fixed, Security | YAMA |

Düzey `-Tur yama|kucuk|buyuk`, sürüm `-Surum 1.0.0-rc.1` ile elle verilebilir. Hiç etiket yokken ilk sürüm
`Cargo.toml`'daki sürümdür. Betik `main` dışında ve commit edilmemiş değişiklik varken çalışmaz.

**GitHub tarafı (`.github/workflows/surum.yml`):** `vX.Y.Z` etiketi gelince etiket ile `Cargo.toml` sürümünün aynı
olduğunu denetler, sabit sürümlü GStreamer'ı (özeti doğrulanarak) ve gerekirse Inno Setup'ı kurar,
`derle.ps1 -Test -Paket -Kurulum` çalıştırır ve GitHub Release'i oluşturur: başlık `RustKicket X.Y.Z`, notlar
`CHANGELOG.md`'deki o sürümün bölümü, ekler `RustKicket-X.Y.Z-setup.exe` ve `RustKicket-X.Y.Z-windows-x64.zip`.
Ayrı `.sha256` dosyası yüklenmez: özetler notlarda yazar, güncelleyici GitHub'ın her dosya için verdiği özeti
(`digest`) kullanır. Tireli sürümler (`-rc.1`) ön sürüm olarak yayımlanır; uygulama
bunları önermez. İlerleme: GitHub → Actions → Sürüm.

**Yayımlanmış sürüme düzeltme eklemek** (önerilmez; o sürümü indirmiş olanlar yenisini almaz, yeni yama sürümü
tercih edilir): değişiklik `CHANGELOG.md`'de o sürümün bölümüne yazılıp commit edilir, `git tag -f vX.Y.Z`,
`git push origin main` ve `git push --force origin vX.Y.Z`. İş akışı Release'in zaten var olduğunu görür ve
dosyalarla notları yerinde değiştirir.

## Güncelleme denetimi

`app/src/guncelleme.rs`. Uygulama açıldıktan ~8 sn sonra, günde en çok bir kez (Ayarlar → Hakkında'dan kapatılabilir)
`api.github.com/repos/nightbluees/RustKicket/releases/latest` sorulur; etiket SemVer'e göre çalışan sürümle
karşılaştırılır. Yeni sürüm varsa sağ altta kart çıkar; Hakkında'da notlar, "İndir ve kur", sürüm sayfası ve "Bu
sürümü atla" vardır.

Kurulum: paket `%LOCALAPPDATA%\RustKicket\guncelleme`'ye iner, GitHub'ın SHA-256 özetiyle doğrulanır (özet yoksa
kurulmaz) ve `tar.exe` ile açılır. "Yeniden başlat" uygulamayı temiz kapatır; yeni sürümün exe'si
`--guncelleme-uygula <pid> <klasör>` ile eski süreci bekler, dosyaları değiştirir (hata olursa geri alır) ve uygulamayı
yeniden açar. Bu bağımsız değişkenler eski sürümlerce çağrıldığı için **değiştirilmez**. Kendini güncelleme yalnızca
paketten kurulmuş ve yazılabilir klasörde çalışır; `cargo run` ile açılan sürüm yalnızca sürüm sayfasını önerir.

Denetim GitHub'a oturumsuz sorar: depo **herkese açık değilse** GitHub 404 döner ve uygulama "güncel" der (hata
göstermez). Uygulama içi güncellemenin çalışması için depo ve Release'ler herkese açık olmalıdır.

## Test kancaları

Yalnızca geliştirme içindir; ortam değişkeniyle açılır.

| Değişken | Etki |
|---|---|
| `RUSTKICKET_TEST_PERF=1` | 10 sn'de bir kare hızı günlüğü; oynatıcı sessiz |
| `RUSTKICKET_TEST_KANAL=<ad>` ya da `ilk` | Açılışta kanalı açar |
| `RUSTKICKET_TEST_AYAR=gorunum` | Ayarları o sekmede açar |
| `RUSTKICKET_TEST_CPU_DONUSTUR=1` | Görüntü dönüşümünü işlemcide yapar |
| `RUSTKICKET_TEST_COKME=panik` ya da `yerel` | Çökme kaydını denemek için bilerek çöker |
