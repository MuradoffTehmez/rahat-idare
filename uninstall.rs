#![windows_subsystem = "windows"]
use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};
fn main() {
    let preview = std::env::args().any(|a| a == "--wizard-preview");
    let exe = std::env::current_exe().unwrap();
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
        .join("Programs")
        .join("GenclerSeheri");
    if !preview && exe != dir.join("Uninstall.exe") {
        std::process::exit(1)
    }
    let ps = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    let logo = std::env::temp_dir().join(format!("Gencler-Uninstall-{}-{}.png", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos())); if std::fs::OpenOptions::new().write(true).create_new(true).open(&logo).and_then(|mut f| std::io::Write::write_all(&mut f, include_bytes!("ui/brand.png"))).is_err() { std::process::exit(1); } let script = include_str!("uninstall-ui.ps1");
    let status = Command::new(&ps)
        .creation_flags(0x08000000)
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("GS_UNINSTALL_EXE", &exe).env("GS_UNINSTALL_LOGO", &logo)
        .env("GS_UNINSTALL_PREVIEW", if preview { "1" } else { "0" })
        .status();
    let _ = std::fs::remove_file(&logo); let status = match status {
        Ok(s) => s,
        Err(_) => std::process::exit(1),
    };
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1))
    }
    if preview {
        return;
    }
    let cleanup = r#"$ErrorActionPreference='Stop'; $p=Get-Process -Id ([int]$env:GS_PARENT_PID) -ErrorAction SilentlyContinue; if($p -and -not $p.WaitForExit(15000)){exit 1}; $dir=Join-Path $env:LOCALAPPDATA 'Programs\GenclerSeheri'; $expected=[IO.Path]::GetFullPath((Join-Path $dir 'Uninstall.exe')); if([IO.Path]::GetFullPath($env:GS_UNINSTALL_EXE) -ne $expected){exit 1}; if((Get-Item -LiteralPath $dir -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){exit 1}; for($i=0;$i -lt 20;$i++){if(-not (Test-Path -LiteralPath $expected -PathType Leaf)){exit 0}; try {Remove-Item -LiteralPath $expected -Force; exit 0} catch {Start-Sleep -Milliseconds 250}}; exit 1"#;
    if Command::new(&ps)
        .creation_flags(0x08000000)
        .args(["-NoProfile", "-NonInteractive", "-Command", cleanup])
        .env("GS_UNINSTALL_EXE", &exe).env("GS_UNINSTALL_LOGO", &logo)
        .env("GS_PARENT_PID", std::process::id().to_string())
        .spawn()
        .is_err()
    {
        std::process::exit(1)
    }
}
