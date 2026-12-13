# RustKicket — geliştirme ortamı (yalnızca kaynak koddan derleyecekler için, bir kez).
# Visual Studio Build Tools (C++), Rust ve GStreamer geliştirme dosyalarını winget ile kurar; kurulu olanı atlar.
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch {}
$WG = '--exact', '--silent', '--accept-package-agreements', '--accept-source-agreements', '--disable-interactivity'

if (-not (Get-Command winget -ErrorAction SilentlyContinue)) { throw 'winget bulunamadı. Microsoft Store''dan "Uygulama Yükleyicisi"ni kurun.' }

function Find-BuildTools {
    $vw = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    (Test-Path $vw) -and [bool](& $vw -products * -latest -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath)
}
function Find-Gst {
    @($env:GSTREAMER_1_0_ROOT_MSVC_X86_64, "$env:LOCALAPPDATA\Programs\gstreamer\1.0\msvc_x86_64", "$env:ProgramFiles\gstreamer\1.0\msvc_x86_64", 'C:\gstreamer\1.0\msvc_x86_64') |
        Where-Object { $_ -and (Test-Path "$_\lib\pkgconfig\gstreamer-1.0.pc") -and (Test-Path "$_\bin\pkg-config.exe") } | Select-Object -First 1
}

Write-Host '1/3 Visual Studio Build Tools (C++)'
if (-not (Find-BuildTools)) {
    winget install --id Microsoft.VisualStudio.2022.BuildTools @WG --override '--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'
    if (-not (Find-BuildTools)) { throw 'Build Tools kurulamadı (yönetici izni reddedilmiş olabilir).' }
}

Write-Host '2/3 Rust'
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (-not (Get-Command rustup -ErrorAction SilentlyContinue) -and -not (Test-Path "$cargoBin\rustup.exe")) { winget install --id Rustlang.Rustup @WG }
if (Test-Path $cargoBin) { $env:Path = "$cargoBin;$env:Path" }
cmd /c 'rustup toolchain install stable-msvc --profile default 2>&1'
if ($LASTEXITCODE -ne 0) { throw 'Rust araç zinciri kurulamadı.' }

Write-Host '3/3 GStreamer'
if (-not (Find-Gst)) {
    winget install --id gstreamerproject.gstreamer --exact --force --accept-package-agreements --accept-source-agreements --disable-interactivity --override '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER /TYPE=devel'
    if (-not (Find-Gst)) { throw 'GStreamer geliştirme dosyaları kurulamadı.' }
}
# Kaynak koddan çalıştırmak (cargo run) için GStreamer'ın bin klasörü kullanıcı PATH'inde olmalı
$bin = Join-Path (Find-Gst) 'bin'
$yol = [string][Environment]::GetEnvironmentVariable('Path', 'User')
if (($yol -split ';') -notcontains $bin) { [Environment]::SetEnvironmentVariable('Path', ($yol.TrimEnd(';') + ';' + $bin).TrimStart(';'), 'User') }

Write-Host 'Hazır. Yeni bir terminalde: cargo build --release' -ForegroundColor Green
