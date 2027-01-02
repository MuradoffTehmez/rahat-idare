#![cfg_attr(not(test),windows_subsystem="windows")]
mod snapshot;
mod sync;
mod bundle;
mod access;
mod invites;
mod archive;
mod transfer;
mod session;
mod rfid_capture;
mod product_info;
mod storage_center;
mod operations_center;
#[cfg(feature="postgres")]
#[path="postgres/runtime.rs"]
mod runtime;
#[cfg(feature="postgres")]
#[path="postgres/local_config.rs"]
mod local_config;
#[cfg(feature="postgres")]
#[path="postgres/desktop.rs"]
mod desktop;
#[cfg(feature="postgres")]
#[path="postgres/finance.rs"]
mod pg_finance;
#[cfg(feature="postgres")]
#[path="postgres/secure_data.rs"]
mod pg_secure_data;
#[cfg(feature="postgres")]
#[path="postgres/staff_ops.rs"]
mod pg_staff;
#[cfg(feature="postgres")]
#[path="postgres/property_ops.rs"]
mod pg_property;
#[cfg(feature="postgres")]
#[path="postgres/rfid_ops.rs"]
mod pg_rfid;
#[cfg(feature="postgres")]
#[path="postgres/archive_ops.rs"]
mod pg_backup;
#[cfg(feature="postgres")]
#[path="postgres/integration_ops.rs"]
mod pg_integration;
use anyhow::{Result,ensure,bail};
use rusqlite::{Connection as Db,params};
use serde_json::{Value as V,json};
use argon2::{Argon2,PasswordHasher,PasswordVerifier,password_hash::{phc::PasswordHash}};
use chrono::{Local,NaiveDate};
use std::{path::{Path,PathBuf},sync::Mutex};
use tauri::Manager;
fn hex_lower(bytes:&[u8])->String{bytes.iter().map(|b|format!("{b:02x}")).collect()}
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
struct Session{name:String,role:String,revision:i64,expires_at:i64,cache:Option<V>,pending:Option<(V,PathBuf,bool)>,capture:rfid_capture::Capture}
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
fn format_report_dates(report: &mut V) {
    if let Some(sheets) = report.as_object_mut() {
        for sheet in sheets.values_mut() {
            format_report_dates(sheet);
        }
        return;
    }
    let Some(rows) = report.as_array_mut() else { return };
    let Some((header, body)) = rows.split_first_mut() else { return };
    let Some(columns) = header.as_array() else { return };
    for (index, title) in columns.iter().enumerate() {
        let month_only = title == "Dövr";
        if !month_only && !matches!(title.as_str(), Some(
            "Tarix" | "Ödəniş" | "Başlanğıc" | "Son" | "Son tarix" | "Verilib" | "Vaxt"
        )) {
            continue;
        }
        for row in body.iter_mut() {
            let Some(cell) = row.get_mut(index) else { continue };
            let Some(value) = cell.as_str() else { continue };
            let formatted = if month_only {
                NaiveDate::parse_from_str(&format!("{value}-01"), "%Y-%m-%d")
                    .ok().map(|date| date.format("%m.%Y").to_string())
            } else {
                let Some(text) = value.get(..10) else { continue };
                NaiveDate::parse_from_str(text, "%Y-%m-%d")
                    .or_else(|_| NaiveDate::parse_from_str(text, "%d.%m.%Y"))
                    .ok()
                    .and_then(|date| {
                        if value.len() == 10 {
                            Some(date.format("%d.%m.%Y").to_string())
                        } else {
                            value.get(11..16).filter(|time| chrono::NaiveTime::parse_from_str(time,"%H:%M").is_ok())
                                .map(|time| format!("{} {time}", date.format("%d.%m.%Y")))
                        }
                    })
            };
            if let Some(formatted) = formatted {
                *cell = json!(formatted);
            }
        }
    }
}

