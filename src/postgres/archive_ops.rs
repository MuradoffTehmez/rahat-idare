// Tenant-scoped authenticated backups. No plaintext SQL dump is written to disk.
use aes_gcm::{aead::{Aead,AeadCore,Payload}, Aes256Gcm,Nonce};
use anyhow::{ensure,Result};
use postgres::{Transaction,fallible_iterator::FallibleIterator};
use rand_core::OsRng;
use serde_json::{Value as V,json};
use std::{collections::BTreeMap,fs::{self,File,OpenOptions},io::{Read,Write},path::{Path,PathBuf},time::UNIX_EPOCH};
const MAGIC:&[u8;8]=b"RHPGBK01";
const DOMAIN:&[&str]=&["organizations","complexes","buildings","entrances","floors","units","people","occupancy","access_devices","cards","services","bills","payments","allocations","documents","rfid_intake","access_zones","access_approvals","unit_access_codes","initial_codes","imported_snapshots","integration_sources"];
const HISTORY:&[&str]=&["staff","staff_complex_grants","staff_global_grants","registration_requests","activation_invites","activation_limits","recovery_requests","audit","archive_policy","archive_runs","registration_policy"];
fn tables()->impl Iterator<Item=&'static str>{DOMAIN.iter().chain(HISTORY).copied()}
fn count(tx:&mut Transaction<'_>,tenant:&str,t:&str)->Result<i64>{Ok(tx.query_one(&format!("SELECT count(*) FROM rahat.{t} WHERE tenant_id=($1::text)::uuid"),&[&tenant])?.get(0))}
fn aad(tenant:&str,counter:u64,archive_id:&str)->String{format!("rahat-backup-v1/{tenant}/{archive_id}/{counter}")}
fn record(f:&mut File,c:&Aes256Gcm,tenant:&str,archive_id:&str,counter:u64,plain:&[u8])->Result<()>{
    ensure!(plain.len()<200_000_000,"Arxiv sətiri çox böyükdür");
    let nonce=Aes256Gcm::generate_nonce(&mut OsRng);let a=aad(tenant,counter,archive_id);
    let enc=c.encrypt(&nonce,Payload{msg:plain,aad:a.as_bytes()}).map_err(|_|anyhow::anyhow!("Arxiv şifrələnmədi"))?;
    f.write_all(&(enc.len() as u64).to_le_bytes())?;f.write_all(&nonce)?;f.write_all(&enc)?;Ok(())
}
fn next(f:&mut File,c:&Aes256Gcm,tenant:&str,archive_id:&str,counter:u64)->Result<V>{
    let mut len=[0;8];f.read_exact(&mut len)?;let len=u64::from_le_bytes(len);
    ensure!((16..200_000_016).contains(&len),"Arxiv ölçüsü düzgün deyil");let mut iv=[0;12];f.read_exact(&mut iv)?;
    let mut enc=vec![0;len as usize];f.read_exact(&mut enc)?;let a=aad(tenant,counter,archive_id);
    let mut raw=c.decrypt(Nonce::from_slice(&iv),Payload{msg:&enc,aad:a.as_bytes()}).map_err(|_|anyhow::anyhow!("Arxiv bütövlüyü doğrulanmadı"))?;
    let v=serde_json::from_slice(&raw);raw.fill(0);Ok(v?)
}
fn archive_path(root:&Path,name:&str)->Result<PathBuf>{
    ensure!(name.starts_with("Arxiv-PG-")&&name.ends_with(".pgbackup")&&name.len()<=100&&name.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'.')),"Arxiv adı düzgün deyil");
    let p=root.join(name);let meta=fs::symlink_metadata(&p)?;ensure!(meta.is_file()&&!meta.file_type().is_symlink()&&p.canonicalize()?.parent()==Some(root.canonicalize()?.as_path()),"Arxiv yolu düzgün deyil");Ok(p)
}
fn read_all(root:&Path,tenant:&str,path:&Path,mut each:impl FnMut(&str,&V)->Result<()>)->Result<BTreeMap<String,i64>>{
    let cipher=crate::pg_secure_data::cipher(root,tenant)?;let mut f=File::open(path)?;
    let mut magic=[0;8];f.read_exact(&mut magic)?;ensure!(&magic==MAGIC,"Arxiv formatı uyğun deyil");
    let mut id=[0u8;36];f.read_exact(&mut id)?;let archive_id=std::str::from_utf8(&id)?;
    ensure!(archive_id.bytes().all(|b|b.is_ascii_hexdigit()||b==b'-'),"Arxiv identifikatoru");
    let mut counter=0u64;let mut counts=BTreeMap::<String,i64>::new();
    for table in tables(){
        let head=next(&mut f,&cipher,tenant,archive_id,counter)?;counter+=1;
        ensure!(head["table"]==table,"Arxiv cədvəl sırası düzgün deyil");
        let n=head["count"].as_i64().ok_or_else(||anyhow::anyhow!("Arxiv sayğacı yoxdur"))?;
        ensure!((0..=10_000_000).contains(&n),"Arxiv sətir sayı düzgün deyil");
        for _ in 0..n{let row=next(&mut f,&cipher,tenant,archive_id,counter)?;counter+=1;ensure!(row["tenant_id"]==tenant,"Arxiv təşkilatı uyğun deyil");each(table,&row)?;}
        counts.insert(table.to_string(),n);
    }
    let end=next(&mut f,&cipher,tenant,archive_id,counter)?;
    ensure!(end["end"]==true&&end["counts"]==json!(counts),"Arxiv manifesti uyğun deyil");
    ensure!(f.read(&mut [0u8])?==0,"Arxivdə artıq məlumat var");
    Ok(counts)
}
pub fn write(tx:&mut Transaction<'_>,root:&Path,tenant:&str)->Result<PathBuf>{
    let cipher=crate::pg_secure_data::cipher(root,tenant)?;
    let name=format!("Arxiv-PG-{}.pgbackup",chrono::Utc::now().format("%Y%m%d-%H%M%S-%f"));
    let path=root.join(&name);
    let archive_id:String=tx.query_one("SELECT gen_random_uuid()::text",&[])?.get(0);
    let mut f=OpenOptions::new().create_new(true).write(true).open(&path)?;
    let outcome=(||->Result<BTreeMap<String,i64>>{
        f.write_all(MAGIC)?;f.write_all(archive_id.as_bytes())?;
        let mut counter=0u64;let mut counts=BTreeMap::new();
        for table in tables(){
            let expected=count(tx,tenant,table)?;
            record(&mut f,&cipher,tenant,&archive_id,counter,&serde_json::to_vec(&json!({"table":table,"count":expected}))?)?;counter+=1;
            let sql=format!("SELECT row_to_json(t)::text FROM rahat.{table} t WHERE tenant_id=($1::text)::uuid");
            let params:[&(dyn postgres::types::ToSql+Sync);1]=[&tenant];
            let mut rows=tx.query_raw(&sql,params)?;
            let mut actual=0i64;
            while let Some(row)=rows.next()?{
                let mut raw:String=row.get(0);let result=record(&mut f,&cipher,tenant,&archive_id,counter,raw.as_bytes());unsafe{raw.as_bytes_mut().fill(0);}result?;
                counter+=1;actual+=1;
            }
            ensure!(actual==expected,"Arxiv sətir sayı dəyişdi");counts.insert(table.to_string(),actual);
        }
        record(&mut f,&cipher,tenant,&archive_id,counter,&serde_json::to_vec(&json!({"end":true,"counts":counts}))?)?;
        f.sync_all()?;Ok(counts)
    })();
    drop(f);
    let valid=outcome.and_then(|expected|{ensure!(read_all(root,tenant,&path,|_,_|Ok(()))?==expected,"Arxiv sayları uyğun deyil");Ok(())});
    if valid.is_err(){let _=fs::remove_file(&path);}
    valid?;Ok(path)
}
pub fn list(tx:&mut Transaction<'_>,root:&Path,tenant:&str)->Result<V>{
    let mut files=vec![];for e in fs::read_dir(root)?{let e=e?;let Some(name)=e.file_name().to_str().map(str::to_owned)else{continue};
        let Ok(p)=archive_path(root,&name)else{continue};let m=fs::metadata(&p)?;
        files.push(json!({"name":name,"bytes":m.len(),"modified":m.modified()?.duration_since(UNIX_EPOCH)?.as_secs(),"path":p}));}
    files.sort_by(|a,b|b["modified"].as_u64().cmp(&a["modified"].as_u64()));
    let r=tx.query_one("SELECT pg_database_size(current_database()),coalesce((SELECT interval_hours FROM rahat.archive_policy WHERE tenant_id=($1::text)::uuid),0),coalesce((SELECT extract(epoch FROM last_success)::bigint FROM rahat.archive_policy WHERE tenant_id=($1::text)::uuid),0)",&[&tenant])?;
    Ok(json!({"databaseEngine":"PostgreSQL","files":files,"bytes":r.get::<_,i64>(0),"hours":r.get::<_,i32>(1),"lastSuccess":r.get::<_,i64>(2),"units":count(tx,tenant,"units")?,"bills":count(tx,tenant,"bills")?,"payments":count(tx,tenant,"payments")?,"documents":count(tx,tenant,"documents")?}))
}
pub fn verify(root:&Path,tenant:&str,name:&str)->Result<V>{
    let counts=read_all(root,tenant,&archive_path(root,name)?,|_,_|Ok(()))?;
    Ok(json!({"name":name,"valid":true,"units":counts["units"],"bills":counts["bills"],"payments":counts["payments"],"documents":counts["documents"]}))
}
pub fn restore(tx:&mut Transaction<'_>,root:&Path,tenant:&str,path:&str)->Result<()>{
    let p=Path::new(path);let name=p.file_name().and_then(|s|s.to_str()).ok_or_else(||anyhow::anyhow!("Arxiv adı yoxdur"))?;
    let archive=archive_path(root,name)?;ensure!(archive.canonicalize()?==p.canonicalize()?,"Arxiv yolu düzgün deyil");
    let expected=read_all(root,tenant,&archive,|_,_|Ok(()))?;
    write(tx,root,tenant)?; // rollback-independent recovery file, verified before changing data.
    // Account, session and audit tables remain as-is as promised by current UI.
    // Delete children first; restore parent-first using fixed table identifiers and JSON parameters, never SQL from an archive.
    for table in DOMAIN.iter().rev(){tx.execute(&format!("DELETE FROM rahat.{table} WHERE tenant_id=($1::text)::uuid"),&[&tenant])?;}
    read_all(root,tenant,&archive,|table,row|{
        if DOMAIN.contains(&table){
            let raw=row.to_string();let n=tx.execute(&format!("INSERT INTO rahat.{table} SELECT (jsonb_populate_record(NULL::rahat.{table},($1::text)::jsonb)).*"),&[&raw])?;
            ensure!(n==1,"Arxiv sətiri bərpa edilmədi");
        }Ok(())
    })?;
    for table in DOMAIN{ensure!(count(tx,tenant,table)?==expected[*table],"Bərpa sayı uyğun deyil");}
    Ok(())
}
pub fn backup_policy(tx:&mut Transaction<'_>,tenant:&str,hours:i32)->Result<()>{
    ensure!(matches!(hours,0|24|72|168),"Yedəkləmə müddəti düzgün deyil");
    tx.execute("INSERT INTO rahat.archive_policy(tenant_id,interval_hours) VALUES(($1::text)::uuid,$2) ON CONFLICT(tenant_id) DO UPDATE SET interval_hours=excluded.interval_hours",&[&tenant,&hours])?;Ok(())
}
pub fn mark(tx:&mut Transaction<'_>,tenant:&str)->Result<()>{
    tx.execute("INSERT INTO rahat.archive_policy(tenant_id,last_success) VALUES(($1::text)::uuid,CURRENT_TIMESTAMP) ON CONFLICT(tenant_id) DO UPDATE SET last_success=excluded.last_success",&[&tenant])?;Ok(())
}
pub fn due(tx:&mut Transaction<'_>,tenant:&str)->Result<bool>{
    Ok(tx.query_one("SELECT coalesce((SELECT interval_hours>0 AND (last_success IS NULL OR last_success<CURRENT_TIMESTAMP-make_interval(hours=>interval_hours)) FROM rahat.archive_policy WHERE tenant_id=($1::text)::uuid),false)",&[&tenant])?.get(0))
}
