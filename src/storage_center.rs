use super::*;
use std::fs;
use std::time::UNIX_EPOCH;

fn valid_name(name:&str)->bool{
    name.starts_with("Arxiv-") && name.ends_with(".sqlite") && name.len()<=100 &&
    name.bytes().all(|b|b.is_ascii_alphanumeric() || matches!(b,b'-'|b'.'))
}
fn archive_file(dir:&Path,name:&str)->Result<PathBuf>{
    ensure!(valid_name(name),"Arxiv adı düzgün deyil");
    let p=dir.join(name);
    let meta=fs::symlink_metadata(&p)?;
    ensure!(meta.is_file() && !meta.file_type().is_symlink() && p.canonicalize()?.parent()==Some(dir.canonicalize()?.as_path()),"Arxiv yolu düzgün deyil");
    Ok(p)
}
pub fn compatible(src:&Db,d:&Db)->Result<()>{
    validate(src)?;
    let mut schema="select name,sql from sqlite_master where tbl_name<>'backup_policy'".to_owned();
    for table in ["staff_profile","staff_session_policy","staff_invites","staff_requests","staff_request_credentials","staff_activation_state","staff_recovery"]{
        if src.query_row("select count(*) from sqlite_master where type='table' and name=?",[table],|r|r.get::<_,i64>(0))?==0{
            schema.push_str(&format!(" and tbl_name<>'{table}'"));
        }
    }
    schema.push_str(" order by name");
    ensure!(rows(src,&schema)?==rows(d,&schema)?,"Arxiv sxemi uyğun deyil");
    Ok(())
}
pub fn list(d:&Db,dir:&Path)->Result<V>{
    let mut files=vec![];
    for entry in fs::read_dir(dir)?{
        let entry=entry?;
        let Some(name)=entry.file_name().to_str().map(str::to_owned) else{continue};
        if !valid_name(&name){continue}
        let Ok(path)=archive_file(dir,&name) else{continue};
        let m=fs::metadata(path)?;
        let modified=m.modified()?.duration_since(UNIX_EPOCH)?.as_secs();
        files.push(json!({"name":name,"bytes":m.len(),"modified":modified,"path":dir.join(&name)}));
    }
    files.sort_by(|a,b|b["modified"].as_u64().cmp(&a["modified"].as_u64()).then_with(||b["name"].as_str().cmp(&a["name"].as_str())));
    let (hours,last):(i64,i64)=d.query_row("select hours,last_success from backup_policy where id=1",[],|r|Ok((r.get(0)?,r.get(1)?)))?;
    let (pages,page_size):(i64,i64)=(one(d,"pragma page_count")?,one(d,"pragma page_size")?);
    Ok(json!({"files":files,"bytes":pages*page_size,"hours":hours,"lastSuccess":last,
        "units":one(d,"select count(*) from units")?,"bills":one(d,"select count(*) from bills")?,
        "payments":one(d,"select count(*) from payments")?,"documents":one(d,"select count(*) from documents")?}))
}
pub fn verify(d:&Db,dir:&Path,name:&str)->Result<V>{
    let p=archive_file(dir,name)?;
    let src=Db::open_with_flags(&p,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    compatible(&src,d)?;
    Ok(json!({"name":name,"valid":true,"units":one(&src,"select count(*) from units")?,
        "bills":one(&src,"select count(*) from bills")?,"payments":one(&src,"select count(*) from payments")?,
        "documents":one(&src,"select count(*) from documents")?}))
}
pub fn policy(d:&Db,hours:i64)->Result<()>{
    ensure!(matches!(hours,0|24|72|168),"Yedəkləmə müddəti düzgün deyil");
    d.execute("update backup_policy set hours=? where id=1",[hours])?;
    Ok(())
}
pub fn mark_success(d:&Db)->Result<()>{
    d.execute("update backup_policy set last_success=? where id=1",[session::now()])?;Ok(())
}
pub fn auto(d:&Db,dir:&Path)->Result<bool>{
    let (hours,last):(i64,i64)=d.query_row("select hours,last_success from backup_policy where id=1",[],|r|Ok((r.get(0)?,r.get(1)?)))?;
    if hours==0 || session::now().saturating_sub(last)<hours*3600{return Ok(false)}
    backup(d,dir)?;
    mark_success(d)?;
    d.execute("insert into audit(actor,action,detail) values('Sistem','backup','Avtomatik SQLite')",[])?;
    Ok(true)
}
