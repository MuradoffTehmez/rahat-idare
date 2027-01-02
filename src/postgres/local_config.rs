// PostgreSQL local runtime configuration. Credentials are never supplied by WebView IPC.
use anyhow::{ensure, Result};
use serde_json::Value;
use std::path::Path;

pub struct LocalConfig {
    pub tenant: String,
    pub user: String,
    pub password: String,
    pub port: u16,
}
impl Drop for LocalConfig {
    fn drop(&mut self) {
        // Keep password out of diagnostics and wipe the owned bytes before release.
        unsafe { self.password.as_bytes_mut().fill(0); }
    }
}
impl LocalConfig {
    pub fn read(root: &Path) -> Result<Self> {
        let path = root.join("postgres-runtime.dpapi");
        let encrypted = std::fs::read(path).map_err(|_|anyhow::anyhow!("PostgreSQL runtime konfiqurasiyası qurulmayıb"))?;
        let mut raw = crate::protect(&encrypted, false)?;
        let parsed:Result<Value,_> = serde_json::from_slice(&raw);
        raw.fill(0);
        let value=parsed?;
        let tenant=value["tenant"].as_str().unwrap_or_default().to_owned();
        let user=value["user"].as_str().unwrap_or_default().to_owned();
        let password=value["password"].as_str().unwrap_or_default().to_owned();
        let port=value["port"].as_u64().and_then(|v|u16::try_from(v).ok()).unwrap_or(0);
        ensure!(tenant.len()==36 && tenant.bytes().all(|b|b.is_ascii_hexdigit()||b==b'-') && !user.is_empty() && !password.is_empty() && port>0,"PostgreSQL runtime konfiqurasiyası etibarsızdır");
        Ok(Self{tenant,user,password,port})
    }
}

pub fn verify(root:&Path)->Result<()> { verify_port(root,None) }
pub fn verify_port(root:&Path, expected_port:Option<u16>)->Result<()> {
    let cfg=LocalConfig::read(root)?;
    ensure!(expected_port.is_none_or(|port|port==cfg.port),"PostgreSQL port configuration mismatch");
    let mut db=super::runtime::connect_local("rahat_idare",cfg.port,&cfg.user,&cfg.password)?;
    ensure!(super::runtime::verify_schema(&mut db)? >= 5,"PostgreSQL schema not ready");
    let tenant:Option<String>=db.query_one("SELECT rahat.runtime_tenant()::text",&[])?.get(0);
    ensure!(tenant.as_deref()==Some(&cfg.tenant),"PostgreSQL role binding mismatch");
    let mut tx=db.transaction()?;
    tx.query_one("SELECT set_config('rahat.tenant_id',($1::text)::uuid::text,true)",&[&cfg.tenant])?;
    let admin:i64=tx.query_one("SELECT count(*) FROM rahat.staff WHERE tenant_id=($1::text)::uuid AND role='admin' AND active_status=1",&[&cfg.tenant])?.get(0);
    let enrollment:bool=tx.query_one("SELECT coalesce((SELECT enrollment_enabled FROM rahat.registration_policy WHERE tenant_id=($1::text)::uuid),false)",&[&cfg.tenant])?.get(0);ensure!(admin>0 || enrollment,"PostgreSQL administrator account is not ready");
    tx.rollback()?;Ok(())
}
