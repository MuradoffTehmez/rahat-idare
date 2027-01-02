// DPAPI is used only in the local migration environment to verify and rewrap legacy data.
use anyhow::{ensure, Result};
use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};
use std::{
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};

pub fn unprotect(bytes: &[u8]) -> Result<Vec<u8>> {
    ensure!(!bytes.is_empty() && bytes.len() < 100_000_000);
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr() as *mut u8,
    };
    let mut out = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    unsafe {
        ensure!(
            CryptUnprotectData(&input, null_mut(), null(), null(), null(), 1, &mut out) != 0
                && !out.pbData.is_null(),
            "Legacy encrypted data cannot be opened under this Windows account"
        );
        let b = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
        let result = b.to_vec();
        b.fill(0);
        LocalFree(out.pbData.cast());
        Ok(result)
    }
}

pub fn protect(bytes: &[u8]) -> Result<Vec<u8>> {
    ensure!(
        !bytes.is_empty() && bytes.len() < 100_000_000,
        "Invalid encryption input"
    );
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr() as *mut u8,
    };
    let mut out = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    unsafe {
        ensure!(
            CryptProtectData(&input, null(), null(), null(), null(), 1, &mut out) != 0
                && !out.pbData.is_null(),
            "Windows key protection failed"
        );
        let b = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
        let result = b.to_vec();
        b.fill(0);
        LocalFree(out.pbData.cast());
        Ok(result)
    }
}

pub fn local_key(path: &Path) -> Result<[u8; 32]> {
    use aes_gcm::{Aes256Gcm, KeyInit};
    use rand_core::OsRng;
    use std::io::Write;
    if path.is_file() {
        let mut raw = unprotect(&std::fs::read(path)?)?;
        ensure!(raw.len() == 32, "Stored migration key invalid");
        let key: [u8; 32] = raw.as_slice().try_into()?;
        raw.fill(0);
        return Ok(key);
    }
    let key: [u8; 32] = Aes256Gcm::generate_key(&mut OsRng).into();
    let wrapped = protect(&key)?;
    let mut f = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?;
    f.write_all(&wrapped)?;
    f.sync_all()?;
    Ok(key)
}

pub fn verify(path: &Path) -> Result<()> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.execute_batch("PRAGMA query_only=ON; BEGIN")?;
    let raw: String = db.query_row("SELECT body FROM snapshot WHERE id=1", [], |r| r.get(0))?;
    let snapshot: serde_json::Value = serde_json::from_str(&raw)?;
    let docs = snapshot["docs"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Missing document index"))?;
    let mut stmt = db.prepare("SELECT idx,body FROM documents ORDER BY idx")?;
    let mut rows = stmt.query([])?;
    let mut verified = 0usize;
    while let Some(row) = rows.next()? {
        let index: usize = row.get(0)?;
        let encrypted: Vec<u8> = row.get(1)?;
        ensure!(
            index == verified && index < docs.len(),
            "Document index mismatch"
        );
        let mut plain = unprotect(&encrypted)?;
        let digest: String = Sha256::digest(&plain)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let ok = plain.starts_with(b"%PDF-") && docs[index][1].as_str() == Some(&digest);
        plain.fill(0);
        ensure!(ok, "Document integrity check failed");
        verified += 1;
    }
    ensure!(verified == docs.len(), "Document count mismatch");
    // Only counts are printed, never document names, content, hashes, or account records.
    println!("Decrypted and verified {verified} legacy PDF documents.");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use rand_core::{OsRng, RngCore};
    #[test]
    fn generated_keys_are_distinct_and_dpapi_roundtrip() -> Result<()> {
        let path = std::env::temp_dir().join(format!(
            "rahat-test-key-{}-{}.key",
            std::process::id(),
            OsRng.next_u64()
        ));
        let other = path.with_extension("second.key");
        let mut first = local_key(&path)?;
        let mut second = local_key(&other)?;
        let mut restored = local_key(&path)?;
        assert_ne!(first, second);
        assert_eq!(first, restored);
        first.fill(0);
        second.fill(0);
        restored.fill(0);
        std::fs::remove_file(path)?;
        std::fs::remove_file(other)?;
        Ok(())
    }
}
