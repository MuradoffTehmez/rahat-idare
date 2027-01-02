// PostgreSQL archive and PDF access. All sensitive reads are enforced by the trusted dispatcher.
use aes_gcm::{aead::{Aead,AeadCore,Payload},Aes256Gcm,KeyInit,Nonce};
use anyhow::{ensure,Result};
use postgres::Transaction;
use serde_json::{Value as V,json};
use sha2::{Sha256,Digest};
use std::path::Path;
pub fn cipher(root:&Path,tenant:&str)->Result<Aes256Gcm>{
    let protected=std::fs::read(root.join(format!("RahatPostgreSQL-Migration-{tenant}.key")))?;
    let mut key=crate::protect(&protected,false)?;
    let cipher=Aes256Gcm::new_from_slice(&key).map_err(|_|anyhow::anyhow!("Şifrələmə açarı etibarsızdır"));key.fill(0);cipher
}
pub fn open(root:&Path,tenant:&str,aad:&str,bytes:&[u8])->Result<Vec<u8>>{
    ensure!(bytes.len()>=28,"Şifrəli məlumat etibarsızdır");
    cipher(root,tenant)?.decrypt(Nonce::from_slice(&bytes[..12]),Payload{msg:&bytes[12..],aad:aad.as_bytes()}).map_err(|_|anyhow::anyhow!("Şifrəli məlumat açıla bilmədi"))
}
pub fn seal(root:&Path,tenant:&str,aad:&str,bytes:&[u8])->Result<Vec<u8>>{
    use rand_core::OsRng;
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let mut enc=nonce.to_vec();enc.extend(cipher(root,tenant)?.encrypt(&nonce,Payload{msg:bytes,aad:aad.as_bytes()}).map_err(|_|anyhow::anyhow!("Şifrələmə uğursuz oldu"))?);Ok(enc)
}
pub fn pdf(tx:&mut Transaction<'_>,root:&Path,tenant:&str,a:&V)->Result<V>{
    let index=a["index"].as_i64().ok_or_else(||anyhow::anyhow!("PDF seçilməyib"))?;
    let rows=tx.query("SELECT complex_id::text,encrypted_body,content_sha256 FROM rahat.documents WHERE tenant_id=($1::text)::uuid AND legacy_index=$2 AND key_version=1",&[&tenant,&index])?;
    ensure!(rows.len()==1,"PDF üçün kompleks seçimi tələb olunur");
    let row=&rows[0];let complex:String=row.get(0);let bytes:Vec<u8>=row.get(1);let digest:Vec<u8>=row.get(2);
    let mut plain=open(root,tenant,&format!("{tenant}/{complex}/document/{index}"),&bytes)?;
    ensure!(plain.starts_with(b"%PDF-")&&Sha256::digest(&plain).as_slice()==digest.as_slice(),"PDF bütövlüyü doğrulanmadı");
    let dir=root.join("Viewing");std::fs::create_dir_all(&dir)?;
    let path=dir.join(format!("Rahat-PDF-{}-{}.pdf",std::process::id(),chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()));
    use std::io::Write;
    let mut f=std::fs::OpenOptions::new().create_new(true).write(true).open(&path)?;
    let result=f.write_all(&plain);plain.fill(0);result?;drop(f);
    let delete=path.clone();std::thread::spawn(move||{for _ in 0..60{std::thread::sleep(std::time::Duration::from_secs(30));if std::fs::remove_file(&delete).is_ok(){break}}});
    use std::os::windows::process::CommandExt;
    std::process::Command::new(std::path::PathBuf::from(std::env::var_os("SystemRoot").ok_or_else(||anyhow::anyhow!("Windows qovluğu yoxdur"))?).join("explorer.exe")).arg(path).creation_flags(0x08000000).spawn()?;
    Ok(V::Null)
}
pub fn initial(tx:&mut Transaction<'_>,root:&Path,tenant:&str,snapshot:&V,a:&V)->Result<V>{
    let i=a["index"].as_u64().and_then(|i|usize::try_from(i).ok()).ok_or_else(||anyhow::anyhow!("Hesab seçilməyib"))?;
    let account=snapshot["tables"]["Hesab girişləri"].get(i).ok_or_else(||anyhow::anyhow!("Hesab tapılmadı"))?;
    ensure!(account[0]==a["unit"]&&a["unit"].as_str().is_some_and(|s|!s.is_empty()),"Hesab uyğun deyil");
    let identity=crate::transfer::identity(account);let idx=i64::try_from(i)?;
    let row=tx.query_one("SELECT complex_id::text,encrypted_value FROM rahat.initial_codes WHERE tenant_id=($1::text)::uuid AND legacy_index=$2 AND legacy_identity=$3 AND key_version=1",&[&tenant,&idx,&identity])?;
    let complex:String=row.get(0);let enc:Vec<u8>=row.get(1);
    let raw=open(root,tenant,&format!("{tenant}/{complex}/initial/{idx}"),&enc)?;
    Ok(json!(String::from_utf8(raw)?))
}
pub fn archive_export(root:&Path,v:&V,a:&V,can:&impl Fn(&str)->bool,admin:bool)->Result<V>{
    let kind=a["kind"].as_str().unwrap_or_default();
    let permission=match kind{
        "Fakturalar"=>"bills.export","Borclar"|"Tutuşdurma"=>"debt.export","Mədaxil"=>"payments.export","Xidmətlər"=>"rates.export",
        "Mənzillər"|"Əmlaklar"|"Mərtəbələr"=>"units.export","Sakinlər"|"Sakin hesabları"|"Hesab girişləri"=>"accounts.export",
        "RFID kartları"|"Əlavə RFID kartları"|"Admin kartları"|"Əməliyyat jurnalı"=>"cards.export","Cihazlar"|"Giriş qrupları"|"Sistem strukturu"=>"infrastructure.export",_=>"export"
    };
    ensure!(crate::archive::allowed(kind,can)&&(can(permission)||(can("report")&&can("export")&&matches!(kind,"Fakturalar"|"Borclar"|"Tutuşdurma"|"Mədaxil"|"Xidmətlər"))),"İcazə yoxdur");
    let mut request=a.clone();request["offset"]=json!(0);request["size"]=json!(20000);
    let data=crate::archive::query(v,&request,can,admin)?;
    let mut rows=vec![a["headers"].clone()];ensure!(rows[0].is_array(),"Sütunlar düzgün deyil");
    for row in data["rows"].as_array().ok_or_else(||anyhow::anyhow!("Arxiv cədvəli yoxdur"))?{
        let mut cells=row[2].as_array().ok_or_else(||anyhow::anyhow!("Sətir düzgün deyil"))?.clone();
        if rows[0].as_array().unwrap().len()==cells.len()+1{cells.insert(1,row[1].clone());}
        rows.push(json!(cells));
    }
    let p=root.join(format!("Portal-PG-{}.xlsx",chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()));
    let count=rows.len();let mut report=json!(rows);crate::format_report_dates(&mut report);crate::excel(&p,&report)?;
    ensure!(crate::read(&p)?.as_array().is_some_and(|v|v.len()==count),"Excel yoxlaması uğursuz oldu");Ok(json!(p))
}
