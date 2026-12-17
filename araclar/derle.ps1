# RustKicket — derleme, son kullanıcı paketi ve kurulum. (Uygulamayı AÇMAK için gerekmez; exe doğrudan çalışır.)
#
#   .\araclar\derle.ps1                 yalnızca derler (cargo build --release)
#   .\araclar\derle.ps1 -Test           önce testleri çalıştırır
#   .\araclar\derle.ps1 -Paket          dagitim\RustKicket-<sürüm>-windows-x64.zip dosyasını oluşturur
#   .\araclar\derle.ps1 -Paket -Kur     uygulama\ klasörünü günceller; masaüstü kısayolu oradan açar
#   .\araclar\derle.ps1 -Kurulum        zip'e ek olarak dagitim\RustKicket-<sürüm>-setup.exe kurulum sihirbazını
#                                       oluşturur (Inno Setup 6 gerekir; tanım: araclar\kurulum.iss)
#
# Derleyici çıktısı hem ekrana hem raporlar\derleme\ klasörüne yazılır.
# Her çalışmada birikenler temizlenir: 3 GB'ı geçen target\debug, 12 GB'ı geçen target\release (derlemeden önce),
# dagitim\ içindeki eski sürüm dosyaları ve eski paket klasörleri.
param(
    [switch] $Test,
    [switch] $Paket,
    [switch] $Kur,
    [switch] $Kurulum
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch {}
$Kok = Split-Path -Parent $PSScriptRoot
$Raporlar = Join-Path $Kok 'raporlar\derleme'
New-Item -ItemType Directory -Force $Raporlar | Out-Null
$Zaman = Get-Date -Format 'yyyy-MM-dd_HH-mm-ss'
if ($Kur -or $Kurulum) { $Paket = $true }

# ---- Araçlar
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue) -and (Test-Path $cargoBin)) { $env:Path = "$cargoBin;$env:Path" }
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Rust bulunamadı. Önce araclar\gelistirme-ortami-kur.ps1 betiğini çalıştırın.' }

$Gst = @($env:GSTREAMER_1_0_ROOT_MSVC_X86_64, "$env:LOCALAPPDATA\Programs\gstreamer\1.0\msvc_x86_64", "$env:ProgramFiles\gstreamer\1.0\msvc_x86_64", 'C:\gstreamer\1.0\msvc_x86_64') |
    Where-Object { $_ -and (Test-Path (Join-Path $_ 'lib\pkgconfig\gstreamer-1.0.pc')) } | Select-Object -First 1
if (-not $Gst) { throw 'GStreamer geliştirme dosyaları bulunamadı. Önce araclar\gelistirme-ortami-kur.ps1 betiğini çalıştırın.' }
$env:Path = "$Gst\bin;$env:Path"
$env:PKG_CONFIG = "$Gst\bin\pkg-config.exe"
$env:PKG_CONFIG_PATH = "$Gst\lib\pkgconfig"
$env:CARGO_TERM_COLOR = 'never'
# Derleyen kişinin kullanıcı adı/klasör yolları exe'nin içine yazılmasın (dağıtılan dosyada gizlilik)
$cargoEvi = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$env:USERPROFILE=.", "--remap-path-prefix=$cargoEvi=cargo", "--remap-path-prefix=$Kok=rustkicket") -join [char]0x1f

# Cargo'yu çalıştır: çıktı ekrana ve günlük dosyasına. (cmd: PowerShell 5.1 stderr satırlarını hata saymasın)
function Invoke-Cargo([string] $ad, [string] $komut) {
    $log = Join-Path $Raporlar "$Zaman-$ad.log"
    Write-Host "> cargo $komut" -ForegroundColor Cyan
    cmd /c "cargo $komut 2>&1" | ForEach-Object { Write-Host $_; Add-Content -Path $log -Value $_ -Encoding UTF8 }
    if ($LASTEXITCODE -ne 0) { throw "cargo $ad başarısız (kod $LASTEXITCODE). Ayrıntı: $log" }
}

