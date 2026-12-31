#![windows_subsystem="windows"]
use std::{path::PathBuf,process::Command,os::windows::process::CommandExt};
#[link(name="user32")]
extern "system"{fn MessageBoxW(w:isize,t:*const u16,c:*const u16,f:u32)->i32;}
fn main(){
 let dir=PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Programs/GenclerSeheri");
 if std::env::current_exe().unwrap()!=dir.join("Uninstall.exe"){return}
 let wide=|s:&str|s.encode_utf16().chain([0]).collect::<Vec<_>>();
 unsafe{if MessageBoxW(0,wide("Gənclər şəhəri silinsin? Proqramı əvvəlcədən bağlayın. Baza, hesablar, sənədlər və arxivlər saxlanacaq.").as_ptr(),wide("Gənclər şəhəri").as_ptr(),36)!=6{return}}
 let ps=PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32/WindowsPowerShell/v1.0/powershell.exe");
 let script=r#"
 $ErrorActionPreference='Stop'
 Add-Type -AssemblyName System.Windows.Forms
 try {
 $dir=Join-Path $env:LOCALAPPDATA 'Programs\GenclerSeheri'
 $key='HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\az.gencler.local'
 if((Get-ItemProperty -LiteralPath $key).InstallLocation -ne $dir){throw 'Quraşdırma yolu fərqlidir'}
 if((Get-Item -LiteralPath $dir).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Yol təsdiqlənmədi'}
 $app=Join-Path $dir 'Gencler.exe'
 if(Get-Process Gencler -ErrorAction SilentlyContinue|Where-Object Path -eq $app){throw 'Proqramı bağlayın və yenidən cəhd edin'}
 $shortcut=Join-Path ([Environment]::GetFolderPath('Programs')) 'Gənclər şəhəri.lnk'
 if((Test-Path -LiteralPath $shortcut) -and (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut).TargetPath -eq $app){Remove-Item -LiteralPath $shortcut}
 foreach($name in 'Gencler.exe','WebView2Loader.dll','Uninstall.exe'){
 $file=Join-Path $dir $name
 if(Test-Path -LiteralPath $file -PathType Leaf){Remove-Item -LiteralPath $file}
 }
 Remove-Item -LiteralPath $key
 [void][Windows.Forms.MessageBox]::Show('Proqram silindi. Yerli məlumatlar saxlanıldı.','Gənclər şəhəri')
 }catch{[void][Windows.Forms.MessageBox]::Show($_.Exception.Message,'Gənclər şəhəri')}
 "#;
 Command::new(ps).creation_flags(0x08000000).args(["-NoProfile","-NonInteractive","-Command",script]).spawn().expect("PowerShell");
}
