// Map a verified, encrypted legacy import into the operational hierarchy.
// Keep the immutable staging rows and source backup until application cutover is verified.
use aes_gcm::{
    aead::{Aead, AeadCore, Payload},
    Aes256Gcm, KeyInit, Nonce,
};
use anyhow::{ensure, Result};
use postgres::{Client, Transaction};
use rand_core::OsRng;
use rusqlite::{Connection, OpenFlags, Row};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::Path};

type Map = BTreeMap<String, String>;
fn t(r: &Row<'_>, i: usize) -> rusqlite::Result<String> {
    Ok(r.get::<_, Option<String>>(i)?.unwrap_or_default())
}
fn val(v: &str) -> Option<&str> {
    if v.trim().is_empty() {
        None
    } else {
        Some(v)
    }
}
fn id(row: postgres::Row) -> String {
    row.get(0)
}
fn kind(raw: &str) -> &'static str {
    let s = raw.to_lowercase();
    if s.contains("ofis") {
        "office"
    } else if s.contains("mənzil") || s.contains("menzil") || s.contains("apartment") {
        "apartment"
    } else if s.contains("mağaza") {
        "shop"
    } else if s.contains("anbar") {
        "storage"
    } else {
        "other"
    }
}
fn status(raw: &str) -> &'static str {
    let s = raw.to_lowercase();
    if s.contains("satılıb") || s.contains("satilib") || s.contains("sold") {
        "sold"
    } else if s.contains("occupied") {
        "occupied"
    } else {
        "available"
    }
}
fn seal(cipher: &Aes256Gcm, aad: &str, plain: &[u8]) -> Result<Vec<u8>> {
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let encrypted = cipher
        .encrypt(
            &nonce,
            Payload {
                msg: plain,
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| anyhow::anyhow!("Encryption failed"))?;
    let mut out = nonce.to_vec();
    out.extend(encrypted);
    Ok(out)
}
fn verify(cipher: &Aes256Gcm, aad: &str, expected: &[u8], stored: &[u8]) -> Result<()> {
    ensure!(stored.len() >= 28, "Invalid encrypted value");
    let mut raw = cipher
        .decrypt(
            Nonce::from_slice(&stored[..12]),
            Payload {
                msg: &stored[12..],
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| anyhow::anyhow!("Stored value authentication failed"))?;
    let same = raw == expected;
    raw.fill(0);
    ensure!(same, "Stored value differs");
    Ok(())
}
fn n(db: &Connection, table: &str) -> Result<i64> {
    Ok(db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))?)
}
fn pg_count(tx: &mut Transaction<'_>, table: &str, tenant: &str) -> Result<i64> {
    Ok(tx
        .query_one(
            &format!("SELECT count(*) FROM rahat.{table} WHERE tenant_id=($1::text)::uuid"),
            &[&tenant],
        )?
        .get(0))
}
fn unit_data(
    tx: &mut Transaction<'_>,
    src: &Connection,
    tenant: &str,
    org: &str,
) -> Result<(Map, Map)> {
    let mut units = Map::new();
    let mut complexes = Map::new();
    let mut buildings: BTreeMap<(String, String), String> = BTreeMap::new();
    let mut entrances: BTreeMap<(String, String, String), String> = BTreeMap::new();
    let mut floors: BTreeMap<(String, String, String, i32), String> = BTreeMap::new();
    let mut floor_types: BTreeMap<(String, String, String, i32), (bool, bool)> = BTreeMap::new();
    let mut st = src.prepare("SELECT complex,building,block,floor,kind FROM units")?;
    let mut rs = st.query([])?;
    while let Some(r) = rs.next()? {
        let level: i32 = t(r, 3)?.trim().parse()?;
        let key = (t(r, 0)?, t(r, 1)?, t(r, 2)?, level);
        let nonres = kind(&t(r, 4)?) != "apartment";
        let f = floor_types.entry(key).or_default();
        if nonres {
            f.1 = true
        } else {
            f.0 = true
        };
    }
    let mut st=src.prepare("SELECT id,code,complex,building,block,floor,num,kind,area,state,owner,resident,phone,username FROM units ORDER BY id")?;
    let mut rs = st.query([])?;
    while let Some(r) = rs.next()? {
        let legacy = t(r, 0)?;
        let code = t(r, 1)?;
        let complex = t(r, 2)?;
        let building = t(r, 3)?;
        let block = t(r, 4)?;
        let label = t(r, 5)?;
        let level: i32 = label.trim().parse()?;
        let number = t(r, 6)?;
        let raw_kind = t(r, 7)?;
        let area = t(r, 8)?;
        let raw_state = t(r, 9)?;
        let owner = t(r, 10)?;
        let resident = t(r, 11)?;
        let phone = t(r, 12)?;
        let username = t(r, 13)?;
        ensure!(
            [&legacy, &complex, &building, &block, &label, &number]
                .iter()
                .all(|s| !s.trim().is_empty()),
            "Incomplete property identity"
        );
        let cid = if let Some(x) = complexes.get(&complex) {
            x.clone()
        } else {
            let x=id(tx.query_one("INSERT INTO rahat.complexes(tenant_id,organization_id,code,name) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$3) RETURNING id::text",&[&tenant,&org,&complex])?);
            complexes.insert(complex.clone(), x.clone());
            x
        };
        let bkey = (complex.clone(), building.clone());
        let bid = if let Some(x) = buildings.get(&bkey) {
            x.clone()
        } else {
            let x=id(tx.query_one("INSERT INTO rahat.buildings(tenant_id,complex_id,code,name) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$3) RETURNING id::text",&[&tenant,&cid,&building])?);
            buildings.insert(bkey, x.clone());
            x
        };
        let ekey = (complex.clone(), building.clone(), block.clone());
        let eid = if let Some(x) = entrances.get(&ekey) {
            x.clone()
        } else {
            let x=id(tx.query_one("INSERT INTO rahat.entrances(tenant_id,complex_id,building_id,code,name) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,$4) RETURNING id::text",&[&tenant,&cid,&bid,&block])?);
            entrances.insert(ekey, x.clone());
            x
        };
        let fkey = (complex.clone(), building.clone(), block.clone(), level);
        let fid = if let Some(x) = floors.get(&fkey) {
            x.clone()
        } else {
            let f = floor_types[&fkey];
            let fk = match f {
                (true, true) => "mixed",
                (true, false) => "residential",
                _ => "commercial",
            };
            let x=id(tx.query_one("INSERT INTO rahat.floors(tenant_id,complex_id,entrance_id,level,label,kind) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,$5,$6) RETURNING id::text",&[&tenant,&cid,&eid,&level,&label,&fk])?);
            floors.insert(fkey, x.clone());
            x
        };
        let normalized_area = area.trim().replace(',', ".");
        let area_value = if normalized_area
            .parse::<f64>()
            .ok()
            .is_some_and(|a| a.is_finite() && a >= 0.0)
        {
            Some(normalized_area.as_str())
        } else {
            None
        };
        let property_status = status(&format!("{raw_kind} {raw_state}"));
        let uid=id(tx.query_one("INSERT INTO rahat.units(tenant_id,complex_id,floor_id,number,code,kind,area_m2,status,legacy_id,legacy_code,legacy_kind,legacy_state,legacy_area,legacy_owner,legacy_resident,legacy_phone,legacy_username) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,$5,$6,($7::text)::numeric,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17) RETURNING id::text",&[&tenant,&cid,&fid,&number,&val(&code),&kind(&raw_kind),&area_value,&property_status,&legacy,&code,&raw_kind,&raw_state,&area,&owner,&resident,&phone,&username])?);
        ensure!(
            units.insert(legacy, uid.clone()).is_none(),
            "Duplicate legacy property ID"
        );
        // Original rows have unstructured names; retain exactly, don't guess first/last name or dates.
        for (display, rel) in [(&owner, "owner"), (&resident, "resident")] {
            if display.trim().is_empty() {
                continue;
            }
            let person=id(tx.query_one("INSERT INTO rahat.people(tenant_id,first_name,last_name,display_name) VALUES(($1::text)::uuid,'','',$2) RETURNING id::text",&[&tenant,&display])?);
            tx.execute("INSERT INTO rahat.occupancy(tenant_id,unit_id,person_id,relationship,starts_on) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,NULL)",&[&tenant,&uid,&person,&rel])?;
        }
    }
    let mut st = src.prepare("SELECT uid,unit,slot,permission FROM cards")?;
    let mut rs = st.query([])?;
    while let Some(r) = rs.next()? {
        let uid = t(r, 0)?;
        let old = t(r, 1)?;
        let slot = r.get::<_, Option<i32>>(2)?;
        let permission = t(r, 3)?;
        let unit = units
            .get(&old)
            .ok_or_else(|| anyhow::anyhow!("Card property link not found"))?;
        tx.execute("INSERT INTO rahat.cards(tenant_id,complex_id,unit_id,uid,slot,permission) SELECT tenant_id,complex_id,id,$3,$4,$5 FROM rahat.units WHERE tenant_id=($1::text)::uuid AND id=($2::text)::uuid",&[&tenant,&unit,&uid,&slot,&permission])?;
    }
    ensure!(
        pg_count(tx, "units", tenant)? == n(src, "units")?,
        "Property count mismatch"
    );
    ensure!(
        pg_count(tx, "cards", tenant)? == n(src, "cards")?,
        "Resident card count mismatch"
    );
    println!(
        "Mapped properties: {}; resident cards: {}",
        units.len(),
        n(src, "cards")?
    );
    Ok((units, complexes))
}

