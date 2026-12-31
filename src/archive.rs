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
 "Mərtəbələr"=>c("units"),"RFID kartları"|"Əməliyyat jurnalı"|"Admin kartları"=>c("cards"),
 "Cihazlar"|"Giriş qrupları"|"Sistem strukturu"=>c("infrastructure"),_=>false
 }
}
pub fn query(v:&V,a:&V,can:&impl Fn(&str)->bool,admin:bool)->Result<V>{
 if v.is_null(){return Ok(V::Null)}
 let f=|k:&str|a[k].as_str().unwrap_or_default();
 if f("op")=="snapshot"{
 let mut m=json!({"time":v["time"],"counts":{}});
 for (k,r) in v["tables"].as_object().unwrap(){if allowed(k,can){m["counts"][k]=json!(r.as_array().unwrap().len())}}
 if can("cards"){m["sync"]=v["sync"].clone();if !admin&&m["sync"].is_object(){m["sync"]["path"]=V::Null;}}
 if admin{m["sync"]=v["sync"].clone();m["hashes"]=v["hashes"].clone()}

 if can("report")&&v["match"].is_object(){m["stats"]=v["stats"].clone();m["match"]=v["match"].clone();}
 return Ok(m)
 }
 let kind=f("kind");ensure!(allowed(kind,can),"İcazə yoxdur");
 let rows=v["tables"][kind].as_array().ok_or(anyhow::anyhow!("Bölmə yoxdur"))?;
 let search=f("query").to_lowercase();
 let mut result=vec![];let mut count=0;let mut sums=Map::<String,i64>::new();
 let offset=a["offset"].as_u64().unwrap_or(0) as usize;
 let size=a["size"].as_u64().unwrap_or(40).min(20000) as usize;
 let mut codes=Map::new();for x in v["tables"]["Əmlaklar"].as_array().into_iter().flatten(){codes.insert(str_at(x,0),(str_at(x,2),str_at(x,4)));}
 let linked=!matches!(kind,"Admin kartları"|"Cihazlar"|"Giriş qrupları"|"Sistem strukturu"|"Mərtəbələr"|"Hesabat"|"Xidmətlər");
 for (i,x) in rows.iter().enumerate(){
 let id=if linked{str_at(x,0)}else{""};let (code,block)=codes.get(id).copied().unwrap_or_default();
 if (!f("unit").is_empty()&&id!=f("unit")) || (a["missing"]==true&&!id.is_empty()) || (!f("tx").is_empty()&&str_at(x,1)!=f("tx")) || (!f("block").is_empty()&&block!=f("block")){continue}
 if !search.is_empty() && !code.to_lowercase().contains(&search) && !x.as_array().unwrap().iter().any(|s|s.as_str().unwrap_or_default().to_lowercase().contains(&search)){continue}
 if matches!(kind,"Mədaxil"|"Fakturalar"){
 if !f("from").is_empty()||!f("to").is_empty(){
 let Ok(date)=NaiveDate::parse_from_str(str_at(x,15).get(..10).unwrap_or(""),"%d.%m.%Y")else{continue};
 let day=date.to_string();if day.as_str()<f("from")||(!f("to").is_empty()&&day.as_str()>f("to")){continue}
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
pub fn export(d:&Db,v:&V,a:&V,can:&impl Fn(&str)->bool,admin:bool,dir:&Path)->Result<V>{
 let mut req=a.clone();let kind=req["kind"].as_str().unwrap_or("").to_owned();
 let perm=match kind.as_str(){"Fakturalar"=>"bills.export","Borclar"|"Tutuşdurma"=>"debt.export","Mədaxil"=>"payments.export","Xidmətlər"=>"rates.export","Mənzillər"|"Əmlaklar"|"Mərtəbələr"=>"units.export","Sakinlər"|"Sakin hesabları"|"Hesab girişləri"=>"accounts.export","RFID kartları"|"Admin kartları"|"Əməliyyat jurnalı"=>"cards.export","Cihazlar"|"Giriş qrupları"|"Sistem strukturu"=>"infrastructure.export",_=>"export"};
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
