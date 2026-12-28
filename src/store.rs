//! Small text files in the player's data directory: saves and options.
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    /// `$XDG_DATA_HOME/<app>` or `~/.local/share/<app>`. The environment variable `over`, if set,
    /// names another directory. Nothing is created before the first `put`.
    pub fn new(app: &str, over: &str) -> Store {
        let set = |k: &str| std::env::var(k).ok().filter(|s| !s.is_empty()).map(PathBuf::from);
        Store::at(set(over).unwrap_or_else(|| {
            let base = set("XDG_DATA_HOME").unwrap_or_else(|| set("HOME").unwrap_or_else(|| ".".into()).join(".local/share"));
            base.join(app)
        }))
    }
    pub fn at(dir: impl Into<PathBuf>) -> Store {
        Store { dir: dir.into() }
    }
    pub fn dir(&self) -> &Path {
        &self.dir
    }
    /// Write aside, then swap: a crash never leaves half a file.
    pub fn put(&self, name: &str, s: &str) -> io::Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!("{name}.tmp"));
        std::fs::write(&tmp, s)?;
        std::fs::rename(&tmp, self.dir.join(name))
    }
    /// `None` when the file is missing or unreadable.
    pub fn get(&self, name: &str) -> Option<String> {
        std::fs::read_to_string(self.dir.join(name)).ok()
    }
    /// Removing what is not there is fine.
    pub fn remove(&self, name: &str) -> io::Result<()> {
        match std::fs::remove_file(self.dir.join(name)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_replaces_and_removes() {
        let dir = std::env::temp_dir().join(format!("cinderblit-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let s = Store::at(dir.join("deep"));
        assert_eq!(s.get("run"), None);
        s.remove("run").unwrap();
        s.put("run", "one").unwrap();
        s.put("run", "two").unwrap();
        assert_eq!(s.get("run").as_deref(), Some("two"));
        // a failed write leaves the old file alone
        std::fs::create_dir(s.dir().join("run.tmp")).unwrap();
        assert!(s.put("run", "three").is_err());
        assert_eq!(s.get("run").as_deref(), Some("two"));
        std::fs::remove_dir(s.dir().join("run.tmp")).unwrap();
        s.remove("run").unwrap();
        assert_eq!(std::fs::read_dir(s.dir()).unwrap().count(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
