use serde_json::{json, Value};
use std::{path::{Path, PathBuf}, process::Command, os::windows::process::CommandExt};

const REPO: &str = "https://github.com/MuradoffTehmez/rahat-idare";
const COMPANY_SITE: &str = "https://cahaninsaat.az/";
fn product_url(key: &str) -> Option<String> {
    if key == "company" { return Some(COMPANY_SITE.to_owned()); }
    let suffix = match key {
        "repository" => "",
        "issues" => "/issues",
        "wiki" => "/wiki",
        "releases" => "/releases",
        "license" => "/blob/main/LICENSE",
        _ => return None,
    };
    Some(format!("{REPO}{suffix}"))
}

fn registration(exe: &Path) -> Value {
    let script = r#"[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$r=Get-ItemProperty -LiteralPath 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\az.gencler.local' -ErrorAction SilentlyContinue
if($r){[ordered]@{location=$r.InstallLocation;date=$r.InstallDate;source=$r.InstallSource;owner=$r.RegOwner;company=$r.RegCompany;version=$r.DisplayVersion}|ConvertTo-Json -Compress}"#;
    let Some(root) = std::env::var_os("SystemRoot") else { return Value::Null };
    let output = Command::new(PathBuf::from(root).join("System32/WindowsPowerShell/v1.0/powershell.exe"))
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(0x08000000).output();
    let Ok(output) = output else { return Value::Null };
    if !output.status.success() { return Value::Null; }
    let Ok(reg) = serde_json::from_slice::<Value>(&output.stdout) else { return Value::Null };
    let Some(location) = reg["location"].as_str() else { return Value::Null };
    let expected = Path::new(location).join("Gencler.exe");
    if !expected.to_string_lossy().eq_ignore_ascii_case(&exe.to_string_lossy()) { return Value::Null; }
    reg
}

fn program_bytes(exe: &Path, installed: bool) -> u64 {
    let mut total = std::fs::metadata(exe).map_or(0, |m| m.len());
    if installed {
        if let Some(dir) = exe.parent() {
            for file in ["WebView2Loader.dll", "Uninstall.exe"] {
                total = total.saturating_add(std::fs::metadata(dir.join(file)).map_or(0, |m| m.len()));
            }
        }
    }
    total
}

#[tauri::command]
pub async fn product_metadata() -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let reg = registration(&exe);
        let installed = !reg.is_null();
        Ok(json!({
            "name": "Rahat İdarə – Gənclər Şəhəri",
            "version": env!("CARGO_PKG_VERSION"),
            "identifier": "az.gencler.local",
            "publisher": "Cahan İnşaat MMC",
            "department": "İKT Departamenti",
            "author": "Muradov Təhməz",
            "description": "Bina, mənzil, sakin, RFID kartları, ödəniş və hesabatların vahid lokal idarəetmə proqramı.",
            "primary_phone": "*8575",
            "secondary_phone": "+994 10 398 00 00",
            "company_website": COMPANY_SITE,
            "platform": "Windows",
            "architecture": std::env::consts::ARCH,
            "stack": if cfg!(feature="postgres") { "Rust · Tauri · PostgreSQL · WebView2" } else { "Rust · Tauri · SQLite · WebView2" },
            "database": if cfg!(feature="postgres") { "PostgreSQL" } else { "SQLite" },
            "license": "Mənbə kodu görünən xüsusi lisenziya",
            "exe_name": exe.file_name().map(|s| s.to_string_lossy().into_owned()),
            "location": exe.parent().map(|s| s.to_string_lossy().into_owned()),
            "size_bytes": program_bytes(&exe, installed),
            "installed": installed,
            "install_date": reg.get("date"),
            "install_source": reg.get("source"),
            "registered_owner": reg.get("owner"),
            "registered_company": reg.get("company"),
            "registered_version": reg.get("version")
        }))
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn open_product_link(key: String) -> Result<(), String> {
    let url = product_url(&key).ok_or("Keçid tanınmır")?;
    let root = std::env::var_os("SystemRoot").ok_or("Windows qovluğu tapılmadı")?;
    Command::new(PathBuf::from(root).join("explorer.exe")).arg(url)
        .spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn product_links_are_fixed() {
        assert_eq!(product_url("repository").as_deref(), Some(REPO));
        assert_eq!(product_url("company").as_deref(), Some(COMPANY_SITE));
        assert_eq!(product_url("issues").unwrap(), format!("{REPO}/issues"));
        assert!(product_url("https://example.com").is_none());
        assert!(product_url("../").is_none());
    }
}
