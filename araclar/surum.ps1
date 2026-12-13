# RustKicket — sürüm çıkarma (SemVer). Sürümü yükseltir, CHANGELOG.md'deki "Yayımlanmamış" bölümünü tarihli sürüm
# bölümüne çevirir, "Sürüm X.Y.Z" commit'ini ve vX.Y.Z etiketini oluşturur. Etiket GitHub'a gönderilince
# .github/workflows/surum.yml paketi derler ve GitHub Release'i bu notlarla yayımlar.
#
#   .\araclar\surum.ps1 -Kuru                 ne yapılacağını gösterir, hiçbir şeyi değiştirmez
#   .\araclar\surum.ps1                       düzeyi CHANGELOG'dan seçer (aşağıya bakın), commit + etiket
#   .\araclar\surum.ps1 -Tur yama             zorla: yama | kucuk | buyuk
#   .\araclar\surum.ps1 -Surum 1.0.0-rc.1     sürümü elle ver (ön sürüm de olur)
#   .\araclar\surum.ps1 -Gonder               ayrıca main'i ve etiketi GitHub'a gönderir (yayımlamayı başlatır)
#   .\araclar\surum.ps1 -Notlar 0.2.0 -Cikti notlar.md   o sürümün CHANGELOG bölümünü dosyaya yazar (iş akışı kullanır)
#
# Otomatik düzey (SemVer): "**BOZUCU:**" satırı → BÜYÜK (1.0.0 öncesinde KÜÇÜK); Eklenenler / Değişenler / Kaldırılanlar
# → KÜÇÜK; yalnızca Düzeltilenler / Güvenlik → YAMA. Hiç etiket yoksa ilk sürüm Cargo.toml'daki sürümdür.
[CmdletBinding(DefaultParameterSetName = 'Cikar')]
param(
    [Parameter(ParameterSetName = 'Cikar')][ValidateSet('otomatik', 'yama', 'kucuk', 'buyuk')] [string] $Tur = 'otomatik',
    [Parameter(ParameterSetName = 'Cikar')] [string] $Surum,
    [Parameter(ParameterSetName = 'Cikar')] [switch] $Gonder,
    [Parameter(ParameterSetName = 'Cikar')] [switch] $Kuru,
    [Parameter(ParameterSetName = 'Notlar', Mandatory = $true)] [string] $Notlar,
    [Parameter(ParameterSetName = 'Notlar', Mandatory = $true)] [string] $Cikti
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch {}
$Kok = Split-Path -Parent $PSScriptRoot
$Utf8 = New-Object System.Text.UTF8Encoding($false)
$DegisiklikYolu = Join-Path $Kok 'CHANGELOG.md'
$CargoYolu = Join-Path $Kok 'Cargo.toml'
$SemVer = '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(-[0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?$'
$Baslik = 'Yayımlanmamış'

function Read-Metin([string] $yol) { [IO.File]::ReadAllText($yol, [Text.Encoding]::UTF8) -replace "`r`n", "`n" }
function Write-Metin([string] $yol, [string] $metin) { [IO.File]::WriteAllText($yol, $metin, $Utf8) }

# "## [ad]" bölümünün gövdesi (bir sonraki "## [" başlığına kadar); yoksa $null
function Get-Bolum([string] $metin, [string] $ad) {
    $m = [regex]::Match($metin, "(?ms)^## \[$([regex]::Escape($ad))\][^\n]*\n(.*?)(?=^## \[|\z)")
    if ($m.Success) { $m.Groups[1].Value.Trim() } else { $null }
}

function Invoke-Git {
    # git ilerleme bilgisini stderr'e yazar; PowerShell 5.1 bunu hata saymasın diye hata eylemi geçici olarak gevşetilir,
    # başarı yalnızca çıkış koduna göre belirlenir
    $onceki = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try { $cikti = & git -C $Kok @args 2>&1 | ForEach-Object { "$_" } } finally { $ErrorActionPreference = $onceki }
    if ($LASTEXITCODE -ne 0) { throw "git $($args -join ' ') başarısız: $cikti" }
    $cikti
}

# ---- İş akışı için: bir sürümün notlarını dosyaya yaz
if ($PSCmdlet.ParameterSetName -eq 'Notlar') {
    $govde = Get-Bolum (Read-Metin $DegisiklikYolu) $Notlar.TrimStart('v')
    if (-not $govde) { throw "CHANGELOG.md içinde '## [$($Notlar.TrimStart('v'))]' bölümü yok ya da boş." }
    Write-Metin $Cikti ($govde + "`n")
    Write-Host "Notlar yazıldı: $Cikti"
    return
}

# ---- Denetimler
$dal = (Invoke-Git rev-parse --abbrev-ref HEAD | Out-String).Trim()
if ($dal -ne 'main') { throw "Sürüm main dalından çıkarılır (şu an: $dal)." }
if ((Invoke-Git status --porcelain | Out-String).Trim()) { throw 'Çalışma ağacında commit edilmemiş değişiklik var; önce commit edin.' }

$cargo = Read-Metin $CargoYolu
$mevcut = [regex]::Match($cargo, '(?ms)^\[workspace\.package\].*?^version = "([^"]+)"').Groups[1].Value
if ($mevcut -notmatch $SemVer) { throw "Cargo.toml sürümü SemVer değil: '$mevcut'" }

$degisiklik = Read-Metin $DegisiklikYolu
$yeniNotlar = Get-Bolum $degisiklik $Baslik
if (-not $yeniNotlar -or $yeniNotlar -notmatch '(?m)^- ') { throw "CHANGELOG.md: '## [$Baslik]' bölümünde madde yok. Önce değişiklikleri yazın." }

$etiketler = @(Invoke-Git tag -l 'v*' | ForEach-Object { "$_".Trim() } | Where-Object { $_.TrimStart('v') -match $SemVer })
$sonEtiket = $etiketler | Sort-Object { [version](($_.TrimStart('v') -split '-')[0]) }, { $_ } | Select-Object -Last 1

# ---- Yeni sürüm
if ($Surum) {
    $yeni = $Surum.TrimStart('v')
} elseif (-not $sonEtiket) {
    $yeni = $mevcut
    Write-Host "Henüz etiket yok: ilk sürüm Cargo.toml'daki $mevcut olacak."
} else {
    $taban = ($sonEtiket.TrimStart('v') -split '-')[0]
    $p = $taban.Split('.') | ForEach-Object { [int]$_ }
    if ($Tur -eq 'otomatik') {
        if ($yeniNotlar -match '\*\*BOZUCU:\*\*') { $Tur = if ($p[0] -eq 0) { 'kucuk' } else { 'buyuk' } }
        elseif ($yeniNotlar -match '(?m)^### (Eklenenler|Değişenler|Kaldırılanlar)') { $Tur = 'kucuk' }
        else { $Tur = 'yama' }
        Write-Host "CHANGELOG'a göre düzey: $Tur"
    }
    $yeni = switch ($Tur) {
        'buyuk' { "$($p[0] + 1).0.0" }
        'kucuk' { "$($p[0]).$($p[1] + 1).0" }
        'yama' { "$($p[0]).$($p[1]).$($p[2] + 1)" }
    }
}
if ($yeni -notmatch $SemVer) { throw "Geçersiz sürüm: '$yeni' (beklenen: 1.2.3 ya da 1.2.3-rc.1)" }
if ($etiketler -contains "v$yeni") { throw "v$yeni etiketi zaten var." }
if ($sonEtiket) {
    $a = [version](($yeni -split '-')[0]); $b = [version](($sonEtiket.TrimStart('v') -split '-')[0])
    if ($a -lt $b -or ($a -eq $b -and $yeni -notmatch '-' -and $sonEtiket -notmatch '-')) { throw "v$yeni, son sürüm $sonEtiket'den büyük olmalı." }
}
$tarih = Get-Date -Format 'yyyy-MM-dd'

Write-Host ''
Write-Host "Son etiket : $(if ($sonEtiket) { $sonEtiket } else { '(yok)' })"
Write-Host "Cargo.toml : $mevcut -> $yeni"
Write-Host "Etiket     : v$yeni ($tarih)"
Write-Host ''
Write-Host $yeniNotlar
Write-Host ''
if ($Kuru) { Write-Host 'Kuru çalıştırma: hiçbir şey değiştirilmedi.' -ForegroundColor Yellow; return }

# ---- Dosyalar
if ($yeni -ne $mevcut) {
    $cargo = [regex]::Replace($cargo, '(?ms)(^\[workspace\.package\].*?^version = ")[^"]+(")', "`${1}$yeni`${2}", 'None', [TimeSpan]::FromSeconds(5))
    Write-Metin $CargoYolu $cargo
    Push-Location $Kok
    try {
        cmd /c 'cargo update --workspace --offline 2>&1' | Write-Host
        if ($LASTEXITCODE -ne 0) { throw 'Cargo.lock güncellenemedi.' }
    } finally { Pop-Location }
}
$degisiklik = [regex]::Replace($degisiklik, "(?m)^## \[$Baslik\][^\n]*\n", "## [$Baslik]`n`n## [$yeni] — $tarih`n", 'None', [TimeSpan]::FromSeconds(5))
Write-Metin $DegisiklikYolu $degisiklik

Invoke-Git add Cargo.toml Cargo.lock CHANGELOG.md | Out-Null
Invoke-Git commit -m "Sürüm $yeni" | Out-Null
Invoke-Git tag -a "v$yeni" -m "RustKicket $yeni" | Out-Null
Write-Host "Hazır: 'Sürüm $yeni' commit'i ve v$yeni etiketi oluşturuldu." -ForegroundColor Green

if ($Gonder) {
    Invoke-Git push origin main | Out-Null
    Invoke-Git push origin "v$yeni" | Out-Null
    Write-Host 'GitHub''a gönderildi. Derleme ve yayımlama: GitHub → Actions → Sürüm.' -ForegroundColor Green
} else {
    Write-Host 'Yayımlamak için:'
    Write-Host "  git push origin main; git push origin v$yeni"
    Write-Host "Geri almak için (göndermeden önce): git tag -d v$yeni; git reset --hard HEAD~1"
}
