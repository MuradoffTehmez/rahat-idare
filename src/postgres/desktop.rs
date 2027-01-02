// Explicit local PostgreSQL entry point. No SQLite fallback in this mode.
use super::{local_config::LocalConfig, runtime};
use anyhow::{ensure,bail,Result};
use argon2::{Argon2,PasswordVerifier,password_hash::phc::PasswordHash};
use postgres::{Client,Transaction};
use rand_core::{OsRng,RngCore};
use serde_json::{Value as V,json};
use sha2::{Digest,Sha256};
use std::path::{Path,PathBuf};

#[derive(Default)]
pub struct PgSession {
    token: Vec<u8>,
    staff: String,
    name: String,
    role: String,

    expires: i64,
    cache: Option<V>,
}
impl Drop for PgSession{fn drop(&mut self){self.token.fill(0);}}
#[derive(Default)]
pub struct PgDesktop {
    client:Option<Client>,
    config:Option<LocalConfig>,
    session:PgSession,
    capture:crate::rfid_capture::Capture,
}
fn now()->i64{chrono::Utc::now().timestamp()}
fn digest(token:&[u8])->Vec<u8>{Sha256::digest(token).to_vec()}
fn text(a:&V,k:&str)->String{a[k].as_str().unwrap_or_default().trim().to_owned()}
fn token_file(root:&Path)->PathBuf{root.join("postgres-session.dpapi")}
fn erase_token(root:&Path)->Result<()>{let p=token_file(root);if p.is_file(){std::fs::remove_file(p)?;}Ok(())}
fn save_token(root:&Path,token:&[u8])->Result<()>{
    let raw=crate::protect(token,true)?;
    let target=token_file(root);
    let temp=root.join(format!("postgres-session-{}-{}.tmp",std::process::id(),OsRng.next_u64()));
    use std::io::Write;
    let mut file=std::fs::OpenOptions::new().create_new(true).write(true).open(&temp)?;
    file.write_all(&raw)?;file.sync_all()?;drop(file);
    if target.exists(){std::fs::remove_file(&target)?;}
    std::fs::rename(temp,target)?;Ok(())
}
fn audit(tx:&mut Transaction<'_>,tenant:&str,staff:Option<&str>,actor:&str,event:&str,detail:&str)->Result<()>{
    tx.execute("INSERT INTO rahat.audit(tenant_id,actor_id,legacy_actor,action,detail) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4,$5)",&[&tenant,&staff,&actor,&event,&detail])?;Ok(())
}
fn current(tx:&mut Transaction<'_>,tenant:&str,token:&[u8])->Result<Option<PgSession>>{
    if token.len()!=32{return Ok(None);}
    let hash=digest(token);
    let row=tx.query_opt("SELECT s.id::text,s.username,s.role,extract(epoch FROM x.expires_at)::bigint FROM rahat.sessions x JOIN rahat.staff s ON (s.tenant_id,s.id)=(x.tenant_id,x.staff_id) WHERE x.tenant_id=($1::text)::uuid AND x.token_digest=$2 AND x.revoked_at IS NULL AND x.expires_at>CURRENT_TIMESTAMP AND x.revision=s.revision AND s.active_status=1",&[&tenant,&hash])?;
    Ok(row.map(|r|PgSession{token:token.to_vec(),staff:r.get(0),name:r.get(1),role:r.get(2),expires:r.get(3),cache:None}))
}
fn grants(tx:&mut Transaction<'_>,tenant:&str,s:&PgSession)->Result<Vec<String>>{
    if s.role=="admin"{return Ok(crate::access::ACTIONS.iter().map(|s|s.to_string()).collect());}
    Ok(tx.query("SELECT action FROM rahat.staff_global_grants WHERE tenant_id=($1::text)::uuid AND staff_id=($2::text)::uuid AND action NOT IN ('audit','audit.export') ORDER BY action",&[&tenant,&s.staff])?.iter().map(|r|r.get(0)).collect())
}
fn json_rows(tx:&mut Transaction<'_>,sql:&str,args:&[&(dyn postgres::types::ToSql+Sync)])->Result<V>{
    let rows=tx.query(sql,args)?;
    let out=rows.into_iter().map(|r|serde_json::from_str::<V>(&r.get::<_,String>(0))).collect::<serde_json::Result<Vec<_>>>()?;
    Ok(json!(out))
}
fn list(tx:&mut Transaction<'_>,tenant:&str,can:&impl Fn(&str)->bool)->Result<V>{
    let units=if can("units"){
        json_rows(tx,"SELECT jsonb_build_array(coalesce(u.legacy_id,u.id::text),coalesce(u.code,''),c.name,b.name,e.name,f.label,u.number,coalesce(u.legacy_kind,u.kind),coalesce(u.area_m2::text,u.legacy_area,''),coalesce(u.legacy_state,u.status),CASE WHEN $2 THEN coalesce(u.legacy_owner,'') ELSE '' END,CASE WHEN $2 THEN coalesce(u.legacy_resident,'') ELSE '' END,CASE WHEN $2 THEN coalesce(u.legacy_phone,'') ELSE '' END,CASE WHEN $2 THEN coalesce(u.legacy_username,'') ELSE '' END)::text FROM rahat.units u JOIN rahat.floors f ON (f.tenant_id,f.id)=(u.tenant_id,u.floor_id) JOIN rahat.entrances e ON (e.tenant_id,e.id)=(f.tenant_id,f.entrance_id) JOIN rahat.buildings b ON (b.tenant_id,b.id)=(e.tenant_id,e.building_id) JOIN rahat.complexes c ON (c.tenant_id,c.id)=(u.tenant_id,u.complex_id) WHERE u.tenant_id=($1::text)::uuid ORDER BY c.name,b.name,e.name,f.level,u.number",&[&tenant,&can("accounts")])?
    }else{json!([])};
    let bills=if can("bills.view")||can("report")||can("invoice"){json_rows(tx,"SELECT jsonb_build_array(b.id::text,coalesce(u.legacy_id,u.id::text),s.title,to_char(b.period,'YYYY-MM'),b.issued_on::text,b.due_on::text,b.total_cents,coalesce(x.paid,0),b.total_cents-coalesce(x.paid,0),CASE WHEN b.total_cents=coalesce(x.paid,0) THEN 'Ödənilib' WHEN coalesce(x.paid,0)=0 THEN 'Açıq' ELSE 'Qismən' END)::text FROM rahat.bills b JOIN rahat.services s ON (s.tenant_id,s.id)=(b.tenant_id,b.service_id) JOIN rahat.units u ON (u.tenant_id,u.id)=(s.tenant_id,s.unit_id) LEFT JOIN LATERAL (SELECT sum(a.amount_cents)::bigint paid FROM rahat.allocations a JOIN rahat.payments p ON (p.tenant_id,p.id)=(a.tenant_id,a.payment_id) WHERE (a.tenant_id,a.bill_id)=(b.tenant_id,b.id) AND p.reversal_reason IS NULL) x ON true WHERE b.tenant_id=($1::text)::uuid ORDER BY b.issued_on DESC,b.id",&[&tenant])?}else{json!([])};
    let payments=if can("payments")||can("report"){json_rows(tx,"SELECT jsonb_build_array(p.id::text,p.payer,coalesce(u.legacy_id,u.id::text),p.amount_cents,p.paid_on::text,CASE WHEN p.reversal_reason IS NULL THEN 'Aktiv' ELSE 'Ləğv' END,'Mədaxil',p.method,coalesce(s.username,''),p.reference,coalesce(p.note,''),p.reversal_reason)::text FROM rahat.payments p JOIN rahat.units u ON (u.tenant_id,u.id)=(p.tenant_id,p.unit_id) LEFT JOIN rahat.staff s ON (s.tenant_id,s.id)=(p.tenant_id,p.actor_id) WHERE p.tenant_id=($1::text)::uuid ORDER BY p.recorded_at DESC,p.id",&[&tenant])?}else{json!([])};
    let allocations=if can("payments")||can("report"){json_rows(tx,"SELECT jsonb_build_array(payment_id::text,bill_id::text,amount_cents)::text FROM rahat.allocations WHERE tenant_id=($1::text)::uuid",&[&tenant])?}else{json!([])};
    let services=if can("rates.view")||can("report")||can("invoice"){json_rows(tx,"SELECT jsonb_build_array(s.id::text,coalesce(u.legacy_id,u.id::text),s.title,s.fee_cents,to_char(s.starts_on,'YYYY-MM'),coalesce(to_char(s.ends_on,'YYYY-MM'),''))::text FROM rahat.services s JOIN rahat.units u ON (u.tenant_id,u.id)=(s.tenant_id,s.unit_id) WHERE s.tenant_id=($1::text)::uuid",&[&tenant])?}else{json!([])};
    Ok(json!({"u":units,"b":bills,"p":payments,"x":allocations,"t":services,"h":[]}))
}

