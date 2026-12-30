#[cfg(test)]
mod tests{
use super::*;
#[test]
fn full_cycle()->Result<()>{
 let dir=std::env::temp_dir().join(format!("gencler-test-{}",Local::now().format("%s-%f")));
 let mut s=Session::default();
 macro_rules! act{($($x:tt)*)=>{run(&dir,&mut s,json!({$($x)*}))}}
 let pw=SaltString::generate(&mut rand_core::OsRng).to_string();
 act!("op":"init","name":"A","pw":pw)?;
 assert!(act!("op":"login","name":"A","pw":"bad").is_err());
 act!("op":"login","name":"A","pw":pw)?;
 for role in ["operator","reviewer"]{act!("op":"user","name":role,"role":role,"pw":pw)?;}
 assert_eq!(act!("op":"list")?["u"],json!([]));
 let row=json!(["AA","3001","TEST","","C","1","1","","","","","","",""]);
 let path=dir.join("example.xlsx");excel(&path,&json!([vec!["column";14],row]))?;
 let mut r=read(&path)?;r.as_array_mut().unwrap().remove(0);assert_eq!(r[0],row);
 assert!(act!("op":"import","rows":[row,row]).is_err());
 act!("op":"import","rows":r)?;
 let code=SaltString::generate(&mut rand_core::OsRng).to_string();
 act!("op":"code","unit":"AA","code":code)?;
 assert_eq!(act!("op":"reveal","unit":"AA")?,code);
 assert!(!act!("op":"list")?.to_string().contains(&code));
 act!("op":"service","unit":"AA","title":"test","amount":2500,"start":"2026-01")?;
 for period in ["2026-01","2026-01","2026-02"]{act!("op":"bill","period":period,"issued":"2026-01-01","due":"2026-02-10")?;}
 assert_eq!(act!("op":"list")?["b"].as_array().unwrap().len(),2);
 macro_rules! pay{($amt:expr,$ref:expr)=>{act!("op":"pay","unit":"AA","day":"2026-02-02","amount":$amt,"payer":"Demo","method":"Bank","ref":$ref)}}
 assert!(act!("op":"rights","name":"A","rights":[]).is_err());
 act!("op":"rights","name":"operator","rights":["pay","report","payments","units"])?;
 act!("op":"logout")?;act!("op":"login","name":"reviewer","pw":pw)?;
 assert_eq!(act!("op":"list")?["u"],json!([]));
 for action in ["pdf","v5","backup","source","export","user","rights","bill","reverse","seal","preview","refresh","restore","edit"]{ensure!(act!("op":action).unwrap_err().to_string()=="İcazə yoxdur")}
 assert!(act!("op":"reveal","unit":"AA").is_err());assert!(pay!(1,"x").is_err());assert!(act!("op":"backup").is_err());
 act!("op":"logout")?;act!("op":"login","name":"operator","pw":pw)?;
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
 let bak=act!("op":"backup")?;
 act!("op":"reverse","id":"2","reason":"test")?;
 assert_eq!(act!("op":"list")?["b"][0][8],2500);
 assert!(act!("op":"reverse","id":"2","reason":"test").is_err());
 act!("op":"restore","path":bak)?;
 assert_eq!(act!("op":"list")?["b"],v["b"]);
 std::fs::write(bak.as_str().unwrap(),b"bad")?;
 assert!(act!("op":"restore","path":bak).is_err());
 Ok(())
}
}
