// PostgreSQL connection probe for the future server backend.
// It is not exposed as a Tauri command; only the trusted service will own access.
use anyhow::{bail, ensure, Result};
use postgres::{Client, Config, NoTls};
use std::time::Duration;

pub fn connect_local(database: &str, port: u16, user: &str, password: &str) -> Result<Client> {
    ensure!(
        matches!(database, "rahat_idare" | "rahat_idare_test"),
        "Unsupported database"
    );
    ensure!(
        port > 0 && !user.trim().is_empty() && !password.is_empty(),
        "Incomplete PostgreSQL connection"
    );
    ensure!(user != "postgres", "Use a restricted application role");
    let mut config = Config::new();
    config
        .host("127.0.0.1")
        .port(port)
        .dbname(database)
        .user(user)
        .password(password)
        .connect_timeout(Duration::from_secs(3));
    let mut client = config
        .connect(NoTls)
        .map_err(|_| anyhow::anyhow!("PostgreSQL connection failed"))?;
    let role = client.query_one(
        "SELECT rolsuper OR rolbypassrls OR rolcreaterole OR rolcreatedb FROM pg_roles WHERE rolname=current_user",
        &[],
    )?;
    if role.get::<_, bool>(0) {
        bail!("PostgreSQL role has excessive privileges");
    }
    let inherited = client.query_one(
        "SELECT EXISTS (SELECT 1 FROM pg_roles WHERE (rolsuper OR rolbypassrls OR rolcreaterole OR rolcreatedb) AND pg_has_role(current_user,oid,'MEMBER')) OR EXISTS(SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace WHERE n.nspname='rahat' AND pg_has_role(current_user,c.relowner,'MEMBER'))",
        &[],
    )?;
    ensure!(
        !inherited.get::<_, bool>(0),
        "Application role can bypass tenant restrictions"
    );
    Ok(client)
}

pub fn verify_schema(client: &mut Client) -> Result<i32> {
    let server = client
        .query_one("SELECT current_setting('server_version_num')::int", &[])?
        .get::<_, i32>(0);
    ensure!(server >= 180000, "PostgreSQL 18 or later required");
    let version = client
        .query_one(
            "SELECT coalesce(max(version),0) FROM rahat.schema_versions",
            &[],
        )?
        .get::<_, i32>(0);
    ensure!(version >= 2, "PostgreSQL schema migration required");
    let leaked = client
        .query_one("SELECT count(*) FROM rahat.complexes", &[])?
        .get::<_, i64>(0);
    ensure!(leaked == 0, "Tenant context was not isolated");
    Ok(version)
}

#[cfg(test)]
pub fn scoped_complex_count(client: &mut Client, verified_tenant_id: &str) -> Result<i64> {
    // Only a trusted server-side authentication context may supply a tenant ID.
    let mut tx = client.transaction()?;
    tx.query_one(
        "SELECT set_config('rahat.tenant_id', ($1::text)::uuid::text, true)",
        &[&verified_tenant_id],
    )?;
    let count = tx
        .query_one("SELECT count(*) FROM rahat.complexes", &[])?
        .get::<_, i64>(0);
    tx.commit()?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unsafe_config() {
        use rand_core::{OsRng, RngCore};
        let candidate = format!("{:016x}{:016x}", OsRng.next_u64(), OsRng.next_u64());
        assert!(connect_local("postgres", 5432, "app", &candidate).is_err());
        assert!(connect_local("rahat_idare_test", 5432, "postgres", &candidate).is_err());
        assert!(connect_local("rahat_idare_test", 0, "app", &candidate).is_err());
    }
    // Executed only by an explicit disposable-database test harness.
    #[test]
    #[ignore = "requires isolated PostgreSQL fixture"]
    fn scoped_database() -> Result<()> {
        let user = std::env::var("RAHAT_PG_USER")?;
        let pass = std::env::var("RAHAT_PG_PASSWORD")?;
        let port: u16 = std::env::var("RAHAT_PG_PORT")?.parse()?;
        let mut db = connect_local("rahat_idare_test", port, &user, &pass)?;
        assert_eq!(verify_schema(&mut db)?, 2);
        assert_eq!(
            scoped_complex_count(&mut db, "10000000-0000-0000-0000-000000000001")?,
            2
        );
        assert_eq!(
            scoped_complex_count(&mut db, "20000000-0000-0000-0000-000000000001")?,
            1
        );
        assert_eq!(verify_schema(&mut db)?, 2);
        assert!(scoped_complex_count(&mut db, "not-a-uuid").is_err());
        assert_eq!(verify_schema(&mut db)?, 2);
        Ok(())
    }
}
