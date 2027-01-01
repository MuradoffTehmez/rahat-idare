use super::*;
use rand_core::{OsRng,RngCore};
use sha2::{Digest,Sha256};
use rusqlite::OptionalExtension;

pub const DURATION:i64=24*60*60;
pub const MAX_DURATION:i64=168*60*60;
pub fn duration(db:&Db,name:&str)->Result<i64>{
 let hours=db.query_row("select hours from staff_session_policy where name=?",[name],|r|r.get::<_,i64>(0)).optional()?.unwrap_or(DURATION/3600);
 ensure!(matches!(hours,1|8|12|24|48|72|168),"Sessiya müddəti");Ok(hours*3600)
}
pub fn now()->i64{chrono::Utc::now().timestamp()}
fn database(dir:&Path)->Result<Db>{
 let db=Db::open(dir.join("session.sqlite"))?;
 db.execute_batch("CREATE TABLE IF NOT EXISTS remembered(id INTEGER PRIMARY KEY CHECK(id=1),name TEXT NOT NULL,role TEXT NOT NULL,revision INTEGER NOT NULL,credential TEXT NOT NULL,expires INTEGER NOT NULL,digest TEXT NOT NULL,encrypted BLOB NOT NULL)")?;
 Ok(db)
}
fn digest(bytes:&[u8])->String{hex_lower(&Sha256::digest(bytes))}
pub fn revoke(dir:&Path)->Result<()>{
 if dir.join("session.sqlite").exists(){database(dir)?.execute("DELETE FROM remembered",[])?;}
 Ok(())
}
pub fn revoke_for(dir:&Path,name:&str)->Result<()>{
 if dir.join("session.sqlite").exists(){database(dir)?.execute("DELETE FROM remembered WHERE name=?",[name])?;}
 Ok(())
}
pub fn issue(dir:&Path,name:&str,role:&str,revision:i64,hash:&str,duration:i64)->Result<i64>{
 let mut token=[0u8;32];OsRng.try_fill_bytes(&mut token).map_err(|_|anyhow::anyhow!("Session random"))?;
 let encrypted=protect(&token,true)?;let fingerprint=digest(&token);token.fill(0);
 ensure!((3600..=MAX_DURATION).contains(&duration));
 let expires=now()+duration;
 database(dir)?.execute("INSERT OR REPLACE INTO remembered VALUES(1,?,?,?,?,?,?,?)",params![name,role,revision,digest(hash.as_bytes()),expires,fingerprint,encrypted])?;
 Ok(expires)
}
pub fn touch(dir:&Path,d:&Db,s:&mut Session)->Result<i64>{
 let current=now();
 ensure!(s.expires_at>current,"SESSION_EXPIRED");
 let expires=current+duration(d,&s.name)?;
 let db=database(dir)?;
 ensure!(db.execute("UPDATE remembered SET expires=?1 WHERE id=1 AND name=?2 AND role=?3 AND revision=?4 AND expires>?5",params![expires,s.name,s.role,s.revision,current])?==1,"Sessiya bağlanıb");
 s.expires_at=expires;Ok(expires)
}
pub fn resume(dir:&Path,d:&Db,s:&mut Session)->Result<bool>{
 if !dir.join("session.sqlite").exists(){return Ok(false)}
 let db=database(dir)?;
 let row=db.query_row("SELECT name,role,revision,credential,expires,digest,encrypted FROM remembered WHERE id=1",[],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?,r.get::<_,String>(3)?,r.get::<_,i64>(4)?,r.get::<_,String>(5)?,r.get::<_,Vec<u8>>(6)?))).optional()?;
 let Some((name,role,revision,credential,expires,fingerprint,encrypted))=row else{return Ok(false)};
 let current=d.query_row("SELECT u.hash,u.role,i.revision FROM users u JOIN staff_info i ON i.name=u.name WHERE u.name=? AND i.active=1",[&name],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?))).optional()?;
 let valid=expires>now()&&expires<=now()+duration(d,&name)?&&current.is_some_and(|(hash,r,rev)|digest(hash.as_bytes())==credential&&r==role&&rev==revision)&&protect(&encrypted,false).is_ok_and(|mut token|{let valid=token.len()==32&&digest(&token)==fingerprint;token.fill(0);valid});
 if !valid{revoke(dir)?;return Ok(false)}
 *s=Session{name,role,revision,expires_at:expires,..Session::default()};touch(dir,d,s)?;Ok(true)
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn remembered_session_lifecycle()->Result<()>{
  let dir=std::env::temp_dir().join(format!("gencler-session-test-{}-{}",std::process::id(),chrono::Utc::now().timestamp_nanos_opt().unwrap()));
  std::fs::create_dir_all(&dir)?;
  let mut state=Session::default();
  let password=format!("{:016x}{:016x}",OsRng.next_u64(),OsRng.next_u64());
  run(&dir,&mut state,json!({"op":"init","name":"test-admin","pw":password}))?;
  run(&dir,&mut state,json!({"op":"login","name":"test-admin","pw":password}))?;
  let expires=state.expires_at;
  assert!(expires>now()+DURATION-5);
  let mut restart=Session::default();
  assert_eq!(run(&dir,&mut restart,json!({"op":"resume"}))?["name"],"test-admin");
  assert!(restart.expires_at>=expires);
  // Simulate an hour elapsed without sleeping; only a real interaction may renew.
  let old=now()+DURATION-3600;
  restart.expires_at=old;database(&dir.join("Registry"))?.execute("UPDATE remembered SET expires=?",[old])?;
  run(&dir,&mut restart,json!({"op":"me"}))?;assert_eq!(restart.expires_at,old);
  run(&dir,&mut restart,json!({"op":"sessionTouch"}))?;assert!(restart.expires_at>=now()+DURATION-5);
  database(&dir.join("Registry"))?.execute("UPDATE remembered SET expires=?",[old])?;
  let mut reopened=Session::default();run(&dir,&mut reopened,json!({"op":"resume"}))?;assert!(reopened.expires_at>old);
  assert!(run(&dir,&mut restart,json!({"op":"me"})).is_ok());
  run(&dir,&mut restart,json!({"op":"logout"}))?;
  assert!(run(&dir,&mut Session::default(),json!({"op":"resume"}))?.is_null());
  run(&dir,&mut restart,json!({"op":"login","name":"test-admin","pw":password}))?;
  database(&dir.join("Registry"))?.execute("UPDATE remembered SET expires=?",[now()-1])?;
  assert!(run(&dir,&mut Session::default(),json!({"op":"resume"}))?.is_null());
  restart.expires_at=now()-1;
  assert!(run(&dir,&mut restart,json!({"op":"me"})).is_err());
  run(&dir,&mut restart,json!({"op":"login","name":"test-admin","pw":password}))?;
  Db::open(dir.join("Registry/main.sqlite"))?.execute("UPDATE staff_info SET revision=revision+1",[])?;
  assert!(run(&dir,&mut Session::default(),json!({"op":"resume"}))?.is_null());
  Ok(())
 }
}
