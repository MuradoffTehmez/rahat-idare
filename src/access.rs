use super::*;
pub const ACTIONS:&[&str]=&["units","accounts","pdf","reveal","cards","infrastructure","payments","pay","invoice","reverse","report","export","audit","settings","backup","edit","bills.view","debt.view","rates.view","cards.export","payments.export","bills.export","debt.export","units.export","audit.export","accounts.export","infrastructure.export","rates.export","units.create","rates.create","rates.edit","bills.create"];
#[cfg(test)]
pub fn profile(db:&mut Db,a:&V,actor:&str,admin:bool)->Result<V>{
 let read=|db:&Db|->Result<V>{
  Ok(db.query_row("select u.name,u.role,coalesce(s.display,u.name),coalesce(p.first_name,''),coalesce(p.last_name,''),coalesce(p.job_title,''),coalesce(p.avatar,''),coalesce(s.created,''),coalesce(s.last_login,'') from users u left join staff_info s on s.name=u.name left join staff_profile p on p.name=u.name where u.name=?",[actor],|r|Ok(json!({"username":r.get::<_,String>(0)?,"role":r.get::<_,String>(1)?,"display":r.get::<_,String>(2)?,"first":r.get::<_,String>(3)?,"last":r.get::<_,String>(4)?,"title":r.get::<_,String>(5)?,"avatar":r.get::<_,String>(6)?,"created":r.get::<_,String>(7)?,"lastLogin":r.get::<_,String>(8)?})))?)
 };
 if a["op"]=="profileInfo"{return read(db)}
 ensure!(a["op"]=="profileSave" && a.get("name").is_none() && a.get("role").is_none() && a.get("rights").is_none(),"Profil yalnız öz hesabınız üçündür");
 let field=|k:&str,max:usize|->Result<String>{
  let v=a[k].as_str().ok_or(anyhow::anyhow!("Profil məlumatı"))?.trim();
  ensure!(v.chars().count()<=max && !v.chars().any(char::is_control),"Profil məlumatı uyğun deyil");
  Ok(v.to_owned())
 };
 let first=field("first",100)?;let last=field("last",100)?;let title=if admin{field("title",160)?}else{read(db)?["title"].as_str().unwrap_or("").to_owned()};
 let avatar=a["avatar"].as_str().ok_or(anyhow::anyhow!("Şəkil"))?;
 ensure!(avatar.len()<=160000,"Şəkil çox böyükdür");
 if !avatar.is_empty(){
  let data=avatar.strip_prefix("data:image/jpeg;base64,").ok_or(anyhow::anyhow!("Şəkil formatı"))?;
  ensure!(data.starts_with("/9j/") && data.len()%4==0 && data.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'+'||b==b'/'||b==b'='),"Şəkil formatı");
 }
 let tx=db.transaction()?;
 tx.execute("insert into staff_profile(name,first_name,last_name,job_title,avatar) values(?,?,?,?,?) on conflict(name) do update set first_name=excluded.first_name,last_name=excluded.last_name,job_title=excluded.job_title,avatar=excluded.avatar",params![actor,first,last,title,avatar])?;
 tx.execute("insert into audit(actor,action,detail) values(?,'profile','Profil yeniləndi')",[actor])?;
 tx.commit()?;read(db)
}
#[cfg(test)]
pub fn admin(db:&mut Db,a:&V,actor:&str)->Result<V>{
 let op=a["op"].as_str().unwrap_or("");
 if op=="staff"{return rows(db,"select u.name,u.role,coalesce((select group_concat(action) from rights where name=u.name),''),coalesce(s.display,u.name),coalesce(s.active,1),s.created,s.last_login,coalesce(p.first_name,''),coalesce(p.last_name,''),coalesce(p.job_title,''),coalesce((select hours from staff_session_policy where name=u.name),24) from users u left join staff_info s on u.name=s.name left join staff_profile p on u.name=p.name order by u.name")}
 let name=a["name"].as_str().unwrap_or("").trim();
 ensure!(!name.is_empty()&&(name!=actor||op=="sessionPolicy"),"Öz administrator hesabınız qorunur");
 let tx=db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 let role:String=tx.query_row("select role from users where name=?",[name],|r|r.get(0))?;
 let mut detail=name.to_owned();
 match op{
 "rights"=>{
 ensure!(role!="admin","Admin qorunur");
 let list:Vec<String>=serde_json::from_value(a["rights"].clone())?;
 tx.execute("delete from rights where name=?",[name])?;
 for k in &list{ensure!(ACTIONS.contains(&k.as_str()));tx.execute("insert into rights values(?,?)",params![name,k])?;}
 tx.execute("insert into staff_info(name,revision) values(?,1) on conflict(name) do update set revision=revision+1",[name])?;
 detail=format!("{} {}",name,list.join(","));
 },
 "account"=>{
 let new=a["role"].as_str().unwrap_or("");
 let active=if let Some(status)=a["status"].as_i64(){ensure!((0..=2).contains(&status),"Status");status}else{if a["active"].as_bool().ok_or(anyhow::anyhow!("Status"))?{1}else{0}};
 ensure!(matches!(new,"reviewer"|"operator"|"admin"));
 tx.execute("update users set role=? where name=?",params![new,name])?;
 let label=a["display"].as_str().unwrap_or("").trim();
 tx.execute("insert into staff_info(name,display,active,revision) values(?1,?2,?3,1) on conflict(name) do update set display=?2,active=?3,revision=revision+1",params![name,if label.is_empty(){name}else{label},active])?;
 ensure!(one(&tx,"select count(*) from users u left join staff_info s on u.name=s.name where u.role='admin' and coalesce(s.active,1)=1")?>0);
  if let Some(title)=a["jobTitle"].as_str(){let title=title.trim();ensure!(title.chars().count()<=160&&!title.chars().any(char::is_control),"Vəzifə");tx.execute("insert into staff_profile(name,job_title) values(?,?) on conflict(name) do update set job_title=excluded.job_title",params![name,title])?;}
 for (key,col) in [("first","first_name"),("last","last_name")]{if let Some(value)=a[key].as_str(){let v=value.trim();ensure!(v.chars().count()<=100&&!v.chars().any(char::is_control),"Ad və soyad");tx.execute(&format!("insert into staff_profile(name,{col}) values(?,?) on conflict(name) do update set {col}=excluded.{col}"),params![name,v])?;}}
 detail=format!("{name} {new} {active}");
 },
 "sessionPolicy"=>{
 let hours=a["hours"].as_i64().ok_or(anyhow::anyhow!("Sessiya müddəti"))?;
 ensure!(matches!(hours,1|8|12|24|48|72|168),"Sessiya müddəti");
 tx.execute("insert into staff_session_policy(name,hours) values(?,?) on conflict(name) do update set hours=excluded.hours",params![name,hours])?;
 tx.execute("insert into staff_info(name,revision) values(?,1) on conflict(name) do update set revision=revision+1",[name])?;
 detail=format!("{name} {hours} saat");
 },
 "sessionRevoke"=>{
 ensure!(a["confirm"]==true,"Sessiyanın ləğvini təsdiqləyin");
 tx.execute("insert into staff_info(name,revision) values(?,1) on conflict(name) do update set revision=revision+1",[name])?;
 },
 "password"=>{
 let pw=a["pw"].as_str().unwrap_or("");ensure!(pw.chars().count()>=10,"Ən azı 10 simvol");
 let hash=Argon2::default().hash_password(pw.as_bytes()).map_err(|_|anyhow::anyhow!("Şifrə"))?.to_string();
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
