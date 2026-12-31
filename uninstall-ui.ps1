$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
[System.Windows.Forms.Application]::EnableVisualStyles()
function Add-Text($parent,$caption,$x,$y,$w,$h,$size,$color,$bold) { $l=[System.Windows.Forms.Label]::new(); $l.Text=$caption; $l.SetBounds($x,$y,$w,$h); $style=if($bold){[System.Drawing.FontStyle]::Bold}else{[System.Drawing.FontStyle]::Regular}; $l.Font=[System.Drawing.Font]::new('Segoe UI',$size,$style); $l.ForeColor=[System.Drawing.ColorTranslator]::FromHtml($color); $parent.Controls.Add($l); return $l }
$form=[System.Windows.Forms.Form]::new(); $form.Text='Gənclər şəhəri - Silinmə'; $form.ClientSize=[System.Drawing.Size]::new(720,430); $form.StartPosition='CenterScreen'; $form.FormBorderStyle='FixedDialog'; $form.MaximizeBox=$false; $form.MinimizeBox=$false; $form.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#F2F5F8')
$left=[System.Windows.Forms.Panel]::new(); $left.SetBounds(24,24,226,382); $left.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#DCEBF7'); $form.Controls.Add($left)
$right=[System.Windows.Forms.Panel]::new(); $right.SetBounds(250,24,446,382); $right.BackColor=[System.Drawing.Color]::White; $form.Controls.Add($right)
try { $icon=[System.Drawing.Icon]::ExtractAssociatedIcon($env:GS_UNINSTALL_EXE); if($null -ne $icon){$form.Icon=$icon; $logo=[System.Windows.Forms.PictureBox]::new(); $logo.SetBounds(28,28,80,80); $logo.SizeMode='Zoom'; $logo.Image=$icon.ToBitmap(); $left.Controls.Add($logo)} } catch {}
[void](Add-Text $left 'Gənclər şəhəri' 28 135 165 66 18 '#20354A' $true)
[void](Add-Text $left 'Yaşayış kompleksinin idarəetmə sistemi' 28 208 170 62 10 '#52677D' $false)
[void](Add-Text $left 'İKT Departamenti' 28 331 170 24 9 '#52677D' $false)
$heading=Add-Text $right 'Proqramı silmək' 34 34 375 42 17 '#20354A' $true
$description=Add-Text $right 'Gənclər şəhəri tətbiqi bu kompüterdən silinəcək.' 34 88 366 60 10 '#52677D' $false
$details=Add-Text $right 'Baza, hesablar, sənədlər və arxivlər saxlanılacaq. Davam etməzdən əvvəl proqramı bağlayın.' 34 151 370 76 10 '#52677D' $false
$status=Add-Text $right 'Silməyə hazırsınız?' 34 268 365 25 9 '#52677D' $false
$primary=[System.Windows.Forms.Button]::new(); $primary.SetBounds(260,325,142,40); $primary.Text='Sil'; $primary.Font=[System.Drawing.Font]::new('Segoe UI',10,[System.Drawing.FontStyle]::Bold); $primary.BackColor=[System.Drawing.ColorTranslator]::FromHtml('#2176C7'); $primary.ForeColor=[System.Drawing.Color]::White; $primary.FlatStyle='Flat'; $primary.FlatAppearance.BorderSize=0; $right.Controls.Add($primary)
$cancel=[System.Windows.Forms.Button]::new(); $cancel.SetBounds(112,325,132,40); $cancel.Text='Ləğv et'; $cancel.Font=[System.Drawing.Font]::new('Segoe UI',10); $cancel.FlatStyle='Flat'; $cancel.FlatAppearance.BorderColor=[System.Drawing.ColorTranslator]::FromHtml('#CCD8E3'); $right.Controls.Add($cancel); $form.CancelButton=$cancel; $cancel.Add_Click({$form.Close()})
$script:done=$false
$primary.Add_Click({
    if($script:done){$form.Close(); return}
    $primary.Enabled=$false; $cancel.Enabled=$false; $status.Text='Silinir...'; $form.Refresh()
    try {
        if($env:GS_UNINSTALL_PREVIEW -ne '1'){
            $dir=Join-Path $env:LOCALAPPDATA 'Programs\GenclerSeheri'; $key='HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\az.gencler.local';
            if((Get-ItemProperty -LiteralPath $key).InstallLocation -ne $dir){throw 'Quraşdırma yolu fərqlidir'}
            if((Get-Item -LiteralPath $dir).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Yol təsdiqlənmədi'}
            $app=Join-Path $dir 'Gencler.exe'; if(Get-Process Gencler -ErrorAction SilentlyContinue | Where-Object Path -eq $app){throw 'Proqramı bağlayın və yenidən cəhd edin'}
            $shell=New-Object -ComObject WScript.Shell;
            foreach($folder in 'Programs','Desktop'){ $shortcut=Join-Path ([Environment]::GetFolderPath($folder)) 'Gencler Seheri.lnk'; if((Test-Path -LiteralPath $shortcut) -and $shell.CreateShortcut($shortcut).TargetPath -eq $app){Remove-Item -LiteralPath $shortcut} }
            foreach($name in 'Gencler.exe','WebView2Loader.dll'){ $file=Join-Path $dir $name; if(Test-Path -LiteralPath $file -PathType Leaf){Remove-Item -LiteralPath $file} }
            Remove-Item -LiteralPath $key;
        }
        $script:done=$true; $heading.Text='Silinmə tamamlandı'; $description.Text='Gənclər şəhəri tətbiqi silindi.'; $details.Text='Baza, hesablar, sənədlər və arxivlər saxlanıldı.'; $status.Text='Tamamlandı'; $primary.Text='Bağla'; $cancel.Visible=$false; if($env:GS_UNINSTALL_PREVIEW -eq '1'){$heading.Text='Önizləmə tamamlandı'; $description.Text='Heç bir fayl silinmədi.'; $details.Text='Bu yalnız görünüş sınağıdır.'}; $form.Refresh(); $msg=if($env:GS_UNINSTALL_PREVIEW -eq '1'){'Önizləmə: silinmə sınağı tamamlandı.'}else{'Proqram silindi. Yerli məlumatlar saxlanıldı.'}; [void][System.Windows.Forms.MessageBox]::Show($form,$msg,'Gənclər şəhəri',[System.Windows.Forms.MessageBoxButtons]::OK,[System.Windows.Forms.MessageBoxIcon]::Information)
    } catch {
        $heading.Text='Silmək mümkün olmadı'; $description.Text='Əməliyyat tamamlanmadı. Səbəb:'; $details.Text=$_.Exception.Message; $status.Text='Yenidən cəhd edə bilərsiniz'; $primary.Text='Yenidən cəhd et'; $cancel.Enabled=$true;
    }
    $primary.Enabled=$true;
})
[void]$form.ShowDialog()
if ($script:done) { exit 0 } else { exit 1 }