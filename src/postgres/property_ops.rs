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


// Platform catalog: identity is UUID-based, independent of whether a complex has
// any units yet. All operations run inside the authenticated tenant transaction.
fn platform_field<'a>(a:&'a V,key:&str,limit:usize,required:bool)->Result<&'a str>{
    let value=a[key].as_str().unwrap_or_default().trim();
    ensure!((!required||!value.is_empty())&&value.chars().count()<=limit&&!value.chars().any(char::is_control),"Struktur məlumatı düzgün deyil");
    Ok(value)
}
fn platform_rows(tx:&mut Transaction<'_>,tenant:&str,sql:&str)->Result<V>{
    let rows=tx.query(sql,&[&tenant])?;
    Ok(json!(rows.into_iter().map(|r|serde_json::from_str::<V>(&r.get::<_,String>(0))).collect::<serde_json::Result<Vec<_>>>()?))
}
pub fn platform_catalog(tx:&mut Transaction<'_>,tenant:&str)->Result<V>{
    let organizations=platform_rows(tx,tenant,"SELECT jsonb_build_object('id',id::text,'code',code,'name',name,'legalName',coalesce(legal_name,''),'registrationNumber',coalesce(registration_number,''),'address',coalesce(address,''))::text FROM rahat.organizations WHERE tenant_id=($1::text)::uuid ORDER BY name,id")?;
    let complexes=platform_rows(tx,tenant,"SELECT jsonb_build_object('id',c.id::text,'organizationId',c.organization_id::text,'organization',o.name,'code',c.code,'name',c.name,'address',coalesce(c.address,''),'construction',c.construction_status,'sales',c.sales_status,'operation',c.operation_status,'codeTemplate',c.code_template,'buildings',(SELECT count(*) FROM rahat.buildings b WHERE (b.tenant_id,b.complex_id)=(c.tenant_id,c.id)),'blocks',(SELECT count(*) FROM rahat.entrances e WHERE (e.tenant_id,e.complex_id)=(c.tenant_id,c.id)),'units',(SELECT count(*) FROM rahat.units u WHERE (u.tenant_id,u.complex_id)=(c.tenant_id,c.id)))::text FROM rahat.complexes c JOIN rahat.organizations o ON (o.tenant_id,o.id)=(c.tenant_id,c.organization_id) WHERE c.tenant_id=($1::text)::uuid ORDER BY o.name,c.name,c.id")?;
    let structure=platform_rows(tx,tenant,"SELECT jsonb_build_object('complexId',b.complex_id::text,'buildingId',b.id::text,'building',b.name,'blockId',e.id::text,'block',coalesce(e.name,''),'floors',(SELECT count(*) FROM rahat.floors f WHERE (f.tenant_id,f.entrance_id)=(e.tenant_id,e.id)),'units',(SELECT count(*) FROM rahat.units u JOIN rahat.floors f ON(f.tenant_id,f.id)=(u.tenant_id,u.floor_id) WHERE (f.tenant_id,f.entrance_id)=(e.tenant_id,e.id)))::text FROM rahat.buildings b LEFT JOIN rahat.entrances e ON(e.tenant_id,e.building_id)=(b.tenant_id,b.id) WHERE b.tenant_id=($1::text)::uuid ORDER BY b.name,e.name,b.id,e.id")?;
    let floors=platform_rows(tx,tenant,"SELECT jsonb_build_object('id',f.id::text,'complexId',f.complex_id::text,'blockId',f.entrance_id::text,'level',f.level,'label',f.label,'kind',f.kind)::text FROM rahat.floors f WHERE f.tenant_id=($1::text)::uuid ORDER BY f.level,f.id")?;
    let properties=platform_rows(tx,tenant,"SELECT jsonb_build_object('id',u.id::text,'floorId',u.floor_id::text,'complexId',u.complex_id::text,'number',u.number,'code',coalesce(u.code,''),'kind',u.kind)::text FROM rahat.units u WHERE u.tenant_id=($1::text)::uuid ORDER BY u.number,u.id")?;
    Ok(json!({"organizations":organizations,"complexes":complexes,"structure":structure,"floors":floors,"properties":properties}))
}
pub fn platform_create(tx:&mut Transaction<'_>,tenant:&str,op:&str,a:&V)->Result<V>{
    let code=platform_field(a,"code",80,true)?;
    let name=platform_field(a,"name",120,true)?;
    let address=platform_field(a,"address",240,false)?;
    let id:String=match op{
        "platformOrganizationCreate"=>{
            let legal=platform_field(a,"legalName",160,false)?;
            let registration=platform_field(a,"registrationNumber",40,false)?;
            tx.query_one("INSERT INTO rahat.organizations(tenant_id,code,name,legal_name,registration_number,address) VALUES(($1::text)::uuid,$2,$3,NULLIF($4,''),NULLIF($5,''),NULLIF($6,'')) RETURNING id::text",&[&tenant,&code,&name,&legal,&registration,&address])?.get(0)
        },
        "platformComplexCreate"=>{
            let organization=platform_field(a,"organizationId",36,true)?;
            let construction=platform_field(a,"construction",32,true)?;
            let sales=platform_field(a,"sales",32,true)?;
            let operation=platform_field(a,"operation",32,true)?;
            ensure!(matches!(construction,"planned"|"under_construction"|"completed")&&matches!(sales,"not_started"|"selling"|"sold")&&matches!(operation,"not_started"|"active"|"archived"),"Struktur statusu düzgün deyil");
            let parent=tx.query_opt("SELECT id::text FROM rahat.organizations WHERE tenant_id=($1::text)::uuid AND id::text=$2",&[&tenant,&organization])?;
            ensure!(parent.is_some(),"Təşkilat tapılmadı");
            tx.query_one("INSERT INTO rahat.complexes(tenant_id,organization_id,code,name,address,construction_status,sales_status,operation_status) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4,NULLIF($5,''),$6,$7,$8) RETURNING id::text",&[&tenant,&organization,&code,&name,&address,&construction,&sales,&operation])?.get(0)
        },
        "platformBuildingCreate"=>{
            let complex=platform_field(a,"complexId",36,true)?;
            ensure!(tx.query_opt("SELECT id FROM rahat.complexes WHERE tenant_id=($1::text)::uuid AND id::text=$2",&[&tenant,&complex])?.is_some(),"Kompleks tapılmadı");
            tx.query_one("INSERT INTO rahat.buildings(tenant_id,complex_id,code,name) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4) RETURNING id::text",&[&tenant,&complex,&code,&name])?.get(0)
        },
        "platformBlockCreate"=>{
            let building=platform_field(a,"buildingId",36,true)?;
            let complex:String=tx.query_opt("SELECT complex_id::text FROM rahat.buildings WHERE tenant_id=($1::text)::uuid AND id::text=$2",&[&tenant,&building])?.ok_or_else(||anyhow::anyhow!("Bina tapılmadı"))?.get(0);
            tx.query_one("INSERT INTO rahat.entrances(tenant_id,complex_id,building_id,code,name) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,$5) RETURNING id::text",&[&tenant,&complex,&building,&code,&name])?.get(0)
        },
        _=>anyhow::bail!("Əməliyyat tanınmadı")
    };
    Ok(json!({"id":id}))
}
#[cfg(test)]
#[test]
fn platform_fields_are_bounded_plain_text(){
    assert!(platform_field(&json!({"name":"  "}),"name",120,true).is_err());
    assert!(platform_field(&json!({"name":"A
B"}),"name",120,true).is_err());
    assert!(platform_field(&json!({"name":"x".repeat(121)}),"name",120,true).is_err());
    assert_eq!(platform_field(&json!({"name":"  Test ' ; --  "}),"name",120,true).unwrap(),"Test ' ; --");
}


pub fn platform_floor_create(tx:&mut Transaction<'_>,tenant:&str,a:&V)->Result<V>{
    let block=platform_field(a,"blockId",36,true)?;
    let label=platform_field(a,"label",80,true)?;
    let level=a["level"].as_i64().and_then(|v|i32::try_from(v).ok()).ok_or_else(||anyhow::anyhow!("Mərtəbə düzgün deyil"))?;
    let kind=platform_field(a,"kind",24,true)?;
    ensure!((-20..=300).contains(&level)&&matches!(kind,"residential"|"commercial"|"mixed"|"parking"|"technical"|"other"),"Mərtəbə düzgün deyil");
    let complex:String=tx.query_opt("SELECT complex_id::text FROM rahat.entrances WHERE tenant_id=($1::text)::uuid AND id::text=$2",&[&tenant,&block])?.ok_or_else(||anyhow::anyhow!("Blok tapılmadı"))?.get(0);
    let id:String=tx.query_one("INSERT INTO rahat.floors(tenant_id,complex_id,entrance_id,level,label,kind) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,$5,$6) RETURNING id::text",&[&tenant,&complex,&block,&level,&label,&kind])?.get(0);
    Ok(json!({"id":id}))
}
pub fn platform_unit_create(tx:&mut Transaction<'_>,tenant:&str,a:&V)->Result<V>{
    let floor=platform_field(a,"floorId",36,true)?;
    let number=platform_field(a,"number",80,true)?;
    let manual_code=platform_field(a,"code",128,false)?;
    let kind=platform_field(a,"kind",24,true)?;
    ensure!(matches!(kind,"apartment"|"office"|"shop"|"storage"|"parking"|"technical"|"other"),"Əmlak növü düzgün deyil");
    let area=platform_field(a,"area",24,false)?.replace(',',".");
    if !area.is_empty(){let n:f64=area.parse()?;ensure!(n.is_finite()&&n>=0.0&&n<10_000_000.0,"Sahə düzgün deyil");}
    let parent=tx.query_opt("SELECT c.id::text,c.code,b.code,e.code,f.level::text,c.code_template FROM rahat.floors f JOIN rahat.entrances e ON(e.tenant_id,e.id)=(f.tenant_id,f.entrance_id) JOIN rahat.buildings b ON(b.tenant_id,b.id)=(e.tenant_id,e.building_id) JOIN rahat.complexes c ON(c.tenant_id,c.id)=(f.tenant_id,f.complex_id) WHERE f.tenant_id=($1::text)::uuid AND f.id::text=$2",&[&tenant,&floor])?.ok_or_else(||anyhow::anyhow!("Mərtəbə tapılmadı"))?;
    let complex:String=parent.get(0);
    let code=if manual_code.is_empty(){let template:String=parent.get(5);let c:String=parent.get(1);let b:String=parent.get(2);let e:String=parent.get(3);let f:String=parent.get(4);render_code(&template,[&c,&b,&e,&f,number])?}else{manual_code.to_owned()};
    let rooms=if a["rooms"].is_null(){None}else{Some(a["rooms"].as_i64().and_then(|n|i32::try_from(n).ok()).filter(|n|(0..=200).contains(n)).ok_or_else(||anyhow::anyhow!("Otaq sayı düzgün deyil"))?)};
    let status=platform_field(a,"status",24,false)?;
    let status=if status.is_empty(){"available"}else{status};
    ensure!(matches!(status,"available"|"occupied"|"sold"|"inactive"),"Əmlak statusu düzgün deyil");
    let id:String=tx.query_one("INSERT INTO rahat.units(tenant_id,complex_id,floor_id,number,code,kind,area_m2,rooms,status) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,$5,$6,NULLIF($7,'')::numeric,$8,$9) RETURNING id::text",&[&tenant,&complex,&floor,&number,&code,&kind,&area,&rooms,&status])?.get(0);
    Ok(json!({"id":id,"code":code}))
}


// Occupancy and ownership are temporal relationships, not a single text field.
// Historical imports with unknown start dates remain unchanged.
fn scoped_property(tx:&mut Transaction<'_>,tenant:&str,a:&V)->Result<String>{
    let id=platform_field(a,"unitId",36,true)?;
    tx.query_opt("SELECT id::text FROM rahat.units WHERE tenant_id=($1::text)::uuid AND id::text=$2 FOR UPDATE",&[&tenant,&id])?
        .map(|r|r.get::<_,String>(0)).ok_or_else(||anyhow::anyhow!("Əmlak tapılmadı"))
}
pub fn platform_occupancy_list(tx:&mut Transaction<'_>,tenant:&str,a:&V)->Result<V>{
    let unit=platform_field(a,"unitId",36,true)?;
    ensure!(tx.query_opt("SELECT id::text FROM rahat.units WHERE tenant_id=($1::text)::uuid AND id::text=$2",&[&tenant,&unit])?.is_some(),"Əmlak tapılmadı");
    let rows=tx.query("SELECT jsonb_build_object('id',o.id::text,'personId',p.id::text,'display',coalesce(nullif(p.display_name,''),trim(p.first_name||' '||p.last_name)),'relationship',o.relationship,'starts',coalesce(o.starts_on::text,''),'ends',coalesce(o.ends_on::text,''))::text FROM rahat.occupancy o JOIN rahat.people p ON(p.tenant_id,p.id)=(o.tenant_id,o.person_id) WHERE o.tenant_id=($1::text)::uuid AND o.unit_id::text=$2 ORDER BY o.ends_on NULLS FIRST,o.starts_on NULLS FIRST,o.id",&[&tenant,&unit])?;
    Ok(json!(rows.into_iter().map(|r|serde_json::from_str::<V>(&r.get::<_,String>(0))).collect::<serde_json::Result<Vec<_>>>()?))
}
pub fn platform_occupancy_create(tx:&mut Transaction<'_>,tenant:&str,a:&V)->Result<V>{
    let unit=scoped_property(tx,tenant,a)?;
    let relation=platform_field(a,"relationship",24,true)?;
    ensure!(matches!(relation,"owner"|"resident"|"tenant"|"family"|"other"),"Əlaqə növü düzgün deyil");
    let starts=crate::day(platform_field(a,"starts",10,true)?)?;
    let end=platform_field(a,"ends",10,false)?;
    let end=if end.is_empty(){None}else{Some(crate::day(end)?)};
    ensure!(end.is_none_or(|e|e>=starts),"Tarix aralığı düzgün deyil");
    let existing=platform_field(a,"personId",36,false)?;
    let person:String=if existing.is_empty(){
        let first=platform_field(a,"firstName",100,true)?;
        let last=platform_field(a,"lastName",100,true)?;
        let father=platform_field(a,"fatherName",100,false)?;
        let phone=platform_field(a,"phone",48,false)?;
        let email=platform_field(a,"email",160,false)?;
        tx.query_one("INSERT INTO rahat.people(tenant_id,first_name,last_name,father_name,phone,email,display_name) VALUES(($1::text)::uuid,$2,$3,NULLIF($4,''),NULLIF($5,''),NULLIF($6,''),concat_ws(' ',$2::text,$3::text)) RETURNING id::text",&[&tenant,&first,&last,&father,&phone,&email])?.get(0)
    }else{
        tx.query_opt("SELECT id::text FROM rahat.people WHERE tenant_id=($1::text)::uuid AND id::text=$2",&[&tenant,&existing])?.map(|r|r.get(0)).ok_or_else(||anyhow::anyhow!("Şəxs tapılmadı"))?
    };
    let conflict:bool=tx.query_one("SELECT EXISTS(SELECT 1 FROM rahat.occupancy WHERE tenant_id=($1::text)::uuid AND unit_id=($2::text)::uuid AND person_id=($3::text)::uuid AND relationship=$4 AND (starts_on IS NULL OR ($6::text)::date IS NULL OR starts_on<=($6::text)::date) AND (ends_on IS NULL OR ends_on>=($5::text)::date))",&[&tenant,&unit,&person,&relation,&starts,&end])?.get(0);
    ensure!(!conflict,"Bu əlaqə tarix aralığında artıq mövcuddur");
    let id:String=tx.query_one("INSERT INTO rahat.occupancy(tenant_id,unit_id,person_id,relationship,starts_on,ends_on) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,($5::text)::date,($6::text)::date) RETURNING id::text",&[&tenant,&unit,&person,&relation,&starts,&end])?.get(0);
    Ok(json!({"id":id,"personId":person}))
}
pub fn platform_occupancy_end(tx:&mut Transaction<'_>,tenant:&str,a:&V)->Result<V>{
    let unit=scoped_property(tx,tenant,a)?;
    let id=platform_field(a,"id",36,true)?;
    let ends=crate::day(platform_field(a,"ends",10,true)?)?;
    ensure!(tx.execute("UPDATE rahat.occupancy SET ends_on=($4::text)::date WHERE tenant_id=($1::text)::uuid AND unit_id=($2::text)::uuid AND id::text=$3 AND ends_on IS NULL AND (starts_on IS NULL OR starts_on<=($4::text)::date)",&[&tenant,&unit,&id,&ends])?==1,"Əlaqə bağlana bilmədi");
    Ok(json!({"id":id}))
}


// A template is a limited, non-executable grammar. Only the five known
// placeholders and bounded numeric zero-padding are allowed.
fn render_code(template:&str,values:[&str;5])->Result<String>{
    ensure!(!template.is_empty()&&template.chars().count()<=128&&!template.chars().any(char::is_control),"Kodlaşdırma qaydası düzgün deyil");
    let mut out=String::new();let mut rest=template;let mut unit_used=false;
    while let Some(open)=rest.find('{'){
        let literal=&rest[..open];ensure!(!literal.contains('}'),"Kodlaşdırma qaydası düzgün deyil");out.push_str(literal);
        let tail=&rest[open+1..];let close=tail.find('}').ok_or_else(||anyhow::anyhow!("Kodlaşdırma qaydası düzgün deyil"))?;
        let token=&tail[..close];let mut parts=token.split(':');let name=parts.next().unwrap_or_default();let width=parts.next();
        ensure!(parts.next().is_none(),"Kodlaşdırma qaydası düzgün deyil");
        let index=match name{"complex"=>0,"building"=>1,"entrance"=>2,"floor"=>3,"unit"=>{unit_used=true;4},_=>anyhow::bail!("Kodlaşdırma qaydası düzgün deyil")};
        let value=values[index];
        if let Some(width)=width{
            ensure!(matches!(index,3|4),"Kodlaşdırma qaydası düzgün deyil");
            let n:usize=width.parse().map_err(|_|anyhow::anyhow!("Kodlaşdırma qaydası düzgün deyil"))?;ensure!((1..=6).contains(&n),"Kodlaşdırma qaydası düzgün deyil");
            let (sign,digits)=value.strip_prefix('-').map(|v|("-",v)).unwrap_or(("",value));
            if !digits.is_empty()&&digits.bytes().all(|b|b.is_ascii_digit()){
                out.push_str(sign);for _ in digits.len()..n{out.push('0')}out.push_str(digits);
            }else{out.push_str(value)}
        }else{out.push_str(value)}
        rest=&tail[close+1..];
    }
    ensure!(unit_used&&!rest.contains('}'),"Kodlaşdırma qaydası düzgün deyil");out.push_str(rest);
    ensure!(!out.trim().is_empty()&&out.chars().count()<=128&&!out.chars().any(char::is_control),"Yaradılan kod düzgün deyil");
    Ok(out)
}
pub fn platform_code_template(tx:&mut Transaction<'_>,tenant:&str,a:&V)->Result<V>{
    let complex=platform_field(a,"complexId",36,true)?;
    let template=platform_field(a,"template",128,true)?;
    let example=render_code(template,["CMP","B1","A","2","1"])?;
    ensure!(tx.execute("UPDATE rahat.complexes SET code_template=$3 WHERE tenant_id=($1::text)::uuid AND id::text=$2",&[&tenant,&complex,&template])?==1,"Kompleks tapılmadı");
    Ok(json!({"id":complex,"template":template,"example":example}))
}
#[cfg(test)]
#[test]
fn platform_code_template_is_bounded_and_non_executable(){
    assert_eq!(render_code("{entrance}-{floor:2}-{unit:2}",["C","B","A","2","1"]).unwrap(),"A-02-01");
    assert_eq!(render_code("P/{building}/{floor:2}/{unit:3}",["C","B","A","-1","005"]).unwrap(),"P/B/-01/005");
    assert!(render_code("{unknown}-{unit}",["C","B","A","2","1"]).is_err());
    assert!(render_code("{entrance}-{floor}",["C","B","A","2","1"]).is_err());
    assert!(render_code("{unit:999}",["C","B","A","2","1"]).is_err());
}
