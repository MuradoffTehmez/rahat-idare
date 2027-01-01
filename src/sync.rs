use super::snapshot::sheet;
use super::*;
use std::collections::{BTreeMap as Map,BTreeSet as Set};
use std::time::UNIX_EPOCH;
fn groups(s:&str)->Set<&str>{s.split(',').map(str::trim).collect()}
fn stamp(p:&Path)->Result<i64>{
 Ok(p.metadata()?.modified()?.duration_since(UNIX_EPOCH)?.as_millis() as i64)
}
fn apply(d:&mut Db,p:&Path,modified:i64,hash:&str,rows:&[Vec<String>],log:&[Vec<String>],admin:&[Vec<String>],floors:&[Vec<String>],extras:&[Vec<String>],actor:&str)->Result<V>{
 let mut codes=Map::new();
 let mut uids=Set::new();let mut complete=0;let mut next=String::new();let mut current=String::new();
 let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 let snapshot=snapshot::get(&tx)?;
 for r in snapshot["tables"]["Mənzillər"].as_array().ok_or(anyhow::anyhow!("Əsas reyestr yoxdur"))?{
 codes.insert(r[2].as_str().unwrap_or_default().to_string(),r[0].as_str().unwrap_or_default().to_string());
 }
 ensure!(rows.len()==codes.len() && !rows.is_empty(),"Mənzil sayı dəyişib");
 let mut standards=Map::<String,Map<String,usize>>::new();
 for r in rows{*standards.entry(r[1].clone()).or_default().entry(r[13].clone()).or_default()+=1;}
 let mut exceptions=vec![];
 let mut seen=Set::new();let mut normalized=vec![];
 for r in rows{
 let id=codes.get(&r[0]).ok_or(anyhow::anyhow!("Kod fərqi"))?;
 ensure!(seen.insert(id),"Təkrar mənzil");
 let count=[8,9].iter().filter(|&&j|!r[j].is_empty()).count();
 ensure!(r[5].parse::<usize>()?==count && r[4].parse::<usize>()?==2,"Kart sayı uyğun deyil");
 if count==2{complete+=1}else if next.is_empty(){next=id.clone()}
 if !r[13].is_empty(){
 let typical=standards[&r[1]].iter().max_by_key(|(_,n)|*n).unwrap().0;
 if typical!=&r[13]{
 ensure!(tx.query_row("select count(*) from approved_access where unit=? and expected=?",params![id,r[13]],|z|z.get::<_,i64>(0))?==1,"Təsdiqlənməmiş qeyri-standart icazə");
 exceptions.push(id.clone());
 }
 for (uid,actual) in [(8,14),(9,16)]{
 if !r[uid].is_empty(){ensure!(groups(&r[actual])==groups(&r[13]),"Faktiki qrup fərqi");}
 }}
 let mut row=r.clone();row.insert(0,id.clone());normalized.push(row);
 for j in [8,9]{
 let uid=&r[j];if uid.is_empty(){continue}
 ensure!(uids.insert(uid.to_uppercase()),"Təkrar UID");
 ensure!(tx.execute("insert into cards(uid,unit,slot,permission) values(?,?,?,?) on conflict(uid) do update set permission=excluded.permission where cards.unit=excluded.unit and cards.slot=excluded.slot",params![uid,id,j-7,r.to_vec().join("|")])?==1,"UID başqa mənzilə düşür");
 }
 }
 let cardcount=uids.len();
 let mut extra_rows=Vec::new();
 let mut extra_slots=Set::new();
 let main_by_code=rows.iter().map(|r| (r[0].as_str(),r)).collect::<Map<_,_>>();
 for r in extras{
  ensure!(r.len()==8,"Əlavə kart sütunları uyğun deyil");
  let id=codes.get(&r[0]).ok_or(anyhow::anyhow!("Əlavə kartın mənzil kodu tapılmadı"))?;
  let main=main_by_code.get(r[0].as_str()).ok_or(anyhow::anyhow!("Əsas kart reyestri yoxdur"))?;
  let slot=r[2].parse::<i64>()?;
  ensure!(matches!(slot,3|4)&&!main[8].is_empty()&&!main[9].is_empty(),"Əlavə kartdan əvvəl iki əsas kart olmalıdır");
  let uid=&r[3];
  ensure!(!uid.is_empty()&&uid.len()<=20&&uid.bytes().all(|b|b.is_ascii_digit())&&uids.insert(uid.to_uppercase()),"Əlavə UID yanlışdır və ya təkrarlanır");
  ensure!(!main[13].is_empty()&&groups(&r[4])==groups(&main[13])&&r[5]=="Aktiv"&&r[6]=="Göndərildi","Əlavə kart təsdiqi və giriş qrupu uyğun deyil");
  ensure!(extra_slots.insert((id.clone(),slot)),"Əlavə kart yuvası təkrarlanır");
  ensure!(tx.execute("insert into cards(uid,unit,slot,permission) values(?,?,?,?) on conflict(uid) do update set permission=excluded.permission where cards.unit=excluded.unit and cards.slot=excluded.slot",params![uid,id,slot,r[4]])?==1,"Əlavə kart başqa mənzilə düşür");
  let mut row=r.clone();row.insert(0,id.clone());extra_rows.push(row);
 }
 for (id,slot) in &extra_slots{ensure!(*slot!=4||extra_slots.contains(&(id.clone(),3)),"Əvvəl üçüncü kart qeyd edilməlidir")}
 ensure!(one(&tx,"select count(*) from cards")?==uids.len() as i64,"Kart silinib və ya əvəz edilib");
 let extra_count=extra_rows.len();
 for a in admin{if !a[2].is_empty(){ensure!(uids.insert(a[2].to_uppercase()),"Təkrar admin kartı")}}
 let mut events=vec![];
 for l in log{
 let id=codes.get(&l[1]).ok_or(anyhow::anyhow!("Jurnal kodu"))?;
 ensure!(tx.query_row("select count(*) from cards where uid=? and unit=?",params![l[4],id],|r|r.get::<_,i64>(0))?==1,"Jurnal kartı uyğun deyil");
 let mut r=l.clone();r.insert(0,id.clone());events.push(r);current=id.clone();
 }
 if one(&tx,"select count(*) from mirror")?>0{
 let old:String=tx.query_row("select body from mirror",[],|r|r.get(0))?;
 let prev:V=serde_json::from_str(&old)?;
 ensure!(events.len()>=prev["Əməliyyat jurnalı"].as_array().unwrap().len() && admin.len()==prev["Admin kartları"].as_array().unwrap().len() && floors.len()==prev["Mərtəbələr"].as_array().unwrap().len(),"Natamam fayl");
 ensure!(modified>=one(&tx,"select modified from mirror")?,"Köhnə mənbə");
 }
 let meta=json!({"exceptions":exceptions,"path":p,"time":Local::now().to_rfc3339(),"admin":uids.len()-cardcount-extra_count,"cards":cardcount,"extra":extra_count,"full":complete,"total":rows.len(),"next":next,"current":current,"hash":hash});
 let body=json!({"RFID kartları":normalized,"Əlavə RFID kartları":extra_rows,"Əməliyyat jurnalı":events,"Admin kartları":admin,"Mərtəbələr":floors});
 tx.execute("insert or replace into mirror values(1,?,?,?,?,?)",params![p.to_str().unwrap(),modified,hash,meta.to_string(),body.to_string()])?;
 tx.execute("insert into audit(actor,action,detail) values(?,'RFID',?)",params![actor,meta.to_string()])?;
 tx.commit()?;Ok(meta)
}
pub fn refresh(d:&mut Db,selected:Option<PathBuf>,actor:&str)->Result<V>{
 let p=if let Some(p)=selected{p}else{
 if one(d,"select count(*) from mirror")?==0{return Ok(V::Null)}
 PathBuf::from(d.query_row("select path from mirror",[],|r|r.get::<_,String>(0))?)
 };
 let now=stamp(&p)?;
 if one(d,"select count(*) from mirror")?>0 && now==one(d,"select modified from mirror")? && d.query_row("select path from mirror",[],|r|r.get::<_,String>(0))?==p.to_string_lossy(){return Ok(V::Null)}
 ensure!(std::time::SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as i64-now>=2000,"Fayl yazılır");
 let h=snapshot::fingerprint(&p)?;
 let r=sheet(&p,"RFID kartları",7,"BCDEFGHIJKLMNOPQRST")?;
 let l=sheet(&p,"Əməliyyat jurnalı",2,"ABCDEFGH")?;
 let extras={
  use calamine::{open_workbook_auto,Reader};
  let w=open_workbook_auto(&p)?;
  if w.sheet_names().iter().any(|n|n=="Əlavə RFID kartları"){drop(w);sheet(&p,"Əlavə RFID kartları",2,"ABCDEFGH")?}else{Vec::new()}
 };
 let a=sheet(&p,"Admin kartları",7,"BCDEFGHIJK")?;
 let f=sheet(&p,"Mərtəbələr",7,"BCDEFGHI")?;
 let main=sheet(&p,"Mənzillər",5,"BC")?;
 let old=snapshot::get(d)?;
 let src=old["tables"]["Mənzillər"].as_array().ok_or(anyhow::anyhow!("Əsas baza yoxdur"))?;
 ensure!(src.len()==main.len() && main.iter().all(|x|src.iter().any(|v|v[0]==x[0] && v[2]==x[1])),"Mənzil ID fərqi");
 ensure!(stamp(&p)?==now && snapshot::fingerprint(&p)?==h,"Dəyişən fayl");
 apply(d,&p,now,&h,&r,&l,&a,&f,&extras,actor)
}
pub fn overlay(d:&Db,v:&mut V)->Result<()>{
 if one(d,"select count(*) from mirror")?==0{return Ok(())}
 let (meta,body):(String,String)=d.query_row("select meta,body from mirror",[],|r|Ok((r.get(0)?,r.get(1)?)))?;
 let data:V=serde_json::from_str(&body)?;
 for (k,r) in data.as_object().unwrap(){v["tables"][k]=r.clone()}
 v["sync"]=serde_json::from_str(&meta)?;Ok(())
}
#[cfg(test)]
#[test]
fn card_update()->Result<()>{
 let mut db=Db::open_in_memory()?;db.execute_batch(include_str!("schema.sql"))?;
 db.execute("insert into snapshot values(1,?)",[json!({"tables":{"Mənzillər":[["U","U","C"]]}}).to_string()])?;
 db.execute("insert into units(id,code) values('U','C')",[])?;
 let mut row=vec![String::new();19];row[0]="C".into();row[4]="2".into();row[5]="0".into();
 let mut run=|r:Vec<String>,t|apply(&mut db,Path::new("test"),t,"hash",&[r],&[],&[],&[],&[],"test");
 run(row.clone(),1)?;row[5]="1".into();row[8]="00000000000001AB".into();run(row.clone(),2)?;run(row.clone(),2)?;
 row[5]="2".into();row[9]=row[8].clone();ensure!(run(row.clone(),3).is_err());
 row[9]="00000000000002AB".into();run(row.clone(),4)?;
 row[8].clear();row[5]="1".into();ensure!(run(row,5).is_err());
 ensure!(one(&db,"select count(*) from cards")?==2);Ok(())
}
pub fn approve(d:&Db,p:&Path,code:&str,actor:&str)->Result<()>{
 let rows=sheet(p,"RFID kartları",7,"BCDEFGHIJKLMNOPQRST")?;
 let mut selected=rows.iter().filter(|x|x[0]==code);
 let r=selected.next().ok_or(anyhow::anyhow!("Ev kodu tapılmadı"))?;
 ensure!(selected.next().is_none()&&!r[13].is_empty()&&r[13]==r[14]&&r[14]==r[16]&&r[18]=="Uyğundur");
 ensure!(rows.iter().filter(|x|x[1]==r[1]&&x[13]==r[13]).count()==1);
 let snapshot=snapshot::get(d)?;
 let units=snapshot["tables"]["Mənzillər"].as_array().unwrap();
 let id=units.iter().find(|x|x[2]==code).and_then(|x|x[0].as_str()).ok_or(anyhow::anyhow!("ID yoxdur"))?;
 let tx=d.unchecked_transaction()?;
 tx.execute("insert into approved_access(unit,expected) values(?,?)",params![id,r[13]])?;
 tx.execute("insert into audit(actor,action,detail) values(?,'RFID • yerli müqayisə istisnası',?)",params![actor,id])?;
 tx.commit()?;Ok(())
}

