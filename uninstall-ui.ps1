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
function Add-Text($parent,$caption,$x,$y,$w,$h,$size,$color,$bold) { $l=[System.Windows.Forms.Label]::new(); $l.Text=$caption; $l.SetBounds($x,$y,$w,$h); $style=if($bold){[System.Drawing.FontStyle]::Bold}else{[System.Drawing.FontStyle]::Regular}; $l.Font=[System.Drawing.Font]::new('Segoe UI',$size,$style); $l.ForeColor=[System.Drawing.ColorTranslator]::FromHtml($color); $parent.Controls.Add($l); return $l }
$form=[System.Windows.Forms.Form]::new(); $form.Text='Gənclər şəhəri - Silinmə'; $form.ClientSize=[System.Drawing.Size]::new(720,430); $form.StartPosition='CenterScreen'; $form.FormBorderStyle='FixedDialog'; $form.MaximizeBox=$false; $form.MinimizeBox=$false; $form.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#F2F5F8')
$left=[System.Windows.Forms.Panel]::new(); $left.SetBounds(24,24,226,382); $left.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#DCEBF7'); $form.Controls.Add($left)
$right=[System.Windows.Forms.Panel]::new(); $right.SetBounds(250,24,446,382); $right.BackColor=[System.Drawing.Color]::White; $form.Controls.Add($right)
try { $icon=[System.Drawing.Icon]::ExtractAssociatedIcon($env:GS_UNINSTALL_EXE); if($null -ne $icon){$form.Icon=$icon; $logo=[System.Windows.Forms.PictureBox]::new(); $logo.SetBounds(28,22,170,100); $logo.SizeMode='Zoom'; $logo.Image=if($env:GS_UNINSTALL_LOGO -and (Test-Path -LiteralPath $env:GS_UNINSTALL_LOGO)){[System.Drawing.Image]::FromFile($env:GS_UNINSTALL_LOGO)}else{$icon.ToBitmap()}; $left.Controls.Add($logo)} } catch {}
$complex=Add-Text $left 'Gənclər şəhəri' 18 132 190 34 17 '#20354A' $true; $complex.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
$project=Add-Text $left 'Rahat İdarə' 18 174 190 28 13 '#52677D' $true; $project.TextAlign=[System.Drawing.ContentAlignment]::MiddleCenter
[void](Add-Text $left 'Yaşayış kompleksinin idarəetmə sistemi' 28 208 170 62 10 '#52677D' $false)
[void](Add-Text $left 'İKT Departamenti' 28 331 170 24 9 '#52677D' $false)
$heading=Add-Text $right 'Proqramı silmək' 34 34 375 42 17 '#20354A' $true
$description=Add-Text $right 'Gənclər şəhəri tətbiqi bu kompüterdən silinəcək.' 34 88 366 60 10 '#52677D' $false
$details=Add-Text $right 'Silmə növünü seçin. Tam silmə proqramın yaratdığı bütün yerli məlumatları geri qaytarılmayacaq şəkildə silir.' 34 145 370 57 10 '#52677D' $false
$keep=[System.Windows.Forms.RadioButton]::new(); $keep.Text='Yalnız proqramı sil (məlumatlar qalır)'; $keep.SetBounds(34,207,375,28); $keep.Font=[System.Drawing.Font]::new('Segoe UI',10); $keep.Checked=$true; $right.Controls.Add($keep)
$full=[System.Windows.Forms.RadioButton]::new(); $full.Text='Tam silmə (baza, hesablar, sənədlər, arxivlər)'; $full.SetBounds(34,238,380,28); $full.Font=[System.Drawing.Font]::new('Segoe UI',10); $full.ForeColor=[System.Drawing.ColorTranslator]::FromHtml('#B42318'); $right.Controls.Add($full)
$status=Add-Text $right 'Silməyə hazırsınız?' 34 268 365 25 9 '#52677D' $false
$primary=[System.Windows.Forms.Button]::new(); $primary.SetBounds(260,325,142,40); $primary.Text='Sil'; $primary.Font=[System.Drawing.Font]::new('Segoe UI',10,[System.Drawing.FontStyle]::Bold); $primary.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#2176C7'); $primary.ForeColor=[System.Drawing.Color]::White; $primary.FlatStyle='Flat'; $primary.FlatAppearance.BorderSize=0; $right.Controls.Add($primary)
$cancel=[System.Windows.Forms.Button]::new(); $cancel.SetBounds(112,325,132,40); $cancel.Text='Ləğv et'; $cancel.Font=[System.Drawing.Font]::new('Segoe UI',10); $cancel.FlatStyle='Flat'; $cancel.FlatAppearance.BorderColor=[System.Drawing.ColorTranslator]::FromHtml('#CCD8E3'); $right.Controls.Add($cancel); $form.CancelButton=$cancel; $cancel.Add_Click({$form.Close()})
$script:done=$false
$primary.Add_Click({
    if($script:done){$form.Close(); return}
    $purge=$full.Checked
    if($purge -and $env:GS_UNINSTALL_PREVIEW -ne '1'){
        $answer=[System.Windows.Forms.MessageBox]::Show($form,'Bütün yerli baza, hesablar, sənədlər və arxivlər birdəfəlik silinəcək. Davam edilsin?','Tam silməni təsdiqləyin',[System.Windows.Forms.MessageBoxButtons]::YesNo,[System.Windows.Forms.MessageBoxIcon]::Warning,[System.Windows.Forms.MessageBoxDefaultButton]::Button2)
        if($answer -ne [System.Windows.Forms.DialogResult]::Yes){return}
    }
    $keep.Enabled=$false; $full.Enabled=$false; $primary.Enabled=$false; $cancel.Enabled=$false; $status.Text='Silinir...'; $form.Refresh()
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
        $script:done=$true; $heading.Text='Silinmə tamamlandı'; $description.Text='Gənclər şəhəri tətbiqi silindi.'; $details.Text=if($purge){'Proqram və bütün yerli məlumatlar silindi.'}else{'Yerli baza, hesablar, sənədlər və arxivlər saxlanıldı.'}; $keep.Visible=$false; $full.Visible=$false; $status.Text='Tamamlandı'; $primary.Text='Bağla'; $cancel.Visible=$false; if($env:GS_UNINSTALL_PREVIEW -eq '1'){$heading.Text='Önizləmə tamamlandı'; $description.Text='Heç bir fayl silinmədi.'; $details.Text='Bu yalnız görünüş sınağıdır.'}; $form.Refresh(); $msg=if($env:GS_UNINSTALL_PREVIEW -eq '1'){'Önizləmə: silinmə sınağı tamamlandı.'}else{if($purge){'Proqram və bütün yerli məlumatlar silindi.'}else{'Proqram silindi. Yerli məlumatlar saxlanıldı.'}}; [void][System.Windows.Forms.MessageBox]::Show($form,$msg,'Gənclər şəhəri',[System.Windows.Forms.MessageBoxButtons]::OK,[System.Windows.Forms.MessageBoxIcon]::Information)
    } catch {
        $heading.Text='Silmək mümkün olmadı'; $description.Text='Əməliyyat tamamlanmadı. Səbəb:'; $details.Text=$_.Exception.Message; $status.Text='Yenidən cəhd edə bilərsiniz'; $primary.Text='Yenidən cəhd et'; $cancel.Enabled=$true; $keep.Enabled=$true; $full.Enabled=$true;
    }
    $primary.Enabled=$true;
})
[void]$form.ShowDialog()
if ($script:done) { exit 0 } else { exit 1 }