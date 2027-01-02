mod domain_map;
mod legacy_crypto;
mod legacy_stage;
mod migration_inventory;
mod preflight;
mod runtime;
use anyhow::Result;

fn probe() -> Result<()> {
    let user = std::env::var("RAHAT_PG_USER")?;
    let pass = std::env::var("RAHAT_PG_PASSWORD")?;
    let database = std::env::var("RAHAT_PG_DATABASE").unwrap_or_else(|_| "rahat_idare".to_string());
    let port = std::env::var("RAHAT_PG_PORT")
        .unwrap_or_else(|_| "5432".to_string())
        .parse()?;
    let mut db = runtime::connect_local(&database, port, &user, &pass)?;
    let schema = runtime::verify_schema(&mut db)?;
    println!("PostgreSQL connection and schema {} verified.", schema);
    Ok(())
}

fn stage_legacy_args(mapping: bool) -> Result<()> {
    use anyhow::ensure;
    let args = std::env::args_os().skip(2).collect::<Vec<_>>();
    ensure!(
        args.len() == 3,
        "Provide verified backup path, tenant UUID and tenant name"
    );
    let source = std::path::Path::new(&args[0]).canonicalize()?;
    let tenant = args[1]
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("Invalid tenant"))?;
    let tenant_name = args[2]
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("Invalid tenant name"))?;
    ensure!(
        tenant.len() == 36 && tenant.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-'),
        "Invalid tenant UUID"
    );
    let file = source
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    ensure!(
        file.starts_with("PrePostgreSQL-") && file.ends_with(".sqlite"),
        "Use an independently verified backup"
    );
    let key_path = source
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Backup parent missing"))?
        .join(format!("RahatPostgreSQL-Migration-{tenant}.key"));
    let user = std::env::var("RAHAT_PG_USER")?;
    let password = std::env::var("RAHAT_PG_PASSWORD")?;
    let port = std::env::var("RAHAT_PG_PORT")
        .unwrap_or_else(|_| "5432".to_string())
        .parse()?;
    let mut db = runtime::connect_local("rahat_idare", port, &user, &password)?;
    if mapping {
        ensure!(key_path.is_file(), "Migration key missing");
    }
    let mut key = legacy_crypto::local_key(&key_path)?;
    let result = if mapping {
        domain_map::map(&mut db, &source, tenant, tenant_name, &key)
    } else {
        legacy_stage::stage(&mut db, &source, tenant, tenant_name, &key)
    };
    key.fill(0);
    result
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--map-legacy") {
        if stage_legacy_args(true).is_err() {
            eprintln!("Domain mapping failed; transaction rolled back. Source and staging remain protected.");
            std::process::exit(2);
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--stage-legacy") {
        if stage_legacy_args(false).is_err() {
            eprintln!("Staging failed. Existing data is protected; no cutover occurred.");
            std::process::exit(2);
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--verify-legacy-documents") {
        let result = std::env::args_os()
            .nth(2)
            .ok_or_else(|| anyhow::anyhow!("Legacy database path required"))
            .and_then(|p| legacy_crypto::verify(std::path::Path::new(&p)));
        if result.is_err() {
            eprintln!("Legacy document verification failed; no source data changed.");
            std::process::exit(2);
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--sqlite-inventory") {
        let result = std::env::args_os()
            .nth(2)
            .ok_or_else(|| anyhow::anyhow!("Provide the legacy SQLite path"))
            .and_then(|p| migration_inventory::run(std::path::Path::new(&p)));
        if result.is_err() {
            eprintln!("Migration inventory requires review; no source records were changed.");
            std::process::exit(2);
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--discover") {
        println!("{:?}", preflight::discover_local(5432));
        return;
    }
    if probe().is_err() {
        eprintln!("PostgreSQL preflight failed. Check local service, schema and restricted role.");
        std::process::exit(1);
    }
}
