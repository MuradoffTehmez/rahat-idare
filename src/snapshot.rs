use super::*;
use calamine::{Reader,open_workbook_auto};
use std::collections::BTreeMap as Map;
#[cfg(feature = "legacy-source-tools")]
use std::collections::BTreeSet as Set;
use sha2::{Sha256,Digest};
type Row=Vec<String>;
pub fn sheet(p:&Path,name:&str,start:u32,letters:&str)->Result<Vec<Row>>{
 let mut w=open_workbook_auto(p)?;
 let names=w.sheet_names().to_owned();
 let tab=if name=="#"{&names[0]}else{name};
 let a=w.worksheet_range(tab)?;
 ensure!(a.height()<100000 && a.width()<200);
 let mut out=vec![];
 for i in start-1..=a.end().unwrap_or_default().0{
 for b in letters.bytes(){
 if matches!((name,b),("RFID kartları",b'J'|b'K')|("Admin kartları",b'D')|("Əlavə RFID kartları",b'D')|("Əməliyyat jurnalı",b'E')){
 if let Some(cell)=a.get_value((i,(b-b'A') as u32)){
 ensure!(matches!(cell,calamine::Data::String(_)|calamine::Data::Empty),"{}!{}{} • UID mətn olmalıdır. Rəqəm bərpa edilmir.",name,b as char,i+1);
 }}}
 let row:Row=letters.bytes().map(|b|a.get_value((i,(b-b'A') as u32)).map(|x|x.to_string().trim().to_string()).unwrap_or_default()).collect();
 if row.iter().any(|s|!s.is_empty()){out.push(row)}
 }
 Ok(out)
}
pub fn cents(s:&str)->Result<i64>{
 let s=s.trim();let neg=s.starts_with('-');let raw=s.strip_prefix('-').unwrap_or(s);
 let (whole,frac)=if let Some(pair)=raw.split_once('.') {pair}else{raw.split_once(',').unwrap_or((raw,""))};
 let groups=whole.split(',').collect::<Vec<_>>();
 ensure!(groups.len()==1||groups[0].len()<=3&&groups[1..].iter().all(|x|x.len()==3),"Minlik formatı");
 let whole=groups.concat();
 ensure!(!whole.is_empty()&&whole.len()<=11&&frac.len()<=2&&whole.bytes().chain(frac.bytes()).all(|b|b.is_ascii_digit()),"Məbləğ formatı • iki qəpik rəqəmi");
 let n=whole.parse::<i64>()?*100+format!("{:0<2}",frac).parse::<i64>()?;
 Ok(if neg{-n}else{n})
}
#[test]
fn excel_precision()->Result<()>{
 let p=std::env::temp_dir().join(format!("precision-{}.xlsx",std::process::id()));
 let ids=["9007199254740992","9007199254740993","12345678901234561","12345678901234562","00000000000001AB"];
 let db=Db::open_in_memory()?;db.execute_batch("create table mirror_test(uid text primary key)")?;
 for bad in [false,true]{
 let mut w=rust_xlsxwriter::Workbook::new();
 let s=w.add_worksheet();s.write_number(0,0,25.50)?.write_string(1,0,"25.50")?.write_string(2,0,"25,50")?;
 let tabs=[("RFID kartları",9,"J"),("Admin kartları",3,"D"),("Əməliyyat jurnalı",4,"E")];
 for (tab,col,_) in tabs{let sh=w.add_worksheet();sh.set_name(tab)?;
 for (i,id) in ids.iter().enumerate(){sh.write_string(i as u32,col,*id)?;}
 if bad{sh.write_number(5,col,12345678901234561.0)?;}}
 w.save(&p)?;
 for x in sheet(&p,"#",1,"A")?{assert_eq!(cents(&x[0])?,2550)}
 for (tab,_,letter) in tabs{let rows=sheet(&p,tab,1,letter);
 if bad{assert!(rows.unwrap_err().to_string().contains(&format!("{tab}!{letter}6")));continue}
 for x in rows?{db.execute("insert or ignore into mirror_test values(?)",[&x[0]])?;}}
 let found=db.prepare("select uid from mirror_test order by rowid")?.query_map([],|r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
 assert_eq!(found,ids);
 let export=p.with_extension("export.xlsx");
 let table=json!(found.iter().map(|id|vec![id]).collect::<Vec<_>>());
 excel(&export,&table)?;assert_eq!(read(&export)?,table);std::fs::remove_file(export)?;
 }
 std::fs::remove_file(p)?;Ok(())
}
pub fn fingerprint(p:&Path)->Result<String>{Ok(crate::hex_lower(&Sha256::digest(std::fs::read(p)?)))}
#[cfg(feature = "legacy-source-tools")]
fn stats(rows:&[Row],i:usize)->Result<i64>{rows.iter().try_fold(0,|a,r|Ok(a+cents(&r[i])?))}
#[cfg(feature = "legacy-source-tools")]
fn unique(rows:&[Row])->Result<()>{
 let mut seen=Set::new();for r in rows{ensure!(!r[0].is_empty() && seen.insert(&r[0]),"Təkrar və ya boş ID")}Ok(())
}
#[cfg(feature = "legacy-source-tools")]
fn key(r:&Row,idx:&[usize])->String{idx.iter().map(|&i|r[i].as_str()).collect::<Vec<_>>().join("|")}
#[cfg(feature = "legacy-source-tools")]
fn lookup(r:&Vec<Row>,idx:&[usize])->Map<String,String>{
 let mut m=Map::new();for row in r{m.entry(key(row,idx)).and_modify(|v:&mut String|v.clear()).or_insert(row[0].clone());}m
}
#[cfg(feature = "legacy-source-tools")]
pub fn parse(path:&Path)->Result<V>{
 let hashes=vec![fingerprint(path)?];
 let mut tables=Map::<String,Vec<Row>>::new();
 for (name,start,cols) in [
 ("Mənzillər",5,"BCDEFGHIJKL"),("Əmlaklar",7,"BCDEFGHIJK"),
 ("Sakin hesabları",7,"BCDEFGHIJL"),("Hesab girişləri",3,"ABCDEFGHIJLMNOP"),
 ("Sakinlər",6,"ABCDF"),("RFID kartları",7,"BCDEFGHIJKLMNOPQRST"),
 ("Admin kartları",7,"BCDEFGHIJK"),("Cihazlar",7,"BCDEFGHIJKLMNOPQRSTUVWXYZ"),
 ("Giriş qrupları",7,"BCDEFGH"),("Sistem strukturu",6,"BCDEF"),
 ("Mərtəbələr",7,"BCDEFGHI"),("Əməliyyat jurnalı",2,"ABCDEFGH")]{
 let mut r=sheet(path,name,start,cols)?;
 if name=="Giriş qrupları"||name=="Sistem strukturu"{r.retain(|v|!v[1].is_empty())}
 tables.insert(name.into(),r);
 }
 let docs=pdf_index(path,&tables["Hesab girişləri"])?;
 for r in tables.get_mut("Hesab girişləri").unwrap(){r.remove(12);}
 let props=&tables["Əmlaklar"];let main=&tables["Mənzillər"];
 unique(props)?;unique(main)?;
 let ids:Map<_,_>=props.iter().map(|r|(r[0].clone(),r[1].clone())).collect();
 let codes=lookup(main,&[1]);ensure!(codes.len()==main.len());
 for r in main.iter().chain(&tables["Sakin hesabları"]){ensure!(ids.get(&r[0])==Some(&r[1]),"Əmlak ID / kod uyğunluğu")}
 let addr=lookup(props,&[2,3,4,5]);let usernames=lookup(&tables["Sakin hesabları"],&[8]);
 let mut units=vec![];
 for p in props{
 let m=main.iter().find(|r|r[0]==p[0]);if m.is_none(){continue}
 let get=|i:usize|m.map(|r|r[i].clone()).unwrap_or_default();
 let complex=tables["Hesab girişləri"].iter().find(|r|addr.get(&key(r,&[3,4,5,6]))==Some(&p[0])).map(|r|r[2].clone()).unwrap_or_default();
 units.push(json!([p[0],p[1],complex,p[2],p[3],p[4],p[5],p[8],p[7],"",p[6],get(5),get(6),get(10)]));
 }
 let mut stats_map=Map::<String,i64>::new();
 let mut q=|k:&str,v:i64|{stats_map.insert(k.into(),v);};
 q("PDF",docs.iter().filter(|row|!row[1].is_empty()).count() as i64);
 q("Mənzil",units.len() as i64);
 q("Əlavə əmlak",props.len() as i64-units.len() as i64);
  for (k,rr) in &mut tables{
 let mut unknown=0;
 for x in rr.iter_mut(){
 let id=match k.as_str(){
 "Hesab girişləri"=>addr.get(&key(x,&[3,4,5,6])).filter(|v|!v.is_empty()).or_else(||{
 let u=usernames.get(&x[9])?;
 if !x[9].is_empty()&&!u.is_empty()&&codes.get(&x[1])==Some(u){Some(u)}else{None}
 }),
 "Sakinlər"|"RFID kartları"=>codes.get(&x[0]),
 "Əməliyyat jurnalı"=>codes.get(&x[1]),
 "Sakin hesabları"|"Mənzillər"|"Əmlaklar"=>ids.get_key_value(&x[0]).map(|(id,_)|id),
 _=>continue}.cloned().unwrap_or_default();
 if id.is_empty(){unknown+=1}x.insert(0,id);
 }
 if unknown>0{q(&format!("Uyğunlaşmadı • {k}"),unknown)}
 }
 ensure!(hashes[0]==fingerprint(path)?,"Mənbə dəyişib");Ok(json!({"version":2,"origin":"GSL1","docs":docs,"stats":stats_map,"units":units,"tables":tables,"hashes":hashes,"time":Local::now().to_rfc3339()}))
}

pub fn summary(v:&V)->V{
 let mut counts=Map::new();
 for (k,r) in v["tables"].as_object().unwrap(){counts.insert(k,r.as_array().unwrap().len());}
 json!({"counts":counts,"stats":v["stats"],"time":v["time"],"hashes":v["hashes"]})
}
#[cfg(test)]
pub fn write(d:&mut Db,v:&V,actor:&str,base:&Path,password:Option<&str>)->Result<()>{
 ensure!(v["version"]==2);
 let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 ensure!(one(&tx,"select count(*) from units")?==0 && one(&tx,"select count(*) from snapshot")?==0,"Yalnız boş bazaya idxal mümkündür");
 for row in v["units"].as_array().ok_or(anyhow::anyhow!("Paket"))?{
 let r:Row=serde_json::from_value(row.clone())?;
 ensure!(r.len()==14 && !r[0].is_empty());
 tx.execute("insert into units values(?,?,?,?,?,?,?,?,?,?,?,?,?,?)",rusqlite::params_from_iter(r.iter()))?;
 }
 if let Some(pw)=password{ensure!(crate::bundle::open(base,pw,Some(&tx))?==*v,"Paket dəyişib")}else{crate::bundle::local(&tx,v,base)?;}
 let mut public=v.clone();
 if let Some(private)=public.as_object_mut().unwrap().remove("operations"){crate::transfer::restore(&tx,&private)?;}
 tx.execute("insert into snapshot values(1,?)",[public.to_string()])?;
 tx.execute("insert into audit(actor,action,detail) values(?,'snapshot',?)",params![actor,summary(v).to_string()])?;
 validate(&tx)?;tx.commit()?;Ok(())
}

pub fn cipher(pw:&str,salt:&[u8])->Result<aes_gcm::Aes256Gcm>{
 use aes_gcm::KeyInit;
 ensure!(pw.chars().count()>=12,"Paket üçün 12+ simvol");
 let mut key=[0u8;32];
 Argon2::default().hash_password_into(pw.as_bytes(),salt,&mut key).map_err(|_|anyhow::anyhow!("Açar"))?;
 Ok(aes_gcm::Aes256Gcm::new((&key).into()))
}
#[cfg(feature = "legacy-source-tools")]
pub fn seal(v:&V,pw:&str)->Result<Vec<u8>>{
 use aes_gcm::aead::Aead;use rand_core::RngCore;
 let mut head=[0u8;28];rand_core::OsRng.fill_bytes(&mut head);
 let mut buf=head.to_vec();buf.extend(cipher(pw,&head[..16])?.encrypt(aes_gcm::Nonce::from_slice(&head[16..]),v.to_string().as_bytes()).map_err(|_|anyhow::anyhow!("Paket"))?);
 Ok(buf)
}
#[cfg(feature = "legacy-source-tools")]
pub fn unseal(b:&[u8],pw:&str)->Result<V>{
 use aes_gcm::aead::Aead;
 ensure!(b.len()>44);
 let raw=cipher(pw,&b[..16])?.decrypt(aes_gcm::Nonce::from_slice(&b[16..28]),&b[28..]).map_err(|_|anyhow::anyhow!("Şifrə və ya paket yanlışdır"))?;
 let v:V=serde_json::from_slice(&raw)?;ensure!(v["version"]==2 && v["tables"].is_object() && v["units"].is_array() && v["tables"].as_object().unwrap().values().all(|r|r.is_array()));
 Ok(v)
}
#[cfg(test)]
pub fn get(d:&Db)->Result<V>{
 if one(d,"select count(*) from snapshot")?==0{return Ok(V::Null)}
 let raw:String=d.query_row("select body from snapshot",[],|r|r.get(0))?;
 Ok(serde_json::from_str(&raw)?)
}

#[cfg(feature = "legacy-source-tools")]
fn xml_tags(x:&str,tag:&[u8])->Result<Vec<Map<String,String>>>{
 use quick_xml::{Reader,events::Event};
 let mut r=Reader::from_str(x);let mut out=vec![];
 loop{match r.read_event()?{
 Event::Start(e)|Event::Empty(e) if e.local_name().as_ref()==tag=>{
 let mut m=Map::new();
 for a in e.attributes(){let a=a?;m.insert(std::str::from_utf8(a.key.local_name().as_ref())?.to_string(),a.decode_and_unescape_value(r.decoder())?.to_string());}
 out.push(m)
 },Event::Eof=>break,_=>{}
 }}Ok(out)
}
pub fn pdf_path(root:&Path,rel:&str)->Result<PathBuf>{
 let p=Path::new(rel);
 ensure!(p.components().all(|x|matches!(x,std::path::Component::Normal(_))) && p.components().count()==3 && !rel.contains(':') && rel.to_lowercase().ends_with(".pdf"));
 let path=root.join(p).canonicalize()?;
 ensure!(path.starts_with(root.canonicalize()?) && path.is_file());
 Ok(path)
}
#[cfg(feature = "legacy-source-tools")]
fn pdf_index(book:&Path,accounts:&[Row])->Result<Vec<Row>>{
 use std::io::Read;
 let mut zip=zip::ZipArchive::new(std::fs::File::open(book)?)?;
 let mut rel=String::new();let mut xml=String::new();
 zip.by_name("xl/worksheets/_rels/sheet8.xml.rels")?.read_to_string(&mut rel)?;
 zip.by_name("xl/worksheets/sheet8.xml")?.read_to_string(&mut xml)?;
 let mut targets=Map::new();for a in xml_tags(&rel,b"Relationship")?{
 if a.get("Type").is_some_and(|x|x.ends_with("/hyperlink")){targets.insert(a["Id"].clone(),a["Target"].clone());}}
 let mut links=Map::new();for a in xml_tags(&xml,b"hyperlink")?{
 if let Some(t)=targets.get(&a["id"]){links.insert(a["ref"].clone(),percent_encoding::percent_decode_str(t).decode_utf8()?.replace('\\',"/"));}}
 let mut result=vec![];
 for (i,r) in accounts.iter().enumerate(){
 let rel=links.get(&format!("N{}",i+3)).cloned().unwrap_or_default();
 let mut hash=String::new();
 ensure!(Path::new(&rel).file_name().and_then(|x|x.to_str())==Some(r[12].as_str()),"PDF sətri {}",i+3);
 if let Ok(path)=pdf_path(book.parent().unwrap(),&rel){
 let bytes=std::fs::read(path)?;
 if bytes.starts_with(b"%PDF-"){hash=crate::hex_lower(&Sha256::digest(bytes));}
 }
 result.push(vec![rel,hash]);
 }
 Ok(result)
}
#[cfg(feature = "legacy-source-tools")]
#[cfg(test)]
pub fn document(d:&Db,root:&Path,actor:&str,index:usize)->Result<PathBuf>{
 let v=get(d)?;let doc=&v["docs"][index];let p=pdf_path(root,doc[0].as_str().unwrap_or(""))?;
 ensure!(doc[1]==fingerprint(&p)?,"PDF uyğun deyil");
 d.execute("insert into audit(actor,action,detail) values(?,'PDF',?)",params![actor,format!("N{}",index+3)])?;
 Ok(p)
}
