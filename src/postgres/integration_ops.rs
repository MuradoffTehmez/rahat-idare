// Local Excel RFID integration, with transactional validation of IDs, slots, groups and missing rows.
use anyhow::{ensure,Result};
use postgres::Transaction;
use serde_json::{Value as V,json};
use std::{collections::{BTreeMap as Map,BTreeSet as Set},path::{Path,PathBuf}};
use crate::snapshot::{sheet,fingerprint};
fn stamp(p:&Path)->Result<i64>{Ok(p.metadata()?.modified()?.duration_since(std::time::UNIX_EPOCH)?.as_millis() as i64)}
fn groups(s:&str)->Set<&str>{s.split(',').map(str::trim).collect()}
fn get_snapshot(tx:&mut Transaction<'_>,root:&Path,tenant:&str)->Result<(String,String,V)>{
    let rows=tx.query("SELECT id::text,complex_id::text,payload_encrypted FROM rahat.imported_snapshots WHERE tenant_id=($1::text)::uuid FOR UPDATE",&[&tenant])?;
    ensure!(rows.len()==1,"Kompleks arxivi seçilməlidir");let r=&rows[0];let snapshot:String=r.get(0);let complex:String=r.get(1);let enc:Vec<u8>=r.get(2);
    let mut plain=crate::pg_secure_data::open(root,tenant,&format!("{tenant}/{complex}/snapshot"),&enc)?;
    let v=serde_json::from_slice(&plain);plain.fill(0);Ok((snapshot,complex,v?))
}
fn config(tx:&mut Transaction<'_>,root:&Path,tenant:&str,complex:&str)->Result<Option<(String,V)>>{
    let rows=tx.query("SELECT id::text,config_encrypted FROM rahat.integration_sources WHERE tenant_id=($1::text)::uuid AND complex_id=($2::text)::uuid AND source_kind='rfid-excel'",&[&tenant,&complex])?;
    ensure!(rows.len()<=1,"Təkrarlanan inteqrasiya mənbəyi");let Some(r)=rows.first()else{return Ok(None)};
    let enc:Vec<u8>=r.get(1);let mut raw=crate::pg_secure_data::open(root,tenant,&format!("{tenant}/{complex}/rfid-source"),&enc)?;let v=serde_json::from_slice(&raw);raw.fill(0);Ok(Some((r.get(0),v?)))
}
fn id_map(tx:&mut Transaction<'_>,tenant:&str,complex:&str)->Result<Map<String,String>>{
    Ok(tx.query("SELECT coalesce(legacy_id,id::text),id::text FROM rahat.units WHERE tenant_id=($1::text)::uuid AND complex_id=($2::text)::uuid",&[&tenant,&complex])?.iter().map(|r|(r.get(0),r.get(1))).collect())
}
fn insert_card(tx:&mut Transaction<'_>,tenant:&str,complex:&str,unit:Option<&str>,uid:&str,slot:Option<i32>,permission:&str,category:&str)->Result<()>{
    ensure!(!uid.is_empty()&&uid.len()<=64&&uid.bytes().all(|b|b.is_ascii_alphanumeric()),"Kart UID düzgün deyil");
    ensure!(tx.execute("INSERT INTO rahat.cards(tenant_id,complex_id,unit_id,uid,slot,permission,category) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,$5,$6,$7) ON CONFLICT(tenant_id,lower(uid)) DO UPDATE SET permission=excluded.permission WHERE rahat.cards.complex_id=excluded.complex_id AND rahat.cards.unit_id IS NOT DISTINCT FROM excluded.unit_id AND rahat.cards.slot IS NOT DISTINCT FROM excluded.slot AND rahat.cards.category=excluded.category",&[&tenant,&complex,&unit,&uid,&slot,&permission,&category])?==1,"UID başqa əmlak və ya kateqoriyaya aiddir");Ok(())
}
pub fn refresh(tx:&mut Transaction<'_>,root:&Path,tenant:&str,selected:Option<PathBuf>)->Result<bool>{
    let (sid,complex,mut v)=get_snapshot(tx,root,tenant)?;
    let previous=config(tx,root,tenant,&complex)?;
    let p=if let Some(p)=selected{p.canonicalize()?}else if let Some((_,old))=&previous{PathBuf::from(old["path"].as_str().ok_or_else(||anyhow::anyhow!("Mənbə yolu yoxdur"))?).canonicalize()?}else{return Ok(false)};
    ensure!(p.is_file()&&p.extension().is_some_and(|e|e.to_string_lossy().eq_ignore_ascii_case("xlsx")),"Excel mənbəyi düzgün deyil");
    #[cfg(windows)] ensure!(matches!(p.components().next(),Some(std::path::Component::Prefix(x)) if matches!(x.kind(),std::path::Prefix::Disk(_)|std::path::Prefix::VerbatimDisk(_))),"Yerli diskdəki Excel mənbəyini seçin");
    let modified=stamp(&p)?;let hash=fingerprint(&p)?;
    if previous.as_ref().is_some_and(|(_,old)|old["hash"].as_str()==Some(&hash)&&old["path"].as_str()==p.to_str()){return Ok(false)}
    ensure!(chrono::Utc::now().timestamp_millis()-modified>=2000,"Fayl hələ yazılır");
    let rows=sheet(&p,"RFID kartları",7,"BCDEFGHIJKLMNOPQRST")?;
    let log=sheet(&p,"Əməliyyat jurnalı",2,"ABCDEFGH")?;
    let admin=sheet(&p,"Admin kartları",7,"BCDEFGHIJK")?;
    let floors=sheet(&p,"Mərtəbələr",7,"BCDEFGHI")?;
    let main=sheet(&p,"Mənzillər",5,"BC")?;
    let extras={use calamine::{open_workbook_auto,Reader};let w=open_workbook_auto(&p)?;if w.sheet_names().iter().any(|n|n=="Əlavə RFID kartları"){drop(w);sheet(&p,"Əlavə RFID kartları",2,"ABCDEFGH")?}else{vec![]}};
    let old=v["tables"]["Mənzillər"].as_array().ok_or_else(||anyhow::anyhow!("Əsas reyestr yoxdur"))?;
    ensure!(old.len()==main.len()&&main.iter().all(|x|x.len()>=2&&old.iter().any(|r|r[0]==x[0]&&r[2]==x[1])),"Əmlak ID fərqi");
    let code_map:Map<String,String>=old.iter().map(|r|(r[2].as_str().unwrap_or_default().to_string(),r[0].as_str().unwrap_or_default().to_string())).collect();
    ensure!(!rows.is_empty()&&rows.len()==code_map.len(),"Mənzil say fərqi");
    let ids=id_map(tx,tenant,&complex)?;
    let mut standards=Map::<String,Map<String,usize>>::new();for row in &rows{ensure!(row.len()==19,"RFID sütunları");*standards.entry(row[1].clone()).or_default().entry(row[13].clone()).or_default()+=1;}
    let mut seen=Set::new();let mut uids=Set::new();let mut normalized=vec![];let mut complete=0usize;let mut next=String::new();let mut current=String::new();
    for row in &rows{
        let legacy=code_map.get(&row[0]).ok_or_else(||anyhow::anyhow!("Mənzil kodu uyğun deyil"))?;
        let uid=ids.get(legacy).ok_or_else(||anyhow::anyhow!("Əmlak bağlantısı yoxdur"))?;
        ensure!(seen.insert(legacy),"Təkrar mənzil");
        let count=[8,9].iter().filter(|&&j|!row[j].is_empty()).count();
        ensure!(row[5].parse::<usize>()?==count&&row[4].parse::<usize>()?==2,"Kart sayı uyğun deyil");
        if count==2{complete+=1}else if next.is_empty(){next=legacy.clone();}
        if !row[13].is_empty(){
            let typical=standards[&row[1]].iter().max_by_key(|(_,n)|*n).unwrap().0;
            if typical!=&row[13]{let approved:i64=tx.query_one("SELECT count(*) FROM rahat.access_approvals WHERE tenant_id=($1::text)::uuid AND unit_id=($2::text)::uuid AND expected=to_jsonb($3::text)",&[&tenant,&uid,&row[13]])?.get(0);ensure!(approved==1,"Təsdiqlənməmiş qeyri-standart giriş qrupu");}
            for (key,actual) in [(8,14),(9,16)]{if !row[key].is_empty(){ensure!(groups(&row[actual])==groups(&row[13]),"Faktiki giriş qrupu fərqi");}}
        }
        for j in [8,9]{if !row[j].is_empty(){ensure!(uids.insert(row[j].to_lowercase()),"Təkrar RFID");insert_card(tx,tenant,&complex,Some(uid),&row[j],Some((j-7) as i32),&row[13],"resident")?;}}
        let mut r=row.clone();r.insert(0,legacy.clone());normalized.push(r);
    }
    let primary_count=uids.len();let mut extra_rows=vec![];let mut extra_slots=Set::new();let by_code:Map<&str,&Vec<String>>=rows.iter().map(|r|(r[0].as_str(),r)).collect();
    for r in extras{
        ensure!(r.len()==8,"Əlavə kart sütunları");let legacy=code_map.get(&r[0]).ok_or_else(||anyhow::anyhow!("Əlavə kart kodu"))?;let uid=ids.get(legacy).unwrap();let mainrow=by_code[r[0].as_str()];let slot=r[2].parse::<i32>()?;
        ensure!(matches!(slot,3|4)&&!mainrow[8].is_empty()&&!mainrow[9].is_empty()&&!mainrow[13].is_empty()&&groups(&r[4])==groups(&mainrow[13])&&r[5]=="Aktiv"&&r[6]=="Göndərildi"&&r[3].len()<=20&&r[3].bytes().all(|b|b.is_ascii_digit())&&uids.insert(r[3].to_lowercase())&&extra_slots.insert((legacy.clone(),slot)),"Əlavə kart uyğun deyil");
        insert_card(tx,tenant,&complex,Some(uid),&r[3],Some(slot),&r[4],"resident")?;let mut r=r;r.insert(0,legacy.clone());extra_rows.push(r);
    }
    for (legacy,slot) in &extra_slots{ensure!(*slot!=4||extra_slots.contains(&(legacy.clone(),3)),"Əvvəl üçüncü kart daxil edilməlidir");}
    let resident_count=uids.len();
    for r in &admin{ensure!(r.len()>=8,"Admin kart sütunları");if !r[2].is_empty(){ensure!(uids.insert(r[2].to_lowercase()),"Admin UID təkrarlanır");insert_card(tx,tenant,&complex,None,&r[2],None,&r[7],"admin")?;}}
    let stored:i64=tx.query_one("SELECT count(*) FROM rahat.cards WHERE tenant_id=($1::text)::uuid AND complex_id=($2::text)::uuid",&[&tenant,&complex])?.get(0);ensure!(stored==uids.len() as i64,"Kart silinib və ya əvəz edilib");
    let mut events=vec![];for l in log{
        let legacy=code_map.get(&l[1]).ok_or_else(||anyhow::anyhow!("Jurnal kodu uyğun deyil"))?;let uid=ids.get(legacy).unwrap();
        let count:i64=tx.query_one("SELECT count(*) FROM rahat.cards WHERE tenant_id=($1::text)::uuid AND unit_id=($2::text)::uuid AND lower(uid)=lower($3)",&[&tenant,&uid,&l[4]])?.get(0);
        ensure!(count==1,"Jurnal kartı uyğun deyil");let mut r=l;r.insert(0,legacy.clone());events.push(r);current=legacy.clone();
    }
    ensure!(events.len()>=v["tables"]["Əməliyyat jurnalı"].as_array().map(Vec::len).unwrap_or(0)&&admin.len()==v["tables"]["Admin kartları"].as_array().map(Vec::len).unwrap_or(0)&&floors.len()==v["tables"]["Mərtəbələr"].as_array().map(Vec::len).unwrap_or(0),"Natamam fayl");
    ensure!(stamp(&p)?==modified&&fingerprint(&p)?==hash,"Dəyişən Excel faylı");
    let extra=extra_rows.len();
    v["tables"]["RFID kartları"]=json!(normalized);v["tables"]["Əlavə RFID kartları"]=json!(extra_rows);v["tables"]["Əməliyyat jurnalı"]=json!(events);v["tables"]["Admin kartları"]=json!(admin);v["tables"]["Mərtəbələr"]=json!(floors);
    v["sync"]=json!({"time":chrono::Local::now().to_rfc3339(),"admin":uids.len()-resident_count,"cards":primary_count,"extra":extra,"full":complete,"total":rows.len(),"next":next,"current":current,"hash":hash,"path":p.file_name().map(|n|n.to_string_lossy())});
    let enc=crate::pg_secure_data::seal(root,tenant,&format!("{tenant}/{complex}/snapshot"),&serde_json::to_vec(&v)?)?;
    tx.execute("UPDATE rahat.imported_snapshots SET payload_encrypted=$3,imported_at=CURRENT_TIMESTAMP WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&sid,&enc])?;
    let cfg=json!({"path":p,"hash":hash,"modified":modified});let enc=crate::pg_secure_data::seal(root,tenant,&format!("{tenant}/{complex}/rfid-source"),&serde_json::to_vec(&cfg)?)?;let display=p.file_name().unwrap().to_string_lossy().to_string();
    if let Some((id,old))=previous{ensure!(modified>=old["modified"].as_i64().unwrap_or(0),"Köhnə mənbə");tx.execute("UPDATE rahat.integration_sources SET display_name=$3,content_digest=$4,modified_at=to_timestamp($5::bigint/1000.0),config_encrypted=$6,key_version=1 WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&id,&display,&hash,&modified,&enc])?;}
    else{tx.execute("INSERT INTO rahat.integration_sources(tenant_id,complex_id,source_kind,display_name,content_digest,modified_at,config_encrypted,key_version) VALUES(($1::text)::uuid,($2::text)::uuid,'rfid-excel',$3,$4,to_timestamp($5::bigint/1000.0),$6,1)",&[&tenant,&complex,&display,&hash,&modified,&enc])?;}
    Ok(true)
}
pub fn approve(tx:&mut Transaction<'_>,root:&Path,tenant:&str,code:&str)->Result<()>{
    let (_,complex,v)=get_snapshot(tx,root,tenant)?;let (_,cfg)=config(tx,root,tenant,&complex)?.ok_or_else(||anyhow::anyhow!("Excel mənbəyi yoxdur"))?;
    let p=PathBuf::from(cfg["path"].as_str().unwrap_or_default());let rows=sheet(&p,"RFID kartları",7,"BCDEFGHIJKLMNOPQRST")?;
    let mut matched=rows.iter().filter(|r|r[0]==code);let r=matched.next().ok_or_else(||anyhow::anyhow!("Əmlak kodu tapılmadı"))?;
    ensure!(matched.next().is_none()&&!r[13].is_empty()&&r[13]==r[14]&&r[14]==r[16]&&r[18]=="Uyğundur","Giriş qrupu uyğun deyil");
    ensure!(rows.iter().filter(|x|x[1]==r[1]&&x[13]==r[13]).count()==1,"İstisna birmənalı deyil");
    let legacy=v["tables"]["Mənzillər"].as_array().and_then(|rows|rows.iter().find(|x|x[2]==code)).and_then(|x|x[0].as_str()).ok_or_else(||anyhow::anyhow!("Əmlak ID yoxdur"))?;
    let ids=id_map(tx,tenant,&complex)?;let id=ids.get(legacy).ok_or_else(||anyhow::anyhow!("Əmlak əlaqəsi yoxdur"))?;
    tx.execute("INSERT INTO rahat.access_approvals(tenant_id,unit_id,expected) VALUES(($1::text)::uuid,($2::text)::uuid,to_jsonb($3::text)) ON CONFLICT(tenant_id,unit_id) DO UPDATE SET expected=excluded.expected,approved_at=CURRENT_TIMESTAMP",&[&tenant,&id,&r[13]])?;Ok(())
}
pub fn enroll(tx:&mut Transaction<'_>,root:&Path,tenant:&str)->Result<usize>{
    let (_,complex,v)=get_snapshot(tx,root,tenant)?;let (_,cfg)=config(tx,root,tenant,&complex)?.ok_or_else(||anyhow::anyhow!("Excel mənbəyi yoxdur"))?;
    let p=PathBuf::from(cfg["path"].as_str().unwrap_or_default());let accounts=v["tables"]["Hesab girişləri"].as_array().ok_or_else(||anyhow::anyhow!("Hesab arxivi yoxdur"))?;
    let src=sheet(&p,"Hesab girişləri",3,"BHIJKN")?;ensure!(src.len()==accounts.len(),"Hesab sayı uyğun deyil");
    let mut n=0;for (i,(row,a)) in src.iter().zip(accounts).enumerate(){
        ensure!(a[2]==row[0]&&a[8]==row[1]&&a[9]==row[2]&&a[10]==row[3]&&Path::new(v["docs"][i][0].as_str().unwrap_or_default()).file_name().and_then(|x|x.to_str())==Some(row[5].as_str()),"Hesab və PDF əlaqəsi dəyişib");
        if a[0]==""||row[4].len()!=8||!row[4].bytes().all(|b|b.is_ascii_digit())||row[3].is_empty(){continue;}
        let idx=i as i64;let identity=crate::transfer::identity(a);let enc=crate::pg_secure_data::seal(root,tenant,&format!("{tenant}/{complex}/initial/{idx}"),row[4].as_bytes())?;
        n+=tx.execute("INSERT INTO rahat.initial_codes(tenant_id,complex_id,legacy_index,legacy_identity,encrypted_value,key_version) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4,$5,1) ON CONFLICT DO NOTHING",&[&tenant,&complex,&idx,&identity,&enc])? as usize;
    }Ok(n)
}
