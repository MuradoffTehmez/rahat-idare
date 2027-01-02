// Read-only pre-migration inventory. Outputs counts, never customer data or credentials.
use anyhow::{ensure, Result};
use rusqlite::{Connection, OpenFlags};
use std::{collections::BTreeSet, path::Path};

pub const TABLES: &[&str] = &[
    "users",
    "rights",
    "units",
    "snapshot",
    "documents",
    "cards",
    "rfid_intake",
    "mirror",
    "codes",
    "services",
    "bills",
    "payments",
    "parts",
    "audit",
    "enrollment",
    "staff_info",
    "staff_profile",
    "staff_requests",
    "staff_request_credentials",
    "staff_activation_state",
    "staff_recovery",
    "staff_invites",
    "staff_session_policy",
    "initial_codes",
    "approved_access",
    "backup_policy",
];

fn count(db: &Connection, sql: &str) -> Result<i64> {
    Ok(db.query_row(sql, [], |r| r.get(0))?)
}

fn inspect(db: &Connection) -> Result<bool> {
    let mut stmt = db.prepare(
        "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'",
    )?;
    let actual = stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<BTreeSet<_>>>()?;
    let expected = TABLES
        .iter()
        .map(|v| v.to_string())
        .collect::<BTreeSet<_>>();
    ensure!(
        actual == expected,
        "Legacy schema differs from migration inventory"
    );
    let integrity: String = db.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
    ensure!(integrity == "ok", "Legacy database integrity check failed");
    for table in TABLES {
        // Names are fixed by the allowlist above, not supplied by callers.
        println!(
            "{table}: {}",
            count(db, &format!("SELECT count(*) FROM {table}"))?
        );
    }
    let fk = count(db, "SELECT count(*) FROM pragma_foreign_key_check")?;
    let missing = count(db, "SELECT count(*) FROM units WHERE trim(coalesce(complex,''))='' OR trim(coalesce(building,''))='' OR trim(coalesce(block,''))='' OR trim(coalesce(floor,''))='' OR trim(coalesce(num,''))=''")?;
    let empty_codes = count(
        db,
        "SELECT count(*) FROM units WHERE trim(coalesce(code,''))=''",
    )?;
    let duplicate_codes = count(db, "SELECT count(*) FROM (SELECT complex,lower(code) FROM units WHERE trim(coalesce(code,''))<>'' GROUP BY complex,lower(code) HAVING count(*)>1)")?;
    let duplicate_addresses = count(db, "SELECT count(*) FROM (SELECT complex,building,block,floor,num FROM units GROUP BY complex,building,block,floor,num HAVING count(*)>1)")?;
    let empty_docs = count(db, "SELECT count(*) FROM documents WHERE length(body)=0")?;
    let bytes = count(db, "SELECT coalesce(sum(length(body)),0) FROM documents")?;
    println!("foreign_key_violations={fk}; incomplete_addresses={missing}; blank_codes={empty_codes}; duplicate_code_groups={duplicate_codes}; duplicate_addresses={duplicate_addresses}; empty_documents={empty_docs}; document_bytes={bytes}");
    Ok(fk == 0
        && missing == 0
        && empty_codes == 0
        && duplicate_codes == 0
        && duplicate_addresses == 0
        && empty_docs == 0)
}

pub fn run(path: &Path) -> Result<()> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.execute_batch("PRAGMA query_only=ON; BEGIN;")?;
    let ready = inspect(&db)?;
    db.execute_batch("ROLLBACK;")?;
    ensure!(ready, "Legacy records require explicit migration mapping");
    println!("Inventory checks passed; this is not a migration or a cutover.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_all_existing_tables_and_detects_code_conflicts() -> Result<()> {
        let db = Connection::open_in_memory()?;
        db.execute_batch(include_str!("../schema.sql"))?;
        assert!(inspect(&db)?);
        db.execute("INSERT INTO units(id,complex,building,block,floor,num,code) VALUES('one','test','B1','A','2','1','test-1'),('two','test','B2','A','2','1','test-1'),('three','test','B3','A','2','1','')", [])?;
        assert!(!inspect(&db)?);
        Ok(())
    }
}
