#[cfg(test)]
mod tests{
use super::*;
#[test]
fn full_cycle()->Result<()>{
 let dir=std::env::temp_dir().join(format!("gencler-test-{}",Local::now().format("%s-%f")));
 let mut s=Session::default();
 macro_rules! act{($($x:tt)*)=>{run(&dir,&mut s,json!({$($x)*}))}}
 let pw=format!("{:016x}{:016x}",rand_core::RngCore::next_u64(&mut rand_core::OsRng),rand_core::RngCore::next_u64(&mut rand_core::OsRng));
 act!("op":"init","name":"A","pw":pw)?;
 assert!(act!("op":"login","name":"A","pw":"bad").is_err());
 assert!(act!("op":"login","name":"unknown-test","pw":"bad").is_err());
 act!("op":"login","name":"A","pw":pw)?;
 assert!(act!("op":"login","name":"A","pw":pw).is_err());
 assert!(act!("op":"init","name":"B","pw":pw,"registry":false).is_err());
 assert!(act!("op":"account","name":"A","active":false,"role":"admin").is_err());
 for role in ["operator","reviewer"]{act!("op":"user","name":role,"role":role,"pw":pw)?;}
 assert_eq!(act!("op":"staff")?.as_array().unwrap().len(),3);
 let security=act!("op":"securitySummary")?;assert_eq!(security["active"],3);assert_eq!(security["failed24h"],2);
 let events=act!("op":"auditPage","category":"security","query":"loginFailed")?;assert_eq!(events["total"],2);assert_eq!(act!("op":"auditPage","category":"security","event":"loginFailed")?["total"],2);assert!(!events.to_string().contains("unknown-test"));
 assert_eq!(act!("op":"auditPage","category":"work","query":"loginFailed")?["total"],0);
 act!("op":"account","name":"reviewer","status":2,"role":"reviewer","jobTitle":"Auditor")?;
 let mut blocked=Session::default();assert!(run(&dir,&mut blocked,json!({"op":"login","name":"reviewer","pw":pw})).is_err());
 act!("op":"profileSave","first":"Test","last":"Administrator","title":"IT","avatar":"")?;
 assert_eq!(act!("op":"profileInfo")?["first"],"Test");
 assert!(act!("op":"profileSave","name":"reviewer","first":"X","last":"Y","title":"No","avatar":"").is_err());
 assert!(act!("op":"profileSave","first":"X","last":"Y","title":"No","avatar":"data:image/svg+xml;base64,AAAA").is_err());
 act!("op":"account","name":"reviewer","active":false,"role":"reviewer")?;
 let mut session=Session::default();
 assert!(run(&dir,&mut session,json!({"op":"login","name":"reviewer","pw":pw})).is_err());
 act!("op":"account","name":"reviewer","active":true,"role":"reviewer")?;
 act!("op":"password","name":"reviewer","pw":pw)?;
 act!("op":"sessionPolicy","name":"reviewer","hours":72)?;
 assert!(act!("op":"sessionPolicy","name":"reviewer","hours":999).is_err());
 let mut remembered=Session::default();run(&dir,&mut remembered,json!({"op":"login","name":"reviewer","pw":pw}))?;
 assert!(remembered.expires_at>session::now()+72*3600-10);
 assert!(run(&dir,&mut remembered,json!({"op":"sessionPolicy","name":"reviewer","hours":168})).is_err());
 act!("op":"sessionRevoke","name":"reviewer","confirm":true)?;
 assert!(run(&dir,&mut remembered,json!({"op":"me"})).is_err());
 assert!(run(&dir,&mut Session::default(),json!({"op":"resume"}))?.is_null());
 assert_eq!(act!("op":"list")?["u"],json!([]));
 let row=json!(["AA","3001","TEST","","C","1","1","","","","","","",""]);
 let path=dir.join("example.xlsx");excel(&path,&json!([vec!["column";14],row]))?;
 let mut r=read(&path)?;r.as_array_mut().unwrap().remove(0);assert_eq!(r[0],row);
 assert!(act!("op":"import","rows":[row,row]).is_err());
 act!("op":"import","rows":r)?;
 let code=format!("{:016x}{:016x}",rand_core::RngCore::next_u64(&mut rand_core::OsRng),rand_core::RngCore::next_u64(&mut rand_core::OsRng));
 act!("op":"code","unit":"AA","code":code)?;
 assert_eq!(act!("op":"reveal","unit":"AA")?,code);
 assert!(!act!("op":"list")?.to_string().contains(&code));
 act!("op":"service","unit":"AA","title":"test","amount":2500,"start":"2026-01")?;
 for period in ["2026-01","2026-01","2026-02"]{act!("op":"bill","period":period,"issued":"2026-01-01","due":"2026-02-10")?;}
 assert_eq!(act!("op":"list")?["b"].as_array().unwrap().len(),2);
 macro_rules! pay{($amt:expr,$ref:expr)=>{act!("op":"pay","unit":"AA","day":"2026-02-02","amount":$amt,"payer":"Demo","method":"Bank","ref":$ref)}}
 assert!(act!("op":"rights","name":"A","rights":[]).is_err());
 act!("op":"rights","name":"operator","rights":["pay","report","payments","units","audit","audit.export"])?;
 act!("op":"logout")?;act!("op":"login","name":"reviewer","pw":pw)?;
 act!("op":"profileSave","first":"Test","last":"Reviewer","title":"Administrator","avatar":"")?;
 let profile=act!("op":"profileInfo")?;assert_eq!(profile["role"],"reviewer");assert_eq!(profile["title"],"Auditor");
 assert_eq!(act!("op":"me")?,json!([]));
 assert_eq!(act!("op":"list")?["u"],json!([]));
 for action in ["pdf","v5","backup","source","export","user","rights","bill","reverse","seal","preview","refresh","restore","edit","securitySummary","backupList","backupVerify","backupPolicy","backupIntegrity","backupOpenFolder","qualityStatus","integrationStatus","systemDiagnostics"]{ensure!(act!("op":action).unwrap_err().to_string()=="İcazə yoxdur")}
 assert!(act!("op":"reveal","unit":"AA").is_err());assert!(pay!(1,"x").is_err());assert!(act!("op":"backup").is_err());
 act!("op":"logout")?;act!("op":"login","name":"operator","pw":pw)?;
 for category in ["","security","work"]{assert!(act!("op":"auditPage","category":category).is_err());} assert!(act!("op":"securitySummary").is_err());assert!(act!("op":"tableRowExport","table":"local:h").is_err());
 pay!(1101,"x")?;assert_eq!(act!("op":"list")?["b"][1][8],1399);
 assert!(pay!(1,"x").is_err());assert!(pay!(3900,"y").is_err());
 pay!(3899,"y")?;let v=act!("op":"list")?;assert_eq!(v["b"][0][8],0);assert_eq!(v["x"].as_array().unwrap().len(),3);
 assert!(act!("op":"reverse","id":"2","reason":"test").is_err());
 s=Session::default();act!("op":"login","name":"A","pw":pw)?;
 assert_eq!(act!("op":"list")?["p"],v["p"]);
 act!("op":"rights","name":"operator","rights":[])?;
 let mut emp=Session::default();run(&dir,&mut emp,json!({"op":"login","name":"operator","pw":pw}))?;
 ensure!(run(&dir,&mut emp,json!({"op":"pay"})).is_err());
 let p=act!("op":"export","from":"2026-02-01","to":"2026-02-28")?;
 let exported=read(Path::new(p.as_str().unwrap()))?;
 assert_eq!(exported.as_array().unwrap().len(),3);
 assert_eq!(exported[1][6].as_str().unwrap().parse::<f64>()?+exported[2][6].as_str().unwrap().parse::<f64>()?,50.);
 let list=act!("op":"auditPage","query":"login","size":1)?;
 assert_eq!(list["rows"].as_array().unwrap().len(),1);
 assert_eq!(act!("op":"auditPage","from":"2999-12-31")?["total"],0);
 assert_eq!(act!("op":"backupList")?["hours"],0);
 assert_eq!(act!("op":"backupAuto")?,false);
 assert!(act!("op":"backupPolicy","hours":2).is_err());
 act!("op":"backupPolicy","hours":24)?;
 assert_eq!(act!("op":"backupAuto")?,true);
 assert_eq!(act!("op":"backupAuto")?,false);
 assert_eq!(act!("op":"backupList")?["hours"],24);
 assert_eq!(act!("op":"backupIntegrity")?,true);
 let q=act!("op":"qualityStatus")?;
 assert_eq!(q["integrity"],true);assert_eq!(q["units"],1);assert_eq!(q["balance"],0);
 assert_eq!(q["checks"].as_array().unwrap().len(),8);
 let incomplete=q["checks"].as_array().unwrap().iter().find(|c|c["key"]=="card_incomplete").unwrap();assert_eq!(incomplete["count"],1);assert_eq!(incomplete["sample"],json!(["AA"]));
 let integration=act!("op":"integrationStatus")?;
 assert_eq!(integration["source"]["state"],"unconfigured");assert_eq!(integration["hardwareVerified"],false);
 let diag=act!("op":"systemDiagnostics")?;
 assert_eq!(diag["integrity"],true);assert_eq!(diag["version"],env!("CARGO_PKG_VERSION"));
 assert!(diag.get("user").is_none()&&diag.get("path").is_none());
 let bak=act!("op":"backup")?;
 let filename=Path::new(bak.as_str().unwrap()).file_name().unwrap().to_str().unwrap();
 assert_eq!(act!("op":"backupVerify","name":filename)?["valid"],true);
 assert!(act!("op":"backupVerify","name":"../main.sqlite").is_err());
 assert!(act!("op":"backupList")?["files"].as_array().unwrap().len()>=2);
 act!("op":"backupPolicy","hours":0)?;
 act!("op":"reverse","id":"2","reason":"test")?;
 assert_eq!(act!("op":"list")?["b"][0][8],2500);
 assert!(act!("op":"reverse","id":"2","reason":"test").is_err());
 {
 use sha2::{Digest,Sha256};
 act!("op":"rights","name":"operator","rights":["payments"])?;
 let src=Db::open(dir.join("Registry/main.sqlite"))?;
 let pdf=b"%PDF-1.4\n% synthetic test\n%%EOF";
 src.execute("insert into documents values(0,?)",[protect(pdf,true)?])?;
 let manifest=json!({"version":2,"tables":{"Hesab girişləri":[["AA"]]},"stats":{},"docs":[["sample.pdf",crate::hex_lower(&Sha256::digest(pdf))]],"units":rows(&src,"select * from units")?,"operations":transfer::capture(&src)?});
 let path=dir.join("sample.gsdata");
 bundle::save(&src,&manifest,&path,&pw)?;
 assert!(bundle::open(&path,"incorrect-password",None).is_err());
 let mut dst=Db::open_in_memory()?;dst.execute_batch(include_str!("schema.sql"))?;
 dst.execute_batch("insert into users values('new','unused','admin')")?;
 snapshot::write(&mut dst,&manifest,"new",&path,Some(&pw))?;
 assert_eq!(one(&dst,"select count(*) from rights where action='payments'")?,1);
 assert_eq!(one(&dst,"select count(*) from payments where reason is not null")?,1);
 assert_eq!(one(&dst,"select sum(total-paid) from ledger")?,3899);
 assert!(one(&dst,"select count(*) from audit")?>one(&src,"select count(*) from audit")?);
 let enc:Vec<u8>=dst.query_row("select body from documents where idx=0",[],|r|r.get(0))?;
 assert_eq!(protect(&enc,false)?,pdf);
 ensure!(snapshot::get(&dst)?.get("operations").is_none());
 }
 // A pre-1.3.0 backup must restore accounting rows without replacing live profiles.
 Db::open(bak.as_str().unwrap())?.execute_batch("drop table staff_session_policy;drop table staff_profile;drop table backup_policy")?;
 act!("op":"restore","confirm":true,"path":bak)?;
 assert_eq!(act!("op":"profileInfo")?["first"],"Test");
 assert_eq!(act!("op":"list")?["b"],v["b"]);
 std::fs::write(bak.as_str().unwrap(),b"bad")?;
 assert!(act!("op":"restore","confirm":true,"path":bak).is_err());
 assert!(act!("op":"backupVerify","name":filename).is_err());
 let replacement=format!("replacement-{pw}");act!("op":"change","old":pw,"pw":replacement)?;assert!(act!("op":"me").is_err());
 assert!(run(&dir,&mut Session::default(),json!({"op":"resume"}))?.is_null());
 act!("op":"login","name":"A","pw":replacement)?;assert_eq!(act!("op":"auditPage","category":"security","query":"passwordChange")?["total"],1);
 Ok(())
}
}
