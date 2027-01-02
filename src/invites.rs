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
fn fingerprint(code:&str,key:&[u8])->Result<String>{
 ensure!(code.len()==8&&code.bytes().all(|b|b.is_ascii_digit())&&key.len()==32,"{INVALID}");
 let mut h=Sha256::new();h.update(b"rahat-activation-v2");h.update(key);h.update(code.as_bytes());Ok(hex_lower(&h.finalize()))
}
fn activation_key(d:&Db)->Result<Vec<u8>>{
 let stored:Option<Vec<u8>>=d.query_row("select secret from staff_activation_state where id=1",[],|r|r.get(0))?;
 if let Some(cipher)=stored{return protect(&cipher,false)}
 let mut key=vec![0;32];OsRng.try_fill_bytes(&mut key).map_err(|_|anyhow::anyhow!("Kod yaradıla bilmədi"))?;
 d.execute("update staff_activation_state set secret=? where id=1",[protect(&key,true)?])?;Ok(key)
}
fn new_code(d:&Db,key:&[u8])->Result<(String,String)>{
 for _ in 0..32{
  let mut bytes=[0;4];OsRng.try_fill_bytes(&mut bytes).map_err(|_|anyhow::anyhow!("Kod yaradıla bilmədi"))?;
  let n=u32::from_le_bytes(bytes);if n>=4_200_000_000{continue}
  let code=format!("{:08}",n%100_000_000);let digest=fingerprint(&code,key)?;
  if d.query_row("select count(*) from staff_invites where code_hash=?",[&digest],|r|r.get::<_,i64>(0))?==0{return Ok((code,digest))}
 }
 bail!("Kod yaradıla bilmədi")
}
pub fn request(d:&mut Db,a:&V)->Result<V>{
 // The IPC envelope is supplied by call() for every operation; accept only those
 // validated metadata fields plus the registration fields, never role or grants.
 ensure!(a.as_object().is_some_and(|o|o.keys().all(|k|matches!(k.as_str(),"op"|"demo"|"registry"|"name"|"first"|"last"|"father"|"pw"|"confirmPw"))),"Müraciət məlumatı düzgün deyil");
 let name=bounded(a,"name",100,true)?;let first=bounded(a,"first",100,true)?;let last=bounded(a,"last",100,true)?;let father=bounded(a,"father",100,true)?;
 let pw=a["pw"].as_str().unwrap_or("");ensure!((10..=256).contains(&pw.chars().count())&&a["confirmPw"].as_str()==Some(pw),"Şifrələr eyni və ən azı 10 simvol olmalıdır");
 let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 ensure!(tx.query_row("select count(*) from staff_requests where status='pending'",[],|r|r.get::<_,i64>(0))?<200,"Müraciət limiti dolub");
 ensure!(tx.query_row("select count(*) from users where name=? collate nocase",[&name],|r|r.get::<_,i64>(0))?==0,"Müraciət qəbul edilmədi");
 // Earlier test requests without a password may be completed once; don't overwrite a valid request.
 ensure!(tx.execute("insert into staff_requests(name,first_name,last_name,created) values(?,?,?,?) on conflict(name) do update set first_name=excluded.first_name,last_name=excluded.last_name,created=excluded.created,status='pending' where staff_requests.status in ('pending','approved') and not exists(select 1 from staff_request_credentials where name=excluded.name)",params![name,first,last,session::now()])?==1,"Müraciət artıq mövcuddur");
 let hash=Argon2::default().hash_password(pw.as_bytes()).map_err(|_|anyhow::anyhow!("Şifrə"))?.to_string();
 tx.execute("insert into staff_request_credentials(name,father,pass_hash) values(?,?,?)",params![name,father,hash])?;
 tx.execute("update staff_invites set revoked=1 where name=? collate nocase and used=0",[&name])?;
 tx.execute("insert into audit(actor,action,detail) values('Qeydiyyat','registrationRequest',?)",[&name])?;tx.commit()?;Ok(json!(true))
}
pub fn requests(d:&Db)->Result<V>{
 rows(d,"select r.name,r.first_name,r.last_name,coalesce(c.father,''),r.created,r.status,case when c.pass_hash is not null and c.pass_hash<>'' then 1 else 0 end from staff_requests r left join staff_request_credentials c on c.name=r.name order by case r.status when 'pending' then 0 else 1 end,r.created desc limit 200")
}
pub fn recovery(d:&mut Db,a:&V)->Result<V>{
 let name=bounded(a,"name",100,true)?;
 let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 let n=tx.execute("insert or ignore into staff_recovery(name,created) select name,?2 from users where name=?1 collate nocase",params![name,session::now()])?;
 if n==1{tx.execute("insert into audit(actor,action,detail) values('Giriş ekranı','recoveryRequest','Şifrə bərpası müraciəti')",[])?;}
 tx.commit()?;Ok(json!(true))
}
pub fn recoveries(d:&Db)->Result<V>{rows(d,"select r.name,r.created,coalesce(p.first_name,''),coalesce(p.last_name,''),u.role,coalesce(s.active,0),coalesce(s.last_login,''),coalesce(p.job_title,'') from staff_recovery r join users u on u.name=r.name left join staff_info s on s.name=u.name left join staff_profile p on p.name=u.name order by r.created desc limit 200")}
pub fn reject(d:&mut Db,a:&V,actor:&str)->Result<V>{
 ensure!(d.query_row("select count(*) from users u join staff_info s on u.name=s.name where u.name=? and u.role='admin' and s.active=1",[actor],|r|r.get::<_,i64>(0))?==1,"İcazə yoxdur");
 let name=bounded(a,"name",100,true)?;let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 ensure!(tx.execute("update staff_requests set status='rejected' where name=? collate nocase and status='pending'",[&name])?==1,"Gözləyən müraciət yoxdur");
 tx.execute("update staff_request_credentials set pass_hash='' where name=? collate nocase",[&name])?;tx.execute("insert into audit(actor,action,detail) values(?,'registrationReject',?)",params![actor,name])?;tx.commit()?;Ok(V::Null)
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
 ensure!(tx.query_row("select count(*) from staff_request_credentials where name=? collate nocase and pass_hash<>''",[&name],|r|r.get::<_,i64>(0))?==1,"Qeydiyyat şifrəsi tələb olunur");
 let mut key=activation_key(&tx)?;let (code,digest)=new_code(&tx,&key)?;key.fill(0);
 let now=session::now();let expires=now+15*60;
 tx.execute("update staff_invites set revoked=1 where name=? collate nocase and used=0",[&name])?;
 tx.execute("insert into staff_invites(code_hash,name,role,rights,job_title,issuer,expires,created) values(?,?,?,?,?,?,?,?)",params![digest,name,role,serde_json::to_string(&rights)?,title,actor,expires,now])?;
 tx.execute("insert into audit(actor,action,detail) values(?,'inviteCreate',?)",params![actor,name])?;tx.commit()?;
 // Plaintext is returned only once to the authorized administrator and is never persisted.
 let display=code;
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
 ensure!(a.as_object().is_some_and(|o|o.keys().all(|k|matches!(k.as_str(),"op"|"demo"|"registry"|"invite"))),"{INVALID}");
 let code=a["invite"].as_str().unwrap_or("");
 let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 let now=session::now();let (attempts,window,locked):(i64,i64,i64)=tx.query_row("select attempts,window_start,locked_until from staff_activation_state where id=1",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
 ensure!(locked<=now,"Çox cəhd edilib. 5 dəqiqə sonra yenidən yoxlayın.");
 let mut key=activation_key(&tx)?;
 let digest=fingerprint(code,&key);key.fill(0);
 let row=if let Ok(ref hash)=digest{
 tx.query_row("select i.name,i.role,i.rights,i.job_title,r.first_name,r.last_name,c.pass_hash from staff_invites i join users u on u.name=i.issuer join staff_info s on s.name=u.name join staff_requests r on r.name=i.name join staff_request_credentials c on c.name=r.name where i.code_hash=? and i.used=0 and i.revoked=0 and i.expires>? and u.role='admin' and s.active=1 and r.status='approved' and c.pass_hash<>''",params![hash,now],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,String>(5)?,r.get::<_,String>(6)?))).optional()?
 }else{None};
 let Some((reserved,role,raw,title,first,last,hash))=row else{
  let fresh=window<=now-300||window>now;let n=if fresh{1}else{attempts+1};
  tx.execute("update staff_activation_state set attempts=?,window_start=?,locked_until=? where id=1",params![n,if fresh{now}else{window},if n>=5{now+300}else{0}])?;
  tx.commit()?;bail!("{INVALID}")
 };
 let digest=digest?;ensure!(matches!(role.as_str(),"operator"|"reviewer"),"{INVALID}");
 let rights:Vec<String>=serde_json::from_str(&raw)?;ensure!(!rights.is_empty()&&rights.iter().all(|k|access::ACTIONS.contains(&k.as_str())),"{INVALID}");
 ensure!(tx.query_row("select count(*) from users where name=? collate nocase",[&reserved],|r|r.get::<_,i64>(0))?==0,"{INVALID}");
 ensure!(tx.execute("update staff_invites set used=1 where code_hash=? and used=0 and revoked=0 and expires>?",params![digest,now])?==1,"{INVALID}");
 ensure!(tx.execute("update staff_requests set status='activated' where name=? collate nocase and status='approved'",[&reserved])?==1,"{INVALID}");
 tx.execute("insert into users(name,hash,role) values(?,?,?)",params![reserved,hash,role])?;
 tx.execute("insert into staff_info(name,display,active,created) values(?1,?1,1,CURRENT_TIMESTAMP)",[&reserved])?;
 tx.execute("insert into staff_profile(name,first_name,last_name,job_title) values(?,?,?,?)",params![reserved,first,last,title])?;
 for right in rights{tx.execute("insert into rights(name,action) values(?,?)",params![reserved,right])?;}
 tx.execute("update staff_request_credentials set pass_hash='' where name=? collate nocase",[&reserved])?;
 tx.execute("update staff_activation_state set attempts=0,window_start=0,locked_until=0 where id=1",[])?;
 tx.execute("insert into audit(actor,action,detail) values(?,'registration','Hesab aktivləşdirildi')",[&reserved])?;tx.commit()?;Ok(json!(reserved))
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn invite_is_scoped_one_time_and_revocable()->Result<()>{
  let root=std::env::temp_dir().join(format!("gencler-auth-{}-{}",std::process::id(),chrono::Utc::now().timestamp_nanos_opt().unwrap()));
  let mut admin=Session::default();let mut employee=Session::default();
  let pw=format!("QA-{:016x}{:016x}",OsRng.next_u64(),OsRng.next_u64());
  run(&root,&mut admin,json!({"op":"init","name":"qa-admin","pw":pw}))?;
  run(&root,&mut admin,json!({"op":"login","name":"qa-admin","pw":pw}))?;
  let req=|name:&str|json!({"op":"registrationRequest","demo":false,"registry":"","name":name,"first":"Test","last":"Employee","father":"Parent","pw":pw,"confirmPw":pw});
  let approve=|name:&str|json!({"op":"inviteCreate","demo":false,"registry":"","name":name,"role":"reviewer","rights":["units"],"jobTitle":"Nümunə"});
  assert!(run(&root,&mut admin,approve("qa-employee")).is_err());
  let mut malicious=req("qa-employee");malicious["role"]=json!("admin");assert!(run(&root,&mut employee,malicious).is_err());
  run(&root,&mut employee,req("qa-employee"))?;
  assert!(run(&root,&mut employee,req("qa-employee")).is_err());
  assert!(run(&root,&mut employee,json!({"op":"login","name":"qa-employee","pw":pw})).is_err());
  assert!(run(&root,&mut employee,approve("qa-employee")).is_err());
  let invite=run(&root,&mut admin,approve("qa-employee"))?;let code=invite["code"].as_str().unwrap();
  assert_eq!(code.len(),8);assert!(code.bytes().all(|b|b.is_ascii_digit()));
  let activation=|c:&str|json!({"op":"registerInvite","demo":false,"registry":"","invite":c});
  assert_eq!(run(&root,&mut employee,activation(code))?,json!("qa-employee"));
  assert!(run(&root,&mut employee,activation(code)).is_err());
  assert_eq!(run(&root,&mut employee,json!({"op":"login","name":"qa-employee","pw":pw}))?,json!("reviewer"));
  assert!(run(&root,&mut employee,json!({"op":"registrationRequests"})).is_err());
  run(&root,&mut employee,json!({"op":"logout"}))?;
  run(&root,&mut employee,req("qa-revoked"))?;let other=run(&root,&mut admin,approve("qa-revoked"))?;
  run(&root,&mut admin,json!({"op":"inviteRevoke","name":"qa-revoked"}))?;
  assert!(run(&root,&mut employee,activation(other["code"].as_str().unwrap())).is_err());
  for _ in 0..5 {assert!(run(&root,&mut employee,activation("invalid")).is_err());}
  run(&root,&mut employee,req("qa-locked"))?;let locked=run(&root,&mut admin,approve("qa-locked"))?;
  assert!(run(&root,&mut employee,activation(locked["code"].as_str().unwrap())).is_err());
  run(&root,&mut employee,json!({"op":"recoveryRequest","name":"qa-employee"}))?;
  assert!(run(&root,&mut admin,json!({"op":"recoveryList"}))?.to_string().contains("qa-employee"));
  Ok(())
 }
}
