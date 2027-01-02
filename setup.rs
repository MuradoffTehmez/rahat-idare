#![windows_subsystem="windows"]
use std::{io::{self,Read,Seek,SeekFrom},fs::{self,File},process::Command,os::windows::process::CommandExt,path::PathBuf};
#[link(name="user32")]
extern "system"{fn MessageBoxW(w:isize,t:*const u16,c:*const u16,f:u32)->i32;}
fn msg(t:&str,f:u32)->i32{
 let wide=|s:&str|s.encode_utf16().chain([0]).collect::<Vec<_>>();
 unsafe{MessageBoxW(0,wide(t).as_ptr(),wide("Rahat İdarə – Gənclər Şəhəri • Setup").as_ptr(),f)}
}
fn ps(script:&str,path:&PathBuf)->io::Result<bool>{
 let exe=PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32/WindowsPowerShell/v1.0/powershell.exe");
 Ok(Command::new(exe).creation_flags(0x08000000).args(["-NoProfile","-NonInteractive","-Command",script]).env("GS_APP",path).status()?.success())
}
fn ps_checked(script:&str,path:&PathBuf)->io::Result<()>{ let exe=PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32/WindowsPowerShell/v1.0/powershell.exe"); let out=Command::new(exe).creation_flags(0x08000000).args(["-NoProfile","-NonInteractive","-EncodedCommand",&encoded(script)]).env("GS_APP",path).env("GS_SETUP_SOURCE",std::env::current_exe()?).env("GS_SUPPORT_PRIMARY",option_env!("GS_SUPPORT_PRIMARY").unwrap_or("")).env("GS_SUPPORT_SECONDARY",option_env!("GS_SUPPORT_SECONDARY").unwrap_or("")).output()?; if !out.status.success(){return Err(io::Error::other(format!("Qısayol və ya Windows qeydiyyatı tamamlanmadı ({}): {}",out.status,String::from_utf8_lossy(&out.stderr).trim())))} Ok(()) }
fn install(smoke:bool)->io::Result<()>{
 let mut src=File::open(std::env::current_exe()?)?;
 src.seek(SeekFrom::End(-16))?;
 let mut n=[0;8];src.read_exact(&mut n)?;let app=u64::from_le_bytes(n);
 src.read_exact(&mut n)?;let web=u64::from_le_bytes(n);
 src.seek(SeekFrom::End(-16-(app+web) as i64))?;
 let dir=if smoke{std::env::current_dir()?.join("Smoke")}else{PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Programs").join("GenclerSeheri")};
 fs::create_dir_all(&dir)?;
 let exe=dir.join("Gencler.exe");let tmp=dir.join(format!("new-{}.tmp",std::process::id()));
 if io::copy(&mut (&mut src).take(app),&mut File::create_new(&tmp)?)?!=app{return Err(io::Error::other("Fayl natamamdır"))}
 let check=r#"$id='\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';foreach($root in 'HKLM:\SOFTWARE\WOW6432Node','HKCU:\Software'){if((Get-ItemProperty ($root+$id) -ErrorAction SilentlyContinue).pv -gt '0.0.0.0'){exit 0}};exit 1"#;
 if !ps(check,&exe)?{
 if smoke{return Err(io::Error::other("WebView2 yoxdur"))}
 let w=dir.join(format!("WebView2-{}.exe",std::process::id()));
 io::copy(&mut src.take(web),&mut File::create_new(&w)?)?;
 if !ps(" $s=Get-AuthenticodeSignature -LiteralPath $env:GS_APP;if($s.Status -ne 'Valid' -or $s.SignerCertificate.Subject -notlike 'CN=Microsoft Corporation,*'){exit 1}",&w)?{return Err(io::Error::other("Microsoft imzası təsdiqlənmədi"))}
 Command::new(&w).args(["/silent","/install"]).status()?;fs::remove_file(w)?;
 if !ps(check,&exe)?{return Err(io::Error::other("WebView2 quraşdırılmadı"))}
 }
 let loader=dir.join("WebView2Loader.dll");
 let dll_tmp=dir.join(format!("loader-{}.tmp",std::process::id()));
 fs::write(&dll_tmp,include_bytes!("WebView2Loader.dll"))?;
 fs::rename(dll_tmp,loader)?;
 // A PostgreSQL trial installer refuses to replace the working app unless DB-role, schema and active admin are verified.
 if !smoke && option_env!("GS_POSTGRES_SETUP")==Some("1") {
  let mut check_cmd=Command::new(&tmp);check_cmd.creation_flags(0x08000000).arg("--postgres-check");if let Ok(port)=std::env::var("GS_PG_PORT"){check_cmd.arg(port);}let ready=check_cmd.status()?;
  if !ready.success(){let _=fs::remove_file(&tmp);return Err(io::Error::other("PostgreSQL tətbiq bağlantısı və administrator hesabı hazır deyil. Mövcud proqram qorundu."))}
 }
 fs::rename(tmp,&exe)?;
 fs::write(dir.join("Uninstall.exe"),include_bytes!("uninstaller-stub.exe"))?;
 if !smoke {ps_checked(r#"
 $ErrorActionPreference='Stop'; [Console]::OutputEncoding=[Text.UTF8Encoding]::new($false); trap { [Console]::Error.WriteLine($_.Exception.Message); exit 1 }; $env:GS_APP=[IO.Path]::GetFullPath($env:GS_APP)
 $dir=Split-Path -Parent $env:GS_APP
 $programs=[Environment]::GetFolderPath('Programs')
 $w=New-Object -ComObject WScript.Shell
 $path=Join-Path $programs 'Gencler Seheri.lnk'
 $l=$w.CreateShortcut($path)
 if((Test-Path -LiteralPath $path) -and (!$l.TargetPath -or [IO.Path]::GetFullPath($l.TargetPath) -ne $env:GS_APP)){throw 'Start menyusunda eyni adlı başqa proqram var'}
 $l.TargetPath=$env:GS_APP;$l.WorkingDirectory=$dir;$l.IconLocation=$env:GS_APP+',0';$l.Save()
 if($env:GS_DESKTOP -eq '1'){ $dp=Join-Path ([Environment]::GetFolderPath('Desktop')) 'Gencler Seheri.lnk'; $d=$w.CreateShortcut($dp); if((Test-Path -LiteralPath $dp) -and (!$d.TargetPath -or [IO.Path]::GetFullPath($d.TargetPath) -ne $env:GS_APP)){throw 'İş masasında eyni adlı başqa qısayol var'}; $d.TargetPath=$env:GS_APP; $d.WorkingDirectory=$dir; $d.IconLocation=$env:GS_APP+',0'; $d.Save() }

 $key='HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\az.gencler.local'
 New-Item -Path $key -Force|Out-Null
 # Record installed program files only, not setup downloads, databases or documents.
 $sizeBytes=0L
 foreach($file in @($env:GS_APP,(Join-Path $dir 'WebView2Loader.dll'),(Join-Path $dir 'Uninstall.exe'))){
     $sizeBytes+=[long](Get-Item -LiteralPath $file -ErrorAction Stop).Length
 }
 $sizeKiB=[int][Math]::Min([long][int]::MaxValue,[Math]::Ceiling($sizeBytes/1024.0))
 $repo='https://github.com/MuradoffTehmez/rahat-idare'
 $comments='Bina, mənzil, sakin, RFID kartları, ödəniş və hesabatların vahid lokal idarəetmə proqramı. Müəllif: Muradov Təhməz.'
 $comments+=' Cahan İnşaat: *8575; İnşaat ofisi: +994 10 398 00 00.'
 $fields=@{
     DisplayName='Rahat İdarə – Gənclər Şəhəri'
     DisplayVersion='1.5.0'
     Publisher='Cahan İnşaat MMC'
     Comments=$comments
     Contact='İKT Departamenti'
     HelpLink=($repo+'/issues')
     URLInfoAbout='https://cahaninsaat.az/'
     URLUpdateInfo=($repo+'/releases')
     Readme=($repo+'/wiki')
     InstallDate=(Get-Date -Format 'yyyyMMdd')
     InstallSource=(Split-Path -Parent $env:GS_SETUP_SOURCE)
     InstallLocation=$dir
     RegCompany='Cahan İnşaat MMC'
     RegOwner=[Environment]::UserName
     DisplayIcon=$env:GS_APP+',0'
     UninstallString=('"'+(Join-Path $dir 'Uninstall.exe')+'"')
 }
 $fields['HelpTelephone']='+994 10 398 00 00'
 foreach($k in $fields.Keys){New-ItemProperty -Path $key -Name $k -Value $fields[$k] -PropertyType String -Force|Out-Null}
 New-ItemProperty -Path $key -Name EstimatedSize -Value $sizeKiB -PropertyType DWord -Force|Out-Null
 foreach($k in 'NoModify','NoRepair'){New-ItemProperty -Path $key -Name $k -Value 1 -PropertyType DWord -Force|Out-Null}
 $registered=Get-ItemProperty -Path $key
 foreach($k in $fields.Keys){if([string]$registered.$k -ne [string]$fields[$k]){throw ('Windows qeydiyyat sahəsi yoxlanılmadı: '+$k)}}
 if($registered.EstimatedSize -ne $sizeKiB -or !(Test-Path -LiteralPath $path)){throw 'Qeydiyyat və ya Start qısayolu yoxlanılmadı'}
 "#,&exe)?;}
 Ok(())
}
fn encoded(script:&str)->String { let bytes:Vec<u8>=script.encode_utf16().flat_map(|c| c.to_le_bytes()).collect(); let alphabet=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"; let mut out=String::new(); for c in bytes.chunks(3) { let n=((c[0] as u32)<<16)|((c.get(1).copied().unwrap_or(0) as u32)<<8)|(c.get(2).copied().unwrap_or(0) as u32); out.push(alphabet[((n>>18)&63) as usize] as char); out.push(alphabet[((n>>12)&63) as usize] as char); out.push(if c.len()>1 {alphabet[((n>>6)&63) as usize] as char} else {'='}); out.push(if c.len()>2 {alphabet[(n&63) as usize] as char} else {'='}); } out }
fn wizard(preview:bool)->io::Result<()> { let dir=std::env::temp_dir().join(format!("GenclerWizard-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos())); fs::create_dir(&dir)?; let logo=dir.join("brand.png"); let icon=dir.join("wizard.ico"); let script=dir.join("wizard.ps1"); let result=(||->io::Result<()> { fs::write(&logo,include_bytes!("ui/brand.png"))?; fs::write(&icon,include_bytes!("icons/icon.ico"))?; let exe=PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32/WindowsPowerShell/v1.0/powershell.exe"); fs::write(&script,include_bytes!("setup-ui.ps1"))?; let status=Command::new(exe).creation_flags(0x08000000).args(["-NoProfile","-NonInteractive","-STA","-Command",r#"& ([scriptblock]::Create([IO.File]::ReadAllText($env:GS_WIZARD_SCRIPT,[Text.Encoding]::UTF8)))"#]).env("GS_WIZARD_SCRIPT",&script).env("GS_SETUP",std::env::current_exe()?).env("GS_LOGO",&logo).env("GS_ICON",&icon).env("GS_PREVIEW",if preview {"1"} else {"0"}).env("GS_POSTGRES_SETUP",option_env!("GS_POSTGRES_SETUP").unwrap_or("0")).status()?; if status.success(){Ok(())}else{Err(io::Error::other("Quraşdırma pəncərəsi açıla bilmədi"))} })(); let _=fs::remove_file(&logo); let _=fs::remove_file(&icon); let _=fs::remove_file(&script); let _=fs::remove_dir(&dir); result }
fn check_embedded(port:&str)->io::Result<i32>{
 let port=port.parse::<u16>().ok().filter(|p|*p>0).ok_or_else(||io::Error::other("Invalid PostgreSQL port"))?;
 let mut src=File::open(std::env::current_exe()?)?;let len=src.metadata()?.len();src.seek(SeekFrom::End(-16))?;let mut n=[0;8];src.read_exact(&mut n)?;let app=u64::from_le_bytes(n);src.read_exact(&mut n)?;let web=u64::from_le_bytes(n);
 let start=len.checked_sub(16).and_then(|x|x.checked_sub(app)).and_then(|x|x.checked_sub(web)).ok_or_else(||io::Error::other("Package length"))?;src.seek(SeekFrom::Start(start))?;
 let d=std::env::temp_dir().join(format!("RahatPgCheck-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));fs::create_dir(&d)?;let exe=d.join("Gencler.exe");let loader=d.join("WebView2Loader.dll");
 let result=(||->io::Result<i32>{let mut out=File::create_new(&exe)?;if io::copy(&mut src.take(app),&mut out)?!=app{return Err(io::Error::other("Package length"))}drop(out);fs::write(&loader,include_bytes!("WebView2Loader.dll"))?;let status=Command::new(&exe).creation_flags(0x08000000).arg("--postgres-check").arg(port.to_string()).status()?;Ok(status.code().unwrap_or(2))})();let _=fs::remove_file(&exe);let _=fs::remove_file(&loader);let _=fs::remove_dir(&d);result
}
fn main(){ let arg=std::env::args().nth(1).unwrap_or_default(); if arg=="--check-postgres"{std::process::exit(check_embedded(&std::env::args().nth(2).unwrap_or_default()).unwrap_or(4));} if arg=="--smoke" { if install(true).is_err(){std::process::exit(1)}; return } if arg=="--install-action" { if let Err(e)=install(false){ if let Some(path)=std::env::var_os("GS_SETUP_RESULT"){ if let Ok(mut f)=fs::OpenOptions::new().write(true).create_new(true).open(path){let _=std::io::Write::write_all(&mut f,e.to_string().as_bytes());} } std::process::exit(1); } return } if let Err(e)=wizard(arg=="--wizard-preview"){msg(&e.to_string(),16); std::process::exit(1);} }
