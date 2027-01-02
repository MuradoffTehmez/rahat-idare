// PostgreSQL RFID intake and diagnostics. No hardware commands are dispatched by these operations.
use anyhow::{ensure,Result};
use postgres::Transaction;
use serde_json::{Value as V,json};
use std::{collections::BTreeMap,path::Path};
use crate::rfid_capture::Capture;
fn count(tx:&mut Transaction<'_>,query:&str,tenant:&str)->Result<i64>{Ok(tx.query_one(query,&[&tenant])?.get(0))}
fn single_complex(tx:&mut Transaction<'_>,tenant:&str,requested:Option<&str>)->Result<String>{
    let rows=tx.query("SELECT id::text FROM rahat.complexes WHERE tenant_id=($1::text)::uuid AND ($2::text IS NULL OR id::text=$2)",&[&tenant,&requested])?;
    ensure!(rows.len()==1,"Kompleks seçimi tələb olunur");Ok(rows[0].get(0))
}
pub fn capture(tx:&mut Transaction<'_>,root:&Path,tenant:&str,actor:&str,op:&str,a:&V,c:&mut Capture)->Result<V>{
    match op{
        "rfidCaptureStart"=>{
            let path=rfd::FileDialog::new().add_filter("Yerli jurnal",&["tsv","log","txt"]).pick_file().ok_or_else(||anyhow::anyhow!("Fayl seçilmədi"))?;
            let r=c.start(path)?;if a["autoRecord"]==true{c.enable_recording();}let _=r;Ok(c.status())
        }
        "rfidCapturePoll"=>{
            let before=c.status()["last"].clone();let result=c.poll()?;
            if result["last"]!=before{c.set_recorded(false);
                if result["autoRecord"]==true{if let Some(uid)=result["last"].as_str(){
                    let complex=single_complex(tx,tenant,a["complex"].as_str())?;
                    let inserted=tx.execute("INSERT INTO rahat.rfid_intake(tenant_id,complex_id,uid,actor_id) SELECT ($1::text)::uuid,($2::text)::uuid,$3,($4::text)::uuid WHERE NOT EXISTS(SELECT 1 FROM rahat.cards WHERE tenant_id=($1::text)::uuid AND lower(uid)=lower($3)) ON CONFLICT DO NOTHING",&[&tenant,&complex,&uid,&actor])?;
                    if inserted==1{tx.execute("INSERT INTO rahat.audit(tenant_id,actor_id,action,detail) VALUES(($1::text)::uuid,($2::text)::uuid,'rfid_intake','')",&[&tenant,&actor])?;}
                    c.set_recorded(inserted==1);
                }}
            }Ok(c.status())
        }
        "rfidCaptureStop"=>{*c=Capture::default();Ok(c.status())}
        "rfidCaptureStatus"=>Ok(c.status()),
        "rfidCaptureExport"=>{
            let data=tx.query("SELECT r.uid,to_char(r.first_seen AT TIME ZONE 'Asia/Baku','DD.MM.YYYY HH24:MI'),coalesce(s.username,'') FROM rahat.rfid_intake r LEFT JOIN rahat.staff s ON(s.tenant_id,s.id)=(r.tenant_id,r.actor_id) WHERE r.tenant_id=($1::text)::uuid ORDER BY r.first_seen,r.uid",&[&tenant])?;
            let mut rows=vec![json!(["UID","İlk oxunuş (Bakı vaxtı)","Əməkdaş"])];
            for row in data{rows.push(json!([row.get::<_,String>(0),row.get::<_,String>(1),row.get::<_,String>(2)]));}
            let p=root.join(format!("RFID-jurnal-PG-{}.xlsx",chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()));crate::excel(&p,&json!(rows))?;Ok(json!(p))
        }
        _=>anyhow::bail!("RFID əməliyyatı tanınmadı")
    }
}
pub fn registration(tx:&mut Transaction<'_>,tenant:&str,snapshot:&V,c:&Capture)->Result<V>{
    let mut expected=BTreeMap::new();for row in snapshot["tables"]["RFID kartları"].as_array().into_iter().flatten(){if let (Some(id),Some(group))=(row[0].as_str(),row[14].as_str()){expected.insert(id,group);}}
    let data=tx.query("SELECT coalesce(u.legacy_id,u.id::text),coalesce(u.code,''),coalesce(nullif(u.legacy_resident,''),u.legacy_owner,''),e.name,coalesce((SELECT array_agg(c.slot ORDER BY c.slot) FROM rahat.cards c WHERE (c.tenant_id,c.unit_id)=(u.tenant_id,u.id) AND c.category='resident' AND c.slot BETWEEN 1 AND 4),ARRAY[]::int[]) FROM rahat.units u JOIN rahat.floors f ON(f.tenant_id,f.id)=(u.tenant_id,u.floor_id) JOIN rahat.entrances e ON(e.tenant_id,e.id)=(f.tenant_id,f.entrance_id) WHERE u.tenant_id=($1::text)::uuid AND u.kind='apartment' ORDER BY e.name,f.level,u.number",&[&tenant])?;
    let planned=snapshot["tables"]["Mənzillər"].as_array().map(|rows|rows.iter().filter_map(|r|r[0].as_str()).collect::<std::collections::BTreeSet<_>>());
    let mut apartments=vec![];for row in data{let id:String=row.get(0);if planned.as_ref().is_some_and(|ids|!ids.contains(id.as_str())){continue;} apartments.push(json!({"id":id,"code":row.get::<_,String>(1),"name":row.get::<_,String>(2),"block":row.get::<_,String>(3),"slots":row.get::<_,Vec<i32>>(4),"groups":expected.get(id.as_str()).copied().unwrap_or_default()}));}
    let mut log=vec![];for row in snapshot["tables"]["Əməliyyat jurnalı"].as_array().into_iter().flatten().rev().take(10){log.push(json!({"time":row[1],"code":row[2],"slot":row[4],"uid":row[5]}));}
    let admin=count(tx,"SELECT count(*) FROM rahat.cards WHERE tenant_id=($1::text)::uuid AND category='admin'",tenant)?;
    let configured=count(tx,"SELECT count(*) FROM rahat.integration_sources WHERE tenant_id=($1::text)::uuid",tenant)?>0;
    Ok(json!({"apartments":apartments,"sourceConfigured":configured,"sourceTime":snapshot["time"],"adminCards":admin,"capture":c.status(),"log":log}))
}
pub fn integration(tx:&mut Transaction<'_>,tenant:&str,c:&Capture)->Result<V>{
    let source=tx.query_opt("SELECT display_name,extract(epoch FROM modified_at)::bigint FROM rahat.integration_sources WHERE tenant_id=($1::text)::uuid ORDER BY modified_at DESC NULLS LAST LIMIT 1",&[&tenant])?;
    let source=source.map(|r|json!({"state":"configured","file":r.get::<_,String>(0),"lastModified":r.get::<_,Option<i64>>(1)})).unwrap_or(json!({"state":"unconfigured","file":null,"lastModified":null}));
    let state=c.status();
    let last:Option<String>=tx.query_one("SELECT to_char(max(first_seen) AT TIME ZONE 'UTC','YYYY-MM-DD HH24:MI:SS') FROM rahat.rfid_intake WHERE tenant_id=($1::text)::uuid",&[&tenant])?.get(0);
    Ok(json!({"source":source,"capture":state,"cards":count(tx,"SELECT count(*) FROM rahat.cards WHERE tenant_id=($1::text)::uuid",tenant)?,"intake":count(tx,"SELECT count(*) FROM rahat.rfid_intake WHERE tenant_id=($1::text)::uuid",tenant)?,"lastIntake":last,"hardwareVerified":false}))
}
pub fn quality(tx:&mut Transaction<'_>,tenant:&str)->Result<V>{
    let start=std::time::Instant::now();
    let checks=[
        ("unit_required","Əmlak: boş kod","SELECT coalesce(legacy_id,id::text) FROM rahat.units WHERE tenant_id=($1::text)::uuid AND (code IS NULL OR trim(code)='')","u"),
        ("unit_duplicate","Əmlak: eyni binada təkrar kod","SELECT lower(u.code) FROM rahat.units u JOIN rahat.floors f ON(f.tenant_id,f.id)=(u.tenant_id,u.floor_id) JOIN rahat.entrances e ON(e.tenant_id,e.id)=(f.tenant_id,f.entrance_id) WHERE u.tenant_id=($1::text)::uuid AND u.code IS NOT NULL GROUP BY e.building_id,lower(u.code) HAVING count(*)>1","u"),
        ("card_unit","RFID: əmlak bağlantısı olmayan sakin kartı","SELECT uid FROM rahat.cards WHERE tenant_id=($1::text)::uuid AND category='resident' AND unit_id IS NULL","rf"),
        ("card_slot","RFID: uyğun olmayan kart yeri","SELECT uid FROM rahat.cards WHERE tenant_id=($1::text)::uuid AND category='resident' AND (slot IS NULL OR slot NOT BETWEEN 1 AND 4)","rf"),
        ("card_incomplete","RFID: iki əsas kartı olmayan mənzil","SELECT coalesce(u.legacy_id,u.id::text) FROM rahat.units u WHERE u.tenant_id=($1::text)::uuid AND u.kind='apartment' AND (SELECT count(*) FROM rahat.cards c WHERE (c.tenant_id,c.unit_id)=(u.tenant_id,u.id) AND c.slot IN (1,2))<2","rf"),
        ("payment_parts","Ödəniş: məbləğ bölgüsü fərqi","SELECT p.id::text FROM rahat.payments p WHERE p.tenant_id=($1::text)::uuid AND p.amount_cents<>(SELECT coalesce(sum(a.amount_cents),0) FROM rahat.allocations a WHERE(a.tenant_id,a.payment_id)=(p.tenant_id,p.id))","p"),
        ("payment_unit","Ödəniş: başqa əmlakın fakturası","SELECT a.payment_id::text FROM rahat.allocations a JOIN rahat.payments p ON(p.tenant_id,p.id)=(a.tenant_id,a.payment_id) JOIN rahat.bills b ON(b.tenant_id,b.id)=(a.tenant_id,a.bill_id) JOIN rahat.services s ON(s.tenant_id,s.id)=(b.tenant_id,b.service_id) WHERE a.tenant_id=($1::text)::uuid AND s.unit_id<>p.unit_id","p"),
        ("overpaid","Faktura: artıq ödəniş","SELECT b.id::text FROM rahat.bills b WHERE b.tenant_id=($1::text)::uuid AND b.total_cents<(SELECT coalesce(sum(a.amount_cents),0) FROM rahat.allocations a JOIN rahat.payments p ON(p.tenant_id,p.id)=(a.tenant_id,a.payment_id) WHERE(a.tenant_id,a.bill_id)=(b.tenant_id,b.id) AND p.reversal_reason IS NULL)","b"),
    ];
    let mut findings=vec![];
    for (key,title,q,section) in checks{
        let n=count(tx,&format!("SELECT count(*) FROM ({q}) AS findings"),tenant)?;
        let sample:Vec<String>=tx.query(&format!("{q} LIMIT 100"),&[&tenant])?.iter().map(|r|r.get(0)).collect();
        findings.push(json!({"key":key,"title":title,"count":n,"sample":sample,"section":section}));
    }
    let q="SELECT count(*) FILTER(WHERE debt>0),coalesce(sum(debt) FILTER(WHERE debt>0),0)::bigint FROM (SELECT b.total_cents-coalesce((SELECT sum(a.amount_cents)::bigint FROM rahat.allocations a JOIN rahat.payments p ON(p.tenant_id,p.id)=(a.tenant_id,a.payment_id) WHERE(a.tenant_id,a.bill_id)=(b.tenant_id,b.id) AND p.reversal_reason IS NULL),0) AS debt FROM rahat.bills b WHERE b.tenant_id=($1::text)::uuid) x";
    let r=tx.query_one(q,&[&tenant])?;
    Ok(json!({"checks":findings,"elapsedMs":start.elapsed().as_millis() as u64,"integrity":true,
        "units":count(tx,"SELECT count(*) FROM rahat.units WHERE tenant_id=($1::text)::uuid",tenant)?,
        "cards":count(tx,"SELECT count(*) FROM rahat.cards WHERE tenant_id=($1::text)::uuid",tenant)?,
        "bills":count(tx,"SELECT count(*) FROM rahat.bills WHERE tenant_id=($1::text)::uuid",tenant)?,
        "payments":count(tx,"SELECT count(*) FROM rahat.payments WHERE tenant_id=($1::text)::uuid",tenant)?,
        "outstanding":r.get::<_,i64>(0),"balance":r.get::<_,i64>(1)}))
}
