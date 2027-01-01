//! Snapshot of the unsaved document, kept so that it survives a crash.

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// URI of the file being edited, if it was ever saved.
    pub uri: Option<String>,
    /// Line of the edited Mermaid block, when the file is a Markdown document.
    pub line: Option<usize>,
    /// Version of the file that the edits started from.
    pub etag: Option<String>,
    pub source: String,
}

impl Snapshot {
    /// `key=value` header lines, a blank line, then the source as it is.
    fn encode(&self) -> String {
        let mut out = String::new();
        let line = self.line.map(|line| line.to_string());
        for (key, value) in [("uri", &self.uri), ("line", &line), ("etag", &self.etag)] {
            if let Some(value) = value {
                out.push_str(&format!("{key}={value}\n"));
            }
        }
        out.push('\n');
        out.push_str(&self.source);
        out
    }

    fn decode(text: &str) -> Option<Self> {
        let mut snapshot = Self::default();
        let mut rest = text;
        loop {
            let (header, tail) = rest.split_once('\n')?;
            rest = tail;
            if header.is_empty() {
                break;
            }
            match header.split_once('=')? {
                ("uri", value) => snapshot.uri = Some(value.to_owned()),
                ("line", value) => snapshot.line = value.parse().ok(),
                ("etag", value) => snapshot.etag = Some(value.to_owned()),
                _ => return None,
            }
        }
        snapshot.source = rest.to_owned();
        Some(snapshot)
    }
}

/// Replaces the snapshot at `path`, readable only by the user. A crash while
/// writing leaves the previous one in place.
pub fn write(path: &Path, snapshot: &Snapshot) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let partial = path.with_extension("partial");
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&partial)?;
    file.write_all(snapshot.encode().as_bytes())?;
    file.sync_all()?;
    fs::rename(partial, path)
}

pub fn read(path: &Path) -> Option<Snapshot> {
    Snapshot::decode(&fs::read_to_string(path).ok()?)
}

pub fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_what_was_written() {
        let dir = std::env::temp_dir().join(format!("reefgraph-recovery-{}", std::process::id()));
        let path = dir.join("state").join("recovery");
        for snapshot in [
            Snapshot {
                uri: Some("file:///tmp/a%20b.md".into()),
                line: Some(12),
                etag: Some("1:2".into()),
                source: "flowchart TD\n\n    A[x=1] --> B\n".into(),
            },
            Snapshot {
                source: "\nmindmap".into(),
                ..Default::default()
            },
        ] {
            write(&path, &snapshot).unwrap();
            assert_eq!(read(&path), Some(snapshot));
        }
        remove(&path).unwrap();
        assert_eq!(read(&path), None);
        remove(&path).unwrap();
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn rejects_a_file_it_did_not_write() {
        assert_eq!(Snapshot::decode("flowchart TD\n  A --> B\n"), None);
        assert_eq!(Snapshot::decode(""), None);
    }
}
