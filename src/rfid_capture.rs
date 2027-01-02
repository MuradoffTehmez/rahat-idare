use anyhow::{ensure, Result};
use serde_json::{json, Value};
use std::{
    collections::{BTreeSet, VecDeque},
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

const LIMIT: usize = 256 * 1024;
const PREFIX: &str = "unknown identifier ";
const SUFFIX: &str = " (access card) used";

#[derive(Default)]
pub struct Capture {
    path: Option<PathBuf>,
    previous: BTreeSet<(String, String)>,
    recent: VecDeque<String>,
    last: Option<String>,
    auto_record: bool,
    recorded: bool,
}

fn journal(path: &Path) -> Result<BTreeSet<(String, String)>> {
    let mut text = String::new();
    File::open(path)?
        .take((LIMIT + 1) as u64)
        .read_to_string(&mut text)?;
    ensure!(text.len() <= LIMIT, "Jurnal faylı 256 KiB həddini keçir");

    let mut rows = BTreeSet::new();
    // A producer may still be writing the final line.
    for line in text
        .split_inclusive('\n')
        .filter(|line| line.ends_with('\n'))
    {
        let Some((stamp, detail)) = line.trim_end().split_once('\t') else {
            continue;
        };
        let lower = detail.to_ascii_lowercase();
        let Some((_, rest)) = lower.split_once(PREFIX) else {
            continue;
        };
        let Some((uid, _)) = rest.split_once(SUFFIX) else {
            continue;
        };
        ensure!(
            !stamp.is_empty()
                && stamp.len() <= 64
                && (1..=20).contains(&uid.len())
                && uid.bytes().all(|b| b.is_ascii_digit()),
            "Jurnalda tarix və ya kart kodu düzgün deyil"
        );
        rows.insert((stamp.to_owned(), uid.to_owned()));
    }
    Ok(rows)
}

impl Capture {
    pub fn start(&mut self, path: PathBuf) -> Result<Value> {
        let path = path.canonicalize()?;
        #[cfg(windows)]
        ensure!(
            matches!(
                path.components().next(),
                Some(std::path::Component::Prefix(prefix)) if matches!(
                    prefix.kind(),
                    std::path::Prefix::Disk(_) | std::path::Prefix::VerbatimDisk(_)
                )
            ),
            "Yerli diskdə jurnal faylını seçin"
        );
        ensure!(path.is_file(), "Jurnal faylı tapılmadı");
        *self = Self {
            previous: journal(&path)?,
            path: Some(path),
            ..Self::default()
        };
        Ok(self.status())
    }

    pub fn status(&self) -> Value {
        json!({"running":self.path.is_some(),"last":self.last,
               "autoRecord":self.auto_record,"recorded":self.recorded})
    }

    #[cfg(feature="postgres")]
    pub fn set_recorded(&mut self,value:bool){self.recorded=value;}

    pub fn enable_recording(&mut self) {
        self.auto_record = true;
    }

    #[cfg(test)]
    pub fn poll_and_record(&mut self, db: &mut crate::Db, actor: &str) -> Result<Value> {
        let previous = self.last.clone();
        self.poll()?;
        if self.last != previous {
            self.recorded = false;
            if let Some(uid) = self.last.as_deref().filter(|_| self.auto_record) {
                let tx = db.transaction()?;
                let inserted = tx.execute(
                    "INSERT INTO rfid_intake(uid, actor)
                     SELECT ?1, ?2 WHERE NOT EXISTS (SELECT 1 FROM cards WHERE uid = ?1)
                     ON CONFLICT(uid) DO NOTHING",
                    rusqlite::params![uid, actor],
                )?;
                if inserted == 1 {
                    tx.execute(
                        "INSERT INTO audit(actor, action, detail) VALUES (?, 'rfid_intake', '')",
                        [actor],
                    )?;
                }
                tx.commit()?;
                self.recorded = inserted == 1;
            }
        }
        Ok(self.status())
    }

    pub fn poll(&mut self) -> Result<Value> {
        let Some(path) = self.path.as_ref() else {
            return Ok(self.status());
        };
        let current = journal(path)?;
        ensure!(
            self.previous.is_empty() || !current.is_disjoint(&self.previous),
            "Jurnalın ardıcıllığı dəyişib. Yenidən başladın"
        );
        let mut fresh = current.difference(&self.previous);
        if let Some((_, uid)) = fresh.next() {
            ensure!(
                fresh.next().is_none(),
                "Birdən çox yeni oxunuş var. Yenidən başladın"
            );
            if !self.recent.contains(uid) {
                self.last = Some(uid.clone());
                self.recent.push_back(uid.clone());
                if self.recent.len() > 128 {
                    self.recent.pop_front();
                }
            }
        }
        self.previous = current;
        Ok(self.status())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{run, Session};

    #[test]
    fn preserves_uid_and_ignores_incomplete_and_duplicate_reads() -> Result<()> {
        let dir = std::env::temp_dir().join(format!(
            "gencler-rfid-journal-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        std::fs::create_dir(&dir)?;
        let path = dir.join("reads.tsv");
        let first = "1\tUnknown identifier 9007199254740992 (access card) used\n";
        std::fs::write(&path, first)?;
        let mut capture = Capture::default();
        assert!(capture.start(path.clone())?["last"].is_null());
        let second = "2\tUnknown identifier 09007199254740993 (access card) used";
        std::fs::write(&path, format!("{first}{second}"))?;
        assert!(capture.poll()?["last"].is_null());
        std::fs::write(&path, format!("{first}{second}\n"))?;
        assert_eq!(capture.poll()?["last"], "09007199254740993");
        let third = "3\tUnknown identifier 9007199254740992 (access card) used\n";
        std::fs::write(&path, format!("{first}{second}\n{third}"))?;
        assert_eq!(capture.poll()?["last"], "9007199254740992");
        std::fs::write(&path, format!("{first}{second}\n{third}4\tUnknown identifier 09007199254740993 (access card) used\n"))?;
        assert_eq!(capture.poll()?["last"], "9007199254740992");
        std::fs::write(&path, "")?;
        assert!(capture.poll().is_err());
        Ok(())
    }

    #[test]
    fn admin_only_capture_ipc() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "gencler-capture-roles-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        let mut admin = Session::default();
        let pw = "Synthetic test password only";
        run(
            &root,
            &mut admin,
            json!({"op":"init","name":"owner","pw":pw}),
        )?;
        run(
            &root,
            &mut admin,
            json!({"op":"login","name":"owner","pw":pw}),
        )?;
        assert_eq!(
            run(&root, &mut admin, json!({"op":"rfidCaptureStatus"}))?["running"],
            false
        );
        let journal = root.join("capture.tsv");
        std::fs::write(&journal, "")?;
        admin.capture.start(journal.clone())?;
        std::fs::write(
            &journal,
            "1\tUnknown identifier 9007199254740993 (access card) used\n",
        )?;
        assert_eq!(
            run(&root, &mut admin, json!({"op":"rfidCapturePoll"}))?["last"],
            "9007199254740993"
        );
        assert_eq!(
            run(&root, &mut admin, json!({"op":"rfidCaptureStop"}))?["running"],
            false
        );
        for role in ["operator", "reviewer"] {
            run(
                &root,
                &mut admin,
                json!({"op":"user","name":role,"role":role,"pw":pw}),
            )?;
            run(
                &root,
                &mut admin,
                json!({"op":"rights","name":role,"rights":["cards"]}),
            )?;
            let mut employee = Session::default();
            run(
                &root,
                &mut employee,
                json!({"op":"login","name":role,"pw":pw}),
            )?;
            for op in [
                "rfidCaptureStart",
                "rfidCapturePoll",
                "rfidCaptureStop",
                "rfidCaptureStatus",
                "rfidCaptureExport",
                "rfidRegistrationStatus",
                "refresh",
                "source",
            ] {
                assert!(run(&root, &mut employee, json!({"op":op})).is_err());
            }
        }
        admin.capture.start(journal)?;
        admin.expires_at = crate::session::now() - 1;
        assert!(run(&root, &mut admin, json!({"op":"rfidCapturePoll"})).is_err());
        assert_eq!(admin.capture.status()["running"], false);
        Ok(())
    }

    #[test]
    fn auto_capture_registers_once_and_exports_uid_as_text() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "gencler-intake-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        let mut admin = Session::default();
        let pw = "Synthetic intake password";
        run(
            &root,
            &mut admin,
            json!({"op":"init","name":"intake-admin","pw":pw}),
        )?;
        run(
            &root,
            &mut admin,
            json!({"op":"login","name":"intake-admin","pw":pw}),
        )?;
        let path = root.join("fixture.tsv");
        let baseline = "1\tUnknown identifier 7 (access card) used\n";
        let uid = "09007199254740993";
        for stamp in [2, 3] {
            std::fs::write(&path, baseline)?;
            admin.capture.start(path.clone())?;
            admin.capture.enable_recording();
            std::fs::write(
                &path,
                format!("{baseline}{stamp}\tUnknown identifier {uid} (access card) used\n"),
            )?;
            let result = run(&root, &mut admin, json!({"op":"rfidCapturePoll"}))?;
            assert_eq!(result["last"], uid);
            assert_eq!(result["recorded"], stamp == 2);
            run(&root, &mut admin, json!({"op":"rfidCaptureStop"}))?;
        }
        let xlsx = run(&root, &mut admin, json!({"op":"rfidCaptureExport"}))?;
        let rows = crate::read(Path::new(xlsx.as_str().unwrap()))?;
        assert_eq!(rows[1][0], uid);
        assert_eq!(rows.as_array().unwrap().len(), 2);
        let db = crate::Db::open(root.join("Registry/main.sqlite"))?;
        assert_eq!(crate::one(&db, "SELECT count(*) FROM rfid_intake")?, 1);
        assert_eq!(
            crate::one(&db, "SELECT count(*) FROM audit WHERE action='rfid_intake'")?,
            1
        );
        Ok(())
    }
}

#[cfg(test)]
fn apartment_block(code: &str) -> Option<char> {
    let c=code.as_bytes();
    if c.len()!=4 || !c.iter().all(u8::is_ascii_digit) || !(b'1'..=b'6').contains(&c[0]) { return None; }
    let b=c[0]-b'0';
    let floor=(c[1]-b'0')*10+(c[2]-b'0');
    let apt=c[3]-b'0';
    let max_floor=if b<3 {9} else if b<5 {11} else {13};
    let max_apt=if b<5 {8} else {7};
    if floor<2 || floor>max_floor || apt<1 || apt>max_apt { return None; }
    Some(char::from(b'A'+b-1))
}

/// Read the actual authorized local registry, not estimated figures or test placeholders.
#[cfg(test)]
pub fn registration_status(db: &crate::Db, capture: &Capture) -> Result<Value> {
    use std::collections::BTreeMap;
    let mut snapshot=crate::snapshot::get(db)?;
    crate::sync::overlay(db,&mut snapshot)?;
    let planned=snapshot["tables"]["Mənzillər"].as_array().map(|rows|rows.iter().filter_map(|row|row[0].as_str()).collect::<std::collections::BTreeSet<_>>());
    let mut expected=BTreeMap::new();
    for row in snapshot["tables"]["RFID kartları"].as_array().into_iter().flatten() {
        if let (Some(id),Some(group))=(row[0].as_str(),row[14].as_str()) {
            expected.insert(id.to_owned(),group.to_owned());
        }
    }
    let mut slots=BTreeMap::<String,Vec<i64>>::new();
    let mut statement=db.prepare("SELECT unit,slot FROM cards ORDER BY unit,slot")?;
    for item in statement.query_map([],|r| Ok((r.get::<_,String>(0)?,r.get::<_,i64>(1)?)))? {
        let (id,slot)=item?;
        if (1..=4).contains(&slot){slots.entry(id).or_default().push(slot);}
    }
    let mut statement=db.prepare("SELECT id,coalesce(code,''),coalesce(nullif(resident,''),owner,'') FROM units ORDER BY code,id")?;
    let mut apartments=Vec::new();
    for item in statement.query_map([],|r| Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?)))? {
        let (id,code,name)=item?;
        if planned.as_ref().is_some_and(|ids|!ids.contains(id.as_str())){continue;}
        let Some(block)=apartment_block(&code) else {continue};
        apartments.push(json!({"id":id,"code":code,"name":name,"block":block.to_string(),
            "slots":slots.get(&id).cloned().unwrap_or_default(),"groups":expected.get(&id).cloned().unwrap_or_default()}));
    }
    let mut log=Vec::new();
    for row in snapshot["tables"]["Əməliyyat jurnalı"].as_array().into_iter().flatten().rev().take(10) {
        log.push(json!({"time":row[1],"code":row[2],"slot":row[4],"uid":row[5]}));
    }
    let admin_count=snapshot["sync"]["admin"].as_u64().or_else(||snapshot["tables"]["Admin kartları"].as_array().map(|rows|rows.iter().filter_map(|row|row[2].as_str()).filter(|uid|!uid.is_empty()).collect::<std::collections::BTreeSet<_>>().len() as u64));
    Ok(json!({"apartments":apartments,"sourceConfigured":snapshot["sync"].is_object(),
        "sourceTime":snapshot["sync"]["time"],"adminCards":admin_count,"capture":capture.status(),"log":log}))
}
