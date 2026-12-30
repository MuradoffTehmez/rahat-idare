#![cfg_attr(not(test),windows_subsystem="windows")]
mod snapshot;
mod sync;
mod bundle;
use anyhow::{Result,ensure,bail};
use rusqlite::{Connection as Db,params};
use serde_json::{Value as V,json};
use argon2::{Argon2,PasswordHasher,PasswordVerifier,password_hash::{SaltString,PasswordHash}};
use chrono::{Local,NaiveDate};
use std::{path::{Path,PathBuf},sync::Mutex};
use tauri::Manager;
fn protect(bytes:&[u8],encrypt:bool)->Result<Vec<u8>>{
 use windows_sys::Win32::{Security::Cryptography::*,Foundation::LocalFree};
 use std::ptr::{null,null_mut};
 ensure!(!bytes.is_empty() && bytes.len()<100_000_000);
 let src=CRYPT_INTEGER_BLOB{cbData:bytes.len() as u32,pbData:bytes.as_ptr() as *mut u8};
 let mut out=CRYPT_INTEGER_BLOB{cbData:0,pbData:null_mut()};
 // DPAPI owns the output until LocalFree. The input slice lives through the call.
 unsafe{
 let ok=if encrypt{CryptProtectData(&src,null(),null(),null(),null(),1,&mut out)}
 else{CryptUnprotectData(&src,null_mut(),null(),null(),null(),1,&mut out)};
 ensure!(ok!=0 && !out.pbData.is_null(),"Windows profili kodu aça bilmədi");
 let buf=std::slice::from_raw_parts_mut(out.pbData,out.cbData as usize);
 let result=buf.to_vec();buf.fill(0);LocalFree(out.pbData.cast());Ok(result)
 }
}
#[derive(Default)]
struct Session{name:String,role:String,demo:bool,registry:bool,pending:Option<(V,PathBuf,bool)>}
fn rows(db:&Db,q:&str)->Result<V>{
 let mut st=db.prepare(q)?;
 let n=st.column_count();
 let mut r=st.query([])?;
 let mut out=vec![];
 while let Some(row)=r.next()?{
 let mut v=vec![];
 for i in 0..n{v.push(match row.get_ref(i)?{
 rusqlite::types::ValueRef::Integer(x)=>json!(x),
 rusqlite::types::ValueRef::Real(x)=>json!(x),
 rusqlite::types::ValueRef::Text(x)=>json!(std::str::from_utf8(x)?),
 _=>json!("")})}
 out.push(v)}
 Ok(json!(out))
}
fn one(d:&Db,q:&str)->Result<i64>{Ok(d.query_row(q,[],|r|r.get(0))?)}
fn day(x:&str)->Result<&str>{ensure!(x.len()==10 && x.as_bytes()[4]==b'-' && x.as_bytes()[7]==b'-',"Tarix");NaiveDate::parse_from_str(x,"%Y-%m-%d")?;Ok(x)}
fn month(x:&str)->Result<&str>{day(&format!("{x}-01"))?;Ok(x)}
fn unit(d:&Db,v:&V)->Result<()>{
 let r:Vec<String>=serde_json::from_value(v.clone())?;
 ensure!(r.len()==14 && [0,1,4,6].iter().all(|&i: &usize|!r[i].trim().is_empty()),"ID, kod, blok və nömrə vacibdir");
 ensure!(d.query_row("select count(*) from units where code=?",[r[1].trim()],|x|x.get::<_,i64>(0))?==0,"Təkrar kod");
 d.execute("INSERT INTO units VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?)",rusqlite::params_from_iter(r.iter().map(|x|x.trim())))?;Ok(())
}
fn validate(d:&Db)->Result<()>{
 ensure!(one(d,"pragma user_version")?==1 && d.query_row("pragma integrity_check",[],|r|r.get::<_,String>(0))?=="ok" && one(d,"select count(*) from pragma_foreign_key_check")?==0 && one(d,"select count(*) from ledger where paid>total")?==0 && one(d,"select count(*) from payments p where amount<>(select coalesce(sum(amount),0) from parts where payment=p.id)")?==0 && one(d,"select count(*) from parts x join payments p on p.id=x.payment join ledger l on l.id=x.bill where l.unit<>p.unit")?==0,"Baza yoxlamadan keçmədi");Ok(())
}
fn backup(d:&Db,dir:&Path)->Result<PathBuf>{
 let p=dir.join(format!("Arxiv-{}.sqlite",Local::now().format("%Y%m%d-%H%M%S-%f")));
 ensure!(!p.exists());d.backup("main",&p,None)?;
 validate(&Db::open(&p)?)?;Ok(p)
}
fn excel(p:&Path,v:&V)->Result<()>{
 let mut w=rust_xlsxwriter::Workbook::new();
 let sheets=if v.is_object(){v.as_object().unwrap().iter().map(|(k,v)|(k.as_str(),v)).collect::<Vec<_>>()}else{vec![("Data",v)]};
 for (title,v) in sheets{
 let s=w.add_worksheet();s.set_name(title)?;
 for (i,row) in v.as_array().unwrap().iter().enumerate(){for(j,c) in row.as_array().unwrap().iter().enumerate(){
 if let Some(x)=c.as_f64(){s.write_number(i as u32,j as u16,x)?;}else{s.write_string(i as u32,j as u16,c.as_str().unwrap_or(""))?;}
 }}s.autofit();s.set_freeze_panes(1,0)?;}
w.save(p)?;Ok(())
}
fn read(p:&Path)->Result<V>{
 use calamine::{Reader,open_workbook_auto};
 let mut w=open_workbook_auto(p)?;let a=w.worksheet_range_at(0).ok_or(anyhow::anyhow!("Vərəq yoxdur"))??;
 ensure!(a.height()<=20001 && a.width()<=150);
 Ok(json!(a.rows().map(|r|r.iter().map(|c|c.to_string().trim().to_owned()).collect::<Vec<_>>()).collect::<Vec<_>>()))
}
fn run(dir:&Path,s:&mut Session,a:V)->Result<V>{
 let f=|k:&str|a[k].as_str().unwrap_or("").trim();
 let op=f("op");
 if op=="isolated"{return Ok(json!(std::env::args().nth(1).as_deref()==Some("--isolated-test")))}
 if op=="logout"{*s=Session::default();return Ok(V::Null)}
 if s.name.is_empty(){s.demo=a["demo"]==true;s.registry=a["registry"]==true}
 let dir=dir.join(if s.demo{"Demo"}else if s.registry{"Registry"}else{"Real"});
 std::fs::create_dir_all(&dir)?;
 let mut d=Db::open(dir.join("main.sqlite"))?;
 ensure!(one(&d,"pragma user_version")?<=1);
 d.execute_batch(include_str!("schema.sql"))?;
 let empty=one(&d,"select count(*) from users")?==0;
 if op=="status"{return Ok(json!(empty))}
 let name=f("name");let pw=a["pw"].as_str().unwrap_or("");
 if op=="login"{
 let (h,role):(String,String)=d.query_row("select hash,role from users where name=?",[name],|r|Ok((r.get(0)?,r.get(1)?))).map_err(|_|anyhow::anyhow!("Giriş alınmadı"))?;
 ensure!(Argon2::default().verify_password(pw.as_bytes(),&PasswordHash::new(&h).map_err(|_|anyhow::anyhow!("Hesab"))?).is_ok(),"Giriş alınmadı");
 s.name=name.into();s.role=role;return Ok(json!(s.role))
 }
 let init=op=="init" && empty;
 ensure!(init || !s.name.is_empty(),"Giriş tələb olunur");
 const ACTIONS:[&str;15]=["units","accounts","pdf","cards","payments","pay","invoice","reverse","report","export","audit","settings","backup","users","edit"];
 let admin=s.role=="admin";
 let mut grants=vec![];
 if !init{
 ensure!(d.query_row("select role from users where name=?",[&s.name],|r|r.get::<_,String>(0))?==s.role);
 let mut st=d.prepare("select action from rights where name=?")?;
 grants=st.query_map([&s.name],|r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
 }
 let can=|k:&str|admin || grants.iter().any(|a|a==k);
 let allowed=match op{
 "init"=>init,"list"|"snapshot"|"change"|"me"=>true,
 "pdf"=>can("pdf")&&can("accounts"),"pay"=>can("pay"),"reverse"=>can("reverse"),
 "user"=>can("users")&&(admin||f("role")!="admin"),"export"=>can("export")&&can("report"),
 "backup"=>can("backup"),"bill"|"service"|"end"=>can("invoice"),
 "read"|"import"|"edit"=>can("edit")&&can("accounts")&&can("units"),"refresh"=>can("cards"),
 "staff"=>can("users"),"source"=>can("settings")&&admin,
 _=>admin};
 ensure!(allowed,"İcazə yoxdur");
 if op=="me"{return Ok(if admin{json!(ACTIONS)}else{json!(grants)})}
 if op=="staff"{return rows(&d,"select name,role,coalesce((select group_concat(action) from rights where name=users.name),'') from users order by name")}
 if op=="rights"{
 ensure!(admin && name!=s.name);
 let tx=d.transaction()?;
 ensure!(tx.query_row("select role from users where name=?",[name],|r|r.get::<_,String>(0))?!="admin","Admin qorunur");
 let list:Vec<String>=serde_json::from_value(a["rights"].clone())?;
 tx.execute("delete from rights where name=?",[name])?;
 for k in &list{ensure!(ACTIONS.contains(&k.as_str()));tx.execute("insert into rights values(?,?)",params![name,k])?;}
 tx.execute("insert into audit(actor,action,detail) values(?,'rights',?)",params![s.name,format!("{} {}",name,list.join(","))])?;tx.commit()?;return Ok(V::Null)
 }
 if op=="v5"{
 ensure!(admin && one(&d,"select count(*) from mirror")?==1);
 let chrome=PathBuf::from(std::env::var_os("ProgramFiles").unwrap()).join("Google/Chrome/Application/chrome.exe");
 ensure!(chrome.is_file(),"Chrome tapılmadı");
 d.execute("insert into audit(actor,action,detail) values(?,'V5','Chrome')",[&s.name])?;
 std::process::Command::new(chrome).arg("chrome-extension://ncbbbjjmkdgklepgeekjpgojjfboglnk/portal.html").spawn()?;
 return Ok(V::Null)
 }
 if op=="refresh"||op=="source"{
 let selected=if op=="source"{ensure!(s.role=="admin");Some(rfd::FileDialog::new().add_filter("Excel",&["xlsx"]).pick_file().ok_or(anyhow::anyhow!("İmtina"))?)}else{None};
 let result=sync::refresh(&mut d,selected,&s.name)?;
 return Ok(json!(!result.is_null()))
 }
 if op=="pdf"{
 
 let path=bundle::view(&d,&dir,&s.name,a["index"].as_u64().ok_or(anyhow::anyhow!("PDF"))? as usize)?;
 use std::os::windows::process::CommandExt;
 std::process::Command::new(PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("explorer.exe")).arg(path).creation_flags(0x08000000).spawn()?;
 return Ok(V::Null)
 }
 if op=="snapshot"{
 let mut v=snapshot::get(&d)?;sync::overlay(&d,&mut v)?;
 if !v.is_null(){v.as_object_mut().unwrap().remove("docs");if s.role!="admin"{v.as_object_mut().unwrap().remove("sync");}}
 if !admin && !v.is_null(){
 let t=v["tables"].as_object_mut().unwrap();
 t.retain(|k,_|match k.as_str(){
 "Borclar"|"Fakturalar"|"Mədaxil"|"Hesabat"|"Əlaqələr"|"Bölgü"=>can("report"),
 "Sakin hesabları"|"Hesab girişləri"|"Sakinlər"=>can("accounts"),
 "Mərtəbələr"=>can("units"),"RFID kartları"|"Əməliyyat jurnalı"=>can("cards"),_=>false});
 if !can("report"){v["stats"]=json!({});}
 if v["tables"].as_object().unwrap().is_empty(){return Ok(V::Null)}
 }
 return Ok(v)
 }
 if op=="list"{return Ok(json!({
 "u":if can("units"){rows(&d,if can("accounts"){"select * from units order by block,floor+0,num+0"}else{"select id,code,complex,building,block,floor,num,kind,area,state,'','','','' from units order by block,floor+0,num+0"})?}else{json!([])},
 "b":if can("report")||can("invoice"){rows(&d,"select *,total-paid,case when total=paid then 'Ödənilib' when paid=0 then 'Açıq' else 'Qismən' end from ledger order by id desc")?}else{json!([])},
 "p":if can("payments")||can("report"){rows(&d,"select id,payer,unit,amount,day,case when reason is null then 'Aktiv' else 'Ləğv' end,'Mədaxil',method,actor,ref,note,reason from payments order by id desc")?}else{json!([])},
 "x":if can("payments")||can("report"){rows(&d,"select * from parts")?}else{json!([])},
 "t":if can("report")||can("invoice"){rows(&d,"select * from services")?}else{json!([])},
 "h":if can("audit"){rows(&d,"select * from audit order by id desc")?}else{json!([])}
 }))}
 if op=="export"{d.execute("insert into audit(actor,action,detail) values(?,'export','Excel')",[&s.name])?;
 let mut v=rows(&d,"select p.id,p.day,p.unit,u.block,p.payer,p.method,p.amount/100.0,p.actor,p.ref from payments p join units u on u.id=p.unit where reason is null order by day")?;
 let r=v.as_array_mut().unwrap();r.retain(|x|{let t=x[1].as_str().unwrap();t>=f("from") && t<=f("to") && (f("block")=="" || x[3]==f("block"))});
 r.insert(0,json!(["ID","Tarix","Mənzil ID","Blok","Ödəyici","Üsul","AZN","Operator","İstinad"]));
 let mut bills=rows(&d,"select l.id,l.unit,u.block,l.title,l.period,l.issued,l.due,l.total/100.0,l.paid/100.0,(l.total-l.paid)/100.0 from ledger l join units u on u.id=l.unit order by l.id")?;
 let all=bills.as_array_mut().unwrap();
 all.retain(|x|f("block")=="" || x[2]==f("block"));
 let mut debt=all.iter().filter(|x|x[9].as_f64().unwrap_or(0.)>0.).cloned().collect::<Vec<_>>();
 all.retain(|x|{let t=x[5].as_str().unwrap();t>=f("from") && t<=f("to")});
 let hdr=json!(["№","Mənzil ID","Blok","Xidmət","Dövr","Verilib","Son tarix","AZN","Cari ödəniş","Cari borc"]);
 debt.insert(0,hdr.clone());all.insert(0,hdr);
 let mut summary=vec![json!(["Başlanğıc","Son","Blok","Üsul","AZN"])];
 for m in ["Nağd","Bank","Terminal","Digər"]{
 let total=r.iter().filter(|x|x[5]==m).map(|x|(x[6].as_f64().unwrap()*100.).round() as i64).sum::<i64>();
 summary.push(json!([f("from"),f("to"),f("block"),m,total as f64/100.]));
 }
 let v=json!({"1 Mədaxil":v,"2 Dövrün fakturaları":bills,"3 Cari açıq borc":debt,"4 Yekun":summary});
 let p=dir.join(format!("Hesabat-{}.xlsx",Local::now().format("%s-%f")));excel(&p,&v)?;return Ok(json!(p))
 }
 if op=="change"{
 ensure!(pw.chars().count()>=10);
 let h:String=d.query_row("select hash from users where name=?",[&s.name],|r|r.get(0))?;
 ensure!(Argon2::default().verify_password(a["old"].as_str().unwrap_or("").as_bytes(),&PasswordHash::new(&h).map_err(|_|anyhow::anyhow!("Hesab"))?).is_ok(),"Şifrə yanlışdır");
 let hash=Argon2::default().hash_password(pw.as_bytes(),&SaltString::generate(&mut rand_core::OsRng)).map_err(|_|anyhow::anyhow!("Şifrə"))?.to_string();
 d.execute("update users set hash=? where name=?",params![hash,s.name])?;return Ok(V::Null)
 }
 
 if op=="seal"{d.execute("insert into audit(actor,action,detail) values(?,'seal','gsdata')",[&s.name])?;
 let mut v=snapshot::get(&d)?;sync::overlay(&d,&mut v)?;v.as_object_mut().map(|m|m.remove("sync"));ensure!(!v.is_null(),"Mənbə yoxdur");
 let p=dir.join(format!("Reyestr-{}.gsdata",Local::now().format("%s-%f")));
 bundle::save(&d,&v,&p,pw)?;return Ok(json!(p))
 }
 if op=="preview"||op=="openpack"{
 s.pending=None;ensure!(one(&d,"select count(*) from units")?==0,"Boş profil seçin");
 let (v,path)=if op=="preview"{
 let x=rfd::FileDialog::new().set_title("Reyestr Excel").add_filter("Excel",&["xlsx"]).pick_file().ok_or(anyhow::anyhow!("İmtina"))?;
 let folder=rfd::FileDialog::new().set_title("Portal ixracları").pick_folder().ok_or(anyhow::anyhow!("İmtina"))?;
 (snapshot::parse(&x,&folder)?,x.parent().unwrap().to_path_buf())
 }else{
 let p=rfd::FileDialog::new().add_filter("Reyestr",&["gsdata"]).pick_file().ok_or(anyhow::anyhow!("İmtina"))?;
 (bundle::open(&p,pw,None)?,p)
 };
 let result=snapshot::summary(&v);s.pending=Some((v,path,op=="openpack"));return Ok(result)
 }
 if op=="commit"{let (v,path,encrypted)=s.pending.take().ok_or(anyhow::anyhow!("Ön baxış"))?;snapshot::write(&mut d,&v,&s.name,&path,if encrypted{Some(pw)}else{None})?;return Ok(json!("OK"))}
 if op=="backup"{d.execute("insert into audit(actor,action,detail) values(?,'backup','SQLite')",[&s.name])?;return Ok(json!(backup(&d,&dir)?))}
 if op=="read"{return match rfd::FileDialog::new().add_filter("Excel",&["xlsx","xls"]).pick_file(){Some(p)=>read(&p),None=>Ok(V::Null)}}

 if op=="restore"{
 let file=PathBuf::from(f("path"));
 ensure!(file.canonicalize()?.parent()==Some(dir.canonicalize()?.as_path()) && file.file_name().unwrap().to_string_lossy().starts_with("Arxiv-"));
 let src=Db::open_with_flags(&file,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
 validate(&src)?;
 let schema="select name,sql from sqlite_master order by name";
 ensure!(rows(&src,schema)?==rows(&d,schema)?);
 backup(&d,&dir)?;
 d.execute("attach database ? as old",[file.to_str().unwrap()])?;
 }
 let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 let u=f("unit");let title=f("title");let amount=a["amount"].as_i64().unwrap_or(0);
 let mut detail=u.to_string();
 match op{
 "code"=>{ensure!(f("code").len()<=256);let val=protect(f("code").as_bytes(),true)?;
 tx.execute("insert into codes values(?,?) on conflict(unit) do update set secret=excluded.secret",params![u,val])?;}
 "reveal"=>{
 let val:Vec<u8>=tx.query_row("select secret from codes where unit=?",[u],|r|r.get(0)).map_err(|_|anyhow::anyhow!("İlkin kod yoxdur"))?;
 let result=String::from_utf8(protect(&val,false)?)?;
 tx.execute("insert into audit(actor,action,detail) values(?,?,?)",params![s.name,op,u])?;
 tx.commit()?;return Ok(json!(result))
 }
 "restore"=>{
 for t in ["documents","mirror","cards","snapshot","codes","parts","payments","bills","services","units"]{tx.execute(&format!("delete from {t}"),[])?;}
 for t in ["units","services","bills","payments","parts","codes","snapshot","cards","mirror","documents"]{tx.execute(&format!("insert into {t} select * from old.{t}"),[])?;}
 validate(&tx)?;detail=f("path").into()
 }
 "init"|"user"=>{
 ensure!(!name.is_empty() && pw.chars().count()>=10 && (op!="init" || (init && one(&tx,"select count(*) from users")?==0)),"Ad və ən azı 10 simvolluq şifrə");
 let hash=Argon2::default().hash_password(pw.as_bytes(),&SaltString::generate(&mut rand_core::OsRng)).map_err(|_|anyhow::anyhow!("Şifrə"))?.to_string();
 tx.execute("insert into users values(?,?,?)",params![name,hash,if init{"admin"}else{f("role")}])?;
 detail=name.into();
 if init && s.demo{for i in 1..=6{let b=(64+i as u8) as char;
 unit(&tx,&json!([format!("TEST{i}"),format!("D{i}"),"DEMO","1",b.to_string(),"1","1","Mənzil","60","Test","Nümunə","","",""]))?;
 tx.execute("insert into services(unit,title,fee,start,finish) values(?,'Demo xidmət',2500,'2020-01','')",[format!("TEST{i}")])?;}}
 }
 "edit"=>{let r:Vec<String>=serde_json::from_value(a["row"].clone())?;ensure!(r.len()==14 && !r[1].is_empty() && !r[4].is_empty() && !r[6].is_empty());ensure!(tx.query_row("select count(*) from units where code=? and id<>?",params![r[1],r[0]],|x|x.get::<_,i64>(0))?==0,"Təkrar kod");ensure!(tx.execute("update units set code=?2,complex=?3,building=?4,block=?5,floor=?6,num=?7,kind=?8,area=?9,state=?10,owner=?11,resident=?12,phone=?13,username=?14 where id=?1",rusqlite::params_from_iter(r.iter()))?==1);detail=r[0].clone()}
 "import"=>{let r=a["rows"].as_array().ok_or(anyhow::anyhow!("Excel"))?;for x in r{unit(&tx,x)?}detail=r.len().to_string()}
 "service"=>{
 let start=month(f("start"))?;let end=f("finish");
 ensure!(!title.is_empty() && (end=="" || month(end)? >= start) && (1..=1000000000).contains(&amount));
 ensure!(tx.execute("insert into services(unit,title,fee,start,finish) select ?1,?2,?3,?4,?5 where not exists(select 1 from services where unit=?1 and title=?2 and (finish='' or finish>=?4) and (?5='' or start<=?5))",params![u,title,amount,start,end])?==1,"Tarif tarixləri üst-üstə düşür")
 }
 "end"=>{ensure!(tx.execute("update services set finish=?1 where id=?2 and start<=?1 and not exists(select 1 from bills where service=?2 and period>?1)",params![month(f("finish"))?,f("id")])?==1);detail=f("id").into()}
 "bill"=>{
 let m=month(f("period"))?;let issue=day(f("issued"))?;let due=day(f("due"))?;ensure!(issue<=due);
 let n=tx.execute("insert into bills(service,period,issued,due,total) select id,?1,?2,?3,fee from services where start<=?1 and (finish='' or finish>=?1) on conflict(service,period) do nothing",params![m,issue,due])?;
 detail=format!("{m} • {n} yeni faktura")
 }
 "pay"=>{
 let mut left=amount;let method=f("method");let date=day(f("day"))?;
 ensure!((1..=1000000000).contains(&amount) && !f("payer").is_empty() && !f("ref").is_empty() && matches!(method,"Nağd"|"Bank"|"Terminal"|"Digər"));
 tx.execute("insert into payments(unit,payer,amount,day,method,actor,ref,note) values(?,?,?,?,?,?,?,?)",params![u,f("payer"),amount,date,method,s.name,f("ref"),f("note")])?;
 let id=tx.last_insert_rowid();
 let mut st=tx.prepare("select id,total-paid from ledger where unit=?1 and total>paid and issued<=?2 and (?3='' or id=?3) order by due,id")?;
 let list=st.query_map(params![u,date,f("id")],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,i64>(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
 for (b,due) in list{let x=left.min(due);tx.execute("insert into parts values(?,?,?)",params![id,b,x])?;left-=x;if left==0{break}}
 ensure!(left==0,"Məbləğ həmin tarixdə açıq borcdan çoxdur");detail=format!("#{id} · {u}")
 }
 "reverse"=>{ensure!(!f("reason").is_empty() && tx.execute("update payments set reason=? where id=? and reason is null",params![f("reason"),f("id")])?==1,"Ləğv alınmadı");detail=f("id").into()}
 _=>bail!("Əməliyyat tanınmadı")
 }
 tx.execute("insert into audit(actor,action,detail) values(?,?,?)",params![if init{name}else{&s.name},op,detail])?;tx.commit()?;
 Ok(json!(detail))
}
#[tauri::command]
async fn api(app:tauri::AppHandle,state:tauri::State<'_,Mutex<Session>>,a:V)->Result<V,String>{
 let mut path=app.path().app_local_data_dir().map_err(|e|e.to_string())?;
 if std::env::args().nth(1).as_deref()==Some("--isolated-test"){path=path.join(format!("Test-{}",std::process::id()));}
 run(&path,&mut *state.lock().map_err(|_|"Sessiya")?,a).map_err(|e|e.to_string())
}
#[tauri::command]
fn appearance(window:tauri::WebviewWindow,glass:bool,dark:bool)->bool{
 use tauri::window::{Effect,EffectsBuilder,Color};
 if glass{window.set_effects(EffectsBuilder::new().effect(Effect::Acrylic).color(if dark{Color(18,32,47,175)}else{Color(218,236,245,172)}).build()).is_ok()}
 else{window.set_effects(None).is_ok()}
}
fn main(){tauri::Builder::default().manage(Mutex::new(Session::default())).invoke_handler(tauri::generate_handler![api,appearance]).run(tauri::generate_context!()).expect("Gənclər şəhəri");}

include!("tests.rs");
