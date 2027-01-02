// PostgreSQL account and registration operations. Only trusted authenticated dispatcher calls admin().
use anyhow::{ensure,Result};
use argon2::{Argon2,PasswordHasher,PasswordVerifier,password_hash::phc::PasswordHash};
use postgres::Transaction;
use rand_core::{OsRng,RngCore};
use serde_json::{Value as V,json};
use sha2::{Digest,Sha256};
use std::{collections::BTreeSet,path::Path};
fn t(a:&V,k:&str)->String{a[k].as_str().unwrap_or_default().trim().to_owned()}
fn field(a:&V,k:&str,max:usize,required:bool)->Result<String>{let s=t(a,k);ensure!((!required||!s.is_empty())&&s.chars().count()<=max&&!s.chars().any(char::is_control),"Müraciət məlumatı düzgün deyil");Ok(s)}
fn password(a:&V,k:&str)->Result<String>{let s=a[k].as_str().unwrap_or_default();ensure!((10..=256).contains(&s.chars().count()),"Şifrə ən azı 10 simvol olmalıdır");Ok(Argon2::default().hash_password(s.as_bytes()).map_err(|_|anyhow::anyhow!("Şifrə"))?.to_string())}
fn rights(a:&V)->Result<Vec<String>>{let list:Vec<String>=serde_json::from_value(a["rights"].clone())?;let unique:BTreeSet<_>=list.iter().collect();ensure!(unique.len()==list.len()&&list.iter().all(|k|crate::access::ACTIONS.contains(&k.as_str())&&!matches!(k.as_str(),"audit"|"audit.export")),"İcazə yoxdur");Ok(list)}
fn digest(root:&Path,tenant:&str,code:&str)->Result<Vec<u8>>{
    ensure!(code.len()==8&&code.bytes().all(|b|b.is_ascii_digit()),"Dəvət kodu etibarsızdır");
    let raw=std::fs::read(root.join(format!("RahatPostgreSQL-Migration-{tenant}.key")))?;
    let mut key=crate::protect(&raw,false)?;
    let mut h=Sha256::new();h.update(b"rahat-pg-activation-v1");h.update(&key);h.update(code.as_bytes());key.fill(0);Ok(h.finalize().to_vec())
}
fn rows(tx:&mut Transaction<'_>,query:&str,args:&[&(dyn postgres::types::ToSql+Sync)])->Result<V>{
    Ok(json!(tx.query(query,args)?.iter().map(|r|serde_json::from_str::<V>(&r.get::<_,String>(0))).collect::<serde_json::Result<Vec<_>>>()?))
}
fn grant(tx:&mut Transaction<'_>,tenant:&str,staff:&str,actions:&[String])->Result<()>{
    for a in actions{tx.execute("INSERT INTO rahat.staff_global_grants(tenant_id,staff_id,action) VALUES(($1::text)::uuid,($2::text)::uuid,$3)",&[&tenant,&staff,&a])?;}Ok(())
}
fn audit(tx:&mut Transaction<'_>,tenant:&str,actor:Option<&str>,name:&str,op:&str,detail:&str)->Result<()>{
    tx.execute("INSERT INTO rahat.audit(tenant_id,actor_id,legacy_actor,action,detail) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4,$5)",&[&tenant,&actor,&name,&op,&detail])?;Ok(())
}

