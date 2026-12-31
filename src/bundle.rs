use super::*;
use aes_gcm::{aead::Aead,Aes256Gcm,Nonce};
use sha2::{Sha256,Digest};
use std::io::{Read,Write};
use rand_core::RngCore;
fn check(raw:&[u8],doc:&V)->Result<()>{
 ensure!(raw.starts_with(b"%PDF-") && doc[1]==crate::hex_lower(&Sha256::digest(raw)),"PDF yoxlaması uğursuzdur");Ok(())
}
fn read_blob(d:&Db,i:usize,doc:&V)->Result<Vec<u8>>{
 let enc:Vec<u8>=d.query_row("select body from documents where idx=?",[i],|r|r.get(0))?;
 let bytes=protect(&enc,false)?;check(&bytes,doc)?;Ok(bytes)
}
pub fn save(d:&Db,v:&V,p:&Path,pw:&str)->Result<()>{
 let mut out=std::fs::File::create_new(p)?;
 out.write_all(b"GSARCH02")?;
 let mut salt=[0;16];rand_core::OsRng.fill_bytes(&mut salt);
 out.write_all(&salt)?;
 let cipher=snapshot::cipher(pw,&salt)?;
 let mut append=|bytes:&[u8]|->Result<()>{
 let mut nonce=[0;12];rand_core::OsRng.fill_bytes(&mut nonce);
 let enc=cipher.encrypt(Nonce::from_slice(&nonce),bytes).map_err(|_|anyhow::anyhow!("Şifrə"))?;
 out.write_all(&(enc.len() as u64).to_le_bytes())?;out.write_all(&nonce)?;out.write_all(&enc)?;Ok(())};
 append(&serde_json::to_vec(v)?)?;
 for (i,doc) in v["docs"].as_array().unwrap().iter().enumerate(){append(&read_blob(d,i,doc)?)?}
 out.sync_all()?;drop(out);
 ensure!(open(p,pw,None)?==*v);Ok(())
}
fn next(f:&mut std::fs::File,c:&Aes256Gcm)->Result<Vec<u8>>{
 let mut n=[0;8];let mut iv=[0;12];f.read_exact(&mut n)?;f.read_exact(&mut iv)?;
 let len=u64::from_le_bytes(n);ensure!((16..=100_000_000).contains(&len));
 let mut b=vec![0;len as usize];f.read_exact(&mut b)?;
 c.decrypt(Nonce::from_slice(&iv),b.as_ref()).map_err(|_|anyhow::anyhow!("Şifrə və ya paket yanlışdır"))
}
pub fn open(p:&Path,pw:&str,d:Option<&Db>)->Result<V>{
 let mut f=std::fs::File::open(p)?;let mut head=[0;24];f.read_exact(&mut head)?;
 ensure!(&head[..8]==b"GSARCH02");
 let c=snapshot::cipher(pw,&head[8..])?;
 let v:V=serde_json::from_slice(&next(&mut f,&c)?)?;
 ensure!(v["version"]==2 && v["tables"].is_object() && v["docs"].is_array() && v["tables"]["Hesab girişləri"].as_array().map(Vec::len)==v["docs"].as_array().map(Vec::len));
 for (i,doc) in v["docs"].as_array().unwrap().iter().enumerate(){
 let bytes=next(&mut f,&c)?;check(&bytes,doc)?;
 if let Some(db)=d{db.execute("insert into documents values(?,?)",params![i,protect(&bytes,true)?])?;}
 }
 ensure!(f.read(&mut [0])?==0);Ok(v)
}
pub fn local(d:&Db,v:&V,base:&Path)->Result<()>{
 for (i,doc) in v["docs"].as_array().unwrap().iter().enumerate(){
 let bytes=std::fs::read(snapshot::pdf_path(base,doc[0].as_str().unwrap_or_default())?)?;check(&bytes,doc)?;
 d.execute("insert into documents values(?,?)",params![i,protect(&bytes,true)?])?;
 }Ok(())
}
pub fn view(d:&Db,dir:&Path,actor:&str,i:usize)->Result<PathBuf>{
 let v=snapshot::get(d)?;
 let bytes=read_blob(d,i,&v["docs"][i])?;
 d.execute("insert into audit(actor,action,detail) values(?,'PDF',?)",params![actor,format!("N{}",i+3)])?;
 let tmp=dir.join("Viewing");std::fs::create_dir_all(&tmp)?;
 let p=tmp.join(format!("Account-{}.pdf",Local::now().format("%s-%f")));
 let mut f=std::fs::File::create_new(&p)?;f.write_all(&bytes)?;drop(f);
 let del=p.clone();std::thread::spawn(move||{for _ in 0..60{std::thread::sleep(std::time::Duration::from_secs(30));if std::fs::remove_file(&del).is_ok(){break}}});
 Ok(p)
}