function Get-KlasorGB([string] $yol) {
    if (-not (Test-Path $yol)) { return 0 }
    [math]::Round(((Get-ChildItem $yol -Recurse -Force -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum) / 1GB, 1)
}
# target\release bu derlemenin önbelleği: eski bağımlılık sürümleri birikip 12 GB'ı geçtiyse derlemeden ÖNCE silinir
# (bu derleme baştan yapılır, birkaç dakika daha uzun sürer)
$releaseGB = Get-KlasorGB (Join-Path $Kok 'target\release')
if ($releaseGB -gt 12) {
    Write-Host "Temizlik: target\release silindi ($releaseGB GB); derleme baştan yapılacak" -ForegroundColor DarkGray
    Remove-Item -Recurse -Force (Join-Path $Kok 'target\release') -ErrorAction SilentlyContinue
}

Push-Location $Kok
try {
    if ($Test) { Invoke-Cargo 'test' 'test --release --locked' }
    Invoke-Cargo 'derleme' 'build --release --locked'
} finally { Pop-Location }
# En yeni 10 derleme günlüğü kalsın
Get-ChildItem $Raporlar -Filter *.log | Sort-Object LastWriteTime -Descending | Select-Object -Skip 10 | Remove-Item -Force

# ---- Birikmiş derleme dosyalarını temizle (cargo eskileri kendisi silmez; target\ onlarca GB'a çıkabiliyor)
# target\debug: yalnızca elle çalıştırılan "cargo test" (hata ayıklama derlemesi) kullanır; 3 GB'ı geçince silinir
# (bir sonraki "cargo test" onu birkaç dakikada yeniden oluşturur)
$debugGB = Get-KlasorGB (Join-Path $Kok 'target\debug')
if ($debugGB -gt 3) {
    Remove-Item -Recurse -Force (Join-Path $Kok 'target\debug') -ErrorAction SilentlyContinue
    Write-Host "Temizlik: target\debug silindi ($debugGB GB)" -ForegroundColor DarkGray
}

$Cikti = Join-Path $Kok 'target\release'
Write-Host "Hazır: $Cikti\rustkicket.exe" -ForegroundColor Green
if (-not $Paket) { return }

# ---- Son kullanıcı paketi: exe'ler + yalnızca gereken GStreamer dosyaları + lisanslar
$Surum = [regex]::Match((Get-Content (Join-Path $Kok 'Cargo.toml') -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
$Ad = "RustKicket-$Surum-windows-x64"
$Dagitim = Join-Path $Kok 'dagitim'
$Hedef = Join-Path $Kok "target\paket\$Ad"
New-Item -ItemType Directory -Force $Dagitim | Out-Null
# Eski sürümlerin zip/setup dosyaları ve paket klasörleri silinir (yayımlanmış olanlar GitHub Releases'ta duruyor)
Get-ChildItem $Dagitim -File -Filter 'RustKicket-*' | Where-Object { $_.Name -notlike "RustKicket-$Surum-*" } | ForEach-Object {
    Remove-Item -Force $_.FullName
    Write-Host "Temizlik: dagitim\$($_.Name) silindi" -ForegroundColor DarkGray
}
if (Test-Path (Join-Path $Kok 'target\paket')) {
    Get-ChildItem (Join-Path $Kok 'target\paket') -Directory -Filter 'RustKicket-*' | Where-Object { $_.Name -ne $Ad } | Remove-Item -Recurse -Force
}
if (Test-Path $Hedef) { Remove-Item -Recurse -Force $Hedef }
New-Item -ItemType Directory -Force "$Hedef\lib\gstreamer-1.0", "$Hedef\lib\gio\modules", "$Hedef\lisanslar" | Out-Null

# Giriş yardımcısı lib\ içinde: ana klasörde kullanıcının açacağı tek exe görünsün
Copy-Item "$Cikti\rustkicket.exe" $Hedef
Copy-Item "$Cikti\rustkicket-giris.exe" "$Hedef\lib"
foreach ($e in 'rustkicket.exe', 'lib\rustkicket-giris.exe') {
    $icerik = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes("$Hedef\$e"))
    if ($icerik.IndexOf($env:USERPROFILE, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "$e içinde kullanıcı klasörü yolu kaldı; dağıtılmamalı." }
}
Copy-Item (Join-Path $Kok 'LICENSE') "$Hedef\lisanslar\RustKicket.txt"
Copy-Item (Join-Path $Kok 'docs\UCUNCU-TARAF-LISANSLAR.md') "$Hedef\lisanslar"
Copy-Item (Join-Path $Kok 'docs\paket-beni-oku.txt') "$Hedef\BENI-OKU.txt"
Copy-Item (Join-Path $Kok 'app\assets\fonts\LICENSE-*.txt') "$Hedef\lisanslar"

# Uygulamanın kullandığı eklentiler (app/src/video/mod.rs) ve yedekleri
$Eklentiler = 'coreelements', 'app', 'playback', 'typefindfunctions', 'adaptivedemux2', 'soup', 'mpegtsdemux', 'isomp4', 'id3demux',
    'videoparsersbad', 'audioparsers', 'libav', 'd3d12', 'd3d11', 'videoconvertscale', 'videofilter', 'audioconvert', 'audioresample', 'volume',
    'directsound', 'wasapi2', 'autodetect'
foreach ($e in $Eklentiler) { Copy-Item "$Gst\lib\gstreamer-1.0\gst$e.dll" "$Hedef\lib\gstreamer-1.0" }
Copy-Item "$Gst\lib\gio\modules\gioopenssl.dll" "$Hedef\lib\gio\modules"

# Bağımlı DLL'ler: dumpbin ile kapanış hesaplanır
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$vs = & $vswhere -products * -latest -property installationPath
$dumpbin = (Get-ChildItem "$vs\VC\Tools\MSVC\*\bin\Hostx64\x64\dumpbin.exe" | Select-Object -Last 1).FullName
# VC++ çalışma zamanı uygulamanın yanına konur (kullanıcıdan ayrıca kurması istenmez)
$crt = (Get-ChildItem "$vs\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT" -Directory | Select-Object -Last 1).FullName
$kuyruk = New-Object System.Collections.Generic.Queue[string]
Get-ChildItem $Hedef -Recurse -Include *.exe, *.dll | ForEach-Object { $kuyruk.Enqueue($_.FullName) }
$gorulen = @{}
$eksik = @()
while ($kuyruk.Count) {
    $dosya = $kuyruk.Dequeue()
    foreach ($satir in (& $dumpbin /nologo /dependents $dosya)) {
        if ($satir -notmatch '^\s+(\S+\.dll)\s*$') { continue }
        $dll = $Matches[1].ToLowerInvariant()
        if ($gorulen[$dll]) { continue }
        $gorulen[$dll] = $true
        $kaynak = @("$Gst\bin\$dll", "$crt\$dll") | Where-Object { Test-Path $_ } | Select-Object -First 1
        if ($kaynak) {
            Copy-Item $kaynak $Hedef
            $kuyruk.Enqueue($kaynak)
        } elseif ($dll -match '^(vcruntime|msvcp|concrt|vcomp)') {
            $eksik += "$dll <- $(Split-Path $dosya -Leaf)"
        } elseif ($dll -notmatch '^(api|ext)-ms-' -and -not (Test-Path "$env:windir\System32\$dll")) {
            $eksik += "$dll <- $(Split-Path $dosya -Leaf)"
        }
    }
}
if ($eksik) { throw "Pakete konamayan bağımlılık: $($eksik -join ', ')" }
# lib\ içindeki giriş yardımcısı kitaplıklarını (VC++ çalışma zamanı) kendi klasöründe arar: kökteki kopyaları yanına
foreach ($satir in (& $dumpbin /nologo /dependents "$Hedef\lib\rustkicket-giris.exe")) {
    if ($satir -match '^\s+(\S+\.dll)\s*$' -and (Test-Path "$Hedef\$($Matches[1])")) { Copy-Item "$Hedef\$($Matches[1])" "$Hedef\lib" }
}

# Üçüncü taraf lisansları (pakete giren GStreamer bileşenleri)
foreach ($l in 'gstreamer-1.0', 'gst-plugins-base-1.0', 'gst-plugins-bad-1.0', 'ffmpeg', 'glib',
    'libsoup', 'libxml2', 'openssl', 'sqlite3', 'libpsl', 'nghttp2', 'orc', 'libffi', 'proxy-libintl', 'pcre2', 'zlib', 'bzip2') {
    $k = "$Gst\share\licenses\$l"
    if (Test-Path $k) { Copy-Item $k "$Hedef\lisanslar\$l" -Recurse }
    else { Write-Host "  lisans klasörü yok: $l" -ForegroundColor Yellow }
}

$zip = Join-Path $Dagitim "$Ad.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path $Hedef -DestinationPath $zip
$mb = [math]::Round((Get-ChildItem $Hedef -Recurse -File | Measure-Object Length -Sum).Sum / 1MB, 1)
Write-Host "Paket: $Hedef ($mb MB)" -ForegroundColor Green
Write-Host "Zip:   $zip ($([math]::Round((Get-Item $zip).Length / 1MB, 1)) MB)" -ForegroundColor Green

# ---- Kurulum sihirbazı (setup.exe): Inno Setup 6 ile, marka görselleri burada çizilir (depoya ikili dosya girmez)
if ($Kurulum) {
    $iscc = @((Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source,
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe") | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
    if (-not $iscc) { throw 'Inno Setup 6 bulunamadı (ISCC.exe). Kurulum dosyası için gerekir: winget install JRSoftware.InnoSetup' }
    Add-Type -AssemblyName System.Drawing
    $Gorsel = Join-Path $Kok 'target\paket\kurulum-gorsel'
    New-Item -ItemType Directory -Force $Gorsel | Out-Null
    $simge = [Drawing.Image]::FromFile((Join-Path $Kok 'app\assets\simge.png'))
    $yesil = [Drawing.Color]::FromArgb(0x53, 0xFC, 0x18)
    try {
        foreach ($o in 1, 2) {
            # Büyük görsel (karşılama/bitiş sayfasının solu): koyu zemin, ortada simge, altında "Rust" + yeşil "Kicket"
            $b = New-Object Drawing.Bitmap (164 * $o), (314 * $o), ([Drawing.Imaging.PixelFormat]::Format24bppRgb)
            $g = [Drawing.Graphics]::FromImage($b)
            $g.SmoothingMode = 'AntiAlias'; $g.InterpolationMode = 'HighQualityBicubic'; $g.TextRenderingHint = 'AntiAliasGridFit'
            $g.Clear([Drawing.Color]::FromArgb(0x0E, 0x0E, 0x10))
            $s = 72 * $o
            $g.DrawImage($simge, [int]((164 * $o - $s) / 2), [int](104 * $o), $s, $s)
            $yazi = New-Object Drawing.Font 'Segoe UI', (15 * $o), ([Drawing.FontStyle]::Bold), ([Drawing.GraphicsUnit]::Pixel)
            $w1 = $g.MeasureString('Rust', $yazi, [Drawing.PointF]::Empty, [Drawing.StringFormat]::GenericTypographic).Width
            $w2 = $g.MeasureString('Kicket', $yazi, [Drawing.PointF]::Empty, [Drawing.StringFormat]::GenericTypographic).Width
            $x = (164 * $o - $w1 - $w2) / 2; $y = 190 * $o
            $g.DrawString('Rust', $yazi, [Drawing.Brushes]::White, $x, $y, [Drawing.StringFormat]::GenericTypographic)
            $g.DrawString('Kicket', $yazi, (New-Object Drawing.SolidBrush $yesil), ($x + $w1), $y, [Drawing.StringFormat]::GenericTypographic)
            $g.Dispose(); $b.Save("$Gorsel\buyuk-$($o)00.bmp", [Drawing.Imaging.ImageFormat]::Bmp); $b.Dispose()
            # Küçük görsel (sayfa başlığının sağı): beyaz zemin üstünde simge
            $k = New-Object Drawing.Bitmap (55 * $o), (55 * $o), ([Drawing.Imaging.PixelFormat]::Format24bppRgb)
            $g = [Drawing.Graphics]::FromImage($k)
            $g.SmoothingMode = 'AntiAlias'; $g.InterpolationMode = 'HighQualityBicubic'
            $g.Clear([Drawing.Color]::White)
            $g.DrawImage($simge, (4 * $o), (4 * $o), (47 * $o), (47 * $o))
            $g.Dispose(); $k.Save("$Gorsel\kucuk-$($o)00.bmp", [Drawing.Imaging.ImageFormat]::Bmp); $k.Dispose()
        }
    } finally { $simge.Dispose() }
    $kurulumExe = Join-Path $Dagitim "RustKicket-$Surum-setup.exe"
    if (Test-Path $kurulumExe) { Remove-Item -Force $kurulumExe }
    & $iscc /Q "/DSurum=$Surum" "/DKaynak=$Hedef" "/DCikti=$Dagitim" "/DGorsel=$Gorsel" (Join-Path $PSScriptRoot 'kurulum.iss')
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $kurulumExe)) { throw 'Kurulum dosyası oluşturulamadı' }
    Write-Host "Setup: $kurulumExe ($([math]::Round((Get-Item $kurulumExe).Length / 1MB, 1)) MB)" -ForegroundColor Green
}
if (-not $Kur) { return }

# ---- Kurulum: depo içindeki uygulama\ klasörü + kısayollar (her şey tek yerde). Zip'e girmez: giriş çerezlerini içerir.
$Kurulu = Join-Path $Kok 'uygulama'
$calisan = Get-Process rustkicket, rustkicket-giris -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$Kurulu\*" }
if ($calisan) { throw 'RustKicket şu an açık. Kapatıp yeniden deneyin.' }
New-Item -ItemType Directory -Force $Kurulu | Out-Null
# Eski kitaplıklar ve eski yerindeki giriş yardımcısı (0.1.0: kökteydi) kalmasın. Eski giriş penceresi verisi
# (rustkicket-giris.exe.WebView2) silinmez: uygulama ilk açılışta %LOCALAPPDATA%\RustKicket\giris-penceresi'ne taşır.
Get-ChildItem $Kurulu -File -Filter *.dll | Remove-Item -Force
if (Test-Path "$Kurulu\rustkicket-giris.exe") { Remove-Item -Force "$Kurulu\rustkicket-giris.exe" }
foreach ($k in 'lib', 'lisanslar') { if (Test-Path "$Kurulu\$k") { Remove-Item -Recurse -Force "$Kurulu\$k" } }
Copy-Item "$Hedef\*" $Kurulu -Recurse -Force
$kabuk = New-Object -ComObject WScript.Shell
foreach ($yer in 'Desktop', 'Programs') {
    $k = $kabuk.CreateShortcut((Join-Path ([Environment]::GetFolderPath($yer)) 'RustKicket.lnk'))
    $k.TargetPath = "$Kurulu\rustkicket.exe"
    $k.WorkingDirectory = $Kurulu
    $k.IconLocation = "$Kurulu\rustkicket.exe,0"
    $k.Description = 'RustKicket - Kick istemcisi'
    $k.Save()
}
Write-Host "Kuruldu: $Kurulu\rustkicket.exe" -ForegroundColor Green
