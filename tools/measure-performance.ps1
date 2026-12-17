# RustKicket performans ölçümü (geliştiriciler için).
# Uygulamayı açar, isteğe bağlı bir kanalı otomatik oynatır, her saniye bellek/CPU/iş parçacığı/tutamaç örnekler,
# sonunda günlükteki "perf:" ve "canlı gecikme" satırlarıyla birlikte özet yazar.
#
#   .\measure-performance.ps1 -Exe <rustkicket.exe> -Sure 90 -Kanal ilk -Etiket once
#   -Kanal ""      : yalnızca Gözat (boşta)
#   -Kanal ilk     : Gözat listesindeki ilk (en çok izlenen) yayın
#   -Kanal <ad>    : o kanal
#   -Isinma <sn>   : özet bu saniyeden sonraki örneklerden hesaplanır (açılış dalgalanması hariç)
param(
    [Parameter(Mandatory)] [string] $Exe,
    [int] $Sure = 90,
    [string] $Kanal = "",
    [string] $Etiket = "olcum",
    [int] $Isinma = 20,
    [string] $Cikti = (Join-Path (Split-Path -Parent $PSScriptRoot) 'raporlar\olcumler')
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Cikti | Out-Null
$gst = "$env:LOCALAPPDATA\Programs\gstreamer\1.0\msvc_x86_64\bin"
if (Test-Path $gst) { $env:Path = "$gst;$env:Path" }

$gunluk = Join-Path $env:APPDATA ("RustKicket\gunlukler\rustkicket.{0}.log" -f (Get-Date -Format 'yyyy-MM-dd'))
$baslangicBoyut = if (Test-Path $gunluk) { (Get-Item $gunluk).Length } else { 0 }

$env:RUSTKICKET_TEST_PERF = '1'
if ($Kanal) { $env:RUSTKICKET_TEST_KANAL = $Kanal } else { Remove-Item Env:RUSTKICKET_TEST_KANAL -ErrorAction SilentlyContinue }
Remove-Item Env:RUSTKICKET_TEST_AYAR -ErrorAction SilentlyContinue

$cekirdek = [Environment]::ProcessorCount
$p = Start-Process -FilePath $Exe -PassThru
$ornekler = New-Object System.Collections.Generic.List[object]
$oncekiCpu = [TimeSpan]::Zero
$oncekiZaman = Get-Date
for ($i = 1; $i -le $Sure; $i++) {
    Start-Sleep -Milliseconds 1000
    try { $p.Refresh() } catch { break }
    if ($p.HasExited) { Write-Host "Uygulama kapandı!" -ForegroundColor Red; break }
    $simdi = Get-Date
    $cpu = $p.TotalProcessorTime
    $yuzde = ($cpu - $oncekiCpu).TotalMilliseconds / ($simdi - $oncekiZaman).TotalMilliseconds / $cekirdek * 100
    $oncekiCpu = $cpu; $oncekiZaman = $simdi
    $ornekler.Add([pscustomobject]@{
        sn = $i
        calisma_mb = [math]::Round($p.WorkingSet64 / 1MB, 1)
        ozel_mb = [math]::Round($p.PrivateMemorySize64 / 1MB, 1)
        cpu_yuzde = [math]::Round($yuzde, 2)
        is_parcacigi = $p.Threads.Count
        tutamac = $p.HandleCount
    })
}
if (-not $p.HasExited) {
    $null = $p.CloseMainWindow()
    if (-not $p.WaitForExit(5000)) { Stop-Process -Id $p.Id -Force }
}
Start-Sleep -Milliseconds 500

$csv = Join-Path $Cikti "$Etiket.csv"
$ornekler | Export-Csv -NoTypeInformation -Encoding UTF8 $csv
$sabit = $ornekler | Where-Object { $_.sn -gt $Isinma }
if (-not $sabit) { $sabit = $ornekler }
function Ozet($ad) { $m = $sabit | Measure-Object -Property $ad -Average -Maximum -Minimum; "{0,-13} ort {1,8:N2}  en az {2,8:N2}  en çok {3,8:N2}" -f $ad, $m.Average, $m.Minimum, $m.Maximum }
$son = $ornekler[$ornekler.Count - 1]
$satirlar = @("== $Etiket  (kanal='$Kanal', $Sure sn, ısınma $Isinma sn, $cekirdek mantıksal çekirdek) ==")
$satirlar += Ozet 'calisma_mb'; $satirlar += Ozet 'ozel_mb'; $satirlar += Ozet 'cpu_yuzde'; $satirlar += Ozet 'is_parcacigi'; $satirlar += Ozet 'tutamac'
$satirlar += "son örnek: çalışma $($son.calisma_mb) MB, özel $($son.ozel_mb) MB, iş parçacığı $($son.is_parcacigi), tutamaç $($son.tutamac)"
# İlk/son 10 saniyelik bellek eğimi (sızıntı göstergesi)
if ($sabit.Count -ge 20) {
    $ilk = ($sabit | Select-Object -First 10 | Measure-Object ozel_mb -Average).Average
    $sonlar = ($sabit | Select-Object -Last 10 | Measure-Object ozel_mb -Average).Average
    $dk = ($sabit[-1].sn - $sabit[0].sn) / 60
    if ($dk -gt 0) { $satirlar += "özel bellek eğimi: {0:N2} MB/dk" -f (($sonlar - $ilk) / $dk) }
}
if (Test-Path $gunluk) {
    $fs = [IO.File]::Open($gunluk, 'Open', 'Read', 'ReadWrite')
    $null = $fs.Seek($baslangicBoyut, 'Begin')
    $yeni = (New-Object IO.StreamReader($fs, [Text.Encoding]::UTF8)).ReadToEnd() -split "`n"
    $fs.Close()
    $satirlar += ($yeni | Where-Object { $_ -match 'açılış:|ilk liste|perf:|canlı gecikme|video bileşeni:|yayın seçildi|video hatası|video durdu|takılma|yeniden bağlan|video çözme genişliği|panic|ERROR|WARN' } | ForEach-Object { $_.Trim() })
}
$ozetDosya = Join-Path $Cikti "$Etiket.txt"
$satirlar | Out-File -Encoding utf8 $ozetDosya
$satirlar
