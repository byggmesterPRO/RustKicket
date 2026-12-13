; RustKicket — Windows kurulum sihirbazı (Inno Setup 6). Elle derlenmez: araclar\derle.ps1 -Kurulum çağırır ve
; şu tanımları verir: Surum (X.Y.Z), Kaynak (paket klasörü), Cikti (dagitim), Gorsel (sihirbaz görsellerinin klasörü).
;
; - Yönetici izni İSTEMEZ: %LOCALAPPDATA%\Programs\RustKicket'e kurar (uygulama içi güncelleme bu klasöre yazabilsin;
;   app/src/guncelleme.rs → kurulum_klasoru). İlk kurulumda başka klasör seçilebilir; sonrakiler aynı yeri kullanır.
; - Masaüstü (isteğe bağlı, varsayılan açık) ve Başlat menüsü kısayolu; "Yüklü uygulamalar"da görünür, kaldırılabilir.
; - Üzerine kurulum: açık RustKicket kapatılması istenir; eski kitaplıklar temizlenir; ayarlar (%APPDATA%\RustKicket),
;   giriş penceresi verisi ve önbellek (%LOCALAPPDATA%\RustKicket) ile Kimlik Bilgisi Yöneticisi kayıtlarına DOKUNULMAZ.
; - Kaldırıcı "kaldir\" alt klasöründe: uygulama içi güncelleme kurulum klasörünün kökündeki tanımadığı .exe'leri
;   kaldırdığı için kökte durmamalı.
; - Kaldırırken ayarların ve giriş verilerinin de silinmesi isteğe bağlıdır (varsayılan: korunur).
; - AppId değişmemeli: "Yüklü uygulamalar" kaydı ve app/src/sistem_bilgisi.rs → KALDIRMA_ANAHTARI buna bağlı.

#ifndef Surum
  #error "Surum tanımlı değil (araclar\derle.ps1 -Kurulum ile derleyin)"
#endif

#define Ad "RustKicket"
#define Exe "rustkicket.exe"
#define Depo "https://github.com/nightbluees/RustKicket"

