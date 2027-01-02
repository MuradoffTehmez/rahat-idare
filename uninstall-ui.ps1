$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Cahan -Name WizardIdentity -MemberDefinition '[System.Runtime.InteropServices.DllImport("shell32.dll", CharSet=System.Runtime.InteropServices.CharSet.Unicode)] public static extern int SetCurrentProcessExplicitAppUserModelID(string id);'
[void][Cahan.WizardIdentity]::SetCurrentProcessExplicitAppUserModelID('Cahan.GenclerSeheri.Uninstall')
[System.Windows.Forms.Application]::EnableVisualStyles()
function Remove-AppData($root) {
    $root=[IO.Path]::GetFullPath($root)
    $data=[IO.Path]::GetFullPath((Join-Path $root 'az.gencler.local'))
    if([IO.Path]::GetDirectoryName($data) -ne $root -or [IO.Path]::GetFileName($data) -ne 'az.gencler.local'){throw 'Məlumat qovluğu təsdiqlənmədi'}
    if(!(Test-Path -LiteralPath $data)){return}
    if((Get-Item -LiteralPath $data -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Məlumat qovluğu yönləndirilmiş yoldur'}
    $pending=[Collections.Generic.Stack[string]]::new()
    $pending.Push($data)
    while($pending.Count -gt 0){
        $parent=$pending.Pop()
        foreach($entry in Get-ChildItem -LiteralPath $parent -Force){
            if($entry.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Yönləndirilmiş fayl və ya qovluq aşkarlandı; məlumatlar silinmədi'}
            if($entry.PSIsContainer){$pending.Push($entry.FullName)}
        }
    }
    Remove-Item -LiteralPath $data -Recurse -Force -ErrorAction Stop
    if(Test-Path -LiteralPath $data){throw 'Yerli məlumatların silinməsi tamamlanmadı'}
}
function Add-Text($parent,$caption,$x,$y,$w,$h,$size,$color,$bold) { $l=[System.Windows.Forms.Label]::new(); $l.Text=$caption; $l.SetBounds($x,$y,$w,$h); $style=if($bold){[System.Drawing.FontStyle]::Bold}else{[System.Drawing.FontStyle]::Regular}; $l.Font=[System.Drawing.Font]::new('Segoe UI',[single]$size,$style); $l.ForeColor=[System.Drawing.ColorTranslator]::FromHtml($color); $l.BackColor=[System.Drawing.Color]::Transparent; $parent.Controls.Add($l); return $l }
$uninstallVersion='Müəyyən edilmədi'; try { if($env:GS_UNINSTALL_EXE -and (Test-Path -LiteralPath $env:GS_UNINSTALL_EXE)){ $v=(Get-Item -LiteralPath $env:GS_UNINSTALL_EXE).VersionInfo.ProductVersion; if($v -match '^\d+\.\d+\.\d+(?:\.\d+)?$'){ $uninstallVersion=$v } } } catch {}
$form=[System.Windows.Forms.Form]::new(); $form.Text='Rahat İdarə · Silinmə'; $form.ClientSize=[System.Drawing.Size]::new(790,486); $form.StartPosition='CenterScreen'; $form.FormBorderStyle='FixedDialog'; $form.MaximizeBox=$false; $form.MinimizeBox=$false; $form.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#F1F5F9')
$left=[System.Windows.Forms.Panel]::new(); $left.SetBounds(0,0,264,486); $left.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#10233F'); $form.Controls.Add($left)
$right=[System.Windows.Forms.Panel]::new(); $right.SetBounds(264,0,526,486); $right.BackColor=[System.Drawing.Color]::White; $form.Controls.Add($right); $brandAccent=[System.Windows.Forms.Panel]::new(); $brandAccent.SetBounds(0,0,264,4); $brandAccent.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#5EA2EF'); $left.Controls.Add($brandAccent)
$icon=$null; try{$icon=[System.Drawing.Icon]::ExtractAssociatedIcon($env:GS_UNINSTALL_EXE)}catch{}; $form.ShowIcon=$true; if($null -ne $icon){$form.Icon=$icon}; $logo=[System.Windows.Forms.PictureBox]::new(); $logo.SetBounds(39,30,186,108); $logo.SizeMode='Zoom'; $logo.BackColor=[System.Drawing.Color]::White; try { if($env:GS_UNINSTALL_LOGO -and (Test-Path -LiteralPath $env:GS_UNINSTALL_LOGO)){ $logo.Image=[System.Drawing.Image]::FromFile($env:GS_UNINSTALL_LOGO) } elseif($icon){ $logo.Image=$icon.ToBitmap() } } catch { if($icon){$logo.Image=$icon.ToBitmap()} }; $left.Controls.Add($logo)
$complex=Add-Text $left 'Rahat İdarə' 18 154 228 35 19 '#FFFFFF' $true; $complex.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$project=Add-Text $left 'Gənclər şəhəri' 18 193 228 28 13 '#C5D3E6' $true; $project.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$divider=[System.Windows.Forms.Panel]::new(); $divider.SetBounds(50,267,164,1); $divider.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#395373'); $left.Controls.Add($divider)
$tagline=Add-Text $left 'Yaşayış kompleksinin idarəetmə sistemi' 24 280 216 52 11 '#C5D3E6' $false; $tagline.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$versionLabel=Add-Text $left ('Versiya '+$uninstallVersion) 18 226 228 25 10 '#9CC7FF' $true; $versionLabel.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$dept=Add-Text $left 'İKT Departamenti' 24 338 216 28 11 '#FFFFFF' $true; $dept.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$platform=Add-Text $left 'WINDOWS x64  ·  YERLİ TƏTBİQ' 18 429 228 22 8 '#C5D3E6' $false; $platform.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$stage=Add-Text $right 'SİLMƏ MƏRKƏZİ     01 / 03 · HAZIRLIQ' 34 28 458 26 9 '#2563B7' $true
$stepLabels=@(); $stepNames= @('Hazırlıq','Silinir','Tamamlandı')
for($i=0;$i -lt 3;$i++){ $step=Add-Text $left $stepNames[$i] (14+$i*79) 383 76 34 8 '#C5D3E6' $true; $step.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter; $step.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#273F5C'); $stepLabels+=,$step }
function Update-StepVisual { $active=0; if($stage.Text -like '*02 / 03*'){$active=1}elseif($stage.Text -like '*03 / 03*'){$active=2}; for($j=0;$j -lt 3;$j++){ $tone=if($j -eq $active -and $stage.Text -like '*XƏTA*'){'#B42318'}elseif($j -lt $active){'#147C62'}elseif($j -eq $active){'#2563B7'}else{'#273F5C'}; $stepLabels[$j].BackColor=[System.Drawing.ColorTranslator]::FromHtml($tone); $stepLabels[$j].ForeColor=[System.Drawing.ColorTranslator]::FromHtml('#FFFFFF') } }
$stage.Add_TextChanged({Update-StepVisual}); Update-StepVisual

$heading=Add-Text $right 'Proqramı silmək' 34 59 458 42 18 '#172B46' $true
$description=Add-Text $right 'Rahat İdarəni bu kompüterdən silmək üçün uyğun rejimi seçin.' 34 109 458 46 11 '#52667E' $false
$details=Add-Text $right 'Silinməzdən əvvəl proqramı bağlayın.' 34 153 434 25 10 '#52667E' $false
$keep=[System.Windows.Forms.RadioButton]::new(); $keep.Text='Yalnız proqramı sil'; $keep.SetBounds(34,190,458,28); $keep.Font=[System.Drawing.Font]::new('Segoe UI',11,[System.Drawing.FontStyle]::Bold); $keep.ForeColor=[System.Drawing.ColorTranslator]::FromHtml('#172B46'); $keep.Checked=$true; $right.Controls.Add($keep)
$keepNote=Add-Text $right 'Yerli baza, hesablar, sənədlər və arxivlər saxlanılır.' 54 221 438 38 10 '#52667E' $false
$full=[System.Windows.Forms.RadioButton]::new(); $full.Text='Tam silmə'; $full.SetBounds(34,264,458,28); $full.Font=[System.Drawing.Font]::new('Segoe UI',11,[System.Drawing.FontStyle]::Bold); $full.ForeColor=[System.Drawing.ColorTranslator]::FromHtml('#B42318'); $right.Controls.Add($full)
$fullNote=Add-Text $right 'Baza, hesablar, sənədlər və arxivlər birdəfəlik silinir. Əlavə təsdiq tələb olunur.' 54 295 438 43 10 '#B42318' $false
$footerLine=[System.Windows.Forms.Panel]::new(); $footerLine.SetBounds(34,388,458,1); $footerLine.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#E1E8F0'); $right.Controls.Add($footerLine)
$status=Add-Text $right 'Hazırdır · Məlumatlar qorunacaq' 34 352 458 26 10 '#52667E' $false
$primary=[System.Windows.Forms.Button]::new(); $primary.SetBounds(334,416,158,42); $primary.Text='Sil'; $primary.Font=[System.Drawing.Font]::new('Segoe UI',10,[System.Drawing.FontStyle]::Bold); $primary.FlatStyle='Flat'; $primary.FlatAppearance.BorderSize=0; $primary.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#2563B7'); $primary.ForeColor=[System.Drawing.Color]::White; $primary.Cursor=[System.Windows.Forms.Cursors]::Hand; $right.Controls.Add($primary)
$cancel=[System.Windows.Forms.Button]::new(); $cancel.SetBounds(184,416,134,42); $cancel.Text='Ləğv et'; $cancel.Font=[System.Drawing.Font]::new('Segoe UI',10); $cancel.FlatStyle='Flat'; $cancel.FlatAppearance.BorderSize=1; $cancel.Cursor=[System.Windows.Forms.Cursors]::Hand; $cancel.FlatAppearance.BorderColor=[System.Drawing.ColorTranslator]::FromHtml('#CAD6E4'); $cancel.BackColor=[System.Drawing.Color]::White; $cancel.ForeColor=[System.Drawing.ColorTranslator]::FromHtml('#172B46'); $right.Controls.Add($cancel)
$full.Add_CheckedChanged({ if($script:done){return}; $primary.Text=if($full.Checked){'Tam sil'}else{'Sil'}; $primary.BackColor=[System.Drawing.ColorTranslator]::FromHtml($(if($full.Checked){'#B42318'}else{'#2563B7'})); $status.Text=if($full.Checked){'Diqqət · Məlumatlar birdəfəlik silinəcək'}else{'Hazırdır · Məlumatlar qorunacaq'}; $status.ForeColor=[System.Drawing.ColorTranslator]::FromHtml($(if($full.Checked){'#B42318'}else{'#52667E'})) })
$form.CancelButton=$cancel; $cancel.Add_Click({$form.Close()})
$errorBox=[System.Windows.Forms.TextBox]::new(); $errorBox.SetBounds(34,105,434,74); $errorBox.Multiline=$true; $errorBox.ReadOnly=$true; $errorBox.ScrollBars='Vertical'; $errorBox.Font=[System.Drawing.Font]::new('Segoe UI',10); $errorBox.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#FFF4F2'); $errorBox.ForeColor=[System.Drawing.ColorTranslator]::FromHtml('#842C26'); $errorBox.Visible=$false; $right.Controls.Add($errorBox)
$script:done=$false
$primary.Add_Click({
    if($script:done){$form.Close(); return}
    $purge=$full.Checked
    # Do not remove keys needed by PostgreSQL documents/archives. Database removal requires a separately verified recovery workflow.
    $registryPath=Join-Path $env:LOCALAPPDATA 'az.gencler.local\Registry'
    $pgKey=Get-ChildItem -LiteralPath $registryPath -Filter 'RahatPostgreSQL-Migration-*.key' -File -ErrorAction SilentlyContinue | Select-Object -First 1
    if($purge -and ($pgKey -or (Test-Path -LiteralPath (Join-Path $registryPath 'postgres-runtime.dpapi')))){
        $status.Text='PostgreSQL məlumatları və şifrələmə açarları qorunur.'
        $full.Checked=$false
        $keep.Checked=$true
        [void][System.Windows.Forms.MessageBox]::Show($form,'PostgreSQL bazası və onun şifrələmə açarları avtomatik silinmir. Proqramı məlumatları saxlayaraq silə bilərsiniz.','Məlumatların qorunması',[System.Windows.Forms.MessageBoxButtons]::OK,[System.Windows.Forms.MessageBoxIcon]::Information)
        return
    }
    if($purge -and $env:GS_UNINSTALL_PREVIEW -ne '1'){
        $answer=[System.Windows.Forms.MessageBox]::Show($form,'Bütün yerli baza, hesablar, sənədlər və arxivlər birdəfəlik silinəcək. Davam edilsin?','Tam silməni təsdiqləyin',[System.Windows.Forms.MessageBoxButtons]::YesNo,[System.Windows.Forms.MessageBoxIcon]::Warning,[System.Windows.Forms.MessageBoxDefaultButton]::Button2)
        if($answer -ne [System.Windows.Forms.DialogResult]::Yes){return}
    }
    $keep.Enabled=$false; $full.Enabled=$false; $primary.Enabled=$false; $cancel.Enabled=$false; $stage.Text='SİLMƏ MƏRKƏZİ     02 / 03 · SİLİNİR'; $heading.Text='Silinir'; $status.Text='Davam edir...'; $errorBox.Visible=$false; $description.Visible=$true; $details.Visible=$true; $form.Refresh()
    try {
        if($env:GS_UNINSTALL_PREVIEW -ne '1'){
            $dir=Join-Path $env:LOCALAPPDATA 'Programs\GenclerSeheri'; $key='HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\az.gencler.local';
            if((Get-ItemProperty -LiteralPath $key).InstallLocation -ne $dir){throw 'Quraşdırma yolu fərqlidir'}
            if((Get-Item -LiteralPath $dir).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Yol təsdiqlənmədi'}
            $app=Join-Path $dir 'Gencler.exe'; if(Get-Process Gencler -ErrorAction SilentlyContinue | Where-Object Path -eq $app){throw 'Proqramı bağlayın və yenidən cəhd edin'}
            if($purge){
                if(Get-Process Gencler -ErrorAction SilentlyContinue){throw 'Gənclər şəhəri proqramının bütün pəncərələrini bağlayın'}
                Remove-AppData $env:LOCALAPPDATA
            }
            $shell=New-Object -ComObject WScript.Shell;
            foreach($folder in 'Programs','Desktop'){ $shortcut=Join-Path ([Environment]::GetFolderPath($folder)) 'Gencler Seheri.lnk'; if((Test-Path -LiteralPath $shortcut) -and $shell.CreateShortcut($shortcut).TargetPath -eq $app){Remove-Item -LiteralPath $shortcut} }
            foreach($name in 'Gencler.exe','WebView2Loader.dll'){ $file=Join-Path $dir $name; if(Test-Path -LiteralPath $file -PathType Leaf){Remove-Item -LiteralPath $file} }
            Remove-Item -LiteralPath $key;
        }
        $script:done=$true; $stage.Text='SİLMƏ MƏRKƏZİ     03 / 03 · TAMAMLANDI'; $heading.Text='Silinmə tamamlandı'; $description.Text='Rahat İdarə tətbiqi silindi.'; $details.Text=if($purge){'Proqram və bütün yerli məlumatlar silindi.'}else{'Yerli baza, hesablar, sənədlər və arxivlər saxlanıldı.'}; $keep.Visible=$false; $full.Visible=$false; $keepNote.Visible=$false; $fullNote.Visible=$false; $status.Text='Tamamlandı'; $status.ForeColor=[System.Drawing.ColorTranslator]::FromHtml('#2563B7'); $primary.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#2563B7'); $primary.Text='Bağla'; $cancel.Visible=$false; if($env:GS_UNINSTALL_PREVIEW -eq '1'){$heading.Text='Önizləmə tamamlandı'; $description.Text='Heç bir fayl silinmədi.'; $details.Text='Bu yalnız görünüş sınağıdır.'}; $form.Refresh()
    } catch {
        $stage.Text='SİLMƏ MƏRKƏZİ     03 / 03 · XƏTA'; $heading.Text='Silmək mümkün olmadı'; $description.Visible=$false; $details.Visible=$false; $errorBox.Text=$_.Exception.Message; $errorBox.Visible=$true; $status.Text='Yenidən cəhd edə bilərsiniz'; $primary.Text='Yenidən cəhd et'; $cancel.Enabled=$true; $keep.Enabled=$true; $full.Enabled=$true;
    }
    $primary.Enabled=$true;
})
[void]$form.ShowDialog()
if ($script:done) { exit 0 } else { exit 1 }
