use super::*;
use std::collections::BTreeMap as Map;
fn str_at(r:&V,i:usize)->&str{r[i].as_str().unwrap_or_default()}
pub fn prepare(mut v:V)->Result<V>{
 if v.is_null(){return Ok(v)}
 if let Some(m)=v.as_object_mut(){m.remove("docs");m.remove("units");m.remove("operations");}
 if v["tables"]["Fakturalar"].is_array(){
 let t=&mut v["tables"];
 let mut links=Map::<String,std::collections::BTreeSet<String>>::new();
 for row in t["Əlaqələr"].as_array().into_iter().flatten(){
 if !str_at(row,0).is_empty()&&!str_at(row,8).is_empty(){links.entry(str_at(row,8).to_owned()).or_default().insert(str_at(row,0).to_owned());}
 }
 let mut amounts=Map::<String,[i64;4]>::new();
 let mut services=Map::<String,[i64;3]>::new();
 let mut linked=0;let mut conflict=0;
 for row in t["Fakturalar"].as_array_mut().unwrap(){
 if let Some(ids)=links.get(str_at(row,1)){
 if ids.len()==1 && row[0]==""{row[0]=json!(ids.first().unwrap());linked+=1}
 else if ids.len()!=1||!ids.contains(str_at(row,0)){conflict+=1}
 }
 let a=amounts.entry(str_at(row,0).into()).or_default();
 let s=services.entry(str_at(row,4).into()).or_default();
 for j in 0..3{let q=snapshot::cents(str_at(row,11+j))?;a[j]+=q;if j==0{s[1]+=q}if j==2{s[2]+=q}}
 a[3]+=1;s[0]+=1
 }
 let money=|a:i64|format!("{:.2}",a as f64/100.);
 t["Xidmətlər"]=json!(services.into_iter().map(|(k,a)|json!([k,a[0],money(a[1]),money(a[2])])).collect::<Vec<_>>());
 let mut matches=vec![];let mut exact=0;
 for x in t["Borclar"].as_array().into_iter().flatten(){
 let a=amounts.get(str_at(x,0)).copied().unwrap_or_default();
 let diff=snapshot::cents(str_at(x,13))?-a[2];
 let ok=diff==0&&!str_at(x,0).is_empty();
 if ok{exact+=1}
 matches.push(json!([x[0],x[13],money(a[2]),money(diff),if ok{"Uyğundur"}else{"Yoxlayın"},a[3],x[15]]));
 }
 t["Tutuşdurma"]=json!(matches);
 let mut unresolved=0;let mut gross=0;
 for x in t["Mədaxil"].as_array().into_iter().flatten(){if x[0]==""{unresolved+=1;gross+=snapshot::cents(str_at(x,3))?;}}
 v["match"]=json!({"linked":linked,"conflict":conflict,"exact":exact,"invoices":amounts.get("").copied().unwrap_or_default(),"payments":unresolved,"gross":gross});
 }
 Ok(v)
}
pub fn allowed(k:&str,c:&impl Fn(&str)->bool)->bool{
 match k{
 "Borclar"|"Tutuşdurma"=>c("debt.view")||c("report"),"Fakturalar"=>c("bills.view")||c("report"),"Xidmətlər"=>c("rates.view")||c("report"),"Mədaxil"|"Əlaqələr"|"Bölgü"=>c("payments")||c("report"),"Hesabat"=>c("report"),
 "Sakin hesabları"|"Hesab girişləri"|"Sakinlər"=>c("accounts"),
 "Mənzillər"|"Əmlaklar"=>c("accounts")&&c("units"),
 "Mərtəbələr"=>c("units"),"RFID kartları"|"Əməliyyat jurnalı"|"Admin kartları"=>c("cards"),"Əlavə RFID kartları"=>c("rfid.registration"),
 "Cihazlar"|"Giriş qrupları"|"Sistem strukturu"=>c("infrastructure"),_=>false
 }
}
// Use the same case-insensitive Azerbaijani search across every archived page.
fn search_key(value: &str) -> String {
    value.chars().flat_map(|ch| match ch {
        'I' | '\u{0130}' | '\u{0131}' => 'i'.to_lowercase(),
        _ => ch.to_lowercase(),
    }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}
fn search_field(value: &V, term: &str) -> bool {
    match value {
        V::String(s) => search_key(s).contains(term),
        V::Number(n) => n.to_string().contains(term),
        _ => false,
    }
}
 // Use the same operation date for filtering and choosing the archive month.
fn archive_day(row:&V)->Option<NaiveDate>{
    let value=str_at(row,15).trim().get(..10)?;
    NaiveDate::parse_from_str(value,"%d.%m.%Y").or_else(|_|NaiveDate::parse_from_str(value,"%Y-%m-%d")).ok()
}
fn latest_archive_day(v:&V,can:&impl Fn(&str)->bool)->Option<NaiveDate>{
    ["Fakturalar","Mədaxil"].into_iter().filter(|k|allowed(k,can))
        .flat_map(|k|v["tables"][k].as_array().into_iter().flatten())
        .filter_map(archive_day).max()
}
pub fn query(v:&V,a:&V,can:&impl Fn(&str)->bool,admin:bool)->Result<V>{
 if v.is_null(){return Ok(V::Null)}
 let f=|k:&str|a[k].as_str().unwrap_or_default();
 if f("op")=="snapshot"{
 let mut m=json!({"time":v["time"],"counts":{},"archiveLatestDay":latest_archive_day(v,can).map(|d|d.format("%Y-%m-%d").to_string())});
 for (k,r) in v["tables"].as_object().unwrap(){if allowed(k,can){m["counts"][k]=json!(r.as_array().unwrap().len())}}
 if can("cards"){m["sync"]=v["sync"].clone();if !admin&&m["sync"].is_object(){m["sync"]["path"]=V::Null;}}
 if admin{m["sync"]=v["sync"].clone();m["hashes"]=v["hashes"].clone()}

 if can("report")&&v["match"].is_object(){m["stats"]=v["stats"].clone();m["match"]=v["match"].clone();}
 return Ok(m)
 }
 let kind=f("kind");ensure!(allowed(kind,can),"İcazə yoxdur");
 let period = if matches!(kind, "Mədaxil" | "Fakturalar")
     && (!f("from").is_empty() || !f("to").is_empty())
 {
     let bound = |key| -> Result<Option<NaiveDate>> {
         let value = f(key);
         if value.is_empty() {
             return Ok(None);
         }
         Ok(Some(NaiveDate::parse_from_str(day(value)?, "%Y-%m-%d")?))
     };
     let (from, to) = (bound("from")?, bound("to")?);
     ensure!(
         !matches!((from, to), (Some(from), Some(to)) if from > to),
         "Tarix aralığını yoxlayın"
     );
     Some((from, to))
 } else {
     None
 };
 let rows=v["tables"][kind].as_array().ok_or(anyhow::anyhow!("Bölmə yoxdur"))?;
 let search=search_key(f("query"));
 let mut result=vec![];let mut count=0;let mut sums=Map::<String,i64>::new();
 let offset=a["offset"].as_u64().unwrap_or(0) as usize;
 let size=a["size"].as_u64().unwrap_or(40).min(20000) as usize;
 let mut codes=Map::new();for x in v["tables"]["Əmlaklar"].as_array().into_iter().flatten(){codes.insert(str_at(x,0),(str_at(x,2),str_at(x,4)));}
 let linked=!matches!(kind,"Admin kartları"|"Cihazlar"|"Giriş qrupları"|"Sistem strukturu"|"Mərtəbələr"|"Hesabat"|"Xidmətlər");
 for (i,x) in rows.iter().enumerate(){
 let id=if linked{str_at(x,0)}else{""};let (code,block)=codes.get(id).copied().unwrap_or_default();
 if (!f("unit").is_empty()&&id!=f("unit")) || (a["missing"]==true&&!id.is_empty()) || (!f("tx").is_empty()&&str_at(x,1)!=f("tx")) || (!f("block").is_empty()&&block!=f("block")){continue}
 if !search.is_empty() && !search_key(code).contains(&search) && !x.as_array().unwrap().iter().any(|value|search_field(value,&search)){continue}
 if matches!(kind,"Mədaxil"|"Fakturalar"){
 if let Some((from, to)) = period {
     let Some(date) = archive_day(x) else { continue; };
     if from.is_some_and(|start| date < start) || to.is_some_and(|end| date > end) {
         continue;
     }
 }
 if kind=="Mədaxil"{
 let amount=snapshot::cents(str_at(x,3))?;
 *sums.entry(format!("{} • {}",str_at(x,4),str_at(x,5))).or_default()+=amount;
 if x[4]=="Alış"&&x[5]=="Tamamlandı"{*sums.entry(format!("Metod • {}",str_at(x,9))).or_default()+=amount}
 }else{for(k,j)in [("Hesablanıb",11),("Ödənib",12),("Qalıq",13)]{*sums.entry(k.into()).or_default()+=snapshot::cents(str_at(x,j))?;}}
 }
 if count>=offset && result.len()<size{result.push(json!([i,code,x]))}
 count+=1;
 }
 Ok(json!({"total":count,"rows":result,"sums":sums}))
}
#[cfg(test)]
pub fn export(d:&Db,v:&V,a:&V,can:&impl Fn(&str)->bool,admin:bool,dir:&Path)->Result<V>{
 let mut req=a.clone();let kind=req["kind"].as_str().unwrap_or("").to_owned();
 let perm=match kind.as_str(){"Fakturalar"=>"bills.export","Borclar"|"Tutuşdurma"=>"debt.export","Mədaxil"=>"payments.export","Xidmətlər"=>"rates.export","Mənzillər"|"Əmlaklar"|"Mərtəbələr"=>"units.export","Sakinlər"|"Sakin hesabları"|"Hesab girişləri"=>"accounts.export","RFID kartları"|"Əlavə RFID kartları"|"Admin kartları"|"Əməliyyat jurnalı"=>"cards.export","Cihazlar"|"Giriş qrupları"|"Sistem strukturu"=>"infrastructure.export",_=>"export"};
 ensure!((can(perm)||can("report")&&can("export")&&matches!(kind.as_str(),"Fakturalar"|"Borclar"|"Tutuşdurma"|"Mədaxil"|"Xidmətlər"))&&allowed(&kind,can),"İcazə yoxdur");
 req["offset"]=json!(0);req["size"]=json!(20000);
 let data=query(v,&req,can,admin)?;
 let mut out=vec![a["headers"].clone()];ensure!(out[0].is_array());
 for row in data["rows"].as_array().unwrap(){let mut x=row[2].as_array().unwrap().clone();
 if out[0].as_array().unwrap().len()==x.len()+1{x.insert(1,row[1].clone());}
 out.push(json!(x))}
 let p=dir.join(format!("Portal-{}.xlsx",Local::now().format("%s-%f")));
 let mut report=json!(out);
 format_report_dates(&mut report);
 excel(&p,&report)?;ensure!(read(&p)?.as_array().unwrap().len()==out.len());
 d.execute("insert into audit(actor,action,detail) values(?,'export',?)",params![a["actor"].as_str(),kind])?;
 Ok(json!(p))
}

#[cfg(test)]
mod report_tests {
    use super::*;

    #[test]
    fn archive_search_is_case_insensitive_and_runs_before_pagination() -> Result<()> {
        let snapshot=json!({"tables":{"M\u{0259}rt\u{0259}b\u{0259}l\u{0259}r":[["A",1,"Synthetic"],["B",2,"ILQAR"],["C",3,"\u{0130}lqar"]]}});
        let request=json!({"kind":"M\u{0259}rt\u{0259}b\u{0259}l\u{0259}r","query":"ilqar","offset":1,"size":1});
        let found=query(&snapshot,&request,&|_|true,true)?;
        assert_eq!(found["total"],2);
        assert_eq!(found["rows"][0][2][0],"C");
        let numeric=query(&snapshot,&json!({"kind":"M\u{0259}rt\u{0259}b\u{0259}l\u{0259}r","query":"2"}),&|_|true,true)?;
        assert_eq!(numeric["total"],1);
        Ok(())
    }

    #[test]
    fn archive_latest_day_uses_authorized_operation_dates() -> Result<()> {
        let row=|day:&str|{let mut r=vec![json!("");16];r[15]=json!(day);json!(r)};
        let snapshot=json!({"time":"2027-01-02T12:00:00+04:00","tables":{
            "Fakturalar":[row("2026-11-30"),row("01.12.2026 10:00"),row("invalid")],
            "Mədaxil":[row("2026-12-29 09:00"),row(""),row("30.02.2026")]
        }});
        let a=query(&snapshot,&json!({"op":"snapshot"}),&|_|true,true)?;
        assert_eq!(a["archiveLatestDay"],"2026-12-29");
        let b=query(&snapshot,&json!({"op":"snapshot"}),&|k|k=="bills.view",false)?;
        assert_eq!(b["archiveLatestDay"],"2026-12-01");
        let c=query(&snapshot,&json!({"op":"snapshot"}),&|_|false,false)?;
        assert!(c["archiveLatestDay"].is_null());
        Ok(())
    }

    #[test]
    fn archive_period_uses_same_rows_for_view_and_excel() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "gencler-archive-period-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        std::fs::create_dir(&root)?;
        let db = Db::open_in_memory()?;
        db.execute_batch(include_str!("schema.sql"))?;
        let payment = |id: &str, registered: &str, paid: &str| {
            json!(["SYNTH",id,id,"25.50","Alış","Tamamlandı","","","","Bank",
                   "","","","",registered,paid,"",""])
        };
        let snapshot = json!({"tables":{"Mədaxil":[
            payment("lower", "31.01.2026", "2026-02-01 09:10"),
            payment("upper", "01.03.2026", "28.02.2026 15:10"),
            payment("outside", "15.02.2026", "01.03.2026"),
            payment("unknown", "15.02.2026", "")
        ]}});
        let request = json!({
            "kind":"Mədaxil","from":"2026-02-01","to":"2026-02-28",
            "headers":vec!["Test";18],"actor":"qa"
        });
        let visible = query(&snapshot, &request, &|_| true, true)?;
        assert_eq!(visible["total"], 2);
        assert_eq!(visible["sums"]["Metod • Bank"], 5100);
        let path = export(&db, &snapshot, &request, &|_| true, true, &root)?;
        let exported = read(Path::new(path.as_str().unwrap()))?;
        assert_eq!(exported.as_array().unwrap().len(), 3);
        assert_eq!(exported[1][1], "lower");
        assert_eq!(exported[2][1], "upper");
        Ok(())
    }
}
