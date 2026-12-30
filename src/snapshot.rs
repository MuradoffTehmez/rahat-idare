use super::*;
use calamine::{Reader,open_workbook_auto};
use std::collections::{BTreeMap as Map,BTreeSet as Set};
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
 let row:Row=letters.bytes().map(|b|a.get_value((i,(b-b'A') as u32)).map(|x|x.to_string().trim().to_string()).unwrap_or_default()).collect();
 if row.iter().any(|s|!s.is_empty()){out.push(row)}
 }
 Ok(out)
}
fn cents(s:&str)->Result<i64>{
 let x=s.replace(',',"").parse::<f64>()?*100.;
 ensure!(x.is_finite() && x.abs()<1e13 && (x-x.round()).abs()<0.001,"Qəpik dəqiqliyi");
 Ok(x.round() as i64)
}
pub fn fingerprint(p:&Path)->Result<String>{Ok(format!("{:x}",Sha256::digest(std::fs::read(p)?)))}
fn stats(rows:&[Row],i:usize)->Result<i64>{rows.iter().try_fold(0,|a,r|Ok(a+cents(&r[i])?))}
fn unique(rows:&[Row])->Result<()>{
 let mut seen=Set::new();for r in rows{ensure!(!r[0].is_empty() && seen.insert(&r[0]),"Təkrar və ya boş ID")}Ok(())
}
fn key(r:&Row,idx:&[usize])->String{idx.iter().map(|&i|r[i].as_str()).collect::<Vec<_>>().join("|")}
fn lookup(r:&Vec<Row>,idx:&[usize])->Map<String,String>{
 let mut m=Map::new();for row in r{m.entry(key(row,idx)).and_modify(|v:&mut String|v.clear()).or_insert(row[0].clone());}m
}
pub fn parse(path:&Path,folder:&Path)->Result<V>{
 let mut hashes=vec![fingerprint(path)?];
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
 let addr=lookup(props,&[2,3,4,5]);let short=lookup(props,&[2,3,5]);
 let norm=|x:String|x.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
 let mut names=Map::<String,String>::new();
 for p in props{
 let mut add=|n:String|{
 if !n.is_empty(){let k=format!("{}:{}",key(p,&[2,3,5]),norm(n));
 let old=names.entry(k).or_insert(p[0].clone());if *old!=p[0]{old.clear()}}
 };
 add(p[6].clone());
 for acc in &tables["Sakin hesabları"]{if acc[0]==p[0]{add(format!("{} {}",acc[2],acc[3]));}}
 for acc in &tables["Hesab girişləri"]{if addr.get(&key(acc,&[3,4,5,6]))==Some(&p[0]){add(format!("{} {}",acc[7],acc[8]));}}
 }
 let link=|x:&Row,col:&[usize],i:usize|{
 let a=key(x,col);let k=format!("{}:{}",a,norm(format!("{} {}",x[i],x[i+1])));
 names.get(&k).or_else(||short.get(&a))
 };
 let mut units=vec![];
 for p in props{
 let m=main.iter().find(|r|r[0]==p[0]);
 let get=|i:usize|m.map(|r|r[i].clone()).unwrap_or_default();
 let complex=tables["Hesab girişləri"].iter().find(|r|addr.get(&key(r,&[3,4,5,6]))==Some(&p[0])).map(|r|r[2].clone()).unwrap_or_default();
 units.push(json!([p[0],p[1],complex,p[2],p[3],p[4],p[5],p[8],p[7],"",p[6],get(5),get(6),get(10)]));
 }
 let mut files=vec![];
 for entry in std::fs::read_dir(folder)?{
 let p=entry?.path();let n=p.file_name().unwrap().to_string_lossy().to_lowercase();
 if !n.ends_with(".xlsx"){continue}
 let spec=if n.contains("-transactions-with-invoices-"){("Bölgü",4,"ABCDEFGHIJKLMN")}
 else if n.contains("-transactions-"){("Mədaxil",4,"ABCDEFGHIJKLMNOPQ")}
 else if n.contains("-invoices-"){("Fakturalar",4,"ABCDEFGHIJKLMNOPQRSTU")}
 else if n.starts_with("borclu-"){("Borclar",4,"ABCDEFGHIJKLMNO")}
 else if n.starts_with("gencler seherciyi-"){("Hesabat",1,"ABCDEFGHIJKLMN")}
 else{continue};files.push((p,spec))
 }
 files.sort();
 let mut detail=Map::<String,Row>::new();let mut parts=Map::<String,Vec<Row>>::new();
 for (p,(name,start,letters)) in files{
 hashes.push(fingerprint(&p)?);
 let mut r=sheet(&p,"#",start,letters)?;
 if name=="Hesabat"{tables.insert(name.into(),r);continue}
 r.retain(|x|!x[0].is_empty());unique(&r)?;
 if name=="Bölgü"{
 let mut group=Map::<String,Vec<Row>>::new();
 for x in sheet(&p,"Faktura sətirləri",4,"ABCDEFGHIJKLM")?{if !x[0].is_empty(){group.entry(x[0].clone()).or_default().push(x)}}
 for x in r{
 let id=x[0].clone();let mut items=group.remove(&id).unwrap_or_default();items.sort();
 if let Some(old)=parts.get(&id){ensure!(old==&items && detail[&id]==x,"Ziddiyyətli bölgü")}
 detail.insert(id.clone(),x);parts.insert(id,items);
 }
 ensure!(group.is_empty(),"Sahibsiz bölgü");
 }else{ensure!(tables.insert(name.into(),r).is_none(),"Təkrar ixrac faylı")}
 }
 let mut stats_map=Map::<String,i64>::new();
 let mut q=|k:&str,v:i64|{stats_map.insert(k.into(),v);};
 for k in ["Fakturalar","Mədaxil","Borclar","Hesabat"]{ensure!(tables.contains_key(k),"Çatışmır {k}")}
 let b=&tables["Fakturalar"];let t=&tables["Mədaxil"];let d=&tables["Borclar"];
 let bills:Set<_>=b.iter().map(|r|r[0].clone()).collect();
 let payments:Map<_,_>=t.iter().map(|r|(r[0].clone(),r)).collect();
 q("PDF",docs.iter().filter(|r|!r[1].is_empty()).count() as i64);
 q("Hesablanıb",stats(b,10)?);q("Ödənib",stats(b,11)?);q("Qalıq",stats(b,12)?);q("Borclular üzrə",stats(d,12)?);
 q("Açıq faktura",b.iter().filter(|x|cents(&x[12]).unwrap_or(0)>0).count() as i64);
 q("Borclular üzrə açıq",d.iter().map(|x|x[13].parse::<i64>().unwrap_or(0)).sum());
 q("Fərqli məbləğ",b.iter().filter(|r|cents(&r[10]).unwrap()-cents(&r[11]).unwrap()!=cents(&r[12]).unwrap()).count() as i64);
 q("Ödənişlər • bütün statuslar",stats(t,2)?);
 let mut by=Map::<String,i64>::new();
 for x in t{*by.entry(format!("{} / {}",x[3],x[4])).or_default()+=cents(&x[2])?}
 for (k,v) in by{q(&k,v)}
 q("Sənəd ID-si boş olan bölgü",parts.values().flatten().filter(|x|x[7].is_empty()).count() as i64);
 let mut mismatch=0;let mut links=0;let mut missing=0;
 for (id,r) in &detail{
 let t=payments.get(id).ok_or(anyhow::anyhow!("Tranzaksiya tapılmadı"))?;
 ensure!(r[1]==t[1] && cents(&r[2])?==cents(&t[2])?,"Tranzaksiya fərqi");
 let mut sum=0;
 for a in &parts[id]{if !bills.contains(&a[7]){missing+=1}if !a[12].is_empty(){sum+=cents(&a[12])?}}
 if sum!=cents(&r[2])?{mismatch+=1}links+=sum;
 }
 q("Bölgü cəmi",links);q("Fərqli bölgü",mismatch);q("Faktura tapılmadı",missing);
 let all_cards:Vec<_>=tables["RFID kartları"].iter().flat_map(|x|[&x[8],&x[9]]).chain(tables["Admin kartları"].iter().map(|x|&x[2])).filter(|x|!x.is_empty()).collect();
 q("Kart",all_cards.len() as i64);q("Unikal kart",all_cards.iter().collect::<Set<_>>().len() as i64);
 q("Unikal istifadəçi adı",tables["Hesab girişləri"].iter().map(|x|&x[9]).collect::<Set<_>>().len() as i64);
 q("Əlavə hesab sətri",tables["Sakin hesabları"].len() as i64-ids.len() as i64);
 q("Kodsuz",ids.values().filter(|x|x.is_empty()).count() as i64);
 q("Təkrar kod",(ids.values().filter(|x|!x.is_empty()).count()-ids.values().filter(|x|!x.is_empty()).collect::<Set<_>>().len()) as i64);
 let known:Map<_,_>=detail.iter().filter(|(_,x)|ids.contains_key(&x[8])).map(|(k,x)|(k.clone(),x[8].clone())).collect();
 tables.insert("Əlaqələr".into(),parts.into_values().flatten().collect());
 tables.insert("Bölgü".into(),detail.into_values().collect());
 for (k,rr) in &mut tables{
 let mut unknown=0;
 for x in rr.iter_mut(){
 let id=match k.as_str(){
 "Hesab girişləri"=>addr.get(&key(x,&[3,4,5,6])),
 "Sakinlər"|"RFID kartları"=>codes.get(&x[0]),
 "Əməliyyat jurnalı"=>codes.get(&x[1]),
 "Fakturalar"=>link(x,&[5,6,4],7),
 "Mədaxil"=>known.get(&x[0]).or_else(||link(x,&[11,12,10],5)),
 "Bölgü"|"Əlaqələr"=>known.get(&x[0]),
 "Borclar"|"Sakin hesabları"|"Mənzillər"|"Əmlaklar"=>ids.get_key_value(&x[0]).map(|(id,_)|id),
 _=>continue}.cloned().unwrap_or_default();
 if id.is_empty(){unknown+=1}x.insert(0,id);
 }
 if unknown>0{q(&format!("Uyğunlaşmadı • {k}"),unknown)}
 }
 Ok(json!({"version":2,"docs":docs,"stats":stats_map,"units":units,"tables":tables,"hashes":hashes,"time":Local::now().to_rfc3339()}))
}