[Setup]
AppId={{8F3C2A71-4E5B-4C1D-9A6E-2B7D5C1E9F40}
AppName={#Ad}
AppVersion={#Surum}
AppVerName={#Ad} {#Surum}
AppPublisher={#Ad}
AppPublisherURL={#Depo}
AppSupportURL={#Depo}/issues
AppUpdatesURL={#Depo}/releases
AppCopyright=© 2026 {#Ad}
VersionInfoVersion={#Surum}
VersionInfoProductName={#Ad}
VersionInfoDescription={#Ad} Setup
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\{#Ad}
DisableDirPage=auto
DisableProgramGroupPage=yes
DisableReadyPage=yes
UsePreviousAppDir=yes
UninstallFilesDir={app}\kaldir
UninstallDisplayIcon={app}\{#Exe}
UninstallDisplayName={#Ad}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern
WizardSizePercent=100
SetupIconFile=..\app\assets\simge.ico
WizardImageFile={#Gorsel}\buyuk-100.bmp,{#Gorsel}\buyuk-200.bmp
WizardSmallImageFile={#Gorsel}\kucuk-100.bmp,{#Gorsel}\kucuk-200.bmp
LicenseFile=..\LICENSE
ShowLanguageDialog=no
LanguageDetectionMethod=uilanguage
CloseApplications=yes
RestartApplications=no
Compression=lzma2/ultra64
SolidCompression=yes
OutputDir={#Cikti}
OutputBaseFilename={#Ad}-{#Surum}-setup

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "ar"; MessagesFile: "compiler:Languages\Arabic.isl"

[CustomMessages]
en.VeriSil=Also delete RustKicket settings, favorites and sign-in data from this computer?%n%nChoose No to keep them for a later installation.
tr.VeriSil=RustKicket ayarları, favorileri ve giriş verileri de bu bilgisayardan silinsin mi?%n%nDaha sonra yeniden kurduğunuzda kullanmak için Hayır'ı seçin.
es.VeriSil=¿Eliminar también de este equipo los ajustes, favoritos y datos de inicio de sesión de RustKicket?%n%nElija No para conservarlos para una instalación posterior.
pt.VeriSil=Excluir também deste computador as configurações, favoritos e dados de login do RustKicket?%n%nEscolha Não para mantê-los para uma instalação futura.
ru.VeriSil=Удалить с этого компьютера также настройки, избранное и данные входа RustKicket?%n%nВыберите «Нет», чтобы сохранить их для последующей установки.
ar.VeriSil=هل تريد أيضًا حذف إعدادات RustKicket ومفضلاته وبيانات تسجيل الدخول من هذا الجهاز؟%n%nاختر "لا" للاحتفاظ بها لتثبيت لاحق.
en.Acik=RustKicket is running. Close it, then click OK.
tr.Acik=RustKicket şu an açık. Kapatıp Tamam'a basın.
es.Acik=RustKicket está abierto. Ciérrelo y pulse Aceptar.
pt.Acik=O RustKicket está aberto. Feche-o e clique em OK.
ru.Acik=RustKicket запущен. Закройте его и нажмите «ОК».
ar.Acik=RustKicket قيد التشغيل. أغلقه ثم انقر "موافق".

[Tasks]
Name: "masaustu"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[InstallDelete]
; Önceki sürümün kitaplıkları (sürümü değişen DLL'ler) ve güncellemeden kalan yedekler kalmasın
Type: filesandordirs; Name: "{app}\lib"
Type: filesandordirs; Name: "{app}\lisanslar"
Type: files; Name: "{app}\*.eski"

[Files]
Source: "{#Kaynak}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#Ad}"; Filename: "{app}\{#Exe}"; WorkingDir: "{app}"; Comment: "{#Ad}"
Name: "{autodesktop}\{#Ad}"; Filename: "{app}\{#Exe}"; WorkingDir: "{app}"; Comment: "{#Ad}"; Tasks: masaustu

[Run]
Filename: "{app}\{#Exe}"; WorkingDir: "{app}"; Description: "{cm:LaunchProgram,{#Ad}}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Uygulama içi güncellemelerin eklediği dosyalar da gitsin (kurulumun bilmediği yeni DLL'ler)
Type: filesandordirs; Name: "{app}\lib"
Type: filesandordirs; Name: "{app}\lisanslar"
Type: files; Name: "{app}\*.eski"
Type: files; Name: "{app}\{#Exe}"
Type: dirifempty; Name: "{app}"

[Code]
{ Bu klasörden çalışan RustKicket (ya da giriş penceresi) var mı }
function UygulamaAcik(): Boolean;
var
  Wmi, Sonuc, Surec: Variant;
  Klasor, Yol: String;
  I: Integer;
begin
  Result := False;
  Klasor := Lowercase(AddBackslash(ExpandConstant('{app}')));
  try
    Wmi := CreateOleObject('WbemScripting.SWbemLocator');
    Wmi := Wmi.ConnectServer('.', 'root\CIMV2');
    Sonuc := Wmi.ExecQuery('SELECT ExecutablePath FROM Win32_Process WHERE Name = ''rustkicket.exe'' OR Name = ''rustkicket-giris.exe''');
    if VarIsNull(Sonuc) then Exit;
    for I := 0 to Sonuc.Count - 1 do
    begin
      Surec := Sonuc.ItemIndex(I);
      if not VarIsNull(Surec.ExecutablePath) then
      begin
        Yol := Surec.ExecutablePath;
        if Pos(Klasor, Lowercase(Yol)) = 1 then
        begin
          Result := True;
          Exit;
        end;
      end;
    end;
  except
    Result := False;
  end;
end;

function InitializeUninstall(): Boolean;
begin
  Result := True;
  while Result and UygulamaAcik() do
    Result := MsgBox(CustomMessage('Acik'), mbInformation, MB_OKCANCEL) = IDOK;
end;

{ Kimlik Bilgisi Yöneticisi'ndeki RustKicket kayıtları (Client Secret, oturum, yenileme anahtarları) }
procedure KimlikKayitlariniSil();
var
  Kod: Integer;
begin
  Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "cmdkey /list | ForEach-Object { if ($_ -match ''target=(RustKick(et)?/\S+)'') { cmdkey /delete:$($Matches[1]) | Out-Null } }"',
    '', SW_HIDE, ewWaitUntilTerminated, Kod);
end;

procedure CurUninstallStepChanged(Adim: TUninstallStep);
begin
  if (Adim = usPostUninstall) and not UninstallSilent() then
    if MsgBox(CustomMessage('VeriSil'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
    begin
      DelTree(ExpandConstant('{userappdata}\{#Ad}'), True, True, True);
      DelTree(ExpandConstant('{localappdata}\{#Ad}'), True, True, True);
      KimlikKayitlariniSil();
    end;
end;