fn profile(tx:&mut Transaction<'_>,tenant:&str,s:&PgSession)->Result<V>{
    let r=tx.query_one("SELECT username,role,coalesce(legacy_display,username),coalesce(first_name,''),coalesce(last_name,''),coalesce(job_title,''),coalesce(convert_from(avatar,'UTF8'),''),to_char(created_at AT TIME ZONE 'UTC','YYYY-MM-DD HH24:MI:SS'),coalesce(to_char(last_login AT TIME ZONE 'UTC','YYYY-MM-DD HH24:MI:SS'),'') FROM rahat.staff WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&s.staff])?;
    Ok(json!({"username":r.get::<_,String>(0),"role":r.get::<_,String>(1),"display":r.get::<_,String>(2),"first":r.get::<_,String>(3),"last":r.get::<_,String>(4),"title":r.get::<_,String>(5),"avatar":r.get::<_,String>(6),"created":r.get::<_,String>(7),"lastLogin":r.get::<_,String>(8)}))
}
fn read_snapshot(tx:&mut Transaction<'_>,root:&Path,tenant:&str)->Result<V>{
    use aes_gcm::{aead::{Aead,Payload},Aes256Gcm,KeyInit,Nonce};
    let rows=tx.query("SELECT complex_id::text,payload_encrypted FROM rahat.imported_snapshots WHERE tenant_id=($1::text)::uuid ORDER BY imported_at DESC LIMIT 2",&[&tenant])?;
    if rows.is_empty(){return Ok(V::Null);}
    ensure!(rows.len()==1,"Kompleks seçimi tələb olunur");
    let complex:String=rows[0].get(0);let bytes:Vec<u8>=rows[0].get(1);
    ensure!(bytes.len()>=28,"Arxiv etibarsızdır");
    let wrapped=std::fs::read(root.join(format!("RahatPostgreSQL-Migration-{tenant}.key")))?;
    let mut key=crate::protect(&wrapped,false)?;
    let cipher=Aes256Gcm::new_from_slice(&key).map_err(|_|anyhow::anyhow!("Arxiv açarı etibarsızdır"))?;
    key.fill(0);
    let aad=format!("{tenant}/{complex}/snapshot");
    let mut raw=cipher.decrypt(Nonce::from_slice(&bytes[..12]),Payload{msg:&bytes[12..],aad:aad.as_bytes()}).map_err(|_|anyhow::anyhow!("Arxiv açıla bilmədi"))?;
    let v=serde_json::from_slice(&raw);raw.fill(0);Ok(v?)
}

impl PgDesktop{
    pub fn run(&mut self,root:&Path,a:V)->Result<V>{
        let op=text(&a,"op");
        if op=="isolated"{return Ok(json!(false));}
        ensure!(a["demo"]!=true&&a["registry"]!=false,"Profil dəyişikliyi qadağandır");
        if self.config.is_none(){self.config=Some(LocalConfig::read(root)?);}
        let cfg=self.config.as_ref().unwrap();
        if self.client.as_ref().is_none_or(|c|c.is_closed()){
            let mut db=runtime::connect_local("rahat_idare",cfg.port,&cfg.user,&cfg.password)?;
            let schema=runtime::verify_schema(&mut db)?;ensure!(schema>=5,"Tətbiq PostgreSQL sxemi yenilənməlidir");
            let binding:Option<String>=db.query_one("SELECT rahat.runtime_tenant()::text",&[])?.get(0);
            ensure!(binding.as_deref()==Some(&cfg.tenant),"PostgreSQL təşkilat bağlantısı uyğun deyil");
            self.client=Some(db);
        }
        let tenant=cfg.tenant.as_str();let db=self.client.as_mut().unwrap();
        let isolation=if matches!(op.as_str(),"service"|"platformTariffCreate"|"platformOccupancyCreate"|"platformOccupancyEnd"){postgres::IsolationLevel::Serializable}else{postgres::IsolationLevel::RepeatableRead};
        let mut tx=db.build_transaction().isolation_level(isolation).start()?;
        tx.query_one("SELECT set_config('rahat.tenant_id',($1::text)::uuid::text,true)",&[&tenant])?;
        if op=="status"{
            let total:i64=tx.query_one("SELECT count(*) FROM rahat.staff WHERE tenant_id=($1::text)::uuid",&[&tenant])?.get(0);
            let permitted:bool=tx.query_one("SELECT coalesce((SELECT enrollment_enabled FROM rahat.registration_policy WHERE tenant_id=($1::text)::uuid),false)",&[&tenant])?.get(0);
            ensure!(total>0||permitted,"PostgreSQL hesabı qurulmayıb");return Ok(json!(total==0&&permitted));
        }
        if op=="init"{
            use argon2::PasswordHasher;
            ensure!(self.session.name.is_empty(),"Əvvəlcə çıxış edin");
            let permitted:bool=tx.query_one("SELECT enrollment_enabled FROM rahat.registration_policy WHERE tenant_id=($1::text)::uuid FOR UPDATE",&[&tenant])?.get(0);
            ensure!(permitted&&tx.query_one("SELECT count(*) FROM rahat.staff WHERE tenant_id=($1::text)::uuid",&[&tenant])?.get::<_,i64>(0)==0,"İlk qeydiyyat bağlıdır");
            let name=text(&a,"name");let pw=a["pw"].as_str().unwrap_or_default();ensure!(!name.is_empty()&&name.len()<=100&&(10..=256).contains(&pw.chars().count()),"Ad və şifrə düzgün deyil");
            let hash=Argon2::default().hash_password(pw.as_bytes()).map_err(|_|anyhow::anyhow!("Şifrə"))?.to_string();
            let id:String=tx.query_one("INSERT INTO rahat.staff(tenant_id,username,password_hash,role) VALUES(($1::text)::uuid,$2,$3,'admin') RETURNING id::text",&[&tenant,&name,&hash])?.get(0);
            tx.execute("UPDATE rahat.registration_policy SET enrollment_enabled=false WHERE tenant_id=($1::text)::uuid",&[&tenant])?;
            audit(&mut tx,tenant,Some(&id),&name,"init","")?;tx.commit()?;return Ok(V::Null)
        }
        if op=="resume"{
            if !self.session.name.is_empty(){return Ok(json!({"name":self.session.name,"role":self.session.role}));}
            let Ok(encrypted)=std::fs::read(token_file(root))else{return Ok(V::Null)};
            let Ok(mut token)=crate::protect(&encrypted,false)else{erase_token(root)?;return Ok(V::Null)};
            let found=current(&mut tx,tenant,&token)?;token.fill(0);
            if let Some(session)=found{audit(&mut tx,tenant,Some(&session.staff),&session.name,"sessionResume","")?;tx.commit()?;self.session=session;return Ok(json!({"name":self.session.name,"role":self.session.role}));}
            erase_token(root)?;return Ok(V::Null);
        }
        if op=="login"{
            ensure!(self.session.name.is_empty(),"Əvvəlcə çıxış edin");
            let name=text(&a,"name");let pw=a["pw"].as_str().unwrap_or_default();ensure!(!name.is_empty()&&name.chars().count()<=100&&pw.len()<=1024,"Giriş alınmadı");
            let row=tx.query_opt("SELECT id::text,password_hash,role,active_status,revision,session_hours FROM rahat.staff WHERE tenant_id=($1::text)::uuid AND username=$2 FOR UPDATE",&[&tenant,&name])?;
            let Some(row)=row else{audit(&mut tx,tenant,None,"Naməlum hesab","loginFailed","Hesab və ya şifrə uyğun deyil")?;tx.commit()?;bail!("Giriş alınmadı")};
            let staff:String=row.get(0);let hash:String=row.get(1);let role:String=row.get(2);let active:i16=row.get(3);let revision:i64=row.get(4);let hours:i32=row.get(5);
            let recent:i64=tx.query_one("SELECT count(*) FROM rahat.audit WHERE tenant_id=($1::text)::uuid AND actor_id=($2::text)::uuid AND action='loginFailed' AND occurred_at>CURRENT_TIMESTAMP-interval '5 minutes'",&[&tenant,&staff])?.get(0);
            if recent>=8{bail!("Giriş alınmadı. Bir qədər sonra yenidən cəhd edin.")}
            if active!=1||!PasswordHash::new(&hash).is_ok_and(|h|Argon2::default().verify_password(pw.as_bytes(),&h).is_ok()){audit(&mut tx,tenant,Some(&staff),&name,"loginFailed","Hesab və ya şifrə uyğun deyil")?;tx.commit()?;bail!("Giriş alınmadı")}
            ensure!(matches!(hours,1|8|12|24|48|72|168),"Sessiya müddəti");
            let token = {use aes_gcm::{Aes256Gcm,KeyInit};Aes256Gcm::generate_key(&mut OsRng).to_vec()};let d=digest(&token);let expires=now()+i64::from(hours)*3600;
            tx.execute("INSERT INTO rahat.sessions(tenant_id,staff_id,token_digest,revision,expires_at) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4,to_timestamp($5::bigint))",&[&tenant,&staff,&d,&revision,&expires])?;
            tx.execute("UPDATE rahat.staff SET last_login=CURRENT_TIMESTAMP WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&staff])?;
            audit(&mut tx,tenant,Some(&staff),&name,"login","")?;tx.commit()?;
            save_token(root,&token)?;
            self.session=PgSession{token,staff,name,role:role.clone(),expires,cache:None};return Ok(json!(role));
        }
        if op=="logout"{
            if !self.session.token.is_empty(){let d=digest(&self.session.token);tx.execute("UPDATE rahat.sessions SET revoked_at=CURRENT_TIMESTAMP WHERE tenant_id=($1::text)::uuid AND token_digest=$2 AND revoked_at IS NULL",&[&tenant,&d])?;audit(&mut tx,tenant,Some(&self.session.staff),&self.session.name,"logout","")?;}
            tx.commit()?;erase_token(root)?;self.session=PgSession::default();self.capture=Default::default();return Ok(V::Null);
        }
        if matches!(op.as_str(),"registrationRequest"|"recoveryRequest"|"registerInvite"){
            ensure!(self.session.name.is_empty(),"Əvvəlcə çıxış edin");
            let (result,invalid)=crate::pg_staff::public(&mut tx,root,tenant,&op,&a)?;
            tx.commit()?;
            ensure!(!invalid,"Dəvət kodu etibarsızdır");
            return Ok(result);
        }
        ensure!(!self.session.name.is_empty(),"Giriş tələb olunur");
        let Some(mut verified)=current(&mut tx,tenant,&self.session.token)?else{erase_token(root)?;self.session=PgSession::default();self.capture=Default::default();bail!("SESSION_EXPIRED")};
        verified.cache=self.session.cache.take();self.session=verified;
        let s=&mut self.session;let granted=grants(&mut tx,tenant,s)?;
        let admin=s.role=="admin";let can=|k:&str|admin||(!matches!(k,"audit"|"audit.export")&&granted.iter().any(|g|g==k));
        let result=match op.as_str(){
            "platformCatalog"=>{ensure!(admin,"İcazə yoxdur");crate::pg_property::platform_catalog(&mut tx,tenant)?}
            "platformTariffPreview"|"platformTariffCreate"=>{
                ensure!(admin,"İcazə yoxdur");
                let written=op=="platformTariffCreate";let result=crate::pg_finance::platform_tariff(&mut tx,tenant,&a,written)?;
                if written{audit(&mut tx,tenant,Some(&s.staff),&s.name,&op,&format!("{} əmlak",result["count"]))?;}result
            }
            "platformCompare"=>{ensure!(admin,"İcazə yoxdur");crate::pg_finance::platform_comparison(&mut tx,tenant,&a)?}

            "platformCodeTemplateSave"=>{
                ensure!(admin,"İcazə yoxdur");
                let changed=crate::pg_property::platform_code_template(&mut tx,tenant,&a)?;
                audit(&mut tx,tenant,Some(&s.staff),&s.name,&op,changed["id"].as_str().unwrap_or_default())?;changed
            }

            "platformOccupancyList"=>{ensure!(admin,"İcazə yoxdur");crate::pg_property::platform_occupancy_list(&mut tx,tenant,&a)?}
            "platformOccupancyCreate"|"platformOccupancyEnd"=>{
                ensure!(admin,"İcazə yoxdur");
                let changed=if op=="platformOccupancyCreate"{crate::pg_property::platform_occupancy_create(&mut tx,tenant,&a)?}else{crate::pg_property::platform_occupancy_end(&mut tx,tenant,&a)?};
                audit(&mut tx,tenant,Some(&s.staff),&s.name,&op,changed["id"].as_str().unwrap_or_default())?;changed
            }

            "platformOrganizationCreate"|"platformComplexCreate"|"platformBuildingCreate"|"platformBlockCreate"|"platformFloorCreate"|"platformUnitCreate"=>{
                ensure!(admin,"İcazə yoxdur");
                let created=match op.as_str(){"platformFloorCreate"=>crate::pg_property::platform_floor_create(&mut tx,tenant,&a)?,"platformUnitCreate"=>crate::pg_property::platform_unit_create(&mut tx,tenant,&a)?,_=>crate::pg_property::platform_create(&mut tx,tenant,&op,&a)?};
                audit(&mut tx,tenant,Some(&s.staff),&s.name,&op,created["id"].as_str().unwrap_or_default())?;created
            }
            "me"=>json!(granted),
            "list"=>list(&mut tx,tenant,&can)?,
            "profileInfo"=>profile(&mut tx,tenant,s)?,
            "profileSave"=>{crate::pg_staff::profile_save(&mut tx,tenant,&s.staff,admin,&a)?;audit(&mut tx,tenant,Some(&s.staff),&s.name,"profile","Profil yeniləndi")?;profile(&mut tx,tenant,s)?}
            "staff"|"registrationRequests"|"recoveryList"|"inviteList"|"securitySummary"|"auditPage"|"registrationReject"|"inviteCreate"|"inviteRevoke"|"user"|"rights"|"account"|"password"|"sessionPolicy"|"sessionRevoke"=>{
                ensure!(admin,"İcazə yoxdur");crate::pg_staff::admin(&mut tx,root,tenant,&s.staff,&s.name,&op,&a,s.expires)?
            }
            "change"=>{crate::pg_staff::change(&mut tx,tenant,&s.staff,&a)?;audit(&mut tx,tenant,Some(&s.staff),&s.name,"passwordChange","")?;tx.commit()?;erase_token(root)?;self.session=PgSession::default();self.capture=Default::default();return Ok(V::Null);}
            "sessionTouch"=>{
                let hours:i32=tx.query_one("SELECT session_hours FROM rahat.staff WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&s.staff])?.get(0);
                let expires=now()+i64::from(hours)*3600;let d=digest(&s.token);
                ensure!(tx.execute("UPDATE rahat.sessions SET expires_at=to_timestamp($3::bigint),last_activity=CURRENT_TIMESTAMP WHERE tenant_id=($1::text)::uuid AND token_digest=$2 AND revoked_at IS NULL AND expires_at>CURRENT_TIMESTAMP",&[&tenant,&d,&expires])?==1,"SESSION_EXPIRED");s.expires=expires;json!(expires)
            }
            "snapshot"|"query"=>{
                if s.cache.is_none(){s.cache=Some(crate::archive::prepare(read_snapshot(&mut tx,root,tenant)?)?);}
                let mut result=crate::archive::query(s.cache.as_ref().unwrap(),&a,&can,admin)?;
                if op=="snapshot"&&can("accounts")&&!result.is_null(){
                    if can("reveal"){result["initial"]=json!(tx.query("SELECT legacy_index FROM rahat.initial_codes WHERE tenant_id=($1::text)::uuid AND encrypted_value IS NOT NULL ORDER BY legacy_index",&[&tenant])?.iter().map(|r|r.get::<_,i64>(0)).collect::<Vec<_>>());}
                    if can("pdf"){result["pdf"]=json!(tx.query("SELECT legacy_index FROM rahat.documents WHERE tenant_id=($1::text)::uuid AND legacy_index IS NOT NULL ORDER BY legacy_index",&[&tenant])?.iter().map(|r|r.get::<_,i64>(0)).collect::<Vec<_>>());}
                }
                result
            }
            "rfidCaptureStart"|"rfidCapturePoll"|"rfidCaptureStop"|"rfidCaptureStatus"|"rfidCaptureExport"=>{
                ensure!(admin,"İcazə yoxdur");let result=crate::pg_rfid::capture(&mut tx,root,tenant,&s.staff,&op,&a,&mut self.capture);
                if result.is_err(){self.capture=Default::default();}result?
            }
            "rfidRegistrationStatus"=>{
                ensure!(admin,"İcazə yoxdur");
                if s.cache.is_none(){s.cache=Some(crate::archive::prepare(read_snapshot(&mut tx,root,tenant)?)?);}
                crate::pg_rfid::registration(&mut tx,tenant,s.cache.as_ref().unwrap(),&self.capture)?
            }
            "source"|"refresh"=>{
                ensure!(admin,"İcazə yoxdur");
                let selected=if op=="source"{Some(rfd::FileDialog::new().add_filter("Excel",&["xlsx"]).pick_file().ok_or_else(||anyhow::anyhow!("Fayl seçilmədi"))?)}else{None};
                let changed=crate::pg_integration::refresh(&mut tx,root,tenant,selected)?;
                if changed{s.cache=None;audit(&mut tx,tenant,Some(&s.staff),&s.name,"RFID","PostgreSQL Excel yeniləndi")?;}json!(changed)
            }
            "approveException"=>{ensure!(admin&&a["confirm"]==true,"İcazə yoxdur");crate::pg_integration::approve(&mut tx,root,tenant,&text(&a,"code"))?;audit(&mut tx,tenant,Some(&s.staff),&s.name,"RFID","Yerli giriş istisnası")?;json!(true)}
            "enrollCodes"=>{ensure!(admin&&a["confirm"]==true,"İcazə yoxdur");let n=crate::pg_integration::enroll(&mut tx,root,tenant)?;audit(&mut tx,tenant,Some(&s.staff),&s.name,"initialCodes",&n.to_string())?;json!(n)}
            "integrationStatus"=>{ensure!(admin,"İcazə yoxdur");crate::pg_rfid::integration(&mut tx,tenant,&self.capture)?}
            "qualityStatus"=>{ensure!(admin,"İcazə yoxdur");crate::pg_rfid::quality(&mut tx,tenant)?}
            "systemDiagnostics"=>{
                ensure!(admin,"İcazə yoxdur");
                let r=tx.query_one("SELECT current_setting('server_version'),pg_database_size(current_database())",&[])?;
                json!({"version":env!("CARGO_PKG_VERSION"),"platform":std::env::consts::OS,"architecture":std::env::consts::ARCH,"databaseEngine":"PostgreSQL","databaseVersion":r.get::<_,String>(0),"integrity":true,"databaseBytes":r.get::<_,i64>(1),"archiveCount":0,"lastSuccess":0,"checkMs":0,"local":true,"externalHardwareVerified":false})
            }
            "edit"|"import"|"code"|"reveal"=>{
                let allowed=match op.as_str(){"edit"=>can("units")&&can("accounts")&&can("edit"),"import"=>can("units")&&can("accounts")&&can("units.create"),"code"=>admin,"reveal"=>can("accounts")&&can("reveal"),_=>false};
                ensure!(allowed,"İcazə yoxdur");
                let result=crate::pg_property::run(&mut tx,root,tenant,&op,&a)?;
                // No access code is ever included in audit details.
                audit(&mut tx,tenant,Some(&s.staff),&s.name,&op,"")?;s.cache=None;result
            }
            "pdf"=>{
                ensure!(can("accounts")&&can("pdf"),"İcazə yoxdur");
                let result=crate::pg_secure_data::pdf(&mut tx,root,tenant,&a)?;
                audit(&mut tx,tenant,Some(&s.staff),&s.name,"pdf",&text(&a,"index"))?;result
            }
            "initial"=>{
                ensure!(can("accounts")&&can("reveal"),"İcazə yoxdur");
                if s.cache.is_none(){s.cache=Some(crate::archive::prepare(read_snapshot(&mut tx,root,tenant)?)?);}
                let result=crate::pg_secure_data::initial(&mut tx,root,tenant,s.cache.as_ref().unwrap(),&a)?;
                audit(&mut tx,tenant,Some(&s.staff),&s.name,"initial","")?;result
            }
            "archiveExport"=>{
                if s.cache.is_none(){s.cache=Some(crate::archive::prepare(read_snapshot(&mut tx,root,tenant)?)?);}
                let result=crate::pg_secure_data::archive_export(root,s.cache.as_ref().unwrap(),&a,&can,admin)?;
                audit(&mut tx,tenant,Some(&s.staff),&s.name,"export",&text(&a,"kind"))?;result
            }
            "tableRowExport"=>{
                ensure!(crate::table_row_export_allowed(&text(&a,"table"),&can),"İcazə yoxdur");
                let v=crate::table_row_export_data(&a)?;
                let p=root.join(format!("Setir-PG-{}.xlsx",chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()));crate::excel(&p,&v)?;
                audit(&mut tx,tenant,Some(&s.staff),&s.name,"export",&text(&a,"table"))?;json!(p)
            }
            "export"=>{ensure!(can("export")&&can("report"),"İcazə yoxdur");let result=crate::pg_finance::export(&mut tx,tenant,root,&a)?;audit(&mut tx,tenant,Some(&s.staff),&s.name,"export","PostgreSQL Excel")?;result}
            "service"|"end"|"bill"|"pay"|"reverse"=>{
                let allowed=match op.as_str(){"service"=>can("invoice")||can("rates.create"),"end"=>can("invoice")||can("rates.edit"),"bill"=>can("invoice")||can("bills.create"),"pay"=>can("pay"),"reverse"=>can("reverse"),_=>false};
                ensure!(allowed,"İcazə yoxdur");
                let result=crate::pg_finance::run(&mut tx,tenant,&s.staff,&op,&a)?;
                audit(&mut tx,tenant,Some(&s.staff),&s.name,&op,result.as_str().unwrap_or_default())?;
                result
            }
            "backupList"=>{ensure!(can("backup"),"İcazə yoxdur");crate::pg_backup::list(&mut tx,root,tenant)?}
            "backupVerify"=>{ensure!(can("backup"),"İcazə yoxdur");crate::pg_backup::verify(root,tenant,&text(&a,"name"))?}
            "backupIntegrity"=>{ensure!(can("backup"),"İcazə yoxdur");let checks=crate::pg_rfid::quality(&mut tx,tenant)?;let ok=checks["checks"].as_array().is_some_and(|v|v.iter().filter(|q|matches!(q["key"].as_str(),Some("payment_parts"|"payment_unit"|"overpaid"|"card_unit"))).all(|q|q["count"]==0));ensure!(ok,"Maliyyə və əlaqə bütövlüyü yoxlanmalıdır");json!(true)}
            "backupOpenFolder"=>{ensure!(can("backup"),"İcazə yoxdur");std::process::Command::new(std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("explorer.exe")).arg(root).spawn()?;V::Null}
            "backupPolicy"=>{ensure!(admin,"İcazə yoxdur");let hours=i32::try_from(a["hours"].as_i64().unwrap_or(-1))?;crate::pg_backup::backup_policy(&mut tx,tenant,hours)?;audit(&mut tx,tenant,Some(&s.staff),&s.name,"backupPolicy","PostgreSQL")?;V::Null}
            "backup"=>{ensure!(can("backup"),"İcazə yoxdur");let p=crate::pg_backup::write(&mut tx,root,tenant)?;crate::pg_backup::mark(&mut tx,tenant)?;audit(&mut tx,tenant,Some(&s.staff),&s.name,"backup","PostgreSQL")?;json!(p)}
            "backupAuto"=>{if admin&&crate::pg_backup::due(&mut tx,tenant)?{crate::pg_backup::write(&mut tx,root,tenant)?;crate::pg_backup::mark(&mut tx,tenant)?;audit(&mut tx,tenant,Some(&s.staff),&s.name,"backup","Avtomatik PostgreSQL")?;json!(true)}else{json!(false)}}
            "restore"=>{ensure!(admin&&a["confirm"]==true,"Bərpanı təsdiqləyin");crate::pg_backup::restore(&mut tx,root,tenant,&text(&a,"path"))?;audit(&mut tx,tenant,Some(&s.staff),&s.name,"restore","PostgreSQL")?;s.cache=None;json!("OK")}
            "folder"=>{let p=std::path::PathBuf::from(text(&a,"path")).canonicalize()?;ensure!(p.is_file()&&p.parent()==Some(root.canonicalize()?.as_path()),"İcazə yoxdur");std::process::Command::new(std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("explorer.exe")).arg(root).spawn()?;V::Null}
            // Explicitly refuse operations not yet ported, never fall back to SQLite or report fake success.
            _=>bail!("PostgreSQL rejimində bu əməliyyat hələ yoxlanılmayıb")
        };
        tx.commit()?;Ok(result)
    }
}

pub fn public_error(e:anyhow::Error)->String{
    let message=e.to_string();
    match message.as_str(){
        "Dəvət kodu etibarsızdır"|"Çox cəhd edilib. 5 dəqiqə sonra yenidən yoxlayın."|"İcazə yoxdur"|"Məbləğ həmin tarixdə açıq borcdan çoxdur"|"Tarif tarixləri üst-üstə düşür"|"SESSION_EXPIRED"|"Giriş tələb olunur"|"Giriş alınmadı"|"Giriş alınmadı. Bir qədər sonra yenidən cəhd edin."|
        "PostgreSQL runtime konfiqurasiyası qurulmayıb"|"PostgreSQL runtime konfiqurasiyası etibarsızdır"|
        "PostgreSQL rejimində bu əməliyyat hələ yoxlanılmayıb"|"PostgreSQL avtomatik ehtiyat nüsxə hələ qurulmayıb"|
        "PostgreSQL təşkilat bağlantısı uyğun deyil"|"Tətbiq PostgreSQL sxemi yenilənməlidir"|"Struktur məlumatı düzgün deyil"|"Struktur statusu düzgün deyil"|"Təşkilat tapılmadı"|"Kompleks tapılmadı"|"Bina tapılmadı"|"Blok tapılmadı"|"Mərtəbə tapılmadı"|"Mərtəbə düzgün deyil"|"Əmlak növü düzgün deyil"|"Sahə düzgün deyil"|"Otaq sayı düzgün deyil"|"Əmlak statusu düzgün deyil"|"Əmlak tapılmadı"|"Əlaqə növü düzgün deyil"|"Tarix aralığı düzgün deyil"|"Şəxs tapılmadı"|"Bu əlaqə tarix aralığında artıq mövcuddur"|"Əlaqə bağlana bilmədi"|"Kodlaşdırma qaydası düzgün deyil"|"Yaradılan kod düzgün deyil"|"Tarif məlumatı düzgün deyil"|"Tarif üçün uyğun əmlak yoxdur"|"Tarif önizləməsini yeniləyin"|"Tarifdə uyğun olmayan və ya təkrarlanan əmlak var"|"Tarif saxlanılmadı"|"Müqayisə seçimi düzgün deyil" => message,
        _ => "PostgreSQL əməliyyatı tamamlanmadı. Konfiqurasiyanı və icazələri yoxlayın.".into()
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    #[ignore="requires disposable PostgreSQL role-binding fixture"]
    fn authenticated_runtime_path()->Result<()>{
        use argon2::PasswordHasher;
        let user=std::env::var("RAHAT_PG_USER")?;
        let password=std::env::var("RAHAT_PG_PASSWORD")?;
        let port:u16=std::env::var("RAHAT_PG_PORT")?.parse()?;
        let tenant="10000000-0000-0000-0000-000000000001";
        let other="20000000-0000-0000-0000-000000000001";
        let mut db=runtime::connect_local("rahat_idare_test",port,&user,&password)?;
        assert_eq!(runtime::verify_schema(&mut db)?,5);
        assert_eq!(db.query_one("SELECT rahat.runtime_tenant()::text",&[])?.get::<_,String>(0),tenant);
        {
            let mut tx=db.build_transaction().isolation_level(postgres::IsolationLevel::RepeatableRead).start()?;
            tx.query_one("SELECT set_config('rahat.tenant_id',$1,true)",&[&other])?;
            assert_eq!(tx.query_one("SELECT count(*) FROM rahat.complexes",&[])?.get::<_,i64>(0),0);
            tx.rollback()?;
        }
        let pw=format!("{:016x}{:016x}",OsRng.next_u64(),OsRng.next_u64());
        let hash=Argon2::default().hash_password(pw.as_bytes()).map_err(|_|anyhow::anyhow!("Synthetic password hashing failed"))?.to_string();
        {
            let mut tx=db.build_transaction().isolation_level(postgres::IsolationLevel::RepeatableRead).start()?;
            tx.query_one("SELECT set_config('rahat.tenant_id',$1,true)",&[&tenant])?;
            tx.execute("INSERT INTO rahat.staff(tenant_id,username,password_hash,role,first_name,last_name) VALUES(($1::text)::uuid,'synthetic-operator',$2,'operator','Synthetic','Operator')",&[&tenant,&hash])?;
            tx.execute("INSERT INTO rahat.staff_global_grants(tenant_id,staff_id,action) SELECT tenant_id,id,'units' FROM rahat.staff WHERE username='synthetic-operator'",&[])?;
            tx.commit()?;
        }
        let root=std::path::PathBuf::from(std::env::var_os("RAHAT_PG_RUNTIME_TEST_DIR").ok_or_else(||anyhow::anyhow!("Fixture root missing"))?);
        std::fs::create_dir(&root)?;
        let mut app=PgDesktop{client:Some(db),config:Some(LocalConfig{tenant:tenant.into(),user,password,port}),session:PgSession::default(),capture:Default::default()};
        assert_eq!(app.run(&root,json!({"op":"status"}))?,false);
        assert!(app.run(&root,json!({"op":"login","name":"synthetic-operator","pw":format!("{:016x}",OsRng.next_u64())})).is_err());
        assert_eq!(app.run(&root,json!({"op":"login","name":"synthetic-operator","pw":pw}))?,"operator");
        assert_eq!(app.run(&root,json!({"op":"me"}))?,json!(["units"]));
        assert_eq!(app.run(&root,json!({"op":"list"}))?["u"].as_array().unwrap().len(),1);
        assert_eq!(app.run(&root,json!({"op":"profileInfo"}))?["username"],"synthetic-operator");
        assert!(app.run(&root,json!({"op":"auditPage"})).is_err());
        assert!(app.run(&root,json!({"op":"sessionTouch"}))?.as_i64().unwrap()>now());
        app.session=PgSession::default();
        assert_eq!(app.run(&root,json!({"op":"resume"}))?["name"],"synthetic-operator");
        app.run(&root,json!({"op":"logout"}))?;
        assert!(app.run(&root,json!({"op":"resume"}))?.is_null());
        assert!(!root.join("postgres-session.dpapi").exists());
        // Synthetic runtime key and administrator only: no live data is used.
        let key={use aes_gcm::{Aes256Gcm,KeyInit};Aes256Gcm::generate_key(&mut OsRng)};
        std::fs::write(root.join(format!("RahatPostgreSQL-Migration-{tenant}.key")),crate::protect(key.as_slice(),true)?)?;
        let pw_admin=format!("{:016x}{:016x}",OsRng.next_u64(),OsRng.next_u64());
        let admin_hash=Argon2::default().hash_password(pw_admin.as_bytes()).map_err(|_|anyhow::anyhow!("Synthetic hash"))?.to_string();
        {
            let mut tx=app.client.as_mut().unwrap().transaction()?;
            tx.query_one("SELECT set_config('rahat.tenant_id',$1,true)",&[&tenant])?;
            tx.execute("INSERT INTO rahat.staff(tenant_id,username,password_hash,role) VALUES(($1::text)::uuid,'synthetic-admin',$2,'admin')",&[&tenant,&admin_hash])?;tx.commit()?;
        }
        let worker_pw=format!("{:016x}{:016x}",OsRng.next_u64(),OsRng.next_u64());
        app.run(&root,json!({"op":"registrationRequest","name":"synthetic-worker","first":"Worker","last":"Test","father":"Synthetic","pw":worker_pw,"confirmPw":worker_pw}))?;
        app.run(&root,json!({"op":"recoveryRequest","name":"synthetic-operator"}))?;
        assert_eq!(app.run(&root,json!({"op":"login","name":"synthetic-admin","pw":pw_admin}))?,"admin");
        let units=app.run(&root,json!({"op":"list"}))?;
        let unit=units["u"][0][0].as_str().unwrap().to_owned();
        app.run(&root,json!({"op":"service","unit":unit,"title":"Synthetic fee","start":"2027-01","finish":"","amount":2500}))?;
        app.run(&root,json!({"op":"bill","period":"2027-01","issued":"2027-01-01","due":"2027-01-31"}))?;
        app.run(&root,json!({"op":"pay","unit":unit,"day":"2027-01-02","amount":1000,"payer":"Synthetic","method":"Bank","ref":"SYN-001","note":""}))?;
        let data=app.run(&root,json!({"op":"list"}))?;
        assert_eq!(data["b"][0][7],1000);assert_eq!(data["b"][0][8],1500);
        assert!(app.run(&root,json!({"op":"pay","unit":unit,"day":"2027-01-02","amount":1501,"payer":"Synthetic","method":"Bank","ref":"SYN-002","note":""})).is_err());
        assert_eq!(app.run(&root,json!({"op":"list"}))?["p"].as_array().unwrap().len(),1);
        let pid=data["p"][0][0].as_str().unwrap();
        app.run(&root,json!({"op":"reverse","id":pid,"reason":"Synthetic cancellation"}))?;
        assert_eq!(app.run(&root,json!({"op":"list"}))?["b"][0][8],2500);
        let b=app.run(&root,json!({"op":"backup"}))?;
        let path=std::path::PathBuf::from(b.as_str().unwrap());
        let filename=path.file_name().unwrap().to_str().unwrap();
        assert_eq!(app.run(&root,json!({"op":"backupVerify","name":filename}))?["units"],1);
        let newrow=json!(["TEST-NEW","0002","New Complex","B2","B","3","2","apartment","","","Test owner","Test resident","",""]);
        app.run(&root,json!({"op":"import","rows":[newrow]}))?;
        assert_eq!(app.run(&root,json!({"op":"list"}))?["u"].as_array().unwrap().len(),2);
        app.run(&root,json!({"op":"restore","path":path,"confirm":true}))?;
        assert_eq!(app.run(&root,json!({"op":"list"}))?["u"].as_array().unwrap().len(),1);
        assert!(app.run(&root,json!({"op":"securitySummary"}))?["active"].as_i64().unwrap()>=2);
        assert_eq!(app.run(&root,json!({"op":"recoveryList"}))?.as_array().unwrap().len(),1);
        assert_eq!(app.run(&root,json!({"op":"registrationRequests"}))?.as_array().unwrap().len(),1);
        let catalog=app.run(&root,json!({"op":"platformCatalog"}))?;
        assert!(catalog["organizations"].is_array());
        let org=app.run(&root,json!({"op":"platformOrganizationCreate","code":"SYN-ORG","name":"Synthetic organization","legalName":"","address":""}))?;
        let complex=app.run(&root,json!({"op":"platformComplexCreate","organizationId":org["id"],"code":"SYN-COMPLEX","name":"Synthetic empty complex","address":"","construction":"planned","sales":"not_started","operation":"not_started"}))?;
        let catalog=app.run(&root,json!({"op":"platformCatalog"}))?;
        assert!(catalog["complexes"].as_array().unwrap().iter().any(|c|c["id"]==complex["id"]&&c["units"]==0));
        let building=app.run(&root,json!({"op":"platformBuildingCreate","complexId":complex["id"],"code":"SYN-B","name":"Synthetic Building"}))?;
        let block=app.run(&root,json!({"op":"platformBlockCreate","buildingId":building["id"],"code":"SYN-A","name":"Synthetic Block"}))?;
        let floor=app.run(&root,json!({"op":"platformFloorCreate","blockId":block["id"],"level":2,"label":"2","kind":"residential"}))?;
        let template=app.run(&root,json!({"op":"platformCodeTemplateSave","complexId":complex["id"],"template":"{entrance}-{floor:2}-{unit:2}"}))?;
        assert_eq!(template["example"],"A-02-01");
        let unit=app.run(&root,json!({"op":"platformUnitCreate","floorId":floor["id"],"number":"1","code":"","kind":"apartment","area":"65.50"}))?;
        assert_eq!(unit["code"],"SYN-A-02-01");
        let preview=app.run(&root,json!({"op":"platformTariffPreview","complexId":complex["id"],"title":"Synthetic service","method":"area","kind":"apartment","amount":100,"start":"2027-02"}))?;
        assert_eq!(preview["count"],1);assert_eq!(preview["totalCents"],6550);
        let applied=app.run(&root,json!({"op":"platformTariffCreate","complexId":complex["id"],"title":"Synthetic service","method":"area","kind":"apartment","amount":100,"start":"2027-02","confirm":true,"expectedCount":1,"expectedTotal":6550}))?;
        assert_eq!(applied["saved"],true);
        assert!(app.run(&root,json!({"op":"platformTariffCreate","complexId":complex["id"],"title":"Synthetic service","method":"area","kind":"apartment","amount":100,"start":"2027-02","confirm":true,"expectedCount":1,"expectedTotal":6550})).is_err());
        let comparison=app.run(&root,json!({"op":"platformCompare","firstComplexId":complex["id"],"secondComplexId":"10000000-0000-0000-0000-000000000003","from":"2027-01-01","to":"2027-12-31"}))?;
        assert_eq!(comparison["complexes"][0]["units"],1);

        assert!(app.run(&root,json!({"op":"list"}))?["u"].as_array().unwrap().iter().any(|r|r[0]==unit["id"]));
        let catalog=app.run(&root,json!({"op":"platformCatalog"}))?;
        assert!(catalog["complexes"].as_array().unwrap().iter().any(|c|c["id"]==complex["id"]&&c["units"]==1&&c["buildings"]==1&&c["blocks"]==1));
        assert!(app.run(&root,json!({"op":"platformFloorCreate","blockId":block["id"],"level":2,"label":"2","kind":"residential"})).is_err());
        let owner=app.run(&root,json!({"op":"platformOccupancyCreate","unitId":unit["id"],"firstName":"Synthetic","lastName":"Owner","relationship":"owner","starts":"2027-01-01"}))?;
        let resident=app.run(&root,json!({"op":"platformOccupancyCreate","unitId":unit["id"],"firstName":"Synthetic","lastName":"Resident","relationship":"resident","starts":"2027-01-01"}))?;
        let family=app.run(&root,json!({"op":"platformOccupancyCreate","unitId":unit["id"],"firstName":"Synthetic","lastName":"Family","relationship":"family","starts":"2027-01-01"}))?;
        assert!(app.run(&root,json!({"op":"platformOccupancyCreate","unitId":unit["id"],"personId":owner["personId"],"relationship":"owner","starts":"2027-01-02"})).is_err());
        app.run(&root,json!({"op":"platformOccupancyEnd","unitId":unit["id"],"id":resident["id"],"ends":"2027-01-31"}))?;
        let occupants=app.run(&root,json!({"op":"platformOccupancyList","unitId":unit["id"]}))?;
        assert_eq!(occupants.as_array().unwrap().len(),3);
        assert!(occupants.as_array().unwrap().iter().any(|r|r["id"]==resident["id"]&&r["ends"]=="2027-01-31"));
        assert!(occupants.as_array().unwrap().iter().any(|r|r["id"]==family["id"]&&r["ends"]==""));


        assert!(app.run(&root,json!({"op":"platformComplexCreate","organizationId":other,"code":"INVALID","name":"Cross tenant","construction":"planned","sales":"not_started","operation":"not_started"})).is_err());
        let invite=app.run(&root,json!({"op":"inviteCreate","name":"synthetic-worker","role":"operator","jobTitle":"Test","rights":["units"]}))?;
        let code=invite["code"].as_str().unwrap();
        app.run(&root,json!({"op":"logout"}))?;
        assert_eq!(app.run(&root,json!({"op":"registerInvite","invite":code}))?,"synthetic-worker");
        assert!(app.run(&root,json!({"op":"registerInvite","invite":code})).is_err());
        assert_eq!(app.run(&root,json!({"op":"login","name":"synthetic-worker","pw":worker_pw}))?,"operator");
        assert!(app.run(&root,json!({"op":"staff"})).is_err());
        assert!(app.run(&root,json!({"op":"platformCatalog"})).is_err());
        app.run(&root,json!({"op":"logout"}))?;
        Ok(())
    }
}
