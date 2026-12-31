use super::*;
pub const ACTIONS:&[&str]=&["units","accounts","pdf","reveal","cards","infrastructure","payments","pay","invoice","reverse","report","export","audit","settings","backup","edit","bills.view","debt.view","rates.view","cards.export","payments.export","bills.export","debt.export","units.export","audit.export","accounts.export","infrastructure.export","rates.export","units.create","rates.create","rates.edit","bills.create"];
pub fn admin(db:&mut Db,a:&V,actor:&str)->Result<V>{
 let op=a["op"].as_str().unwrap_or("");
 if op=="staff"{return rows(db,"select u.name,u.role,coalesce((select group_concat(action) from rights where name=u.name),''),coalesce(s.display,u.name),coalesce(s.active,1),s.created,s.last_login from users u left join staff_info s on u.name=s.name order by u.name")}
 let name=a["name"].as_str().unwrap_or("").trim();
 ensure!(!name.is_empty()&&name!=actor,"Öz administrator hesabınız qorunur");
 let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 let role:String=tx.query_row("select role from users where name=?",[name],|r|r.get(0))?;
 let mut detail=name.to_owned();
 match op{
 "rights"=>{
 ensure!(role!="admin","Admin qorunur");
 let list:Vec<String>=serde_json::from_value(a["rights"].clone())?;
 tx.execute("delete from rights where name=?",[name])?;
 for k in &list{ensure!(ACTIONS.contains(&k.as_str()));tx.execute("insert into rights values(?,?)",params![name,k])?;}
 detail=format!("{} {}",name,list.join(","));
 },
 "account"=>{
 let new=a["role"].as_str().unwrap_or("");
 let active=a["active"].as_bool().ok_or(anyhow::anyhow!("Status"))?;
 ensure!(matches!(new,"reviewer"|"operator"|"admin"));
 tx.execute("update users set role=? where name=?",params![new,name])?;
 let label=a["display"].as_str().unwrap_or("").trim();
 tx.execute("insert into staff_info(name,display,active,revision) values(?1,?2,?3,1) on conflict(name) do update set display=?2,active=?3,revision=revision+1",params![name,if label.is_empty(){name}else{label},active])?;
 ensure!(one(&tx,"select count(*) from users u left join staff_info s on u.name=s.name where u.role='admin' and coalesce(s.active,1)=1")?>0);
 detail=format!("{name} {new} {active}");
 },
 "password"=>{
 let pw=a["pw"].as_str().unwrap_or("");ensure!(pw.chars().count()>=10,"Ən azı 10 simvol");
 let hash=Argon2::default().hash_password(pw.as_bytes(),&SaltString::generate(&mut rand_core::OsRng)).map_err(|_|anyhow::anyhow!("Şifrə"))?.to_string();
 tx.execute("update users set hash=? where name=?",params![hash,name])?;
 tx.execute("insert into staff_info(name,revision) values(?,1) on conflict(name) do update set revision=revision+1",[name])?;
 },_=>bail!("İcazə yoxdur")}
 tx.execute("insert into audit(actor,action,detail) values(?,?,?)",params![actor,op,detail])?;
 tx.commit()?;Ok(V::Null)
}
pub fn lock(dir:&Path)->Result<std::fs::File>{
 use std::io::Write;
 std::fs::create_dir_all(dir)?;
 let mut f=std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(dir.join("window.pid"))?;
 if f.try_lock().is_err(){
 let mut s=String::new();if let Ok(data)=std::fs::read_to_string(dir.join("window.info")){s=data}
 #[link(name="user32")]
 extern "system"{fn ShowWindowAsync(h:isize,mode:i32)->i32;fn SetForegroundWindow(h:isize)->i32;fn GetWindowThreadProcessId(h:isize,p:*mut u32)->u32;}
 if let Some((pid,h))=s.split_once(' '){
 let h=h.parse().unwrap_or(0);let mut actual=0;
 unsafe{GetWindowThreadProcessId(h,&mut actual);if actual!=0 && actual.to_string()==pid {ShowWindowAsync(h,9);SetForegroundWindow(h);}}
 }
 bail!("Proqram açıqdır")
 }
 f.set_len(0)?;write!(f,"{} ",std::process::id())?;Ok(f)
}
