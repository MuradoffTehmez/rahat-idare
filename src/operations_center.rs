use super::*;
use std::time::{Instant,UNIX_EPOCH};

pub fn quality(d:&Db)->Result<V>{
    let start=Instant::now();
    // Queries are fixed and read-only. A bounded sample is returned for administrator review.
    let checks=[
        ("unit_required","Mənzil: boş ID, kod, blok və ya nömrə","select count(*) from units where trim(coalesce(id,''))='' or trim(coalesce(code,''))='' or trim(coalesce(block,''))='' or trim(coalesce(num,''))=''","select id from units where trim(coalesce(id,''))='' or trim(coalesce(code,''))='' or trim(coalesce(block,''))='' or trim(coalesce(num,''))='' order by id limit 100","u"),
        ("unit_duplicate","Mənzil: təkrarlanan ev kodu","select count(*) from (select code from units where trim(coalesce(code,''))<>'' group by code having count(*)>1)","select code from units where trim(coalesce(code,''))<>'' group by code having count(*)>1 order by code limit 100","u"),
        ("card_unit","RFID: mənzillə əlaqəsi olmayan kart","select count(*) from cards c left join units u on c.unit=u.id where u.id is null and c.unit is not null","select c.uid from cards c left join units u on c.unit=u.id where u.id is null and c.unit is not null order by c.uid limit 100","rf"),
        ("card_slot","RFID: düzgün olmayan sakin kartı yeri","select count(*) from cards where unit is not null and (slot is null or slot not between 1 and 4)","select uid from cards where unit is not null and (slot is null or slot not between 1 and 4) order by uid limit 100","rf"),
        ("card_incomplete","RFID: iki əsas kartı tamamlanmayan mənzil","select count(*) from units u where exists(select 1 from cards c where c.unit=u.id) and (select count(*) from cards c where c.unit=u.id and c.slot in (1,2))<2","select id from units u where exists(select 1 from cards c where c.unit=u.id) and (select count(*) from cards c where c.unit=u.id and c.slot in (1,2))<2 order by id limit 100","rf"),
        ("payment_parts","Ödəniş: məbləğ və bölüşdürmə fərqi","select count(*) from payments p where amount<>(select coalesce(sum(amount),0) from parts where payment=p.id)","select cast(p.id as text) from payments p where amount<>(select coalesce(sum(amount),0) from parts where payment=p.id) order by p.id limit 100","p"),
        ("payment_unit","Ödəniş: başqa mənzilin fakturasına əlaqə","select count(*) from parts x join payments p on p.id=x.payment join ledger l on l.id=x.bill where l.unit<>p.unit","select cast(x.payment as text) from parts x join payments p on p.id=x.payment join ledger l on l.id=x.bill where l.unit<>p.unit order by x.payment limit 100","p"),
        ("overpaid","Faktura: ödəniş məbləği hesablanandan çoxdur","select count(*) from ledger where paid>total","select cast(id as text) from ledger where paid>total order by id limit 100","b"),
    ];
    let mut out=vec![];
    for (key,title,count,sample,section) in checks{
        let n=one(d,count)?;
        let mut st=d.prepare(sample)?;
        let ids=st.query_map([],|r|r.get::<_,Option<String>>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        out.push(json!({"key":key,"title":title,"count":n,"sample":ids,"section":section}));
    }
    Ok(json!({"checks":out,"elapsedMs":start.elapsed().as_millis() as u64,
      "integrity":validate(d).is_ok(),"units":one(d,"select count(*) from units")?,
      "cards":one(d,"select count(*) from cards")?,"bills":one(d,"select count(*) from bills")?,
      "payments":one(d,"select count(*) from payments")?,"outstanding":one(d,"select count(*) from ledger where total>paid")?,
      "balance":one(d,"select coalesce(sum(total-paid),0) from ledger where total>paid")?}))
}

pub fn integration(d:&Db,capture:&rfid_capture::Capture)->Result<V>{
    let source=d.query_row("select path,modified from mirror where id=1",[],|r|Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?)));
    let source=match source{
        Ok((path,modified))=>{
            let p=Path::new(&path);
            let recent=std::fs::metadata(p).ok().filter(|m|m.is_file()).and_then(|m|m.modified().ok()).and_then(|t|t.duration_since(UNIX_EPOCH).ok()).map(|t|t.as_millis() as i64);
            let state=match recent{None=>"missing",Some(v) if v==modified=>"current",Some(_)=>"changed"};
            json!({"state":state,"file":p.file_name().map(|x|x.to_string_lossy()),"lastModified":modified/1000})
        },
        Err(rusqlite::Error::QueryReturnedNoRows)=>json!({"state":"unconfigured","file":null,"lastModified":null}),
        Err(e)=>return Err(e.into()),
    };
    let c=capture.status();
    Ok(json!({"source":source,"capture":{"running":c["running"],"autoRecord":c["autoRecord"],"recorded":c["recorded"]},
      "cards":one(d,"select count(*) from cards")?,"intake":one(d,"select count(*) from rfid_intake")?,
      "lastIntake":d.query_row("select max(first_seen) from rfid_intake",[],|r|r.get::<_,Option<String>>(0))?,
      "hardwareVerified":false}))
}
pub fn system(d:&Db,dir:&Path)->Result<V>{
    let t=Instant::now();
    let integrity=validate(d).is_ok();
    let storage=storage_center::list(d,dir)?;
    Ok(json!({"version":env!("CARGO_PKG_VERSION"),"platform":std::env::consts::OS,"architecture":std::env::consts::ARCH,
      "sqlite":d.query_row("select sqlite_version()",[],|r|r.get::<_,String>(0))?,"integrity":integrity,
      "databaseBytes":storage["bytes"],"archiveCount":storage["files"].as_array().map(Vec::len).unwrap_or(0),
      "lastSuccess":storage["lastSuccess"],"checkMs":t.elapsed().as_millis() as u64,
      "local":true,"externalHardwareVerified":false}))
}