pub fn public(tx:&mut Transaction<'_>,root:&Path,tenant:&str,op:&str,a:&V)->Result<(V,bool)>{
    if op=="recoveryRequest" {
        let name=field(a,"name",100,true)?;
        let n=tx.execute("INSERT INTO rahat.recovery_requests(tenant_id,staff_id) SELECT tenant_id,id FROM rahat.staff WHERE tenant_id=($1::text)::uuid AND lower(username)=lower($2) ON CONFLICT DO NOTHING",&[&tenant,&name])?;
        if n>0{audit(tx,tenant,None,"Giriş ekranı","recoveryRequest","Şifrə bərpası müraciəti")?;}
        return Ok((json!(true),false));
    }
    if op=="registrationRequest"{
        ensure!(a.as_object().is_some_and(|o|o.keys().all(|k|matches!(k.as_str(),"op"|"demo"|"registry"|"name"|"first"|"last"|"father"|"pw"|"confirmPw"))),"Müraciət məlumatı düzgün deyil");
        let name=field(a,"name",100,true)?;let first=field(a,"first",100,true)?;let last=field(a,"last",100,true)?;let father=field(a,"father",100,true)?;
        ensure!(a["pw"]==a["confirmPw"],"Şifrələr eyni olmalıdır");let hash=password(a,"pw")?;
        let pending:i64=tx.query_one("SELECT count(*) FROM rahat.registration_requests WHERE tenant_id=($1::text)::uuid AND status='pending'",&[&tenant])?.get(0);ensure!(pending<200,"Müraciət limiti dolub");
        ensure!(tx.execute("INSERT INTO rahat.registration_requests(tenant_id,username,first_name,last_name,father_name,password_hash) SELECT ($1::text)::uuid,$2,$3,$4,$5,$6 WHERE NOT EXISTS(SELECT 1 FROM rahat.staff WHERE tenant_id=($1::text)::uuid AND lower(username)=lower($2)) ON CONFLICT DO NOTHING",&[&tenant,&name,&first,&last,&father,&hash])?==1,"Müraciət qəbul edilmədi");
        audit(tx,tenant,None,"Qeydiyyat","registrationRequest",&name)?;return Ok((json!(true),false));
    }
    ensure!(op=="registerInvite"&&a.as_object().is_some_and(|o|o.keys().all(|k|matches!(k.as_str(),"op"|"demo"|"registry"|"invite"))),"Dəvət kodu etibarsızdır");
    tx.execute("INSERT INTO rahat.activation_limits(tenant_id) VALUES(($1::text)::uuid) ON CONFLICT DO NOTHING",&[&tenant])?;
    let limits=tx.query_one("SELECT failed_attempts,coalesce(extract(epoch FROM window_start)::bigint,0),coalesce(extract(epoch FROM locked_until)::bigint,0) FROM rahat.activation_limits WHERE tenant_id=($1::text)::uuid FOR UPDATE",&[&tenant])?;
    let now=chrono::Utc::now().timestamp();let attempts:i32=limits.get(0);let window:i64=limits.get(1);let locked:i64=limits.get(2);ensure!(locked<=now,"Çox cəhd edilib. 5 dəqiqə sonra yenidən yoxlayın.");
    let d=digest(root,tenant,&t(a,"invite")).ok();
    let found=if let Some(d)=d{tx.query_opt("SELECT i.id::text,r.id::text,r.username,r.first_name,r.last_name,r.father_name,r.password_hash,i.role,i.grants::text,i.job_title FROM rahat.activation_invites i JOIN rahat.registration_requests r ON (r.tenant_id,r.id)=(i.tenant_id,i.request_id) JOIN rahat.staff s ON (s.tenant_id,s.id)=(i.tenant_id,i.issuer_id) WHERE i.tenant_id=($1::text)::uuid AND i.code_digest=$2 AND i.consumed_at IS NULL AND i.revoked_at IS NULL AND i.expires_at>CURRENT_TIMESTAMP AND r.status='approved' AND r.password_hash<>'' AND s.role='admin' AND s.active_status=1 FOR UPDATE OF i,r",&[&tenant,&d])?}else{None};
    let Some(r)=found else{
        let fresh=window<=now-300||window>now;let attempts=if fresh{1}else{attempts+1};let start=if fresh{now}else{window};let until=if attempts>=5{Some(now+300)}else{None};
        tx.execute("UPDATE rahat.activation_limits SET failed_attempts=$2,window_start=to_timestamp($3::bigint),locked_until=to_timestamp($4::bigint) WHERE tenant_id=($1::text)::uuid",&[&tenant,&attempts,&start,&until])?;return Ok((V::Null,true));
    };
    let iid:String=r.get(0);let rid:String=r.get(1);let username:String=r.get(2);let first:String=r.get(3);let last:String=r.get(4);let father:Option<String>=r.get(5);let hash:String=r.get(6);let role:String=r.get(7);let raw:String=r.get(8);let title:String=r.get(9);
    let actions:Vec<String>=serde_json::from_str(&raw)?;ensure!(matches!(role.as_str(),"operator"|"reviewer")&&!actions.is_empty()&&actions.iter().all(|a|crate::access::ACTIONS.contains(&a.as_str())&&!matches!(a.as_str(),"audit"|"audit.export")),"Dəvət kodu etibarsızdır");
    let sid:String=tx.query_one("INSERT INTO rahat.staff(tenant_id,username,password_hash,role,first_name,last_name,father_name,job_title) VALUES(($1::text)::uuid,$2,$3,$4,$5,$6,$7,$8) RETURNING id::text",&[&tenant,&username,&hash,&role,&first,&last,&father,&title])?.get(0);
    grant(tx,tenant,&sid,&actions)?;
    tx.execute("UPDATE rahat.activation_invites SET consumed_at=CURRENT_TIMESTAMP WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&iid])?;
    tx.execute("UPDATE rahat.registration_requests SET status='activated',password_hash='' WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&rid])?;
    tx.execute("UPDATE rahat.activation_limits SET failed_attempts=0,window_start=NULL,locked_until=NULL WHERE tenant_id=($1::text)::uuid",&[&tenant])?;
    audit(tx,tenant,Some(&sid),&username,"registration","Hesab aktivləşdirildi")?;Ok((json!(username),false))
}

pub fn admin(tx:&mut Transaction<'_>,root:&Path,tenant:&str,actor:&str,actor_name:&str,op:&str,a:&V,expires:i64)->Result<V>{
    match op{
        "staff"=>return rows(tx,"SELECT jsonb_build_array(s.username,s.role,coalesce((SELECT string_agg(action,',' ORDER BY action) FROM rahat.staff_global_grants g WHERE(g.tenant_id,g.staff_id)=(s.tenant_id,s.id)),''),coalesce(s.legacy_display,s.username),s.active_status,coalesce(to_char(s.created_at AT TIME ZONE 'UTC','YYYY-MM-DD HH24:MI:SS'),''),coalesce(to_char(s.last_login AT TIME ZONE 'UTC','YYYY-MM-DD HH24:MI:SS'),''),coalesce(s.first_name,''),coalesce(s.last_name,''),coalesce(s.job_title,''),s.session_hours)::text FROM rahat.staff s WHERE s.tenant_id=($1::text)::uuid ORDER BY s.username",&[&tenant]),
        "registrationRequests"=>return rows(tx,"SELECT jsonb_build_array(username,first_name,last_name,coalesce(father_name,''),extract(epoch FROM created_at)::bigint,status,CASE WHEN password_hash<>'' THEN 1 ELSE 0 END)::text FROM rahat.registration_requests WHERE tenant_id=($1::text)::uuid ORDER BY CASE status WHEN 'pending' THEN 0 ELSE 1 END,created_at DESC LIMIT 200",&[&tenant]),
        "recoveryList"=>return rows(tx,"SELECT jsonb_build_array(s.username,extract(epoch FROM r.requested_at)::bigint,coalesce(s.first_name,''),coalesce(s.last_name,''),s.role,s.active_status,coalesce(to_char(s.last_login AT TIME ZONE 'UTC','YYYY-MM-DD HH24:MI:SS'),''),coalesce(s.job_title,''))::text FROM rahat.recovery_requests r JOIN rahat.staff s ON (s.tenant_id,s.id)=(r.tenant_id,r.staff_id) WHERE r.tenant_id=($1::text)::uuid ORDER BY r.requested_at DESC LIMIT 200",&[&tenant]),
        "inviteList"=>return rows(tx,"SELECT jsonb_build_array(r.username,i.role,s.username,extract(epoch FROM i.created_at)::bigint,extract(epoch FROM i.expires_at)::bigint,CASE WHEN i.consumed_at IS NOT NULL OR i.legacy_used THEN 'İstifadə olunub' WHEN i.revoked_at IS NOT NULL THEN 'Ləğv edilib' WHEN i.expires_at<=CURRENT_TIMESTAMP THEN 'Müddəti bitib' ELSE 'Aktiv' END)::text FROM rahat.activation_invites i JOIN rahat.registration_requests r ON (r.tenant_id,r.id)=(i.tenant_id,i.request_id) JOIN rahat.staff s ON (s.tenant_id,s.id)=(i.tenant_id,i.issuer_id) WHERE i.tenant_id=($1::text)::uuid ORDER BY i.created_at DESC LIMIT 200",&[&tenant]),
        "securitySummary"=>{
            let r=tx.query_one("SELECT count(*) FILTER(WHERE active_status=1),count(*) FILTER(WHERE active_status=0),count(*) FILTER(WHERE active_status=2) FROM rahat.staff WHERE tenant_id=($1::text)::uuid",&[&tenant])?;
            let e=tx.query_one("SELECT count(*) FILTER(WHERE action='loginFailed'),count(*) FILTER(WHERE action='login') FROM rahat.audit WHERE tenant_id=($1::text)::uuid AND occurred_at>=CURRENT_TIMESTAMP-interval '1 day'",&[&tenant])?;
            return Ok(json!({"active":r.get::<_,i64>(0),"deactivated":r.get::<_,i64>(1),"blocked":r.get::<_,i64>(2),"failed24h":e.get::<_,i64>(0),"login24h":e.get::<_,i64>(1),"expiresAt":expires,"user":actor_name}));
        }
        "auditPage"=>{
            let q=format!("%{}%",t(a,"query"));let from=t(a,"from");let to=t(a,"to");let category=t(a,"category");let event=t(a,"event");
            ensure!(matches!(category.as_str(),""|"security"|"work"),"Audit kateqoriyası");
            if !from.is_empty(){crate::day(&from)?;}if !to.is_empty(){crate::day(&to)?;}
            let sec=["init","login","loginFailed","logout","sessionResume","sessionExpired","sessionInvalid","sessionPolicy","sessionRevoke","password","passwordChange","account","rights","user","inviteCreate","inviteRevoke","registrationRequest","registrationReject","recoveryRequest","registration","profile","accessDenied"];
            let select="FROM rahat.audit a LEFT JOIN rahat.staff s ON (s.tenant_id,s.id)=(a.tenant_id,a.actor_id) WHERE a.tenant_id=($1::text)::uuid AND (coalesce(s.username,a.legacy_actor,'') ILIKE $2 OR a.action ILIKE $2 OR coalesce(a.detail,'') ILIKE $2) AND ($3='' OR (a.occurred_at AT TIME ZONE 'Asia/Baku')::date>=NULLIF($3,'')::date) AND ($4='' OR (a.occurred_at AT TIME ZONE 'Asia/Baku')::date<=NULLIF($4,'')::date) AND ($5='' OR ($5='security' AND a.action=ANY($7::text[])) OR ($5='work' AND NOT a.action=ANY($7::text[]))) AND ($6='' OR a.action=$6)";
            let total:i64=tx.query_one(&format!("SELECT count(*) {select}"),&[&tenant,&q,&from,&to,&category,&event,&&sec[..]])?.get(0);
            let size=a["size"].as_i64().unwrap_or(40).clamp(1,20000);let offset=a["offset"].as_i64().unwrap_or(0).max(0);
            let out=rows(tx,&format!("SELECT jsonb_build_array(a.id,to_char(a.occurred_at AT TIME ZONE 'UTC','YYYY-MM-DD HH24:MI:SS'),coalesce(s.username,a.legacy_actor),a.action,a.detail)::text {select} ORDER BY a.id DESC LIMIT $8 OFFSET $9"),&[&tenant,&q,&from,&to,&category,&event,&&sec[..],&size,&offset])?;
            return Ok(json!({"total":total,"rows":out}));
        }
        _=>{}
    }
    let name=field(a,"name",100,true)?;
    if op=="registrationReject"{
        ensure!(tx.execute("UPDATE rahat.registration_requests SET status='rejected',password_hash='' WHERE tenant_id=($1::text)::uuid AND lower(username)=lower($2) AND status='pending'",&[&tenant,&name])?==1,"Müraciət tapılmadı");
    }else if op=="inviteCreate"{
        let role=field(a,"role",20,true)?;let title=field(a,"jobTitle",160,false)?;let actions=rights(a)?;ensure!(matches!(role.as_str(),"operator"|"reviewer")&&!actions.is_empty(),"İcazə yoxdur");
        let rid:String=tx.query_one("UPDATE rahat.registration_requests SET status='approved' WHERE tenant_id=($1::text)::uuid AND lower(username)=lower($2) AND status IN ('pending','approved') AND password_hash<>'' RETURNING id::text",&[&tenant,&name])?.get(0);
        tx.execute("UPDATE rahat.activation_invites SET revoked_at=CURRENT_TIMESTAMP WHERE tenant_id=($1::text)::uuid AND request_id=($2::text)::uuid AND consumed_at IS NULL AND revoked_at IS NULL",&[&tenant,&rid])?;
        let raw=serde_json::to_string(&actions)?;let expires=chrono::Utc::now().timestamp()+900;
        for _ in 0..32{
            let n=OsRng.next_u32();if n>=4_200_000_000{continue;}let code=format!("{:08}",n%100_000_000);let d=digest(root,tenant,&code)?;
            if tx.execute("INSERT INTO rahat.activation_invites(tenant_id,request_id,issuer_id,code_digest,role,grants,job_title,expires_at) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,$5,($6::text)::jsonb,$7,to_timestamp($8::bigint)) ON CONFLICT(tenant_id,code_digest) DO NOTHING",&[&tenant,&rid,&actor,&d,&role,&raw,&title,&expires])?==1{audit(tx,tenant,Some(actor),actor_name,op,&name)?;return Ok(json!({"name":name,"code":code,"expires":expires}));}
        }anyhow::bail!("Dəvət yaradıla bilmədi")
    }else if op=="inviteRevoke"{
        ensure!(tx.execute("UPDATE rahat.activation_invites i SET revoked_at=CURRENT_TIMESTAMP FROM rahat.registration_requests r WHERE (i.tenant_id,i.request_id)=(r.tenant_id,r.id) AND i.tenant_id=($1::text)::uuid AND lower(r.username)=lower($2) AND i.consumed_at IS NULL AND i.revoked_at IS NULL",&[&tenant,&name])?>0,"Aktiv dəvət yoxdur");
    }else if op=="user"{
        let role=field(a,"role",20,true)?;let first=field(a,"first",100,false)?;let last=field(a,"last",100,false)?;let title=field(a,"jobTitle",160,false)?;let hash=password(a,"pw")?;
        let actions=if a.get("rights").is_some(){rights(a)?}else{vec![]};ensure!(matches!(role.as_str(),"admin"|"operator"|"reviewer")&&(role!="admin"||actions.is_empty()),"İcazə yoxdur");
        let sid:String=tx.query_one("INSERT INTO rahat.staff(tenant_id,username,password_hash,role,first_name,last_name,job_title) VALUES(($1::text)::uuid,$2,$3,$4,$5,$6,$7) RETURNING id::text",&[&tenant,&name,&hash,&role,&first,&last,&title])?.get(0);grant(tx,tenant,&sid,&actions)?;
    }else{
        let r=tx.query_one("SELECT id::text,role FROM rahat.staff WHERE tenant_id=($1::text)::uuid AND username=$2 FOR UPDATE",&[&tenant,&name])?;let sid:String=r.get(0);let existing:String=r.get(1);
        ensure!(sid!=actor||op=="sessionPolicy","Öz administrator hesabınız qorunur");
        match op{
            "rights"=>{ensure!(existing!="admin","Administrator icazələri avtomatikdir");let actions=rights(a)?;tx.execute("DELETE FROM rahat.staff_global_grants WHERE tenant_id=($1::text)::uuid AND staff_id=($2::text)::uuid",&[&tenant,&sid])?;grant(tx,tenant,&sid,&actions)?;}
            "account"=>{let role=field(a,"role",20,true)?;let active=a["status"].as_i64().or_else(||a["active"].as_bool().map(|b|i64::from(b))).unwrap_or(-1);ensure!(matches!(role.as_str(),"admin"|"operator"|"reviewer")&&(0..=2).contains(&active),"Status düzgün deyil");let active=active as i16;
                tx.execute("UPDATE rahat.staff SET role=$3,active_status=$4 WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&sid,&role,&active])?;}
            "password"=>{let hash=password(a,"pw")?;tx.execute("UPDATE rahat.staff SET password_hash=$3 WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&sid,&hash])?;tx.execute("DELETE FROM rahat.recovery_requests WHERE tenant_id=($1::text)::uuid AND staff_id=($2::text)::uuid",&[&tenant,&sid])?;}
            "sessionPolicy"=>{let hours=a["hours"].as_i64().unwrap_or(0) as i32;ensure!(matches!(hours,1|8|12|24|48|72|168),"Sessiya müddəti");tx.execute("UPDATE rahat.staff SET session_hours=$3 WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&sid,&hours])?;}
            "sessionRevoke"=>ensure!(a["confirm"]==true,"Sessiyanın ləğvini təsdiqləyin"),
            _=>anyhow::bail!("Əməliyyat tanınmadı")
        }
        tx.execute("UPDATE rahat.staff SET revision=revision+1 WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&sid])?;
        tx.execute("UPDATE rahat.sessions SET revoked_at=CURRENT_TIMESTAMP WHERE tenant_id=($1::text)::uuid AND staff_id=($2::text)::uuid AND revoked_at IS NULL",&[&tenant,&sid])?;
    }
    audit(tx,tenant,Some(actor),actor_name,op,&name)?;Ok(V::Null)
}
pub fn profile_save(tx:&mut Transaction<'_>,tenant:&str,staff:&str,admin:bool,a:&V)->Result<()>{
    ensure!(a.get("name").is_none()&&a.get("role").is_none()&&a.get("rights").is_none(),"İcazə yoxdur");
    let first=field(a,"first",100,false)?;let last=field(a,"last",100,false)?;let title=field(a,"title",160,false)?;
    let avatar=a["avatar"].as_str().unwrap_or_default();ensure!(avatar.len()<=160000,"Şəkil çox böyükdür");
    if !avatar.is_empty(){let data=avatar.strip_prefix("data:image/jpeg;base64,").ok_or_else(||anyhow::anyhow!("Şəkil formatı"))?;ensure!(data.starts_with("/9j/")&&data.len()%4==0&&data.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'+'|b'/'|b'=')),"Şəkil formatı");}
    tx.execute("UPDATE rahat.staff SET first_name=$3,last_name=$4,job_title=CASE WHEN $5 THEN $6 ELSE job_title END,avatar=$7 WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&staff,&first,&last,&admin,&title,&&avatar.as_bytes()[..]])?;Ok(())
}
pub fn change(tx:&mut Transaction<'_>,tenant:&str,staff:&str,a:&V)->Result<()>{
    let current:String=tx.query_one("SELECT password_hash FROM rahat.staff WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid FOR UPDATE",&[&tenant,&staff])?.get(0);
    ensure!(PasswordHash::new(&current).is_ok_and(|hash|Argon2::default().verify_password(a["old"].as_str().unwrap_or_default().as_bytes(),&hash).is_ok()),"Şifrə yanlışdır");
    let hash=password(a,"pw")?;tx.execute("UPDATE rahat.staff SET password_hash=$3,revision=revision+1 WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&staff,&hash])?;
    tx.execute("UPDATE rahat.sessions SET revoked_at=CURRENT_TIMESTAMP WHERE tenant_id=($1::text)::uuid AND staff_id=($2::text)::uuid AND revoked_at IS NULL",&[&tenant,&staff])?;Ok(())
}
