// Exact typed row staging. Separate from operational data; never marks an app cutover completed.
use aes_gcm::{
    aead::{Aead, AeadCore, Payload},
    Aes256Gcm, KeyInit, Nonce,
};
use anyhow::{ensure, Result};
use postgres::Client;
use rand_core::OsRng;
use rusqlite::{types::ValueRef, Connection, OpenFlags};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, io::Read, path::Path};

pub fn source_hash(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1024 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    buf.fill(0);
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn payload(row: &rusqlite::Row<'_>, count: usize) -> Result<Vec<u8>> {
    let mut result = Vec::new();
    result.extend_from_slice(&(count as u32).to_le_bytes());
    for i in 1..=count {
        match row.get_ref(i)? {
            ValueRef::Null => result.push(0),
            ValueRef::Integer(x) => {
                result.push(1);
                result.extend_from_slice(&x.to_le_bytes());
            }
            ValueRef::Real(x) => {
                result.push(2);
                result.extend_from_slice(&x.to_bits().to_le_bytes());
            }
            ValueRef::Text(x) | ValueRef::Blob(x) => {
                result.push(if matches!(row.get_ref(i)?, ValueRef::Text(_)) {
                    3
                } else {
                    4
                });
                result.extend_from_slice(&(x.len() as u64).to_le_bytes());
                result.extend_from_slice(x);
            }
        }
    }
    Ok(result)
}

pub fn stage(
    db: &mut Client,
    source: &Path,
    tenant: &str,
    tenant_name: &str,
    key: &[u8; 32],
) -> Result<()> {
    ensure!(!tenant_name.trim().is_empty(), "Tenant name required");
    let source_digest = source_hash(source)?;
    let sqlite = Connection::open_with_flags(source, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    sqlite.execute_batch("PRAGMA query_only=ON; BEGIN")?;
    let integrity: String = sqlite.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
    ensure!(integrity == "ok", "Invalid legacy database");
    let mut table_stmt = sqlite.prepare(
        "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'",
    )?;
    let tables = table_stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<BTreeSet<_>>>()?;
    let expected = crate::migration_inventory::TABLES
        .iter()
        .map(|t| t.to_string())
        .collect::<BTreeSet<_>>();
    ensure!(tables == expected, "Unexpected legacy schema");
    let cipher =
        Aes256Gcm::new_from_slice(key).map_err(|_| anyhow::anyhow!("Invalid migration key"))?;
    let mut tx = db.transaction()?;
    tx.query_one(
        "SELECT set_config('rahat.tenant_id',($1::text)::uuid::text,true)",
        &[&tenant],
    )?;
    let version: i32 = tx
        .query_one("SELECT max(version) FROM rahat.schema_versions", &[])?
        .get(0);
    ensure!(version >= 3, "Migration staging schema missing");
    // Bootstrap only an explicitly selected tenant; never overwrite an existing tenant.
    tx.execute(
        "INSERT INTO rahat.tenants(id,name) VALUES(($1::text)::uuid,$2) ON CONFLICT(id) DO NOTHING",
        &[&tenant, &tenant_name],
    )?;
    let existing: String = tx
        .query_one(
            "SELECT name FROM rahat.tenants WHERE id=($1::text)::uuid",
            &[&tenant],
        )?
        .get(0);
    ensure!(existing == tenant_name, "Tenant name mismatch");
    let run:String=tx.query_one("INSERT INTO rahat.migration_runs(tenant_id,source_digest,status) VALUES(($1::text)::uuid,$2,'pending') RETURNING id::text",&[&tenant,&source_digest])?.get(0);
    let mut counts = serde_json::Map::new();
    let mut total = 0i64;
    for table in crate::migration_inventory::TABLES {
        // SQL identifiers are fixed source-schema allowlist, never customer-supplied.
        let mut statement =
            sqlite.prepare(&format!("SELECT rowid,* FROM {table} ORDER BY rowid"))?;
        let columns = statement
            .column_names()
            .into_iter()
            .skip(1)
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let columns_json = serde_json::to_string(&columns)?;
        let count: i64 =
            sqlite.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))?;
        tx.execute("INSERT INTO rahat.legacy_tables(tenant_id,migration_id,table_name,columns_json,row_count) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4,$5)",&[&tenant,&run,&table,&columns_json,&count])?;
        let mut rows = statement.query([])?;
        let mut actual = 0i64;
        while let Some(row) = rows.next()? {
            let id: i64 = row.get(0)?;
            let mut plain = payload(row, columns.len())?;
            let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
            let aad = format!("{tenant}/{run}/{table}/{id}");
            let enc = cipher
                .encrypt(
                    &nonce,
                    Payload {
                        msg: &plain,
                        aad: aad.as_bytes(),
                    },
                )
                .map_err(|_| anyhow::anyhow!("Encryption failed"))?;
            tx.execute("INSERT INTO rahat.legacy_rows(tenant_id,migration_id,table_name,source_rowid,nonce,encrypted_row) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4,$5,$6)", &[&tenant,&run,&table,&id,&&nonce[..],&enc])?;
            let found=tx.query_one("SELECT nonce,encrypted_row FROM rahat.legacy_rows WHERE tenant_id=($1::text)::uuid AND migration_id=($2::text)::uuid AND table_name=$3 AND source_rowid=$4",&[&tenant,&run,&table,&id])?;
            let stored_nonce: Vec<u8> = found.get(0);
            let stored: Vec<u8> = found.get(1);
            ensure!(stored_nonce.len() == 12, "Stored nonce mismatch");
            let mut restored = cipher
                .decrypt(
                    Nonce::from_slice(&stored_nonce),
                    Payload {
                        msg: &stored,
                        aad: aad.as_bytes(),
                    },
                )
                .map_err(|_| anyhow::anyhow!("Stored row authentication failed"))?;
            let same = plain == restored;
            plain.fill(0);
            restored.fill(0);
            ensure!(same, "Stored row mismatch");
            actual += 1;
        }
        let target_count:i64=tx.query_one("SELECT count(*) FROM rahat.legacy_rows WHERE tenant_id=($1::text)::uuid AND migration_id=($2::text)::uuid AND table_name=$3",&[&tenant,&run,&table])?.get(0);
        ensure!(
            actual == count && target_count == count,
            "Table row count mismatch"
        );
        counts.insert(table.to_string(), serde_json::json!(count));
        total += count;
        println!("Staged and verified {table}: {count}");
    }
    ensure!(
        source_hash(source)? == source_digest,
        "Source changed during staging"
    );
    let counts_json = serde_json::Value::Object(counts).to_string();
    tx.execute("UPDATE rahat.migration_runs SET row_counts=($1::text)::jsonb WHERE tenant_id=($2::text)::uuid AND id=($3::text)::uuid",&[&counts_json,&tenant,&run])?;
    tx.commit()?;
    println!("Encrypted staging verified: {} tables, {total} rows. Domain mapping and cutover are still pending.",tables.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires isolated PostgreSQL fixture"]
    fn stage_database() -> Result<()> {
        let user = std::env::var("RAHAT_PG_USER")?;
        let password = std::env::var("RAHAT_PG_PASSWORD")?;
        let port: u16 = std::env::var("RAHAT_PG_PORT")?.parse()?;
        let source = std::env::var_os("RAHAT_PG_TEST_SOURCE")
            .ok_or_else(|| anyhow::anyhow!("Synthetic fixture required"))?;
        let path = Path::new(&source);
        ensure!(!path.exists());
        let sqlite = Connection::open(path)?;
        sqlite.execute_batch(include_str!("../schema.sql"))?;
        sqlite.execute_batch("INSERT INTO units(id,complex,building,block,floor,num,code) VALUES('u1','Synthetic','B1','A','2','1','0001'),('u2','Synthetic','B2','A','2','1','0001'),('u3','Synthetic','B3','A','2','1',''); INSERT INTO cards VALUES('0000000001','u1',1,'all'); INSERT INTO documents VALUES(0,x'0000ff');")?;
        drop(sqlite);
        let mut db = crate::runtime::connect_local("rahat_idare_test", port, &user, &password)?;
        let tenant = "30000000-0000-0000-0000-000000000001";
        let key: [u8; 32] = Aes256Gcm::generate_key(&mut OsRng).into();
        stage(&mut db, path, tenant, "Synthetic Stage", &key)?;
        let mut tx = db.transaction()?;
        tx.query_one("SELECT set_config('rahat.tenant_id',$1,true)", &[&tenant])?;
        assert_eq!(
            tx.query_one("SELECT count(*) FROM rahat.legacy_tables", &[])?
                .get::<_, i64>(0),
            26
        );
        assert_eq!(
            tx.query_one("SELECT count(*) FROM rahat.legacy_rows", &[])?
                .get::<_, i64>(0),
            7
        );
        assert_eq!(
            tx.query_one("SELECT status FROM rahat.migration_runs", &[])?
                .get::<_, String>(0),
            "pending"
        );
        tx.rollback()?;
        assert_eq!(
            db.query_one("SELECT count(*) FROM rahat.legacy_rows", &[])?
                .get::<_, i64>(0),
            0
        );
        assert!(stage(&mut db, path, tenant, "Synthetic Stage", &key).is_err());
        Ok(())
    }
    #[test]
    fn encodes_all_sqlite_types() -> Result<()> {
        let sqlite = Connection::open_in_memory()?;
        sqlite.execute_batch(
            "CREATE TABLE test(a,b,c,d,e); INSERT INTO test VALUES(NULL,-42,1.5,'0007',x'00ff')",
        )?;
        let mut statement = sqlite.prepare("SELECT rowid,* FROM test")?;
        let mut rows = statement.query([])?;
        let row = rows.next()?.unwrap();
        let p = payload(row, 5)?;
        let mut expected = 5u32.to_le_bytes().to_vec();
        expected.push(0);
        expected.push(1);
        expected.extend_from_slice(&(-42i64).to_le_bytes());
        expected.push(2);
        expected.extend_from_slice(&1.5f64.to_bits().to_le_bytes());
        expected.push(3);
        expected.extend_from_slice(&4u64.to_le_bytes());
        expected.extend_from_slice(b"0007");
        expected.push(4);
        expected.extend_from_slice(&2u64.to_le_bytes());
        expected.extend_from_slice(&[0, 255]);
        assert_eq!(p, expected);
        Ok(())
    }
}
