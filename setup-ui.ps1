$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Cahan -Name WizardIdentity -MemberDefinition '[System.Runtime.InteropServices.DllImport("shell32.dll", CharSet=System.Runtime.InteropServices.CharSet.Unicode)] public static extern int SetCurrentProcessExplicitAppUserModelID(string id);'
[void][Cahan.WizardIdentity]::SetCurrentProcessExplicitAppUserModelID('Cahan.GenclerSeheri.Setup')
[System.Windows.Forms.Application]::EnableVisualStyles()
function Add-Text($parent,$caption,$x,$y,$w,$h,$size,$color,$bold) { $l=[System.Windows.Forms.Label]::new(); $l.Text=$caption; $l.SetBounds($x,$y,$w,$h); $style=if($bold){[System.Drawing.FontStyle]::Bold}else{[System.Drawing.FontStyle]::Regular}; $l.Font=[System.Drawing.Font]::new('Segoe UI',[single]$size,$style); $l.ForeColor=[System.Drawing.ColorTranslator]::FromHtml($color); $l.BackColor=[System.Drawing.Color]::Transparent; $parent.Controls.Add($l); return $l }
$setupVersion='Müəyyən edilmədi'; try { if($env:GS_SETUP -and (Test-Path -LiteralPath $env:GS_SETUP)){ $v=(Get-Item -LiteralPath $env:GS_SETUP).VersionInfo.ProductVersion; if($v -match '^\d+\.\d+\.\d+(?:\.\d+)?$'){ $setupVersion=$v } } } catch {}
$form=[System.Windows.Forms.Form]::new(); $form.Text='Rahat İdarə · Quraşdırma'; $form.ClientSize=[System.Drawing.Size]::new(790,486); $form.StartPosition='CenterScreen'; $form.FormBorderStyle='FixedDialog'; $form.MaximizeBox=$false; $form.MinimizeBox=$false; $form.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#F1F5F9')
$left=[System.Windows.Forms.Panel]::new(); $left.SetBounds(0,0,264,486); $left.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#10233F'); $form.Controls.Add($left)
$right=[System.Windows.Forms.Panel]::new(); $right.SetBounds(264,0,526,486); $right.BackColor=[System.Drawing.Color]::White; $form.Controls.Add($right); $brandAccent=[System.Windows.Forms.Panel]::new(); $brandAccent.SetBounds(0,0,264,4); $brandAccent.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#5EA2EF'); $left.Controls.Add($brandAccent)
$icon=if($env:GS_ICON -and (Test-Path -LiteralPath $env:GS_ICON)){[System.Drawing.Icon]::new($env:GS_ICON)}else{[System.Drawing.Icon]::ExtractAssociatedIcon($env:GS_SETUP)}; $form.ShowIcon=$true; if($null -ne $icon){$form.Icon=$icon}; $logo=[System.Windows.Forms.PictureBox]::new(); $logo.SetBounds(39,30,186,108); $logo.SizeMode='Zoom'; $logo.BackColor=[System.Drawing.Color]::White; try { if($env:GS_LOGO -and (Test-Path -LiteralPath $env:GS_LOGO)){ $logo.Image=[System.Drawing.Image]::FromFile($env:GS_LOGO) } elseif($icon){ $logo.Image=$icon.ToBitmap() } } catch { if($icon){$logo.Image=$icon.ToBitmap()} }; $left.Controls.Add($logo)
$complex=Add-Text $left 'Rahat İdarə' 18 154 228 35 19 '#FFFFFF' $true; $complex.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$project=Add-Text $left 'Gənclər şəhəri' 18 193 228 28 13 '#C5D3E6' $true; $project.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$divider=[System.Windows.Forms.Panel]::new(); $divider.SetBounds(50,267,164,1); $divider.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#395373'); $left.Controls.Add($divider)
$tagline=Add-Text $left 'Yaşayış kompleksinin idarəetmə sistemi' 24 280 216 52 11 '#C5D3E6' $false; $tagline.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$versionLabel=Add-Text $left ('Versiya '+$setupVersion) 18 226 228 25 10 '#9CC7FF' $true; $versionLabel.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$dept=Add-Text $left 'İKT Departamenti' 24 338 216 28 11 '#FFFFFF' $true; $dept.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$platform=Add-Text $left 'WINDOWS x64  ·  YERLİ TƏTBİQ' 18 429 228 22 8 '#C5D3E6' $false; $platform.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$stage=Add-Text $right 'QURAŞDIRMA MƏRKƏZİ     01 / 03 · HAZIRLIQ' 34 28 458 26 9 '#2563B7' $true
$stepLabels=@(); $stepNames= @('Hazırlıq','Quraşdırılır','Tamamlandı')
for($i=0;$i -lt 3;$i++){ $step=Add-Text $left $stepNames[$i] (14+$i*79) 383 76 34 8 '#C5D3E6' $true; $step.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter; $step.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#273F5C'); $stepLabels+=,$step }
function Update-StepVisual { $active=0; if($stage.Text -like '*02 / 03*'){$active=1}elseif($stage.Text -like '*03 / 03*'){$active=2}; for($j=0;$j -lt 3;$j++){ $tone=if($j -eq $active -and $stage.Text -like '*XƏTA*'){'#B42318'}elseif($j -lt $active){'#147C62'}elseif($j -eq $active){'#2563B7'}else{'#273F5C'}; $stepLabels[$j].BackColor=[System.Drawing.ColorTranslator]::FromHtml($tone); $stepLabels[$j].ForeColor=[System.Drawing.ColorTranslator]::FromHtml('#FFFFFF') } }
$stage.Add_TextChanged({Update-StepVisual}); Update-StepVisual

$heading=Add-Text $right 'Quraşdırmaya xoş gəlmisiniz' 34 59 458 42 18 '#172B46' $true
$description=Add-Text $right 'Rahat İdarə tətbiqini bu kompüterdə quraşdırın və ya mövcud versiyanı yeniləyin.' 34 109 458 54 11 '#52667E' $false
$details=Add-Text $right 'Davam etməzdən əvvəl tətbiqi bağlayın.' 34 164 434 40 10 '#52667E' $false
$footerLine=[System.Windows.Forms.Panel]::new(); $footerLine.SetBounds(34,388,458,1); $footerLine.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#E1E8F0'); $right.Controls.Add($footerLine)
$status=Add-Text $right 'Hazırdır' 34 323 458 28 10 '#52667E' $false
$progress=[System.Windows.Forms.ProgressBar]::new(); $progress.SetBounds(34,355,458,8); $progress.Style='Marquee'; $progress.MarqueeAnimationSpeed=30; $progress.Visible=$false; $right.Controls.Add($progress)
$primary=[System.Windows.Forms.Button]::new(); $primary.SetBounds(334,416,158,42); $primary.Text='Quraşdır'; $primary.Font=[System.Drawing.Font]::new('Segoe UI',10,[System.Drawing.FontStyle]::Bold); $primary.FlatStyle='Flat'; $primary.FlatAppearance.BorderSize=0; $primary.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#2563B7'); $primary.ForeColor=[System.Drawing.Color]::White; $primary.Cursor=[System.Windows.Forms.Cursors]::Hand; $right.Controls.Add($primary)
$cancel=[System.Windows.Forms.Button]::new(); $cancel.SetBounds(184,416,134,42); $cancel.Text='Ləğv et'; $cancel.Font=[System.Drawing.Font]::new('Segoe UI',10); $cancel.FlatStyle='Flat'; $cancel.FlatAppearance.BorderSize=1; $cancel.Cursor=[System.Windows.Forms.Cursors]::Hand; $cancel.FlatAppearance.BorderColor=[System.Drawing.ColorTranslator]::FromHtml('#CAD6E4'); $cancel.BackColor=[System.Drawing.Color]::White; $cancel.ForeColor=[System.Drawing.ColorTranslator]::FromHtml('#172B46'); $right.Controls.Add($cancel)
$errorBox=[System.Windows.Forms.TextBox]::new(); $errorBox.SetBounds(34,164,434,118); $errorBox.Multiline=$true; $errorBox.ReadOnly=$true; $errorBox.ScrollBars='Vertical'; $errorBox.Font=[System.Drawing.Font]::new('Segoe UI',9); $errorBox.Visible=$true; $errorBox.SetBounds(14,8,410,102); $errorBox.BorderStyle='None'; $errorBox.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#FFF4F2'); $errorBox.ForeColor=[System.Drawing.ColorTranslator]::FromHtml('#842C26'); $errorBox.Font=[System.Drawing.Font]::new('Segoe UI',10); $errorPanel=[System.Windows.Forms.Panel]::new(); $errorPanel.SetBounds(34,164,434,118); $errorPanel.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#FFF4F2'); $errorPanel.Visible=$false; $right.Controls.Add($errorPanel); $accent=[System.Windows.Forms.Panel]::new(); $accent.SetBounds(0,0,4,118); $accent.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#D95650'); $errorPanel.Controls.Add($accent); $errorPanel.Controls.Add($errorBox)
$desktopCheck=[System.Windows.Forms.CheckBox]::new(); $desktopCheck.SetBounds(34,211,458,34); $desktopCheck.Text='İş masasında qısayol yarat'; $desktopCheck.Font=[System.Drawing.Font]::new('Segoe UI',10); $desktopCheck.ForeColor=[System.Drawing.ColorTranslator]::FromHtml('#172B46'); $desktopCheck.BackColor=[System.Drawing.Color]::White; $desktopCheck.Checked=$false; $right.Controls.Add($desktopCheck)
$launchCheck=[System.Windows.Forms.CheckBox]::new(); $launchCheck.SetBounds(34,211,458,34); $launchCheck.Text='Proqramı başlat'; $launchCheck.Font=[System.Drawing.Font]::new('Segoe UI',10); $launchCheck.ForeColor=[System.Drawing.ColorTranslator]::FromHtml('#172B46'); $launchCheck.BackColor=[System.Drawing.Color]::White; $launchCheck.Checked=$false; $launchCheck.Visible=$false; $right.Controls.Add($launchCheck)
$checkLink=[System.Windows.Forms.LinkLabel]::new(); $checkLink.SetBounds(34,257,458,30); $checkLink.Text='Sistem və bağlantını yoxla'; $checkLink.Font=[System.Drawing.Font]::new('Segoe UI',10,[System.Drawing.FontStyle]::Bold); $checkLink.LinkColor=[System.Drawing.ColorTranslator]::FromHtml('#2563B7'); $right.Controls.Add($checkLink)
$build=0; try { $build=[int](Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').CurrentBuildNumber } catch {}; $arch=if($env:PROCESSOR_ARCHITEW6432){$env:PROCESSOR_ARCHITEW6432}else{$env:PROCESSOR_ARCHITECTURE}; $osResult=if($build -ge 10240 -and $arch -eq 'AMD64'){'Windows 10/11, x64: ilkin yoxlama keçdi'}elseif($build -eq 0){'Windows versiyası müəyyən edilə bilmədi'}else{'Windows 10/11 x64 tələb olunur; sisteminizi yoxlayın'}
$webPresent=$false; $id='Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'; foreach($root in 'HKLM:\SOFTWARE\WOW6432Node','HKCU:\Software'){ $p=Get-ItemProperty "$root\$id" -ErrorAction SilentlyContinue; if($p.pv){$webPresent=$true} }; $webResult=if($webPresent){'Microsoft Edge WebView2 Runtime: quraşdırılıb'}else{'Microsoft Edge WebView2 Runtime: tapılmadı; quraşdırıcı onu quraşdırmağa çalışacaq'}

function Get-PostgreSQLStatus([int]$port=5432) {
 $roots=[Collections.Generic.List[string]]::new()
 foreach($base in @($env:ProgramFiles,${env:ProgramFiles(x86)})){
   if($base){$dir=Join-Path $base 'PostgreSQL';if(Test-Path -LiteralPath $dir){ Get-ChildItem -LiteralPath $dir -Directory -ErrorAction SilentlyContinue | ForEach-Object {$roots.Add((Join-Path $_.FullName 'bin'))} }}
 }
 $services=@(Get-CimInstance Win32_Service -Filter "Name LIKE 'postgresql%'" -ErrorAction SilentlyContinue)
 foreach($svc in $services){
   if($svc.PathName -match '^(?:"([^"]+)"|([^\s]+))'){ $exe=if($Matches[1]){$Matches[1]}else{$Matches[2]};if($exe){$roots.Add((Split-Path -Parent $exe))} }
 }
 foreach($root in @('HKLM:\SOFTWARE\PostgreSQL\Installations','HKLM:\SOFTWARE\WOW6432Node\PostgreSQL\Installations')){
   if(Test-Path $root){Get-ChildItem $root -ErrorAction SilentlyContinue | ForEach-Object{$p=Get-ItemProperty $_.PSPath;if($p.'Base Directory'){$roots.Add((Join-Path $p.'Base Directory' 'bin'))}}}
 }
 $candidate=@($roots | Select-Object -Unique | Where-Object {(Test-Path -LiteralPath (Join-Path $_ 'postgres.exe')) -and (Test-Path -LiteralPath (Join-Path $_ 'pg_isready.exe'))})
 if(!$candidate -and !$services){return [pscustomobject]@{State='Missing';Message='PostgreSQL Server tapılmadı.';Bin='';Port=$port}}
 foreach($bin in $candidate){
   try{
     $version=(& (Join-Path $bin 'postgres.exe') --version | Out-String).Trim()
     if($version -notmatch 'PostgreSQL\)\s+(\d+)\.') {continue}
     if([int]$Matches[1] -lt 18){continue}
     & (Join-Path $bin 'pg_isready.exe') -h 127.0.0.1 -p $port -t 2 -q
     if($LASTEXITCODE -eq 0){return [pscustomobject]@{State='Ready';Message="PostgreSQL ($version), 127.0.0.1:$port bağlantı qəbul edir. Tətbiq hesabı ayrıca yoxlanılır.";Bin=$bin;Port=$port}}
     $state=if($LASTEXITCODE -eq 1){'Rejecting'}else{'NoResponse'}
     return [pscustomobject]@{State=$state;Message="PostgreSQL quraşdırılıb, lakin $port portunda hazır bağlantı yoxdur. Xidməti və portu yoxlayın; təkrar quraşdırma edilmir.";Bin=$bin;Port=$port}
   }catch{}
 }
 [pscustomobject]@{State='Unsupported';Message='PostgreSQL xidməti və ya köhnə versiya aşkarlandı. PostgreSQL 18+ serveri və düzgün portu təsdiqləyin; avtomatik ikinci instans yaradılmır.';Bin='';Port=$port}
}
$script:pgPort=5432
$script:pgReady=$false
function Show-PostgreSQLCheck {
 $pgForm=[Windows.Forms.Form]::new();$pgForm.Text='Rahat İdarə · Sistem və bağlantı';$pgForm.ClientSize=[Drawing.Size]::new(790,600);$pgForm.StartPosition='CenterParent';$pgForm.FormBorderStyle='FixedDialog';$pgForm.MaximizeBox=$false;$pgForm.MinimizeBox=$false;$pgForm.BackColor=[Drawing.ColorTranslator]::FromHtml('#F1F5F9');if($icon){$pgForm.Icon=$icon}
 $pgLeft=[Windows.Forms.Panel]::new();$pgLeft.SetBounds(0,0,264,600);$pgLeft.BackColor=[Drawing.ColorTranslator]::FromHtml('#10233F');$pgForm.Controls.Add($pgLeft);$pgAccent=[Windows.Forms.Panel]::new();$pgAccent.SetBounds(0,0,264,4);$pgAccent.BackColor=[Drawing.ColorTranslator]::FromHtml('#5EA2EF');$pgLeft.Controls.Add($pgAccent)
 $pgBrand=[Windows.Forms.PictureBox]::new();$pgBrand.SetBounds(39,30,186,108);$pgBrand.SizeMode='Zoom';$pgBrand.BackColor=[Drawing.Color]::White;$pgBrand.Image=$logo.Image;$pgLeft.Controls.Add($pgBrand)
 $brandTitle=Add-Text $pgLeft 'Rahat İdarə' 18 154 228 35 19 '#FFFFFF' $true;$brandTitle.TextAlign='MiddleCenter'
 $brandSub=Add-Text $pgLeft 'Sistem yoxlaması' 18 193 228 28 13 '#9CC7FF' $true;$brandSub.TextAlign='MiddleCenter'
 $brandVer=Add-Text $pgLeft ('Versiya '+$setupVersion) 18 226 228 25 10 '#C5D3E6' $true;$brandVer.TextAlign='MiddleCenter'
 $brandLine=[Windows.Forms.Panel]::new();$brandLine.SetBounds(50,267,164,1);$brandLine.BackColor=[Drawing.ColorTranslator]::FromHtml('#395373');$pgLeft.Controls.Add($brandLine)
 $brandDept=Add-Text $pgLeft 'İKT Departamenti' 24 287 216 28 11 '#FFFFFF' $true;$brandDept.TextAlign='MiddleCenter'
 $brandText=Add-Text $pgLeft 'WINDOWS x64 • MƏLUMAT BAZASI' 18 540 228 32 8 '#C5D3E6' $false;$brandText.TextAlign='MiddleCenter'
 $pgRight=[Windows.Forms.Panel]::new();$pgRight.SetBounds(264,0,526,600);$pgRight.BackColor=[Drawing.Color]::White;$pgForm.Controls.Add($pgRight)
 [void](Add-Text $pgRight 'QURAŞDIRMA MƏRKƏZİ    •    BAĞLANTI' 34 25 458 24 9 '#2563B7' $true)
 [void](Add-Text $pgRight 'Sistem və bağlantı yoxlaması' 34 56 458 40 17 '#172B46' $true)
 [void](Add-Text $pgRight 'Windows, WebView2, baza serveri və tətbiq hesabı bir paneldə.' 34 101 458 44 10 '#52667E' $false)
 $systemPanel=[Windows.Forms.Panel]::new();$systemPanel.SetBounds(34,148,458,108);$systemPanel.BackColor=[Drawing.ColorTranslator]::FromHtml('#F3F6FA');$pgRight.Controls.Add($systemPanel)
 [void](Add-Text $systemPanel '01  SİSTEM VƏ KOMPONENTLƏR' 16 8 426 20 9 '#2563B7' $true)
 [void](Add-Text $systemPanel ($osResult+' · Build '+$build+' · '+$arch) 16 29 426 27 9 '#172B46' $false)
 [void](Add-Text $systemPanel $webResult 16 58 426 42 9 '#172B46' $false)
 $advanced=[Windows.Forms.CheckBox]::new();$advanced.SetBounds(34,267,306,28);$advanced.Text='Fərqli portu yoxla (əlavə seçim)';$advanced.Font=[Drawing.Font]::new('Segoe UI',9);$advanced.ForeColor=[Drawing.ColorTranslator]::FromHtml('#52667E');$advanced.Checked=$script:pgPort -ne 5432;$pgRight.Controls.Add($advanced)
 $portBox=[Windows.Forms.NumericUpDown]::new();$portBox.SetBounds(374,267,118,28);$portBox.Minimum=1;$portBox.Maximum=65535;$portBox.Value=$script:pgPort;$portBox.Enabled=$advanced.Checked;$portBox.Font=[Drawing.Font]::new('Segoe UI',10);$pgRight.Controls.Add($portBox)
 [void](Add-Text $pgRight 'Yalnız yoxlama portudur; server ayarı dəyişmir.' 34 299 458 25 9 '#52667E' $false)
 $serverPanel=[Windows.Forms.Panel]::new();$serverPanel.SetBounds(34,330,458,77);$serverPanel.BackColor=[Drawing.ColorTranslator]::FromHtml('#F3F6FA');$pgRight.Controls.Add($serverPanel)
 $serverTitle=Add-Text $serverPanel '02  SERVER VƏ PORT' 16 8 426 20 9 '#2563B7' $true
 $result=Add-Text $serverPanel '' 16 30 426 43 9 '#172B46' $false
 $appPanel=[Windows.Forms.Panel]::new();$appPanel.SetBounds(34,416,458,77);$appPanel.BackColor=[Drawing.ColorTranslator]::FromHtml('#F3F6FA');$pgRight.Controls.Add($appPanel)
 [void](Add-Text $appPanel '03  TƏTBİQ HESABI VƏ BAZA' 16 8 426 20 9 '#2563B7' $true)
 $appResult=Add-Text $appPanel '' 16 30 426 42 9 '#172B46' $false
 function New-PgButton($text,$x,$width,$primaryStyle){$b=[Windows.Forms.Button]::new();$b.Text=$text;$b.SetBounds($x,531,$width,42);$b.Font=[Drawing.Font]::new('Segoe UI',10,[Drawing.FontStyle]::Bold);$b.FlatStyle='Flat';$b.FlatAppearance.BorderSize=if($primaryStyle){0}else{1};$b.FlatAppearance.BorderColor=[Drawing.ColorTranslator]::FromHtml('#CAD6E4');$b.BackColor=[Drawing.ColorTranslator]::FromHtml($(if($primaryStyle){'#2563B7'}else{'#FFFFFF'}));$b.ForeColor=[Drawing.ColorTranslator]::FromHtml($(if($primaryStyle){'#FFFFFF'}else{'#172B46'}));$b.Cursor=[Windows.Forms.Cursors]::Hand;$pgRight.Controls.Add($b);return $b}
 $pgFooter=[Windows.Forms.Panel]::new();$pgFooter.SetBounds(34,510,458,1);$pgFooter.BackColor=[Drawing.ColorTranslator]::FromHtml('#E1E8F0');$pgRight.Controls.Add($pgFooter)
 $check=New-PgButton 'Yenidən yoxla' 34 152 $true;$install=New-PgButton 'PostgreSQL quraşdır' 196 176 $false;$done=New-PgButton 'Bağla' 382 110 $false;$pgForm.AcceptButton=$check;$pgForm.CancelButton=$done
 $advanced.Add_CheckedChanged({if($state.Updating){return};$portBox.Enabled=$advanced.Checked;if(!$advanced.Checked){$portBox.Value=5432};$result.Text='Port seçimi dəyişdi. Yenidən yoxlayın.';$appResult.Text='Yoxlama gözlənilir.';$script:pgReady=$false;$install.Enabled=$false})
 $portBox.Add_ValueChanged({if($state.Updating){return};$result.Text='Port seçimi dəyişdi. Yenidən yoxlayın.';$appResult.Text='Yoxlama gözlənilir.';$script:pgReady=$false;$install.Enabled=$false})
 # Worker runspace performs service discovery and application preflight without blocking WinForms.
 $state=@{Worker=$null;Async=$null;Updating=$false;Started=$false;Selected=0;Result=$null;Stop=$false}
 $probeTimer=[Windows.Forms.Timer]::new();$probeTimer.Interval=120
 $workerCode={param($statusFunction,$port,$autoPort,$setupFile,$pgMode,$preview)
  $ErrorActionPreference='Stop';Set-Item -Path Function:Get-PostgreSQLStatus -Value ([scriptblock]::Create($statusFunction))
  if($pgMode -ne '1'){return [pscustomobject]@{State='NotRequired';Message='Bu paketdə PostgreSQL tələb olunmur.';Port=$port;AppReady=$true;AppMessage='Lokal baza rejimi.'}}
  $p=Get-PostgreSQLStatus $port
  if($autoPort -and $p.State -ne 'Ready'){
   try{$pgPids=@(Get-Process -Name postgres -ErrorAction SilentlyContinue|Select-Object -ExpandProperty Id);if($pgPids){$ports=@(Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue|Where-Object {$_.OwningProcess -in $pgPids}|Select-Object -ExpandProperty LocalPort -Unique|Select-Object -First 8);foreach($candidate in $ports){if($candidate -eq $port){continue};$c=Get-PostgreSQLStatus $candidate;if($c.State -eq 'Ready'){$p=$c;break}}}}catch{}
  }
  $appReady=$false;$appMessage='Server hazır olduqdan sonra yoxlanılacaq.'
  if($p.State -eq 'Ready' -and $preview -ne '1'){$probe=Start-Process -FilePath $setupFile -ArgumentList @('--check-postgres',[string]$p.Port) -WindowStyle Hidden -PassThru -Wait;$appReady=$probe.ExitCode -eq 0;$appMessage=if($appReady){'Bağlantı, baza sxemi və tətbiq hesabı təsdiqləndi.'}else{'Tətbiq hesabı və ya port konfiqurasiyası hazır deyil.'}}
  elseif($p.State -eq 'Ready'){$appMessage='Tətbiq hesabı quraşdırma zamanı yoxlanılacaq.'}
  [pscustomobject]@{State=$p.State;Message=$p.Message;Port=$p.Port;AppReady=$appReady;AppMessage=$appMessage}
 }
 $refresh={
   if($state.Worker){return};$state.Started=$true;$state.Selected=[int]$portBox.Value;$script:pgReady=$false;$check.Enabled=$false;$install.Enabled=$false;$advanced.Enabled=$false;$portBox.Enabled=$false;$result.Text='Server və port yoxlanılır…';$appResult.Text='Tətbiq bağlantısı yoxlanılır…';$result.ForeColor=[Drawing.ColorTranslator]::FromHtml('#52667E');$appResult.ForeColor=$result.ForeColor
   try{$state.Worker=[powershell]::Create();[void]$state.Worker.AddScript($workerCode.ToString()).AddArgument(${function:Get-PostgreSQLStatus}.ToString()).AddArgument($state.Selected).AddArgument(!$advanced.Checked).AddArgument($env:GS_SETUP).AddArgument($env:GS_POSTGRES_SETUP).AddArgument($env:GS_PREVIEW);$state.Async=$state.Worker.BeginInvoke();$probeTimer.Start()}catch{$result.Text='Yoxlama başladıla bilmədi.';$check.Enabled=$true;$advanced.Enabled=$true;if($state.Worker){$state.Worker.Dispose();$state.Worker=$null}}
 }
 $probeTimer.Add_Tick({
   if(!$state.Async -or !$state.Async.IsCompleted){return};$probeTimer.Stop()
   try{$items=@($state.Worker.EndInvoke($state.Async));$p=$items|Select-Object -Last 1;if(!$p -or !$p.State){throw 'Yoxlama nəticəsi yoxdur'};$state.Result=$p;$state.Updating=$true;$script:pgPort=[int]$p.Port;$portBox.Value=$script:pgPort;$state.Updating=$false;$script:pgReady=[bool]$p.AppReady;$result.Text=$p.Message;$appResult.Text=$p.AppMessage;$result.ForeColor=[Drawing.ColorTranslator]::FromHtml($(if($p.State -in @('Ready','NotRequired')){'#197344'}else{'#933629'}));$appResult.ForeColor=[Drawing.ColorTranslator]::FromHtml($(if($p.AppReady){'#197344'}else{'#933629'}));$install.Enabled=$p.State -eq 'Missing' -and $env:GS_PREVIEW -ne '1'}catch{$result.Text='Bağlantı yoxlaması tamamlanmadı.';$appResult.Text='Yenidən yoxlayın.';$install.Enabled=$false}finally{$state.Worker.Dispose();$state.Worker=$null;$state.Async=$null;$check.Enabled=$true;$advanced.Enabled=$true;$portBox.Enabled=$advanced.Checked}
 })
 $check.Add_Click($refresh);$done.Add_Click({$pgForm.Close()});$pgForm.Add_Shown({&$refresh})
 $install.Add_Click({
   $p=Get-PostgreSQLStatus ([int]$portBox.Value)
   if($p.State -ne 'Missing'){&$refresh;return}
   $winget=Get-Command winget.exe -ErrorAction SilentlyContinue
   if(!$winget){$result.Text='Windows Package Manager yoxdur. Rəsmi PostgreSQL quraşdırıcısını postgresql.org saytından əldə edin.';return}
   $answer=[Windows.Forms.MessageBox]::Show($pgForm,'PostgreSQL 18 rəsmi interaktiv quraşdırıcısı açılacaq. Administrator şifrəsini və portu özünüz təyin edin. Davam edilsin?','PostgreSQL',[Windows.Forms.MessageBoxButtons]::YesNo,[Windows.Forms.MessageBoxIcon]::Question)
   if($answer -ne [Windows.Forms.DialogResult]::Yes){return}
   $install.Enabled=$false;$result.Text='Rəsmi PostgreSQL quraşdırıcısı başladılır...'
   try{$proc=Start-Process -FilePath $winget.Source -ArgumentList @('install','--id','PostgreSQL.PostgreSQL.18','--exact','--source','winget','--interactive') -WindowStyle Normal -PassThru -Wait;if($proc.ExitCode -ne 0){$result.Text='PostgreSQL quraşdırılması təsdiqlənmədi. Yenidən yoxlayın.';return}}
   catch{$result.Text='Rəsmi PostgreSQL quraşdırıcısı açıla bilmədi.';return}
   &$refresh
 })
 [void]$pgForm.ShowDialog($form);$probeTimer.Stop();$probeTimer.Dispose();if($state.Worker){$state.Worker.Stop();$state.Worker.Dispose()};$pgBrand.Image=$null;$pgForm.Dispose()
}
$checkLink.Add_LinkClicked({Show-PostgreSQLCheck})
$script:running=$false; $script:finished=$false; $script:proc=$null; $script:resultPath=$null
$timer=[System.Windows.Forms.Timer]::new(); $timer.Interval=250
function Complete-Setup($ok,$message) { $timer.Stop(); $script:running=$false; $script:finished=$true; $script:success=$ok; $progress.Visible=$false; $cancel.Visible=$false; $desktopCheck.Visible=$false; $checkLink.Visible=$false; $primary.Enabled=$true; $primary.Text=if($ok){'Bitir'}else{'Bağla'}; if($ok){ $stage.Text='QURAŞDIRMA MƏRKƏZİ     03 / 03 · TAMAMLANDI'; $heading.Text='Quraşdırma tamamlandı'; $description.Text='Rahat İdarə istifadəyə hazırdır.'; $details.Text='Proqramı Başlat menyusundan aça bilərsiniz.'; $launchCheck.Visible=$true; $status.Text='Uğurla tamamlandı' } else { $stage.Text='QURAŞDIRMA MƏRKƏZİ     03 / 03 · XƏTA'; $heading.Text='Quraşdırma tamamlanmadı'; $description.Text='Xəta baş verdi. Aşağıdakı məlumatı yoxlayın.'; $details.Visible=$false; $errorBox.Text=$message; $errorPanel.Visible=$true; $status.Text='Xəta' } }
$timer.Add_Tick({ try { if($env:GS_PREVIEW -eq '1'){ if([DateTime]::UtcNow -ge $script:previewUntil){ Complete-Setup $true '' }; return }; $script:proc.Refresh(); if($script:proc.HasExited){ $code=$script:proc.ExitCode; $message='Quraşdırma başa çatmadı. Yenidən cəhd edin.'; if(Test-Path -LiteralPath $script:resultPath){ $message=[IO.File]::ReadAllText($script:resultPath); Remove-Item -LiteralPath $script:resultPath -Force }; Complete-Setup ($code -eq 0) $message } } catch { Complete-Setup $false $_.Exception.Message } })
$primary.Add_Click({ if($script:finished){ if($script:success -and $launchCheck.Checked -and $env:GS_PREVIEW -ne '1'){ try { $app=Join-Path $env:LOCALAPPDATA 'Programs\GenclerSeheri\Gencler.exe'; Start-Process -FilePath $app -WorkingDirectory (Split-Path -Parent $app) } catch { $launchCheck.Visible=$false; Complete-Setup $false ("Proqram başlatılmadı: " + $_.Exception.Message); return } }; $form.Close(); return }; if($env:GS_POSTGRES_SETUP -eq '1' -and $env:GS_PREVIEW -ne '1'){if(!$script:pgReady){Show-PostgreSQLCheck;if(!$script:pgReady){return}};$env:GS_PG_PORT=[string]$script:pgPort}; $env:GS_DESKTOP=if($desktopCheck.Checked){'1'}else{'0'}; $desktopCheck.Visible=$false; $checkLink.Visible=$false; $script:running=$true; $primary.Enabled=$false; $cancel.Enabled=$false; $stage.Text='QURAŞDIRMA MƏRKƏZİ     02 / 03 · QURAŞDIRILIR'; $heading.Text='Quraşdırılır'; $description.Text='Zəhmət olmasa, quraşdırma tamamlanana qədər gözləyin.'; $details.Text='Bu proses bir neçə dəqiqə çəkə bilər.'; $status.Text='Davam edir...'; $progress.Visible=$true; try { if($env:GS_PREVIEW -eq '1'){ $script:previewUntil=[DateTime]::UtcNow.AddSeconds(2) } else { $script:resultPath=Join-Path ([IO.Path]::GetTempPath()) ('gencler-setup-' + [guid]::NewGuid().ToString('N') + '.txt'); $env:GS_SETUP_RESULT=$script:resultPath; $script:proc=Start-Process -FilePath $env:GS_SETUP -ArgumentList '--install-action' -PassThru }; $timer.Start() } catch { Complete-Setup $false $_.Exception.Message } })
if($build -lt 10240 -or $arch -ne 'AMD64'){ $status.Text='Sistem yoxlamasına baxın' }

$cancel.Add_Click({ $form.Close() }); $form.Add_FormClosing({ param($sender,$e) if($script:running){ $e.Cancel=$true } }); $form.AcceptButton=$primary; $form.CancelButton=$cancel
[void]$form.ShowDialog(); $timer.Dispose(); $form.Dispose()
