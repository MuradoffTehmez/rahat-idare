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
}

fn journal(path: &Path) -> Result<BTreeSet<(String, String)>> {
    let mut text = String::new();
    File::open(path)?
        .take((LIMIT + 1) as u64)
        .read_to_string(&mut text)?;
    ensure!(text.len() <= LIMIT, "Jurnal faylı 256 KiB həddini keçir");

    let mut rows = BTreeSet::new();
    // A producer may still be writing the final line.
    for line in text.split_inclusive('\n').filter(|line| line.ends_with('\n')) {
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
            !stamp.is_empty() && stamp.len() <= 64 &&
                (1..=20).contains(&uid.len()) && uid.bytes().all(|b| b.is_ascii_digit()),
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
        json!({"running":self.path.is_some(),"last":self.last})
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
            ensure!(fresh.next().is_none(), "Birdən çox yeni oxunuş var. Yenidən başladın");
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
        run(&root, &mut admin, json!({"op":"init","name":"owner","pw":pw}))?;
        run(&root, &mut admin, json!({"op":"login","name":"owner","pw":pw}))?;
        assert_eq!(run(&root, &mut admin, json!({"op":"rfidCaptureStatus"}))?["running"], false);
        let journal = root.join("capture.tsv");
        std::fs::write(&journal, "")?;
        admin.capture.start(journal.clone())?;
        std::fs::write(&journal, "1\tUnknown identifier 9007199254740993 (access card) used\n")?;
        assert_eq!(run(&root, &mut admin, json!({"op":"rfidCapturePoll"}))?["last"], "9007199254740993");
        assert_eq!(run(&root, &mut admin, json!({"op":"rfidCaptureStop"}))?["running"], false);
        for role in ["operator", "reviewer"] {
            run(&root, &mut admin, json!({"op":"user","name":role,"role":role,"pw":pw}))?;
            run(&root, &mut admin, json!({"op":"rights","name":role,"rights":["cards"]}))?;
            let mut employee = Session::default();
            run(&root, &mut employee, json!({"op":"login","name":role,"pw":pw}))?;
            for op in ["rfidCaptureStart", "rfidCapturePoll", "rfidCaptureStop", "rfidCaptureStatus"] {
                assert!(run(&root, &mut employee, json!({"op":op})).is_err());
            }
        }
        admin.capture.start(journal)?;
        admin.expires_at = crate::session::now() - 1;
        assert!(run(&root, &mut admin, json!({"op":"rfidCapturePoll"})).is_err());
        assert_eq!(admin.capture.status()["running"], false);
        Ok(())
    }
}