#[cfg(test)]
#[test]
fn excel_reports_show_azerbaijani_date_order() -> Result<()> {
    let root = std::env::temp_dir().join(format!(
        "gencler-date-format-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir(&root)?;
    let file = root.join("dates.xlsx");
    let filtered = json!({"Hesabat":[["Başlanğıc","Son","Tarix","Dövr","UID"],
        ["2026-12-01","2026-12-31","31.12.2026 23:10:00","2026-12","000001"]]});
    let mut export = filtered.clone();
    format_report_dates(&mut export);
    excel(&file, &export)?;
    assert_eq!(read(&file)?[1], json!(["01.12.2026","31.12.2026","31.12.2026 23:10","12.2026","000001"]));
    assert_eq!(filtered["Hesabat"][1][1], "2026-12-31");
    let mut session = Session::default();
    let pw = "Synthetic date fixture";
    run(&root, &mut session, json!({"op":"init","name":"date-test","pw":pw}))?;
    run(&root, &mut session, json!({"op":"login","name":"date-test","pw":pw}))?;
    let db = Db::open(root.join("Registry/main.sqlite"))?;
    db.execute_batch("INSERT INTO audit(stamp,actor,action) VALUES
        ('2026-12-30 23:30:00','date-test','midnight-fixture'),
        ('2026-12-31 20:00:00','date-test','midnight-fixture');")?;
    let page = run(&root, &mut session, json!({
        "op":"auditPage","query":"midnight-fixture","from":"2026-12-31","to":"2026-12-31"
    }))?;
    assert_eq!(page["total"], 1);
    assert_eq!(page["rows"][0][1], "2026-12-30 23:30:00");
    Ok(())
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
fn table_row_export_allowed(key:&str,can:&impl Fn(&str)->bool)->bool{
 if let Some(k)=key.strip_prefix("archive:"){
   let perm=match k{
    "Fakturalar"=>"bills.export","Borclar"|"Tutuşdurma"=>"debt.export",
    "Mədaxil"|"Əlaqələr"|"Bölgü"=>"payments.export","Xidmətlər"=>"rates.export",
    "Mənzillər"|"Əmlaklar"|"Mərtəbələr"=>"units.export",
    "Sakinlər"|"Sakin hesabları"|"Hesab girişləri"=>"accounts.export",
    "RFID kartları"|"Əlavə RFID kartları"|"Admin kartları"|"Əməliyyat jurnalı"=>"cards.export",
    "Cihazlar"|"Giriş qrupları"|"Sistem strukturu"=>"infrastructure.export","Hesabat"=>"export",_=>return false};
   return archive::allowed(k,can)&&(can(perm)||can("export")&&can("report")&&matches!(k,"Fakturalar"|"Borclar"|"Tutuşdurma"|"Mədaxil"|"Xidmətlər"|"Əlaqələr"|"Bölgü"))
 }
 let (view,perm)=match key{
  "local:u"=>(can("units"),"units.export"),
  "local:d"=>(can("units")&&can("report"),"debt.export"),
  "local:b"=>(can("bills.view")||can("invoice")||can("report"),"bills.export"),
  "local:p"|"local:x"=>(can("payments")||can("report"),"payments.export"),
  "local:t"=>(can("rates.view")||can("invoice")||can("report"),"rates.export"),
  "local:h"=>(can("audit"),"audit.export"),
  "local:rfidLog"=>(can("rfid.registration"),"cards.export"),
  _=>return false};
 view&&(can("export")||can(perm))
}
fn table_row_export_data(a:&V)->Result<V>{
 let headers=a["headers"].as_array().ok_or_else(||anyhow::anyhow!("Sütunlar"))?;
 let row=a["row"].as_array().ok_or_else(||anyhow::anyhow!("Sətir"))?;
 ensure!(!headers.is_empty()&&headers.len()<=150&&headers.len()==row.len(),"Sətir formatı");
 ensure!(headers.iter().all(|v|v.as_str().is_some_and(|s|!s.is_empty()&&s.len()<=512&&!matches!(s.to_lowercase().as_str(),"şifrə"|"parol"|"password"|"ilkin kod"))),"Sütun formatı");
 ensure!(row.iter().all(|v|v.as_str().is_some_and(|s|s.len()<=32767)),"Xana formatı");
 Ok(json!([headers,row]))
}
#[test]
fn table_menu_export_permission_and_data()->Result<()>{
 assert!(table_row_export_allowed("local:u",&|k|matches!(k,"units"|"units.export")));
 assert!(!table_row_export_allowed("local:u",&|k|k=="units"));
 assert!(!table_row_export_allowed("local:h",&|k|k=="export"));
 assert!(table_row_export_allowed("archive:Fakturalar",&|k|matches!(k,"report"|"export")));
 assert!(!table_row_export_allowed("archive:Sakinlər",&|k|k=="accounts"));
 assert!(!table_row_export_allowed("unknown",&|_|true));
 let v=table_row_export_data(&json!({"headers":["Kod"],"row":["=1+1"]}))?;
 assert_eq!(v[1][0],"=1+1");
 assert!(table_row_export_data(&json!({"headers":["Kod"],"row":[]})).is_err());
 assert!(table_row_export_data(&json!({"headers":["Şifrə"],"row":["test"]})).is_err());
 Ok(())
}
fn run(dir:&Path,s:&mut Session,a:V)->Result<V>{
 let f=|k:&str|a[k].as_str().unwrap_or("").trim();
 let op=f("op");
 if op=="isolated"{return Ok(json!(std::env::args().nth(1).as_deref()==Some("--isolated-test")))}

 ensure!(a["demo"]!=true && a["registry"]!=false,"Profil dəyişikliyi qadağandır");
 let dir=dir.join("Registry");
 std::fs::create_dir_all(&dir)?;
 let path=dir.join("main.sqlite");
 let new=std::fs::File::create_new(&path).is_ok();
 let mut d=Db::open(&path)?;
 ensure!(one(&d,"pragma user_version")?<=1);
 d.execute_batch(include_str!("schema.sql"))?;
 if new{d.execute("insert or ignore into enrollment values(1,1)",[])?;}
 let empty=one(&d,"select count(*) from users")?==0 && one(&d,"select count(*) from enrollment where permitted=1")?==1;
 if op=="status"{return Ok(json!(empty))}
 if op=="logout"{if !s.name.is_empty(){d.execute("insert into audit(actor,action,detail) values(?,'logout','')",[&s.name])?;}*s=Session::default();session::revoke(&dir)?;return Ok(V::Null)}
 if op=="resume"{
  ensure!(s.name.is_empty(),"Already signed in");
  if session::resume(&dir,&d,s).unwrap_or(false){d.execute("insert into audit(actor,action,detail) values(?,'sessionResume','')",[&s.name])?;return Ok(json!({"name":s.name,"role":s.role}))}
  return Ok(V::Null)
 }
 let name=f("name");let pw=a["pw"].as_str().unwrap_or("");
 if op=="login"{ensure!(s.name.is_empty(),"Əvvəlcə çıxış edin");
 let record=d.query_row("select u.hash,u.role,coalesce(i.active,1) from users u left join staff_info i on i.name=u.name where u.name=?",[name],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,i64>(2)?)));
 let (h,role,active)=match record {
  Ok(row)=>row,
  Err(rusqlite::Error::QueryReturnedNoRows)=>{d.execute("insert into audit(actor,action,detail) values('Naməlum hesab','loginFailed','Hesab və ya şifrə uyğun deyil')",[])?;bail!("Giriş alınmadı")},
  Err(e)=>return Err(e.into())
 };
 let verified=PasswordHash::new(&h).is_ok_and(|hash|Argon2::default().verify_password(pw.as_bytes(),&hash).is_ok());
 if !verified || active!=1 {
  d.execute("insert into audit(actor,action,detail) values(?,'loginFailed',?)",params![name,if active!=1{"Hesab aktiv deyil"}else{"Hesab və ya şifrə uyğun deyil"}])?;
  bail!("Giriş alınmadı")
 }
 let tx=d.transaction()?;
 tx.execute("insert or ignore into staff_info(name,display) values(?1,?1)",[name])?;
 ensure!(tx.execute("update staff_info set last_login=CURRENT_TIMESTAMP where name=? and active=1",[name])?==1,"Giriş alınmadı");
 s.revision=tx.query_row("select revision from staff_info where name=?",[name],|r|r.get(0))?;
 tx.execute("insert into audit(actor,action,detail) values(?,'login','')",[name])?;tx.commit()?;
 let expires=session::issue(&dir,name,&role,s.revision,&h,session::duration(&d,name)?)?;s.name=name.into();s.role=role;s.expires_at=expires;return Ok(json!(s.role))
 }
 if op=="recoveryRequest"{ensure!(s.name.is_empty()&&!empty,"Bərpa yalnız giriş ekranında mümkündür");return invites::recovery(&mut d,&a)}
 if op=="registrationRequest"{ensure!(s.name.is_empty()&&!empty,"Qeydiyyat yalnız giriş ekranında mümkündür");return invites::request(&mut d,&a)}
 if op=="registerInvite"{ensure!(s.name.is_empty()&&!empty,"Qeydiyyat yalnız giriş ekranında mümkündür");return invites::register(&mut d,&a)}
 let init=op=="init" && empty;
 if !s.name.is_empty() && (s.expires_at<=session::now() || s.expires_at>session::now()+session::MAX_DURATION){
  d.execute("insert into audit(actor,action,detail) values(?,'sessionExpired','')",[&s.name])?;session::revoke_for(&dir,&s.name)?;*s=Session::default();bail!("SESSION_EXPIRED")
 }
 ensure!(init || !s.name.is_empty(),"Giriş tələb olunur");
 use access::ACTIONS;
 let admin=s.role=="admin";
 let mut grants=vec![];
 if !init{
 if d.query_row("select count(*) from staff_info where name=? and revision=? and active=1",params![s.name,s.revision],|r|r.get::<_,i64>(0))?!=1 {d.execute("insert into audit(actor,action,detail) values(?,'sessionInvalid','Sessiya etibarsızdır')",[&s.name])?;session::revoke_for(&dir,&s.name)?;*s=Session::default();bail!("Sessiya bağlanıb")}
 ensure!(d.query_row("select role from users where name=?",[&s.name],|r|r.get::<_,String>(0))?==s.role);
 let mut st=d.prepare("select action from rights where name=?")?;
 grants=st.query_map([&s.name],|r|r.get::<_,String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
 }
 let can=|k:&str|admin || (!matches!(k,"audit"|"audit.export") && grants.iter().any(|a|a==k));
 let allowed=match op{
 "rfidRegistrationStatus"|"rfidCaptureStart"|"rfidCapturePoll"|"rfidCaptureStop"|"rfidCaptureStatus"|"rfidCaptureExport"=>admin,
 "query"|"snapshot"|"archiveExport"=>true,"refresh"|"enrollCodes"|"source"|"approveException"=>admin,"pdf"=>can("accounts")&&can("pdf"),"initial"=>can("accounts")&&can("reveal"),
 "init"=>init,"list"|"folder"|"change"|"me"|"profileInfo"|"profileSave"|"sessionTouch"=>true,
 "pay"=>can("pay"),"reverse"=>can("reverse"),
 "user"|"inviteCreate"|"inviteList"|"inviteRevoke"|"registrationRequests"|"registrationReject"|"recoveryList"=>admin,"export"=>can("export")&&can("report"),"tableRowExport"=>table_row_export_allowed(f("table"),&can),
 "backup"|"backupList"|"backupVerify"|"backupIntegrity"|"backupOpenFolder"=>can("backup"),"backupAuto"=>true,"qualityStatus"|"integrationStatus"|"systemDiagnostics"=>admin,"backupPolicy"=>admin,"bill"=>can("invoice")||can("bills.create"),"service"=>can("invoice")||can("rates.create"),"end"=>can("invoice")||can("rates.edit"),
 "import"=>can("units.create")&&can("accounts")&&can("units"),"edit"=>can("edit")&&can("accounts")&&can("units"),
 "auditPage"|"securitySummary"|"staff"|"account"|"password"|"rights"|"sessionPolicy"|"sessionRevoke"|"code"|"restore"|"seal"|"openpack"|"commit"=>admin,
 "reveal"=>can("accounts")&&can("reveal"),_=>false};
 if !allowed{if !s.name.is_empty(){d.execute("insert into audit(actor,action,detail) values(?,'accessDenied','Əməliyyat rədd edildi')",[&s.name])?;}bail!("İcazə yoxdur")}
 match op {
    "rfidCaptureStart" => {
        let path = rfd::FileDialog::new()
            .add_filter("Yerli jurnal", &["tsv", "log", "txt"])
            .pick_file()
            .ok_or_else(|| anyhow::anyhow!("Fayl seçilmədi"))?;
        ensure!(s.expires_at > session::now(), "SESSION_EXPIRED");
        s.capture.start(path)?;
        if a["autoRecord"] == true {
            s.capture.enable_recording();
        }
        return Ok(s.capture.status());
    }
    "rfidCapturePoll" => {
        let result = s.capture.poll_and_record(&mut d, &s.name);
        if result.is_err() {
            s.capture = Default::default();
        }
        return result;
    }
    "rfidCaptureStop" => {
        s.capture = Default::default();
        return Ok(s.capture.status());
    }
    "rfidRegistrationStatus" => return rfid_capture::registration_status(&d,&s.capture),
    "rfidCaptureStatus" => return Ok(s.capture.status()),
    "rfidCaptureExport" => {
        let mut statement = d.prepare("SELECT uid, strftime('%d.%m.%Y %H:%M',first_seen,'+4 hours'), actor FROM rfid_intake ORDER BY first_seen, uid")?;
        let mut report = vec![json!(["UID", "İlk oxunuş (Bakı vaxtı)", "Əməkdaş"])];
        for row in statement.query_map([], |row| {
            Ok([row.get::<_, String>(0)?, row.get(1)?, row.get(2)?])
        })? {
            report.push(json!(row?));
        }
        let filename = format!("RFID-jurnal-{}.xlsx", chrono::Utc::now().format("%Y%m%d-%H%M%S-%f"));
        let destination = dir.join(filename);
        excel(&destination, &json!(report))?;
        return Ok(json!(destination));
    }
    _ => {}
 }
 if op=="recoveryList"{return invites::recoveries(&d)}
 if op=="registrationRequests"{return invites::requests(&d)}
 if op=="registrationReject"{return invites::reject(&mut d,&a,&s.name)}
 if op=="inviteCreate"{return invites::create(&mut d,&a,&s.name)}
 if op=="inviteList"{return invites::list(&d)}
 if op=="inviteRevoke"{return invites::revoke(&mut d,&a,&s.name)}
 if op=="securitySummary"{
  let count=|sql:&str|one(&d,sql);
  return Ok(json!({"active":count("select count(*) from users u left join staff_info i on i.name=u.name where coalesce(i.active,1)=1")?,"deactivated":count("select count(*) from staff_info where active=0")?,"blocked":count("select count(*) from staff_info where active=2")?,"failed24h":count("select count(*) from audit where action='loginFailed' and stamp>=datetime('now','-1 day')")?,"login24h":count("select count(*) from audit where action='login' and stamp>=datetime('now','-1 day')")?,"expiresAt":s.expires_at,"user":s.name}));
 }
 if op=="auditPage"{
 let term=format!("%{}%",f("query"));
 let category=f("category");ensure!(matches!(category,""|"security"|"work"),"Audit kateqoriyası");let event=f("event");ensure!(matches!(event,""|"login"|"loginFailed"|"sessionResume"|"logout"|"sessionExpired"|"sessionInvalid"|"sessionPolicy"|"sessionRevoke"|"password"|"passwordChange"|"account"|"rights"|"user"|"inviteCreate"|"inviteRevoke"|"registrationRequest"|"registrationReject"|"recoveryRequest"|"registration"|"profile"|"accessDenied"),"Hadisə növü");
 let sql="from audit where (actor like ?1 or action like ?1 or detail like ?1) and (?2='' or date(stamp,'+4 hours')>=?2) and (?3='' or date(stamp,'+4 hours')<=?3) and (?4='' or (?4='security' and action in ('init','login','loginFailed','logout','sessionResume','sessionExpired','sessionInvalid','sessionPolicy','sessionRevoke','password','passwordChange','account','rights','user','inviteCreate','inviteRevoke','registrationRequest','registrationReject','recoveryRequest','registration','profile','accessDenied')) or (?4='work' and action not in ('init','login','loginFailed','logout','sessionResume','sessionExpired','sessionInvalid','sessionPolicy','sessionRevoke','password','passwordChange','account','rights','user','inviteCreate','inviteRevoke','registrationRequest','registrationReject','recoveryRequest','registration','profile','accessDenied'))) and (?5='' or action=?5)";
 let n:i64=d.query_row(&format!("select count(*) {sql}"),params![term,f("from"),f("to"),category,event],|r|r.get(0))?;
 let mut st=d.prepare(&format!("select * {sql} order by id desc limit ?6 offset ?7"))?;
 let mut rows=vec![];
 let mut rs=st.query(params![term,f("from"),f("to"),category,event,a["size"].as_u64().unwrap_or(40).min(20000),a["offset"].as_u64().unwrap_or(0)])?;
 while let Some(r)=rs.next()?{rows.push(json!([r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,Option<String>>(2)?,r.get::<_,Option<String>>(3)?,r.get::<_,Option<String>>(4)?]));}
 return Ok(json!({"total":n,"rows":rows}))
 }
 if matches!(op,"profileInfo"|"profileSave"){return access::profile(&mut d,&a,&s.name,admin)}
 if op=="sessionTouch"{return Ok(json!(session::touch(&dir,&d,s)?))}
 if op=="me"{return Ok(if admin{json!(ACTIONS)}else{json!(grants)})}
 if matches!(op,"staff"|"account"|"password"|"rights"|"sessionPolicy"|"sessionRevoke"){ensure!(admin);let result=access::admin(&mut d,&a,&s.name)?;if op=="password"{d.execute("delete from staff_recovery where name=? collate nocase",[name])?;}return Ok(result)}
 if matches!(op,"enrollCodes"|"approveException"){
 ensure!(admin && a["confirm"]==true);
 let p=PathBuf::from(d.query_row("select path from mirror",[],|r|r.get::<_,String>(0))?);
 if op=="enrollCodes"{return Ok(json!(transfer::enroll_codes(&mut d,&p)?))}
 sync::approve(&d,&p,f("code"),&s.name)?;return Ok(json!(true))
 }
 if op=="refresh"||op=="source"{
 let selected=if op=="source"{ensure!(s.role=="admin");Some(rfd::FileDialog::new().add_filter("Excel",&["xlsx"]).pick_file().ok_or(anyhow::anyhow!("İmtina"))?)}else{None};
 if admin && selected.is_none() && one(&d,"select count(*) from approved_access")?==0 && dir.join("comparison.dpapi").is_file(){
 let cfg:V=serde_json::from_slice(&protect(&std::fs::read(dir.join("comparison.dpapi"))?,false)?)?;
 let path=PathBuf::from(d.query_row("select path from mirror",[],|r|r.get::<_,String>(0))?);
 if path.is_file() && cfg["hash"]==snapshot::fingerprint(&path)?{
 sync::approve(&d,&path,cfg["unit"].as_str().unwrap_or_default(),&s.name)?;
 }
 }
 let result=sync::refresh(&mut d,selected,&s.name)?;
 if !result.is_null(){s.cache=None;}
 return Ok(json!(!result.is_null()))
 }
 if op=="pdf"{
 
 let path=bundle::view(&d,&dir,&s.name,a["index"].as_u64().ok_or(anyhow::anyhow!("PDF"))? as usize)?;
 use std::os::windows::process::CommandExt;
 std::process::Command::new(PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("explorer.exe")).arg(path).creation_flags(0x08000000).spawn()?;
 return Ok(V::Null)
 }
 if op=="initial"{
 let i=a["index"].as_u64().ok_or(anyhow::anyhow!("Hesab"))? as usize;
 let v=snapshot::get(&d)?;let account=&v["tables"]["Hesab girişləri"][i];ensure!(account[0]==a["unit"] && !f("unit").is_empty());
 let raw:Vec<u8>=d.query_row("select secret from initial_codes where idx=? and identity=?",params![i,transfer::identity(account)],|r|r.get(0)).map_err(|_|anyhow::anyhow!("İlkin kod təsdiqlənməyib. Orijinal PDF-i açın."))?;
 d.execute("insert into audit(actor,action,detail) values(?,'initial',?)",params![s.name,i])?;
 return Ok(json!(String::from_utf8(protect(&raw,false)?)?))
 }
 if op=="folder"{
 let p=PathBuf::from(f("path")).canonicalize()?;
 ensure!(p.parent()==Some(dir.canonicalize()?.as_path()) && p.is_file());
 std::process::Command::new(PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("explorer.exe")).arg(&dir).spawn()?;return Ok(V::Null)
 }
 if matches!(op,"snapshot"|"query"|"archiveExport"){
 if s.cache.is_none(){let mut raw=snapshot::get(&d)?;if raw["localOnly"]==true{raw=V::Null;}sync::overlay(&d,&mut raw)?;s.cache=Some(archive::prepare(raw)?);}
 let v=s.cache.as_ref().unwrap();
 if op=="archiveExport"{let mut input=a.clone();input["actor"]=json!(&s.name);return archive::export(&d,v,&input,&can,admin,&dir)}
 let mut result=archive::query(v,&a,&can,admin)?;
 if op=="snapshot"&&can("accounts")&&!result.is_null(){
  if can("reveal"){
   result["initial"]=json!(d.prepare("select idx from initial_codes")?.query_map([],|r|r.get::<_,usize>(0))?.collect::<rusqlite::Result<Vec<_>>>()?);
  }
  if can("pdf"){
   result["pdf"]=json!(d.prepare("select idx from documents order by idx")?.query_map([],|r|r.get::<_,usize>(0))?.collect::<rusqlite::Result<Vec<_>>>()?);
  }
 }
 return Ok(result)
 }
 if op=="list"{return Ok(json!({
 "u":if can("units"){rows(&d,if can("accounts"){"select * from units order by block,floor+0,num+0"}else{"select id,code,complex,building,block,floor,num,kind,area,state,'','','','' from units order by block,floor+0,num+0"})?}else{json!([])},
 "b":if can("bills.view")||can("report")||can("invoice"){rows(&d,"select *,total-paid,case when total=paid then 'Ödənilib' when paid=0 then 'Açıq' else 'Qismən' end from ledger order by id desc")?}else{json!([])},
 "p":if can("payments")||can("report"){rows(&d,"select id,payer,unit,amount,day,case when reason is null then 'Aktiv' else 'Ləğv' end,'Mədaxil',method,actor,ref,note,reason from payments order by id desc")?}else{json!([])},
 "x":if can("payments")||can("report"){rows(&d,"select * from parts")?}else{json!([])},
 "t":if can("rates.view")||can("report")||can("invoice"){rows(&d,"select * from services")?}else{json!([])},
 "h":json!([])
 }))}
 if op=="tableRowExport"{
  let v=table_row_export_data(&a)?;
  let p=dir.join(format!("Setir-{}.xlsx",Local::now().format("%s-%f")));
  excel(&p,&v)?;
  d.execute("insert into audit(actor,action,detail) values(?,'export',?)",params![&s.name,format!("Cədvəl sətri · {}",f("table"))])?;
  return Ok(json!(p))
 }
 if op=="export"{ensure!(day(f("from"))?<=day(f("to"))?);d.execute("insert into audit(actor,action,detail) values(?,'export','Excel')",[&s.name])?;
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
 let mut v=json!({"1 Mədaxil":v,"2 Dövrün fakturaları":bills,"3 Cari açıq borc":debt,"4 Yekun":summary});
 format_report_dates(&mut v);
 let p=dir.join(format!("Hesabat-{}.xlsx",Local::now().format("%s-%f")));excel(&p,&v)?;ensure!(read(&p)?.as_array().unwrap().len()==v["1 Mədaxil"].as_array().unwrap().len());return Ok(json!(p))
 }
 if op=="change"{
 ensure!(pw.chars().count()>=10);
 let h:String=d.query_row("select hash from users where name=?",[&s.name],|r|r.get(0))?;
 ensure!(Argon2::default().verify_password(a["old"].as_str().unwrap_or("").as_bytes(),&PasswordHash::new(&h).map_err(|_|anyhow::anyhow!("Hesab"))?).is_ok(),"Şifrə yanlışdır");
 let hash=Argon2::default().hash_password(pw.as_bytes()).map_err(|_|anyhow::anyhow!("Şifrə"))?.to_string();
 let tx=d.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
 tx.execute("update users set hash=? where name=?",params![hash,s.name])?;
 tx.execute("update staff_info set revision=revision+1 where name=?",[&s.name])?;
 tx.execute("insert into audit(actor,action,detail) values(?,'passwordChange','')",[&s.name])?;
 tx.commit()?;session::revoke_for(&dir,&s.name)?;*s=Session::default();return Ok(V::Null)
 }
 
 if op=="seal"{d.execute("insert into audit(actor,action,detail) values(?,'seal','gsdata')",[&s.name])?;
 let mut v=snapshot::get(&d)?;
 if v.is_null(){v=json!({"version":2,"tables":{"Hesab girişləri":[]},"docs":[],"stats":{},"time":Local::now().to_rfc3339(),"localOnly":true,"origin":"GSL1"});}else{sync::overlay(&d,&mut v)?;v.as_object_mut().unwrap().remove("sync");}
 v["origin"]=json!("GSL1");v["operations"]=transfer::capture(&d)?;
 v["units"]=rows(&d,"select * from units order by id")?;
 let p=dir.join(format!("Yerli-{}.gsdata",Local::now().format("%s-%f")));
 bundle::save(&d,&v,&p,pw)?;return Ok(json!(p))
 }
 if op=="openpack"{
 s.pending=None;ensure!(one(&d,"select count(*) from units")?==0&&one(&d,"select count(*) from users")?==1&&one(&d,"select count(*) from audit where action not in ('init','login','loginFailed','logout','sessionResume','sessionExpired','sessionInvalid')")?==0,"Yalnız boş iş bazasına köçürülə bilər");
 let path=rfd::FileDialog::new().add_filter("Yerli uçot",&["gsdata"]).pick_file().ok_or(anyhow::anyhow!("İmtina"))?;
 let v=bundle::open(&path,pw,None)?;
 let result=local_preview(&v)?;s.pending=Some((v,path,true));return Ok(result)
 }
 if op=="commit"{ensure!(a["confirm"]==true);let (v,path,encrypted)=s.pending.take().ok_or(anyhow::anyhow!("Ön baxış"))?;local_preview(&v)?;backup(&d,&dir)?;snapshot::write(&mut d,&v,&s.name,&path,if encrypted{Some(pw)}else{None})?;if encrypted&&v.get("operations").is_some(){*s=Session::default();session::revoke(&dir)?;return Ok(json!("SWITCH"))}return Ok(json!("OK"))}
 if op=="qualityStatus"{return operations_center::quality(&d)}
 if op=="integrationStatus"{return operations_center::integration(&d,&s.capture)}
 if op=="systemDiagnostics"{return operations_center::system(&d,&dir)}
 if op=="backupList"{return storage_center::list(&d,&dir)}
 if op=="backupVerify"{return storage_center::verify(&d,&dir,f("name"))}
 if op=="backupIntegrity"{validate(&d)?;return Ok(json!(true))}
 if op=="backupOpenFolder"{std::process::Command::new(PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("explorer.exe")).arg(&dir).spawn()?;return Ok(V::Null)}
 if op=="backupPolicy"{storage_center::policy(&d,a["hours"].as_i64().unwrap_or(-1))?;d.execute("insert into audit(actor,action,detail) values(?,'backupPolicy','SQLite')",[&s.name])?;return Ok(V::Null)}
 if op=="backupAuto"{return Ok(json!(storage_center::auto(&d,&dir)?))}
 if op=="backup"{d.execute("insert into audit(actor,action,detail) values(?,'backup','SQLite')",[&s.name])?;let p=backup(&d,&dir)?;storage_center::mark_success(&d)?;return Ok(json!(p))}

 if op=="restore"{ensure!(a["confirm"]==true,"Bərpanı təsdiqləyin");
 let file=PathBuf::from(f("path"));
 ensure!(file.canonicalize()?.parent()==Some(dir.canonicalize()?.as_path()) && file.file_name().unwrap().to_string_lossy().starts_with("Arxiv-"));
 let src=Db::open_with_flags(&file,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
 storage_center::compatible(&src,&d)?;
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
 for t in ["initial_codes","approved_access","documents","mirror","cards","snapshot","codes","parts","payments","bills","services","units"]{tx.execute(&format!("delete from {t}"),[])?;}
 for t in ["units","services","bills","payments","parts","codes","snapshot","cards","mirror","documents","approved_access","initial_codes"]{tx.execute(&format!("insert into {t} select * from old.{t}"),[])?;}
 s.cache=None;validate(&tx)?;detail=f("path").into()
 }
 "init"|"user"=>{
 ensure!(!name.is_empty() && pw.chars().count()>=10 && (op!="init" || (init && one(&tx,"select count(*) from users")?==0)),"Ad və ən azı 10 simvolluq şifrə");
 let hash=Argon2::default().hash_password(pw.as_bytes()).map_err(|_|anyhow::anyhow!("Şifrə"))?.to_string();
 tx.execute("insert into users values(?,?,?)",params![name,hash,if init{"admin"}else{f("role")}])?;
 detail=name.into();
 tx.execute("insert into staff_info(name,display,created) values(?1,?1,CURRENT_TIMESTAMP)",[name])?;
 if !init {
  let first=f("first").trim();let last=f("last").trim();let title=f("jobTitle").trim();
  ensure!(first.chars().count()<=100&&last.chars().count()<=100&&title.chars().count()<=160&&![first,last,title].iter().any(|v|v.chars().any(char::is_control)),"Profil məlumatı");
  tx.execute("insert into staff_profile(name,first_name,last_name,job_title) values(?,?,?,?)",params![name,first,last,title])?;
  if let Some(list)=a.get("rights"){let values:Vec<String>=serde_json::from_value(list.clone())?;ensure!(f("role")!="admin"||values.is_empty(),"Administrator icazələri avtomatikdir");for k in values{ensure!(ACTIONS.contains(&k.as_str()),"İcazə");tx.execute("insert into rights values(?,?)",params![name,k])?;}}
 }
 if init{ensure!(tx.execute("update enrollment set permitted=0 where id=1 and permitted=1",[])?==1,"İlk giriş bağlanıb");}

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
async fn api(app:tauri::AppHandle,state:tauri::State<'_,std::sync::Arc<Mutex<Session>>>,a:V)->Result<V,String>{
 let path=app.path().app_local_data_dir().map_err(|e|e.to_string())?;
 #[cfg(feature="postgres")]
 {
  // The PostgreSQL executable never dispatches an IPC command to the legacy SQLite runtime.
  let _=state;
  let session=app.state::<std::sync::Arc<Mutex<desktop::PgDesktop>>>().inner().clone();
  let root=path.join("Registry");
  return tauri::async_runtime::spawn_blocking(move||session.lock().map_err(|_|"Sessiya".to_string())?.run(&root,a).map_err(desktop::public_error)).await.map_err(|e|e.to_string())?;
 }
 #[cfg(not(feature="postgres"))]
 {
  if std::env::args().nth(1).as_deref()==Some("--postgres-local"){return Err("Bu yığım PostgreSQL üçün hazırlanmayıb".into())}
  let mut path=path;if std::env::args().nth(1).as_deref()==Some("--isolated-test"){path=qa_path(&path);}
  let cloned=state.inner().clone();
  tauri::async_runtime::spawn_blocking(move||run(&path,&mut *cloned.lock().map_err(|_|"Sessiya")?,a).map_err(|e|e.to_string())).await.map_err(|e|e.to_string())?
 }
}
#[tauri::command]
fn appearance(window:tauri::WebviewWindow,glass:bool,dark:bool)->bool{
 use tauri::window::{Effect,EffectsBuilder,Color};
 if glass{window.set_effects(EffectsBuilder::new().effect(Effect::Acrylic).color(if dark{Color(18,32,47,175)}else{Color(218,236,245,172)}).build()).is_ok()}
 else{window.set_effects(None).is_ok()}
}
fn local_preview(v:&V)->Result<V>{
 ensure!(v["origin"]=="GSL1" && v["tables"].as_object().is_some_and(|t|t.keys().all(|k|archive::allowed(k,&|_|true))) && v["operations"].is_object(),"Yalnız yeni iş bazası qəbul edilir");
  let mut counts=json!({"PDF":v["docs"].as_array().map(Vec::len),"Mənzil":v["units"].as_array().ok_or(anyhow::anyhow!("Paket"))?.len()});
 for (t,title) in [("users","Əməkdaş"),("bills","Faktura"),("payments","Ödəniş"),("audit","Audit"),("services","Xidmət")]{counts[title]=json!(v["operations"][t].as_array().ok_or(anyhow::anyhow!("Paket"))?.len());}
 Ok(json!({"counts":counts,"time":v["time"]}))
}
fn qa_path(base:&Path)->PathBuf{
 if let Ok(run)=std::env::var("GS_QA_RUN"){
 if run.len()==16&&run.bytes().all(|b|b.is_ascii_digit()){return std::env::temp_dir().join(format!("Gencler-QA-{run}"))}
 }
 base.join("Isolated-QA")
}
fn main(){
 if std::env::args().nth(1).as_deref()==Some("--postgres-check"){
  #[cfg(feature="postgres")]
  {
    let root=PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("az.gencler.local").join("Registry");
    let expected=match std::env::args().nth(2){None=>None,Some(port)=>match port.parse::<u16>(){Ok(p) if p>0=>Some(p),_=>std::process::exit(4)}};
    std::process::exit(if local_config::verify_port(&root,expected).is_ok(){0}else{2});
  }
  #[cfg(not(feature="postgres"))]
  std::process::exit(3);
 }
 let isolated=std::env::args().nth(1).as_deref()==Some("--isolated-test");
 let dir=PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("az.gencler.local");
 let pg_preview=cfg!(feature="postgres");
 let dir=if isolated{qa_path(&dir)}else if pg_preview{dir.join("Postgres-Preview")}else{dir};let _lock=match access::lock(&dir){Ok(f)=>f,Err(_)=>return};
 let builder=tauri::Builder::default();
 #[cfg(feature="postgres")] let builder=builder.manage(std::sync::Arc::new(Mutex::new(desktop::PgDesktop::default())));
 builder.setup(move|app|{
 {let w=app.get_webview_window("main").unwrap();if isolated{w.set_title("Gənclər şəhəri • SINAQ")?;}if pg_preview{w.set_title("Rahat İdarə · PostgreSQL sınaq")?;}std::fs::write(dir.join("window.info"),format!("{} {}",std::process::id(),w.hwnd()?.0 as isize))?;}
 Ok(())}).manage(std::sync::Arc::new(Mutex::new(Session::default()))).invoke_handler(tauri::generate_handler![api,appearance,product_info::product_metadata,product_info::open_product_link]).run(tauri::generate_context!()).expect("Gənclər şəhəri");}

include!("tests.rs");
#[cfg(test)] mod compat_tests;