#[test]
fn v5_workbook_live_mirror_keeps_full_uid_and_retries_unchanged_source() -> Result<()> {
 use rust_xlsxwriter::Workbook;
 use std::time::{SystemTime,Duration};
 fn workbook(path:&Path, uid:Option<&str>, age:u64)->Result<()> {
  let mut w=Workbook::new();
  let units=w.add_worksheet().set_name("Mənzillər")?;
  units.write_string(4,1,"U")?.write_string(4,2,"C")?;
  let cards=w.add_worksheet().set_name("RFID kartları")?;
  cards.write_string(6,1,"C")?.write_string(6,2,"A")?
       .write_string(6,5,"2")?.write_string(6,6,if uid.is_some(){"1"}else{"0"})?
       .write_string(6,14,"TEST-A")?;
  if let Some(uid)=uid {
   cards.write_string(6,9,uid)?.write_string(6,15,"TEST-A")?;
  }
  let journal=w.add_worksheet().set_name("Əməliyyat jurnalı")?;
  journal.write_string(0,0,"Tarix")?;
  if let Some(uid)=uid {
   journal.write_string(1,0,"2026-01-01 10:00:00")?.write_string(1,1,"C")?
          .write_string(1,4,uid)?.write_string(1,5,"TEST-A")?
          .write_string(1,6,"Aktiv")?.write_string(1,7,"Göndərildi")?;
  }
  w.add_worksheet().set_name("Admin kartları")?.write_string(0,0,"Başlıq")?;
  w.add_worksheet().set_name("Mərtəbələr")?.write_string(0,0,"Başlıq")?;
  w.save(path)?;
  std::fs::OpenOptions::new().write(true).open(path)?.set_modified(SystemTime::now()-Duration::from_secs(age))?;
  Ok(())
 }
 let root=std::env::temp_dir().join(format!("gencler-v5-{}-{}",std::process::id(),chrono::Utc::now().timestamp_nanos_opt().unwrap()));
 std::fs::create_dir(&root)?;
 let path=root.join("v5-fixture.xlsx");
 let mut db=Db::open_in_memory()?;
 db.execute_batch(include_str!("schema.sql"))?;
 db.execute("insert into snapshot values(1,?)",[json!({"tables":{"Mənzillər":[["U","U","C"]]}}).to_string()])?;
 db.execute("insert into units(id,code) values('U','C')",[])?;
 workbook(&path,None,10)?;
 assert_eq!(refresh(&mut db,Some(path.clone()),"administrator")?["cards"],0);
 let uid="09007199254740993";
 workbook(&path,Some(uid),5)?;
 assert_eq!(refresh(&mut db,None,"administrator")?["cards"],1);
 assert!(refresh(&mut db,None,"administrator")?.is_null());
 let stored:String=db.query_row("select uid from cards",[],|r|r.get(0))?;
 assert_eq!(stored,uid);
 assert_eq!(one(&db,"select count(*) from cards")?,1);
 Ok(())
}
#[test]
fn v5_extra_cards_keep_two_main_slots_and_confirmed_groups() -> Result<()> {
 let mut db=Db::open_in_memory()?;
 db.execute_batch(include_str!("schema.sql"))?;
 db.execute("insert into snapshot values(1,?)",[json!({"tables":{"Mənzillər":[["U","U","1021"]]}}).to_string()])?;
 db.execute("insert into units(id,code) values('U','1021')",[])?;
 let mut row=vec![String::new();19];
 row[0]="1021".into();row[1]="A".into();row[4]="2".into();row[5]="2".into();
 row[8]="9007199254740991".into();row[9]="9007199254740992".into();
 row[13]="TEST-A".into();row[14]="TEST-A".into();row[16]="TEST-A".into();
 let extra=|slot:&str,uid:&str,group:&str| ["1021","Test",slot,uid,group,"Aktiv","Göndərildi","01.01.2027"].map(str::to_owned).to_vec();
 let main=[row];
 assert!(apply(&mut db,Path::new("test"),1,"hash",&main,&[],&[],&[],&[extra("4","9007199254740993","TEST-A")],"test").is_err());
 assert_eq!(one(&db,"select count(*) from cards")?,0);
 assert!(apply(&mut db,Path::new("test"),2,"hash",&main,&[],&[],&[],&[extra("3","9007199254740993","TEST-B")],"test").is_err());
 let third=extra("3","09007199254740993","TEST-A");
 let fourth=extra("4","09007199254740994","TEST-A");
 let result=apply(&mut db,Path::new("test"),3,"hash",&main,&[],&[],&[],&[third,fourth],"test")?;
 assert_eq!(result["cards"],2);
 assert_eq!(result["extra"],2);
 assert_eq!(result["full"],1);
 assert_eq!(one(&db,"select count(*) from cards")?,4);
 let uid:String=db.query_row("SELECT uid FROM cards WHERE slot=3",[],|r|r.get(0))?;
 assert_eq!(uid,"09007199254740993");
 Ok(())
}