fn staff_data(tx: &mut Transaction<'_>, src: &Connection, tenant: &str) -> Result<Map> {
    let mut staff = Map::new();
    let mut st=src.prepare("SELECT u.name,u.hash,u.role,s.display,coalesce(s.active,1),s.created,s.last_login,coalesce(s.revision,0),p.first_name,p.last_name,p.job_title,p.avatar,coalesce(sp.hours,24),c.father FROM users u LEFT JOIN staff_info s ON s.name=u.name LEFT JOIN staff_profile p ON p.name=u.name LEFT JOIN staff_session_policy sp ON sp.name=u.name LEFT JOIN staff_request_credentials c ON c.name=u.name")?;
    let mut rs = st.query([])?;
    while let Some(r) = rs.next()? {
        let name = t(r, 0)?;
        let hash = t(r, 1)?;
        let role = t(r, 2)?;
        let display = t(r, 3)?;
        let active = r.get::<_, i16>(4)?;
        let created = t(r, 5)?;
        let last = t(r, 6)?;
        let rev = r.get::<_, i64>(7)?;
        let first = t(r, 8)?;
        let last_name = t(r, 9)?;
        let title = t(r, 10)?;
        let avatar = t(r, 11)?;
        let hours = r.get::<_, i32>(12)?;
        let father = t(r, 13)?;
        let sid=id(tx.query_one("INSERT INTO rahat.staff(tenant_id,username,password_hash,role,legacy_display,active_status,created_at,last_login,revision,first_name,last_name,job_title,avatar,session_hours,father_name) VALUES(($1::text)::uuid,$2,$3,$4,$5,$6,coalesce(($7::text)::timestamp AT TIME ZONE 'UTC',CURRENT_TIMESTAMP),($8::text)::timestamp AT TIME ZONE 'UTC',$9,$10,$11,$12,$13,$14,$15) RETURNING id::text",&[&tenant,&name,&hash,&role,&display,&active,&val(&created),&val(&last),&rev,&first,&last_name,&title,&&avatar.as_bytes()[..],&hours,&father])?);
        staff.insert(name, sid);
    }
    let mut st = src.prepare("SELECT name,action FROM rights")?;
    let mut rs = st.query([])?;
    while let Some(r) = rs.next()? {
        let name = t(r, 0)?;
        let action = t(r, 1)?;
        let sid = staff
            .get(&name)
            .ok_or_else(|| anyhow::anyhow!("Invalid staff grant"))?;
        tx.execute("INSERT INTO rahat.staff_global_grants(tenant_id,staff_id,action) VALUES(($1::text)::uuid,($2::text)::uuid,$3)",&[&tenant,&sid,&action])?;
    }
    let mut requests = Map::new();
    let mut st=src.prepare("SELECT r.name,r.first_name,r.last_name,r.created,r.status,c.father,c.pass_hash FROM staff_requests r LEFT JOIN staff_request_credentials c ON c.name=r.name")?;
    let mut rs = st.query([])?;
    while let Some(r) = rs.next()? {
        let name = t(r, 0)?;
        let first = t(r, 1)?;
        let last = t(r, 2)?;
        let created = r.get::<_, i64>(3)?;
        let state = t(r, 4)?;
        let father = t(r, 5)?;
        let hash = t(r, 6)?;
        let rid=id(tx.query_one("INSERT INTO rahat.registration_requests(tenant_id,username,first_name,last_name,father_name,password_hash,status,created_at) VALUES(($1::text)::uuid,$2,$3,$4,$5,$6,$7,to_timestamp($8::bigint)) RETURNING id::text",&[&tenant,&name,&first,&last,&father,&hash,&state,&created])?);
        requests.insert(name.to_lowercase(), rid);
    }
    let mut st=src.prepare("SELECT code_hash,name,role,rights,job_title,issuer,expires,created,used,revoked FROM staff_invites")?;
    let mut rs = st.query([])?;
    while let Some(r) = rs.next()? {
        let digest = t(r, 0)?;
        let name = t(r, 1)?;
        let role = t(r, 2)?;
        let rights = t(r, 3)?;
        let title = t(r, 4)?;
        let issuer = t(r, 5)?;
        let expires = r.get::<_, i64>(6)?;
        let created = r.get::<_, i64>(7)?;
        let used = r.get::<_, i64>(8)? != 0;
        let revoked = r.get::<_, i64>(9)? != 0;
        let rid = requests
            .get(&name.to_lowercase())
            .ok_or_else(|| anyhow::anyhow!("Missing request"))?;
        let sid = staff
            .get(&issuer)
            .ok_or_else(|| anyhow::anyhow!("Missing issuer"))?;
        // Expire all legacy tokens on cutover; the old token secret is not reused.
        tx.execute("INSERT INTO rahat.activation_invites(tenant_id,request_id,issuer_id,code_digest,role,grants,job_title,created_at,expires_at,revoked_at,legacy_used,legacy_revoked) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,decode($4,'hex'),$5,($6::text)::jsonb,$7,to_timestamp($8::bigint),to_timestamp($9::bigint),CURRENT_TIMESTAMP,$10,$11)",&[&tenant,&rid,&sid,&digest,&role,&rights,&title,&created,&expires,&used,&revoked])?;
    }
    let mut st = src.prepare("SELECT name,created FROM staff_recovery")?;
    let mut rs = st.query([])?;
    while let Some(r) = rs.next()? {
        let name = t(r, 0)?;
        let stamp = r.get::<_, i64>(1)?;
        let sid = staff
            .get(&name)
            .ok_or_else(|| anyhow::anyhow!("Missing recovery staff"))?;
        tx.execute("INSERT INTO rahat.recovery_requests(tenant_id,staff_id,requested_at) VALUES(($1::text)::uuid,($2::text)::uuid,to_timestamp($3::bigint))",&[&tenant,&sid,&stamp])?;
    }
    let (attempts, window, locked): (i32, i64, i64) = src.query_row(
        "SELECT attempts,window_start,locked_until FROM staff_activation_state WHERE id=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    tx.execute("INSERT INTO rahat.activation_limits(tenant_id,failed_attempts,window_start,locked_until) VALUES(($1::text)::uuid,$2,to_timestamp(NULLIF($3::bigint,0)),to_timestamp(NULLIF($4::bigint,0)))",&[&tenant,&attempts,&window,&locked])?;
    let enrollment = src.query_row(
        "SELECT coalesce(max(permitted),0) FROM enrollment",
        [],
        |r| r.get::<_, i64>(0),
    )? != 0;
    tx.execute("INSERT INTO rahat.registration_policy(tenant_id,enrollment_enabled) VALUES(($1::text)::uuid,$2)",&[&tenant,&enrollment])?;
    let (hours, last): (i32, i64) = src.query_row(
        "SELECT hours,last_success FROM backup_policy WHERE id=1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    tx.execute("INSERT INTO rahat.archive_policy(tenant_id,interval_hours,last_success) VALUES(($1::text)::uuid,$2,to_timestamp(NULLIF($3::bigint,0)))",&[&tenant,&hours,&last])?;
    ensure!(
        pg_count(tx, "staff", tenant)? == n(src, "users")?
            && pg_count(tx, "staff_global_grants", tenant)? == n(src, "rights")?
            && pg_count(tx, "registration_requests", tenant)? == n(src, "staff_requests")?
            && pg_count(tx, "recovery_requests", tenant)? == n(src, "staff_recovery")?
            && pg_count(tx, "activation_invites", tenant)? == n(src, "staff_invites")?,
        "Staff migration count mismatch"
    );
    println!(
        "Mapped staff and registration history: {} user accounts.",
        staff.len()
    );
    Ok(staff)
}

fn snapshot_assets(
    tx: &mut Transaction<'_>,
    tenant: &str,
    complex: &str,
    v: &serde_json::Value,
) -> Result<()> {
    let mut admin = 0i64;
    let mut devices = 0i64;
    let mut groups = 0i64;
    let s = |row: &serde_json::Value, i: usize| row[i].as_str().unwrap_or_default().to_string();
    for row in v["tables"]["Admin kartları"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let uid = s(row, 2);
        let permission = s(row, 7);
        ensure!(!uid.trim().is_empty(), "Missing admin card UID");
        // Administrative cards are classified separately and never assigned to resident units.
        tx.execute("INSERT INTO rahat.cards(tenant_id,complex_id,uid,permission,category) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4,'admin')",&[&tenant,&complex,&uid,&permission])?;
        admin += 1;
    }
    for row in v["tables"]["Cihazlar"].as_array().into_iter().flatten() {
        let location = s(row, 1);
        let inventory = s(row, 2);
        let model = s(row, 4);
        let name = s(row, 5);
        let ip = s(row, 6);
        let mac = s(row, 7);
        let protocol = s(row, 9);
        let state = s(row, 10);
        let valid_ip = ip
            .trim()
            .parse::<std::net::IpAddr>()
            .ok()
            .map(|x| x.to_string());
        let hex = mac
            .chars()
            .filter(|c| c.is_ascii_hexdigit())
            .collect::<String>();
        // Keep the exact original identifiers in legacy_details; don't guess a malformed MAC.
        let valid_mac = if mac
            .chars()
            .all(|c| c.is_ascii_hexdigit() || matches!(c, ':' | '-' | ' '))
            && hex.len() == 12
        {
            Some(hex)
        } else {
            None
        };
        let raw = row.to_string();
        tx.execute("INSERT INTO rahat.access_devices(tenant_id,complex_id,name,model,address,mac,protocol,location,status,legacy_inventory,legacy_details) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4,($5::text)::inet,($6::text)::macaddr,$7,$8,$9,$10,($11::text)::jsonb)",&[&tenant,&complex,&name,&model,&valid_ip,&valid_mac,&protocol,&location,&state,&inventory,&raw])?;
        devices += 1;
    }
    for row in v["tables"]["Giriş qrupları"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let name = s(row, 2);
        let raw = row.to_string();
        ensure!(!name.trim().is_empty(), "Missing access group name");
        tx.execute("INSERT INTO rahat.access_zones(tenant_id,complex_id,name,zone_kind,legacy_details) VALUES(($1::text)::uuid,($2::text)::uuid,$3,'other',($4::text)::jsonb)",&[&tenant,&complex,&name,&raw])?;
        groups += 1;
    }
    ensure!(tx.query_one("SELECT count(*) FROM rahat.cards WHERE tenant_id=($1::text)::uuid AND category='admin'",&[&tenant])?.get::<_,i64>(0)==admin && pg_count(tx,"access_devices",tenant)?==devices && pg_count(tx,"access_zones",tenant)?==groups,"Snapshot asset count mismatch");
    println!("Mapped {admin} admin cards, {devices} devices and {groups} access groups; no device commands sent.");
    Ok(())
}

fn documents(
    tx: &mut Transaction<'_>,
    src: &Connection,
    tenant: &str,
    complex: &str,
    units: &Map,
    cipher: &Aes256Gcm,
) -> Result<()> {
    let raw: String = src.query_row("SELECT body FROM snapshot WHERE id=1", [], |r| r.get(0))?;
    let v: serde_json::Value = serde_json::from_str(&raw)?;
    let docs = v["docs"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Document index missing"))?;
    let accounts = v["tables"]["Hesab girişləri"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Account index missing"))?;
    snapshot_assets(tx, tenant, complex, &v)?;
    ensure!(docs.len() == accounts.len(), "Account document mismatch");
    let aad = format!("{tenant}/{complex}/snapshot");
    let encrypted = seal(cipher, &aad, raw.as_bytes())?;
    let s=tx.query_one("INSERT INTO rahat.imported_snapshots(tenant_id,complex_id,payload_encrypted,key_version) VALUES(($1::text)::uuid,($2::text)::uuid,$3,1) RETURNING payload_encrypted",&[&tenant,&complex,&encrypted])?.get::<_,Vec<u8>>(0);
    verify(cipher, &aad, raw.as_bytes(), &s)?;
    let mut st = src.prepare("SELECT idx,body FROM documents ORDER BY idx")?;
    let mut rs = st.query([])?;
    let mut count = 0usize;
    while let Some(r) = rs.next()? {
        let idx = r.get::<_, usize>(0)?;
        let encrypted_old = r.get::<_, Vec<u8>>(1)?;
        ensure!(idx == count && idx < docs.len(), "Document index mismatch");
        let mut plain = crate::legacy_crypto::unprotect(&encrypted_old)?;
        let hash = Sha256::digest(&plain);
        let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        ensure!(
            plain.starts_with(b"%PDF-") && docs[idx][1].as_str() == Some(&hex),
            "Document integrity mismatch"
        );
        let old = accounts[idx][0].as_str().unwrap_or_default();
        let unit = units.get(old);
        let filename = docs[idx][0]
            .as_str()
            .unwrap_or_default()
            .rsplit(['/', '\\'])
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or("document.pdf");
        let aad = format!("{tenant}/{complex}/document/{idx}");
        let encrypted = seal(cipher, &aad, &plain)?;
        let index = idx as i64;
        let stored=tx.query_one("INSERT INTO rahat.documents(tenant_id,complex_id,unit_id,title,media_type,encrypted_body,legacy_index,key_version,content_sha256) VALUES(($1::text)::uuid,($2::text)::uuid,($3::text)::uuid,$4,'application/pdf',$5,$6,1,$7) RETURNING encrypted_body",&[&tenant,&complex,&unit,&filename,&encrypted,&index,&&hash[..]])?.get::<_,Vec<u8>>(0);
        let result = verify(cipher, &aad, &plain, &stored);
        plain.fill(0);
        result?;
        count += 1;
    }
    ensure!(
        count == docs.len() && pg_count(tx, "documents", tenant)? == n(src, "documents")?,
        "Document count mismatch"
    );
    let mut st = src.prepare("SELECT idx,identity,secret FROM initial_codes ORDER BY idx")?;
    let mut rs = st.query([])?;
    while let Some(r) = rs.next()? {
        let idx = r.get::<_, i64>(0)?;
        let identity = t(r, 1)?;
        let encrypted_old = r.get::<_, Option<Vec<u8>>>(2)?;
        let aad = format!("{tenant}/{complex}/initial/{idx}");
        let (encrypted, version) = if let Some(e) = encrypted_old {
            let mut plain = crate::legacy_crypto::unprotect(&e)?;
            let enc = seal(cipher, &aad, &plain)?;
            verify(cipher, &aad, &plain, &enc)?;
            plain.fill(0);
            (Some(enc), Some(1i32))
        } else {
            (None, None)
        };
        tx.execute("INSERT INTO rahat.initial_codes(tenant_id,complex_id,legacy_index,legacy_identity,encrypted_value,key_version) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4,$5,$6)",&[&tenant,&complex,&idx,&identity,&encrypted,&version])?;
    }
    ensure!(
        pg_count(tx, "initial_codes", tenant)? == n(src, "initial_codes")?,
        "Initial code count mismatch"
    );
    println!(
        "Mapped and encrypted {count} PDF documents and {} initial codes.",
        n(src, "initial_codes")?
    );
    Ok(())
}

fn audit(tx: &mut Transaction<'_>, src: &Connection, tenant: &str, staff: &Map) -> Result<()> {
    let mut st = src.prepare("SELECT stamp,actor,action,detail FROM audit ORDER BY id")?;
    let mut rs = st.query([])?;
    while let Some(r) = rs.next()? {
        let stamp = t(r, 0)?;
        let actor = t(r, 1)?;
        let action = t(r, 2)?;
        let detail = t(r, 3)?;
        let sid = staff.get(&actor);
        tx.execute("INSERT INTO rahat.audit(tenant_id,actor_id,legacy_actor,action,detail,occurred_at) VALUES(($1::text)::uuid,($2::text)::uuid,$3,$4,$5,($6::text)::timestamp AT TIME ZONE 'UTC')",&[&tenant,&sid,&actor,&action,&detail,&stamp])?;
    }
    ensure!(
        pg_count(tx, "audit", tenant)? == n(src, "audit")?,
        "Audit count mismatch"
    );
    Ok(())
}

pub fn map(
    db: &mut Client,
    source: &Path,
    tenant: &str,
    organization: &str,
    key: &[u8; 32],
) -> Result<()> {
    let source_hash = crate::legacy_stage::source_hash(source)?;
    let src = Connection::open_with_flags(source, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    src.execute_batch("PRAGMA query_only=ON; BEGIN")?;
    let mut tx = db.transaction()?;
    tx.query_one(
        "SELECT set_config('rahat.tenant_id',($1::text)::uuid::text,true)",
        &[&tenant],
    )?;
    ensure!(
        tx.query_one("SELECT max(version) FROM rahat.schema_versions", &[])?
            .get::<_, i32>(0)
            >= 4,
        "Domain mapping schema missing"
    );
    let run:String=tx.query_one("SELECT id::text FROM rahat.migration_runs WHERE tenant_id=($1::text)::uuid AND source_digest=$2 AND status='pending'",&[&tenant,&source_hash])?.get(0);
    ensure!(tx.query_one("SELECT count(*) FROM rahat.legacy_tables WHERE tenant_id=($1::text)::uuid AND migration_id=($2::text)::uuid",&[&tenant,&run])?.get::<_,i64>(0)==26,"Staging incomplete");
    for table in [
        "organizations",
        "units",
        "cards",
        "staff",
        "documents",
        "audit",
        "imported_snapshots",
    ] {
        ensure!(
            pg_count(&mut tx, table, tenant)? == 0,
            "Target domain table is not empty"
        );
    }
    // These operational tables are empty in the current verified source. Fail rather than silently discard future nonempty records.
    for table in [
        "services",
        "bills",
        "payments",
        "parts",
        "mirror",
        "codes",
        "approved_access",
        "rfid_intake",
    ] {
        ensure!(
            n(&src, table)? == 0,
            "Additional legacy operation mapping required"
        );
    }
    let org=id(tx.query_one("INSERT INTO rahat.organizations(tenant_id,name,code) VALUES(($1::text)::uuid,$2,'LEGACY-ORG') RETURNING id::text",&[&tenant,&organization])?);
    let (units, complexes) = unit_data(&mut tx, &src, tenant, &org)?;
    ensure!(
        complexes.len() == 1,
        "Snapshot association requires one unambiguous legacy complex"
    );
    let complex = complexes.values().next().unwrap();
    let staff = staff_data(&mut tx, &src, tenant)?;
    let cipher =
        Aes256Gcm::new_from_slice(key).map_err(|_| anyhow::anyhow!("Invalid encryption key"))?;
    documents(&mut tx, &src, tenant, complex, &units, &cipher)?;
    audit(&mut tx, &src, tenant, &staff)?;
    ensure!(
        crate::legacy_stage::source_hash(source)? == source_hash,
        "Source changed"
    );
    // Still pending until application operations and user acceptance complete.
    tx.commit()?;
    println!("Operational domain rows committed; application cutover is pending.");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn fresh_nonce_and_authenticated_payload() -> Result<()> {
        let cipher = Aes256Gcm::new(&Aes256Gcm::generate_key(&mut OsRng));
        let a = seal(&cipher, "synthetic-aad", b"synthetic")?;
        let b = seal(&cipher, "synthetic-aad", b"synthetic")?;
        assert_ne!(&a[..12], &b[..12]);
        verify(&cipher, "synthetic-aad", b"synthetic", &a)?;
        verify(&cipher, "synthetic-aad", b"synthetic", &b)?;
        assert!(verify(&cipher, "other-tenant-aad", b"synthetic", &a).is_err());
        let mut altered = a.clone();
        *altered.last_mut().unwrap() ^= 1;
        assert!(verify(&cipher, "synthetic-aad", b"synthetic", &altered).is_err());
        Ok(())
    }
    use super::*;
    #[test]
    #[ignore = "requires disposable PostgreSQL instance"]
    fn full_domain_fixture() -> Result<()> {
        let user = std::env::var("RAHAT_PG_USER")?;
        let password = std::env::var("RAHAT_PG_PASSWORD")?;
        let port = std::env::var("RAHAT_PG_PORT")?.parse()?;
        let path = std::env::var_os("RAHAT_PG_TEST_SOURCE")
            .ok_or_else(|| anyhow::anyhow!("Fixture path missing"))?;
        let path = Path::new(&path);
        ensure!(!path.exists());
        let src = Connection::open(path)?;
        src.execute_batch(include_str!("../schema.sql"))?;
        src.execute_batch("INSERT INTO units(id,code,complex,building,block,floor,num,kind,owner,resident) VALUES('u1','0001','Synthetic','B1','A','2','1','apartment / sold','Owner','Resident'),('u2','0001','Synthetic','B2','A','2','1','apartment','Owner2',''),('u3','','Synthetic','B3','A','1','1','office','',''); INSERT INTO cards VALUES('000000001','u1',1,'TEST'); INSERT INTO users VALUES('demo','synthetic_hash','admin'); INSERT INTO staff_info VALUES('demo','Demo',1,'2027-01-01 10:00:00','2027-01-01 11:00:00',0); INSERT INTO rights VALUES('demo','units'); INSERT INTO staff_requests VALUES('employee','First','Last',123456,'activated'); INSERT INTO staff_request_credentials VALUES('employee','Father','synthetic'); INSERT INTO staff_invites VALUES('abcd','employee','operator','[]','Test','demo',123500,123456,1,0); INSERT INTO staff_recovery VALUES('demo',123456); INSERT INTO audit(actor,action,detail) VALUES('demo','test','Synthetic');")?;
        let pdf = b"%PDF-1.4 synthetic migration exercise";
        let hash: String = Sha256::digest(pdf)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let mock = serde_json::json!({"docs":[["synthetic.pdf",hash]],"tables":{"Hesab girişləri":[["u1"]],"Admin kartları":[["","active","000098","","","","","admin"]],"Cihazlar":[["A","Entrance","INV","","Model","Device","127.0.0.1","001122334455","","MQTT","online"]],"Giriş qrupları":[["A","1","Example Zone"]] }});
        src.execute("INSERT INTO snapshot VALUES(1,?)", [mock.to_string()])?;
        src.execute(
            "INSERT INTO documents VALUES(0,?)",
            [crate::legacy_crypto::protect(pdf)?],
        )?;
        src.execute(
            "INSERT INTO initial_codes VALUES(0,'synthetic',?)",
            [crate::legacy_crypto::protect(b"00001234")?],
        )?;
        drop(src);
        let mut db = crate::runtime::connect_local("rahat_idare_test", port, &user, &password)?;
        let tenant = "40000000-0000-0000-0000-000000000001";
        let key: [u8; 32] = Aes256Gcm::generate_key(&mut OsRng).into();
        crate::legacy_stage::stage(&mut db, path, tenant, "Synthetic Domain", &key)?;
        map(&mut db, path, tenant, "Synthetic Organization", &key)?;
        let mut tx = db.transaction()?;
        tx.query_one("SELECT set_config('rahat.tenant_id',$1,true)", &[&tenant])?;
        assert_eq!(pg_count(&mut tx, "units", tenant)?, 3);
        assert_eq!(pg_count(&mut tx, "cards", tenant)?, 2);
        assert_eq!(pg_count(&mut tx, "documents", tenant)?, 1);
        assert_eq!(pg_count(&mut tx, "staff", tenant)?, 1);
        assert_eq!(pg_count(&mut tx, "access_devices", tenant)?, 1);
        assert_eq!(pg_count(&mut tx, "access_zones", tenant)?, 1);
        assert_eq!(
            tx.query_one("SELECT count(*) FROM rahat.units WHERE code IS NULL", &[])?
                .get::<_, i64>(0),
            1
        );
        assert_eq!(
            tx.query_one("SELECT count(*) FROM rahat.units WHERE code='0001'", &[])?
                .get::<_, i64>(0),
            2
        );
        assert_eq!(
            tx.query_one(
                "SELECT count(*) FROM rahat.activation_invites WHERE revoked_at IS NOT NULL",
                &[]
            )?
            .get::<_, i64>(0),
            1
        );
        tx.rollback()?;
        assert_eq!(
            db.query_one("SELECT count(*) FROM rahat.documents", &[])?
                .get::<_, i64>(0),
            0
        );
        assert!(map(&mut db, path, tenant, "Synthetic Organization", &key).is_err());
        Ok(())
    }
}