pub fn summary(v:&V)->V{
 let mut counts=Map::new();
 for (k,r) in v["tables"].as_object().unwrap(){counts.insert(k,r.as_array().unwrap().len());}
 json!({"counts":counts,"stats":v["stats"],"time":v["time"],"hashes":v["hashes"]})
}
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
 tx.execute("insert into snapshot values(1,?)",[v.to_string()])?;
 tx.execute("insert into audit(actor,action,detail) values(?,'snapshot',?)",params![actor,summary(v).to_string()])?;
 validate(&tx)?;tx.commit()?;Ok(())
}
#[cfg(test)]
#[test]
#[ignore]
fn reconcile()->Result<()>{
 let root=PathBuf::from(std::env::var("LOCALAPPDATA")?).join("az.gencler.local");
 let x=PathBuf::from(std::env::var("GS_BOOK")?);
 let v=parse(&x,&root.join("Sources-20261230"))?;
 let pw=SaltString::generate(&mut rand_core::OsRng).to_string();
 let blob=seal(&v,&pw)?;ensure!(unseal(&blob,"wrong-password").is_err());
 let restored=unseal(&blob,&pw)?;ensure!(restored==v);
 let mut db=Db::open_in_memory()?;db.execute_batch(include_str!("schema.sql"))?;
 write(&mut db,&v,"test",x.parent().unwrap(),None)?;document(&db,x.parent().unwrap(),"test",0)?;let meta=sync::refresh(&mut db,Some(x.clone()),"test")?;ensure!(meta["cards"].is_number());ensure!(sync::refresh(&mut db,None,"test")?.is_null());ensure!(write(&mut db,&v,"test",x.parent().unwrap(),None).is_err());
 let pack=root.join(format!("Test-{}.gsdata",Local::now().format("%s-%f")));
 crate::bundle::save(&db,&v,&pack,&pw)?;
 ensure!(crate::bundle::open(&pack,"wrong-password",None).is_err());
 let mut other=Db::open_in_memory()?;other.execute_batch(include_str!("schema.sql"))?;
 write(&mut other,&v,"test",&pack,Some(&pw))?;
 ensure!(one(&other,"select count(*) from documents")?==v["docs"].as_array().unwrap().len() as i64);
 std::fs::remove_file(&pack)?;
 ensure!(v["stats"]["Qalıq"]==v["stats"]["Borclular üzrə"] && v["stats"]["Açıq faktura"]==v["stats"]["Borclular üzrə açıq"] && v["stats"]["Fərqli məbləğ"]==0);
 ensure!(v["tables"]["Fakturalar"].as_array().unwrap().len()==5494 && v["tables"]["Mədaxil"].as_array().unwrap().len()==4801 && v["stats"]["PDF"]==465);
 ensure!(fingerprint(&x)?==v["hashes"][0]);
 let mut summary=summary(&v);summary["hashes"]=V::Null;println!("{summary}");
 if std::env::var("GS_PREPARE").is_ok(){
 ensure!(!root.join("Registry").exists());let dest=root.join(format!("Stage-{}",Local::now().format("%s-%f")));std::fs::create_dir(&dest)?;
 let mut real=Db::open(dest.join("main.sqlite"))?;real.execute_batch(include_str!("schema.sql"))?;
 write(&mut real,&v,"İlkin idxal",x.parent().unwrap(),None)?;sync::refresh(&mut real,Some(x.clone()),"İlkin idxal")?;
 ensure!(one(&real,"select count(*) from users")?+one(&real,"select count(*) from bills")?+one(&real,"select count(*) from payments")?==0);ensure!(one(&real,"select count(*) from documents")?==465 && one(&real,"select count(*) from units")?==460);validate(&real)?;drop(real);std::fs::rename(&dest,root.join("Registry"))?;
 }
 Ok(())
}

