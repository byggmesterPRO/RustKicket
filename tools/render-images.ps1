# README tanıtım görsellerini 4K (3840×2160) PNG olarak üretir.
# Kaynak: docs\images\source\*.html  →  Çıktı: docs\images\<ad>-dark.png ve <ad>-light.png
# Gerekenler: Microsoft Edge ya da Google Chrome (başsız çizim için). İnternet gerekmez.
#
# Kullanım:
#   .\tools\render-images.ps1                 # hepsi, 4K
#   .\tools\render-images.ps1 -Olcek 1        # hızlı önizleme (1920×1080)
#   .\tools\render-images.ps1 -Sayfa 1-showcase # tek sayfa

param(
    [double]$Olcek = 2,
    [string]$Sayfa = ''
)

$ErrorActionPreference = 'Stop'
$kok = Split-Path -Parent $PSScriptRoot
$kaynak = Join-Path $kok 'docs\images\source'
$cikti = Join-Path $kok 'docs\images'

$tarayicilar = @(
    "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe",
    "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe",
    "$env:ProgramFiles\Google\Chrome\Application\chrome.exe",
    "$env:LOCALAPPDATA\Google\Chrome\Application\chrome.exe"
)
$tarayici = $tarayicilar | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $tarayici) { throw 'Microsoft Edge ya da Google Chrome bulunamadı.' }

# Kullanıcının tarayıcı profiline dokunmamak için geçici profil
$profil = Join-Path $env:TEMP "rustkicket-gorsel-$PID"

$sayfalar = Get-ChildItem $kaynak -Filter '*.html' | Sort-Object Name
if ($Sayfa) { $sayfalar = $sayfalar | Where-Object { $_.BaseName -eq $Sayfa } }
if (-not $sayfalar) { throw "Sayfa bulunamadı: $Sayfa" }

try {
    foreach ($s in $sayfalar) {
        $ad = $s.BaseName -replace '^\d+-', ''
        foreach ($tema in 'koyu', 'acik') {
            $sonek = if ($tema -eq 'koyu') { 'dark' } else { 'light' }
            $hedef = Join-Path $cikti "$ad-$sonek.png"
            $adres = ([Uri]$s.FullName).AbsoluteUri + "?tema=$tema"
            $argumanlar = @(
                '--headless=new', '--disable-gpu', '--hide-scrollbars', '--no-first-run',
                '--allow-file-access-from-files',
                "--force-device-scale-factor=$Olcek", '--window-size=1920,1080',
                '--virtual-time-budget=5000',
                "--user-data-dir=$profil",
                "--screenshot=$hedef",
                $adres
            )
            $p = Start-Process -FilePath $tarayici -ArgumentList $argumanlar -Wait -PassThru -WindowStyle Hidden
            if (-not (Test-Path $hedef)) { throw "Üretilemedi: $hedef (çıkış kodu $($p.ExitCode))" }
            $boy = [math]::Round((Get-Item $hedef).Length / 1MB, 2)
            Write-Host ("  {0,-28} {1} MB" -f (Split-Path $hedef -Leaf), $boy)
        }
    }
}
finally {
    if (Test-Path $profil) { Remove-Item $profil -Recurse -Force -ErrorAction SilentlyContinue }
}

Write-Host "Bitti: $cikti"
