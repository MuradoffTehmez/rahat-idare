use super::*;
#[cfg(test)]
const TABLES:&[&str]=&["users","staff_info","staff_profile","staff_session_policy","rights","audit","services","bills","payments","parts","approved_access","cards"];
#[cfg(test)]
pub fn capture(d:&Db)->Result<V>{
 let mut obj=json!({});
 for t in TABLES{
 let mut st=d.prepare(&format!("select * from {t}"))?;
 let n=st.column_count();
 let mut list=vec![];let mut rr=st.query([])?;
 while let Some(r)=rr.next()?{
 let mut row=vec![];
 for i in 0..n{row.push(match r.get_ref(i)?{
 rusqlite::types::ValueRef::Null=>V::Null,
 rusqlite::types::ValueRef::Integer(x)=>json!(x),
 rusqlite::types::ValueRef::Text(x)=>json!(std::str::from_utf8(x)?),_=>bail!("Format")
 })}
 list.push(row);
 }
 obj[t]=json!(list)
 }
 let mut codes=vec![];
 for (t,q) in [("initial_codes","select idx,identity,secret from initial_codes"),("codes","select unit,'',secret from codes")]{
 let mut st=d.prepare(q)?;let mut rr=st.query([])?;
 while let Some(row)=rr.next()?{let val:Vec<u8>=row.get(2)?;
 let id=if t=="codes"{json!(row.get::<_,String>(0)?)}else{json!(row.get::<_,i64>(0)?)};
 codes.push(json!([t,id,row.get::<_,String>(1)?,protect(&val,false)?]));}
 }
 obj["secrets"]=json!(codes);
 Ok(obj)
}
#[cfg(test)]
pub fn restore(d:&Db,v:&V)->Result<()>{
 ensure!(one(d,"select count(*) from users")?==1 && one(d,"select count(*) from payments")?==0 && one(d,"select count(*) from services")?==0);
 // Only a newly enrolled blank destination may accept the source identities.
 ensure!(one(d,"select count(*) from audit where action not in ('init','login','loginFailed','logout','sessionResume','sessionExpired','sessionInvalid')")?==0,"Mövcud profil qorunur");
 d.execute_batch("delete from rights;delete from staff_session_policy;delete from staff_profile;delete from staff_info;delete from users;")?;
 for t in TABLES{
 if matches!(*t,"staff_profile"|"staff_session_policy") && v.get(*t).is_none(){continue;}
 for r in v[t].as_array().ok_or(anyhow::anyhow!("Paket formatı"))?{
 let values=r.as_array().ok_or(anyhow::anyhow!("Sətir formatı"))?;
 ensure!(values.len()<64);
 let mut a=vec![];
 for x in values{a.push(match x{
 V::Null=>rusqlite::types::Value::Null,V::String(s)=>rusqlite::types::Value::Text(s.clone()),V::Number(n)=>rusqlite::types::Value::Integer(n.as_i64().unwrap_or(0)),_=>bail!("Dəyər")})}
 let q=if *t=="audit"{"insert into audit(stamp,actor,action,detail) values(?,?,?,?)".to_owned()}else{format!("insert into {t} values({})",vec!["?";a.len()].join(","))};
 if *t=="audit"{a.remove(0);}
 d.execute(&q,rusqlite::params_from_iter(a))?;
 }}
 ensure!(one(d,"select count(*) from users u left join staff_info s on s.name=u.name where role='admin' and coalesce(s.active,1)=1")?>0);
 for x in v["secrets"].as_array().ok_or(anyhow::anyhow!("Kod formatı"))?{
 let raw:Vec<u8>=serde_json::from_value(x[3].clone())?;
 if x[0]=="codes"{d.execute("insert into codes values(?,?)",params![x[1].as_str(),protect(&raw,true)?])?;}
 else{d.execute("insert into initial_codes values(?,?,?)",params![x[1].as_i64(),x[2].as_str(),protect(&raw,true)?])?;}
 }
 validate(d)
}
pub fn identity(r:&V)->String{
 use sha2::{Digest,Sha256};
 crate::hex_lower(&Sha256::digest(json!([r[0],r[10],r[2],r[8],r[9]]).to_string().as_bytes()))
}
#[cfg(test)]
pub fn enroll_codes(db:&mut Db,p:&Path)->Result<usize>{
 let v=snapshot::get(db)?;
 let accounts=v["tables"]["Hesab girişləri"].as_array().ok_or(anyhow::anyhow!("Hesab yoxdur"))?;
 let src=snapshot::sheet(p,"Hesab girişləri",3,"BHIJKN")?;
 ensure!(src.len()==accounts.len());
 let tx=db.transaction()?;let mut n=0;
 for (i,(row,a)) in src.iter().zip(accounts).enumerate(){
 ensure!(a[2]==row[0] && a[8]==row[1] && a[9]==row[2] && a[10]==row[3] && Path::new(v["docs"][i][0].as_str().unwrap_or_default()).file_name().and_then(|x|x.to_str())==Some(row[5].as_str()),"Hesab / PDF əlaqəsi dəyişib");
 if a[0]=="" || row[4].len()!=8 || !row[4].bytes().all(|b|b.is_ascii_digit()) || row[3].is_empty(){continue}
 n+=tx.execute("insert or ignore into initial_codes values(?,?,?)",params![i,identity(a),protect(row[4].as_bytes(),true)?])?;
 }
 if n>0{tx.execute("insert into audit(actor,action,detail)values('Sistem','İlkin kodlar',?)",[n.to_string()])?;}
 tx.commit()?;Ok(n)
}