pub fn cipher(pw:&str,salt:&[u8])->Result<aes_gcm::Aes256Gcm>{
 use aes_gcm::KeyInit;
 ensure!(pw.chars().count()>=12,"Paket üçün 12+ simvol");
 let mut key=[0u8;32];
 Argon2::default().hash_password_into(pw.as_bytes(),salt,&mut key).map_err(|_|anyhow::anyhow!("Açar"))?;
 Ok(aes_gcm::Aes256Gcm::new((&key).into()))
}
pub fn seal(v:&V,pw:&str)->Result<Vec<u8>>{
 use aes_gcm::aead::Aead;use rand_core::RngCore;
 let mut head=[0u8;28];rand_core::OsRng.fill_bytes(&mut head);
 let mut buf=head.to_vec();buf.extend(cipher(pw,&head[..16])?.encrypt(aes_gcm::Nonce::from_slice(&head[16..]),v.to_string().as_bytes()).map_err(|_|anyhow::anyhow!("Paket"))?);
 Ok(buf)
}
pub fn unseal(b:&[u8],pw:&str)->Result<V>{
 use aes_gcm::aead::Aead;
 ensure!(b.len()>44);
 let raw=cipher(pw,&b[..16])?.decrypt(aes_gcm::Nonce::from_slice(&b[16..28]),&b[28..]).map_err(|_|anyhow::anyhow!("Şifrə və ya paket yanlışdır"))?;
 let v:V=serde_json::from_slice(&raw)?;ensure!(v["version"]==2 && v["tables"].is_object() && v["units"].is_array() && v["tables"].as_object().unwrap().values().all(|r|r.is_array()));
 Ok(v)
}
pub fn get(d:&Db)->Result<V>{
 if one(d,"select count(*) from snapshot")?==0{return Ok(V::Null)}
 let raw:String=d.query_row("select body from snapshot",[],|r|r.get(0))?;
 Ok(serde_json::from_str(&raw)?)
}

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
 if bytes.starts_with(b"%PDF-"){hash=format!("{:x}",Sha256::digest(bytes));}
 }
 result.push(vec![rel,hash]);
 }
 Ok(result)
}
pub fn document(d:&Db,root:&Path,actor:&str,index:usize)->Result<PathBuf>{
 let v=get(d)?;let doc=&v["docs"][index];let p=pdf_path(root,doc[0].as_str().unwrap_or(""))?;
 ensure!(doc[1]==fingerprint(&p)?,"PDF uyğun deyil");
 d.execute("insert into audit(actor,action,detail) values(?,'PDF',?)",params![actor,format!("N{}",index+3)])?;
 Ok(p)
}

