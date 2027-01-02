// Read-only installer preflight. No service, firewall, network or database changes.
use std::{
    path::PathBuf,
    process::{Command, Stdio},
};

#[derive(Debug, PartialEq, Eq)]
pub enum Readiness {
    Missing,
    Ready,
    Rejecting,
    NoResponse,
    ProbeFailed,
}

fn classify(code: Option<i32>) -> Readiness {
    match code {
        Some(0) => Readiness::Ready,
        Some(1) => Readiness::Rejecting,
        Some(2) => Readiness::NoResponse,
        _ => Readiness::ProbeFailed,
    }
}

pub fn discover_local(port: u16) -> Readiness {
    let Some(root) = std::env::var_os("ProgramFiles") else {
        return Readiness::Missing;
    };
    let bin = PathBuf::from(root)
        .join("PostgreSQL")
        .join("18")
        .join("bin");
    if !bin.join("postgres.exe").is_file() || !bin.join("pg_isready.exe").is_file() {
        return Readiness::Missing;
    }
    let mut cmd = Command::new(bin.join("pg_isready.exe"));
    cmd.args(["-h", "127.0.0.1", "-p", &port.to_string(), "-t", "2"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    match cmd.status() {
        Ok(status) => classify(status.code()),
        Err(_) => Readiness::ProbeFailed,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_missing_and_unavailable_service() {
        assert_eq!(classify(Some(0)), Readiness::Ready);
        assert_eq!(classify(Some(1)), Readiness::Rejecting);
        assert_eq!(classify(Some(2)), Readiness::NoResponse);
        assert_eq!(classify(None), Readiness::ProbeFailed);
        assert_ne!(classify(Some(2)), Readiness::Missing);
    }
}
