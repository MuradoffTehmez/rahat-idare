#![windows_subsystem="windows"]
use std::{io::{self,Read,Seek,SeekFrom},fs::{self,File},process::Command,os::windows::process::CommandExt,path::PathBuf};
#[link(name="user32")]
extern "system"{fn MessageBoxW(w:isize,t:*const u16,c:*const u16,f:u32)->i32;}
fn msg(t:&str,f:u32)->i32{
 let wide=|s:&str|s.encode_utf16().chain([0]).collect::<Vec<_>>();
 unsafe{MessageBoxW(0,wide(t).as_ptr(),wide("Gənclər şəhəri • Setup").as_ptr(),f)}
}
fn ps(script:&str,path:&PathBuf)->io::Result<bool>{
 let exe=PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32/WindowsPowerShell/v1.0/powershell.exe");
 Ok(Command::new(exe).creation_flags(0x08000000).args(["-NoProfile","-NonInteractive","-Command",script]).env("GS_APP",path).status()?.success())
}
fn install(smoke:bool)->io::Result<()>{
 let mut src=File::open(std::env::current_exe()?)?;
 src.seek(SeekFrom::End(-16))?;
 let mut n=[0;8];src.read_exact(&mut n)?;let app=u64::from_le_bytes(n);
 src.read_exact(&mut n)?;let web=u64::from_le_bytes(n);
 src.seek(SeekFrom::End(-16-(app+web) as i64))?;
 let dir=if smoke{std::env::current_dir()?.join("Smoke")}else{PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("Programs/GenclerSeheri")};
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
 fs::rename(tmp,&exe)?;
 if !smoke && !ps(r#"$ErrorActionPreference='Stop';$w=New-Object -ComObject WScript.Shell;$l=$w.CreateShortcut([IO.Path]::Combine([Environment]::GetFolderPath('Programs'),'Gencler Seheri.lnk'));$l.TargetPath=$env:GS_APP;$l.Save()"#,&exe)?{return Err(io::Error::other("Start menyusu"))}
 Ok(())
}
fn main(){
 let smoke=std::env::args().nth(1).as_deref()==Some("--smoke");
 if !smoke && msg("Gənclər şəhəri tətbiqi cari istifadəçi üçün quraşdırılsın? Lazım gələrsə Microsoft WebView2 də quraşdırılacaq. Yeniləmə zamanı tətbiqi bağlayın.",36)!=6{return}
 if let Err(e)=install(smoke){if !smoke{msg(&e.to_string(),16);}std::process::exit(1)}
 if !smoke{msg("Hazırdır. Start menyusundan Gencler Seheri seçin.",64);}
}
