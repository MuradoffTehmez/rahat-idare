// Flexible property hierarchy and local unit access codes. All identity scope is server-derived.
use anyhow::{ensure,Result};
use postgres::Transaction;
use serde_json::{Value as V,json};
use std::path::Path;
fn text(a:&V,k:&str)->String{a[k].as_str().unwrap_or_default().trim().to_owned()}
fn kind(raw:&str)->&'static str{let s=raw.to_lowercase();if s.contains("ofis"){"office"}else if s.contains("mənzil")||s.contains("menzil")||s.contains("apartment"){"apartment"}else if s.contains("mağaza"){"shop"}else if s.contains("anbar"){"storage"}else if s.contains("avtopark"){"parking"}else{"other"}}
fn status(raw:&str)->&'static str{let s=raw.to_lowercase();if s.contains("satılıb")||s.contains("satilib")||s.contains("sold"){"sold"}else if s.contains("occupied")||s.contains("yaşayış"){"occupied"}else if s.contains("inactive"){"inactive"}else{"available"}}
fn sole_id(tx:&mut Transaction<'_>,tenant:&str,query:&str,args:&[&(dyn postgres::types::ToSql+Sync)])->Result<Option<String>>{
    let rows=tx.query(query,args)?;ensure!(rows.len()<=1,"Struktur seçimi birmənalı deyil");
    let _=tenant;Ok(rows.first().map(|r|r.get(0)))
}
fn property_id(tx:&mut Transaction<'_>,tenant:&str,value:&str)->Result<String>{
    let found=sole_id(tx,tenant,"SELECT id::text FROM rahat.units WHERE tenant_id=($1::text)::uuid AND (legacy_id=$2 OR id::text=$2) FOR UPDATE",&[&tenant,&value])?;
    found.ok_or_else(||anyhow::anyhow!("Əmlak tapılmadı"))
}
fn record(tx:&mut Transaction<'_>,tenant:&str,v:&V,edit:bool)->Result<String>{
    let row:Vec<String>=serde_json::from_value(v.clone())?;
    ensure!(row.len()==14&&row.iter().all(|s|s.len()<=4096&&!s.chars().any(|c|c.is_control())),"Əmlak sətiri düzgün deyil");
    let old=&row[0];let code=&row[1];let complex=&row[2];let building=&row[3];let block=&row[4];let label=&row[5];let number=&row[6];let raw_kind=&row[7];let area=&row[8];let raw_status=&row[9];let owner=&row[10];let resident=&row[11];let phone=&row[12];let username=&row[13];
    ensure!([code,complex,building,block,label,number].iter().all(|x|!x.trim().is_empty())&&code.len()<=128,"Əmlak məlumatı düzgün deyil");
    let level:i32=label.parse()?;ensure!((-20..=300).contains(&level),"Mərtəbə düzgün deyil");
    let complex_id=if let Some(id)=sole_id(tx,tenant,"SELECT id::text FROM rahat.complexes WHERE tenant_id=($1::text)::uuid AND (code=$2 OR name=$2)",&[&tenant,&complex])?{id}else{
        let orgs=tx.query("SELECT id::text FROM rahat.organizations WHERE tenant_id=($1::text)::uuid",&[&tenant])?;
        ensure!(orgs.len()==1,"MTK və təşkilat seçimi tələb olunur");let org:String=orgs[0].get(0);
        tx.query_one("INSERT INTO rahat.complexes(tenant_id,organization_id,code,name) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$3) RETURNING id::text",&[&tenant,&org,&complex])?.get(0)
    };
    let bid:String=if let Some(x)=sole_id(tx,tenant,"SELECT id::text FROM rahat.buildings WHERE tenant_id=($1::text)::uuid AND complex_id=($2::text)::uuid AND code=$3",&[&tenant,&complex_id,&building])?{x}else{tx.query_one("INSERT INTO rahat.buildings(tenant_id,complex_id,code,name) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$3) RETURNING id::text",&[&tenant,&complex_id,&building])?.get(0)};
    let eid:String=if let Some(x)=sole_id(tx,tenant,"SELECT id::text FROM rahat.entrances WHERE tenant_id=($1::text)::uuid AND building_id=($2::text)::uuid AND code=$3",&[&tenant,&bid,&block])?{x}else{tx.query_one("INSERT INTO rahat.entrances(tenant_id,complex_id,building_id,code,name) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,$4) RETURNING id::text",&[&tenant,&complex_id,&bid,&block])?.get(0)};
    let floor_kind=if kind(raw_kind)=="apartment"{"residential"}else{"commercial"};
    let fid:String=if let Some(x)=sole_id(tx,tenant,"SELECT id::text FROM rahat.floors WHERE tenant_id=($1::text)::uuid AND entrance_id=($2::text)::uuid AND level=$3",&[&tenant,&eid,&level])?{x}else{tx.query_one("INSERT INTO rahat.floors(tenant_id,complex_id,entrance_id,level,label,kind) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,$5,$6) RETURNING id::text",&[&tenant,&complex_id,&eid,&level,&label,&floor_kind])?.get(0)};
    let existing=if edit{Some(property_id(tx,tenant,old)?)}else{None};
    let duplicates:i64=tx.query_one("SELECT count(*) FROM rahat.units u JOIN rahat.floors f ON(f.tenant_id,f.id)=(u.tenant_id,u.floor_id) JOIN rahat.entrances e ON(e.tenant_id,e.id)=(f.tenant_id,f.entrance_id) WHERE u.tenant_id=($1::text)::uuid AND e.building_id=($2::text)::uuid AND lower(u.code)=lower($3) AND (($4::text)::uuid IS NULL OR u.id<>($4::text)::uuid)",&[&tenant,&bid,&code,&existing])?.get(0);
    ensure!(duplicates==0,"Bu binada əmlak kodu təkrarlanır");
    let normalized=area.replace(',',".");let size=if normalized.trim().is_empty(){None}else{let n:f64=normalized.parse()?;ensure!(n.is_finite()&&n>=0.0,"Sahə düzgün deyil");Some(normalized)};
    let k=kind(raw_kind);let st=status(&format!("{raw_kind} {raw_status}"));
    let id=if let Some(id)=existing{
        tx.execute("UPDATE rahat.units SET complex_id=($3::text)::uuid,floor_id=($4::text)::uuid,number=$5,code=$6,kind=$7,area_m2=($8::text)::numeric,status=$9,legacy_kind=$10,legacy_state=$11,legacy_area=$12,legacy_owner=$13,legacy_resident=$14,legacy_phone=$15,legacy_username=$16 WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&id,&complex_id,&fid,&number,&code,&k,&size,&st,&raw_kind,&raw_status,&area,&owner,&resident,&phone,&username])?;id
    }else{
        let legacy=if old.trim().is_empty(){None}else{Some(old)};
        tx.query_one("INSERT INTO rahat.units(tenant_id,complex_id,floor_id,number,code,kind,area_m2,status,legacy_id,legacy_kind,legacy_state,legacy_area,legacy_owner,legacy_resident,legacy_phone,legacy_username) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,$5,$6,($7::text)::numeric,$8,$9,$10,$11,$12,$13,$14,$15,$16) RETURNING id::text",&[&tenant,&complex_id,&fid,&number,&code,&k,&size,&st,&legacy,&raw_kind,&raw_status,&area,&owner,&resident,&phone,&username])?.get(0)
    };
    tx.execute("UPDATE rahat.floors SET kind='mixed' WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid AND kind<>$3",&[&tenant,&fid,&floor_kind])?;
    for (display,relationship) in [(owner,"owner"),(resident,"resident")]{
        tx.execute("UPDATE rahat.occupancy o SET ends_on=CURRENT_DATE FROM rahat.people p WHERE (o.tenant_id,o.person_id)=(p.tenant_id,p.id) AND o.tenant_id=($1::text)::uuid AND o.unit_id=($2::text)::uuid AND o.relationship=$3 AND o.ends_on IS NULL AND coalesce(p.display_name,'')<>$4",&[&tenant,&id,&relationship,&display])?;
        if !display.trim().is_empty(){
            let exists:i64=tx.query_one("SELECT count(*) FROM rahat.occupancy o JOIN rahat.people p ON (p.tenant_id,p.id)=(o.tenant_id,o.person_id) WHERE o.tenant_id=($1::text)::uuid AND o.unit_id=($2::text)::uuid AND o.relationship=$3 AND o.ends_on IS NULL AND p.display_name=$4",&[&tenant,&id,&relationship,&display])?.get(0);
            if exists==0{let person:String=tx.query_one("INSERT INTO rahat.people(tenant_id,first_name,last_name,display_name) VALUES(($1::text)::uuid,'','',$2) RETURNING id::text",&[&tenant,&display])?.get(0);tx.execute("INSERT INTO rahat.occupancy(tenant_id,unit_id,person_id,relationship,starts_on) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,CURRENT_DATE)",&[&tenant,&id,&person,&relationship])?;}
        }
    }
    Ok(id)
}
pub fn run(tx:&mut Transaction<'_>,root:&Path,tenant:&str,op:&str,a:&V)->Result<V>{
    match op{
        "edit"=>Ok(json!(record(tx,tenant,&a["row"],true)?)),
        "import"=>{let rows=a["rows"].as_array().ok_or_else(||anyhow::anyhow!("Excel sətirləri yoxdur"))?;ensure!(rows.len()<=50000,"Excel sətir limiti");for row in rows{record(tx,tenant,row,false)?;}Ok(json!(rows.len().to_string()))}
        "code"=>{let id=property_id(tx,tenant,&text(a,"unit"))?;let code=text(a,"code");ensure!(!code.is_empty()&&code.len()<=256,"Kod düzgün deyil");let aad=format!("{tenant}/unit/{id}");
            let bytes=crate::pg_secure_data::seal(root,tenant,&aad,code.as_bytes())?;
            tx.execute("INSERT INTO rahat.unit_access_codes(tenant_id,unit_id,encrypted_value,key_version) VALUES(($1::text)::uuid,($2::text)::uuid,$3,1) ON CONFLICT(tenant_id,unit_id) DO UPDATE SET encrypted_value=excluded.encrypted_value,key_version=excluded.key_version",&[&tenant,&id,&bytes])?;Ok(json!(id))}
        "reveal"=>{let id=property_id(tx,tenant,&text(a,"unit"))?;let bytes:Vec<u8>=tx.query_one("SELECT encrypted_value FROM rahat.unit_access_codes WHERE tenant_id=($1::text)::uuid AND unit_id=($2::text)::uuid AND key_version=1",&[&tenant,&id])?.get(0);let val=crate::pg_secure_data::open(root,tenant,&format!("{tenant}/unit/{id}"),&bytes)?;Ok(json!(String::from_utf8(val)?))}
        _=>anyhow::bail!("Əmlak əməliyyatı tanınmadı")
    }
}
