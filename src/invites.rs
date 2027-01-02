use super::*;
use rand_core::{OsRng,RngCore};
use sha2::{Digest,Sha256};
use rusqlite::OptionalExtension;
const INVALID:&str="Dəvət kodu etibarsızdır, istifadə olunub və ya müddəti bitib.";
fn bounded(a:&V,key:&str,max:usize,required:bool)->Result<String>{
 let value=a[key].as_str().unwrap_or("").trim();
 ensure!((!required||!value.is_empty())&&value.chars().count()<=max&&!value.chars().any(char::is_control),"Məlumat düzgün deyil");
 Ok(value.to_owned())
}
fn fingerprint(code:&str)->Result<String>{
 let normalized=code.trim().replace('-',"").to_ascii_lowercase();
 ensure!(normalized.len()==32&&normalized.bytes().all(|b|b.is_ascii_hexdigit()),"{INVALID}");
 Ok(hex_lower(&Sha256::digest(normalized.as_bytes())))
}
pub fn request(d:&mut Db,a:&V)->Result<V>{
 ensure!(a.as_object().is_some_and(|o|o.keys().all(|k|matches!(k.as_str(),"name"|"first"|"last"))),"Müraciət məlumatı düzgün deyil");
 let name=bounded(a,"name",100,true)?;let first=bounded(a,"first",100,true)?;let last=bounded(a,"last",100,true)?;
 let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 ensure!(tx.query_row("select count(*) from staff_requests where status='pending'",[],|r|r.get::<_,i64>(0))?<200,"Müraciət limiti dolub");
 ensure!(tx.query_row("select count(*) from users where name=? collate nocase",[&name],|r|r.get::<_,i64>(0))?==0,"Müraciət qəbul edilmədi");
 ensure!(tx.execute("insert or ignore into staff_requests(name,first_name,last_name,created) values(?,?,?,?)",params![name,first,last,session::now()])?==1,"Müraciət artıq mövcuddur");
 tx.execute("insert into audit(actor,action,detail) values('Qeydiyyat','registrationRequest',?)",[&name])?;tx.commit()?;Ok(json!(true))
}
pub fn requests(d:&Db)->Result<V>{
 rows(d,"select name,first_name,last_name,created,status from staff_requests order by case status when 'pending' then 0 else 1 end,created desc limit 200")
}
pub fn reject(d:&mut Db,a:&V,actor:&str)->Result<V>{
 ensure!(d.query_row("select count(*) from users u join staff_info s on u.name=s.name where u.name=? and u.role='admin' and s.active=1",[actor],|r|r.get::<_,i64>(0))?==1,"İcazə yoxdur");
 let name=bounded(a,"name",100,true)?;let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 ensure!(tx.execute("update staff_requests set status='rejected' where name=? collate nocase and status='pending'",[&name])?==1,"Gözləyən müraciət yoxdur");
 tx.execute("insert into audit(actor,action,detail) values(?,'registrationReject',?)",params![actor,name])?;tx.commit()?;Ok(V::Null)
}
pub fn create(d:&mut Db,a:&V,actor:&str)->Result<V>{
 ensure!(d.query_row("select count(*) from users u join staff_info s on u.name=s.name where u.name=? and u.role='admin' and s.active=1",[actor],|r|r.get::<_,i64>(0))?==1,"İcazə yoxdur");
 let name=bounded(a,"name",100,true)?;let title=bounded(a,"jobTitle",160,false)?;
 let role=a["role"].as_str().unwrap_or("");ensure!(matches!(role,"operator"|"reviewer"),"Dəvətlə administrator yaratmaq olmaz");
 let rights:Vec<String>=serde_json::from_value(a["rights"].clone())?;
 ensure!(!rights.is_empty()&&rights.len()<=access::ACTIONS.len()&&rights.iter().all(|x|access::ACTIONS.contains(&x.as_str())),"Ən azı bir uyğun icazə seçin");
 let unique:std::collections::BTreeSet<_>=rights.iter().collect();ensure!(unique.len()==rights.len(),"Təkrar icazə");
 let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 ensure!(tx.query_row("select count(*) from users where name=? collate nocase",[&name],|r|r.get::<_,i64>(0))?==0,"Bu istifadəçi adı artıq mövcuddur");
 ensure!(tx.execute("update staff_requests set status='approved' where name=? collate nocase and status in ('pending','approved')",[&name])?==1,"Əvvəlcə qeydiyyat müraciəti tələb olunur");
 let mut bytes=[0u8;16];OsRng.try_fill_bytes(&mut bytes).map_err(|_|anyhow::anyhow!("Dəvət kodu yaradıla bilmədi"))?;
 let code=hex_lower(&bytes);bytes.fill(0);let digest=fingerprint(&code)?;
 let now=session::now();let expires=now+24*3600;
 tx.execute("update staff_invites set revoked=1 where name=? collate nocase and used=0",[&name])?;
 tx.execute("insert into staff_invites(code_hash,name,role,rights,job_title,issuer,expires,created) values(?,?,?,?,?,?,?,?)",params![digest,name,role,serde_json::to_string(&rights)?,title,actor,expires,now])?;
 tx.execute("insert into audit(actor,action,detail) values(?,'inviteCreate',?)",params![actor,name])?;tx.commit()?;
 // Plaintext is returned only once to the authorized administrator and is never persisted.
 let display=code.as_bytes().chunks(8).map(|c|std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join("-");
 Ok(json!({"name":name,"code":display,"expires":expires}))
}
pub fn list(d:&Db)->Result<V>{
 rows(d,"select name,role,issuer,created,expires,case when used=1 then 'İstifadə olunub' when revoked=1 then 'Ləğv edilib' when expires<=unixepoch() then 'Müddəti bitib' else 'Aktiv' end from staff_invites order by created desc limit 200")
}
pub fn revoke(d:&mut Db,a:&V,actor:&str)->Result<V>{
 ensure!(d.query_row("select count(*) from users u join staff_info s on u.name=s.name where u.name=? and u.role='admin' and s.active=1",[actor],|r|r.get::<_,i64>(0))?==1,"İcazə yoxdur");
 let name=bounded(a,"name",100,true)?;
 let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 ensure!(tx.execute("update staff_invites set revoked=1 where name=? collate nocase and used=0 and revoked=0",[&name])?>0,"Aktiv dəvət yoxdur");
 tx.execute("insert into audit(actor,action,detail) values(?,'inviteRevoke',?)",params![actor,name])?;tx.commit()?;Ok(V::Null)
}
pub fn register(d:&mut Db,a:&V)->Result<V>{
 // No role, rights, title, status or administrator flag can come from an unauthenticated client.
 ensure!(a.get("role").is_none()&&a.get("rights").is_none()&&a.get("status").is_none()&&a.get("jobTitle").is_none(),"{INVALID}");
 let name=bounded(a,"name",100,true)?;
 let pw=a["pw"].as_str().unwrap_or("");ensure!(pw.chars().count()>=10&&pw.chars().count()<=256,"Şifrə ən azı 10 simvol olmalıdır");
 ensure!(a["confirmPw"].as_str()==Some(pw),"Şifrələr eyni olmalıdır");
 let code=fingerprint(a["invite"].as_str().unwrap_or(""))?;
 let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 let row=tx.query_row("select i.name,i.role,i.rights,i.job_title from staff_invites i join users u on u.name=i.issuer join staff_info s on s.name=u.name where i.code_hash=? and i.name=? and i.used=0 and i.revoked=0 and i.expires>? and u.role='admin' and s.active=1",params![code,name,session::now()],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?))).optional()?;
 let Some((reserved,role,raw,title))=row else{bail!("{INVALID}")};
 let (first,last):(String,String)=tx.query_row("select first_name,last_name from staff_requests where name=? collate nocase and status='approved'",[&reserved],|r|Ok((r.get(0)?,r.get(1)?))).optional()?.ok_or_else(||anyhow::anyhow!("{INVALID}"))?;
 ensure!(matches!(role.as_str(),"operator"|"reviewer"),"{INVALID}");
 let rights:Vec<String>=serde_json::from_str(&raw)?;
 ensure!(!rights.is_empty()&&rights.iter().all(|k|access::ACTIONS.contains(&k.as_str())),"{INVALID}");
 ensure!(tx.query_row("select count(*) from users where name=? collate nocase",[&reserved],|r|r.get::<_,i64>(0))?==0,"{INVALID}");
 let hash=Argon2::default().hash_password(pw.as_bytes()).map_err(|_|anyhow::anyhow!("Şifrə"))?.to_string();
 ensure!(tx.execute("update staff_invites set used=1 where code_hash=? and used=0 and revoked=0 and expires>?",params![code,session::now()])?==1,"{INVALID}");
 ensure!(tx.execute("update staff_requests set status='activated' where name=? collate nocase and status='approved'",[&reserved])?==1,"{INVALID}");
 tx.execute("insert into users(name,hash,role) values(?,?,?)",params![reserved,hash,role])?;
 tx.execute("insert into staff_info(name,display,active,created) values(?1,?1,1,CURRENT_TIMESTAMP)",[&reserved])?;
 tx.execute("insert into staff_profile(name,first_name,last_name,job_title) values(?,?,?,?)",params![reserved,first,last,title])?;
 for right in rights{tx.execute("insert into rights(name,action) values(?,?)",params![reserved,right])?;}
 tx.execute("insert into audit(actor,action,detail) values(?,'registration','Dəvətlə hesab aktivləşdirildi')",[&reserved])?;tx.commit()?;Ok(json!(reserved))
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn invite_is_scoped_one_time_and_revocable()->Result<()>{
  let mut d=Db::open_in_memory()?;d.execute_batch(include_str!("schema.sql"))?;
  d.execute("insert into users values('qa-admin','test','admin')",[])?;d.execute("insert into staff_info(name,active) values('qa-admin',1)",[])?;
  let create_req=json!({"name":"qa-employee","role":"reviewer","rights":["units"],"jobTitle":"Nümunə"});
  assert!(create(&mut d,&create_req,"qa-admin").is_err()); let request_data=json!({"name":"qa-employee","first":"Test","last":"Employee"});request(&mut d,&request_data)?;assert!(request(&mut d,&request_data).is_err());assert_eq!(one(&d,"select count(*) from users")?,1);let invite=create(&mut d,&create_req,"qa-admin")?;let code=invite["code"].as_str().unwrap();
  assert!(!list(&d)?.to_string().contains(code));assert_eq!(one(&d,"select count(*) from users")?,1);
  let pw=format!("QA-{:016x}{:016x}",OsRng.next_u64(),OsRng.next_u64());
  let mut reg=json!({"name":"qa-employee","invite":code,"pw":pw,"confirmPw":pw});
  reg["role"]=json!("admin");assert!(register(&mut d,&reg).is_err());reg.as_object_mut().unwrap().remove("role");
  reg["name"]=json!("other");assert!(register(&mut d,&reg).is_err());reg["name"]=json!("qa-employee");
  register(&mut d,&reg)?;assert!(register(&mut d,&reg).is_err());assert_eq!(d.query_row("select status from staff_requests where name='qa-employee'",[],|r|r.get::<_,String>(0))?,"activated");
  assert_eq!(d.query_row("select role from users where name='qa-employee'",[],|r|r.get::<_,String>(0))?,"reviewer");
  assert_eq!(d.query_row("select action from rights where name='qa-employee'",[],|r|r.get::<_,String>(0))?,"units");
  let mut req=create_req.clone();req["name"]=json!("qa-revoked");request(&mut d,&json!({"name":"qa-revoked","first":"Test","last":"Revoked"}))?;let other=create(&mut d,&req,"qa-admin")?;revoke(&mut d,&req,"qa-admin")?;
  reg["name"]=json!("qa-revoked");reg["invite"]=other["code"].clone();assert!(register(&mut d,&reg).is_err());
  req["name"]=json!("qa-expired");request(&mut d,&json!({"name":"qa-expired","first":"Test","last":"Expired"}))?;let exp=create(&mut d,&req,"qa-admin")?;d.execute("update staff_invites set expires=0 where name='qa-expired'",[])?;
  reg["name"]=json!("qa-expired");reg["invite"]=exp["code"].clone();assert!(register(&mut d,&reg).is_err());
  req["role"]=json!("admin");assert!(create(&mut d,&req,"qa-admin").is_err());Ok(())
 }
}