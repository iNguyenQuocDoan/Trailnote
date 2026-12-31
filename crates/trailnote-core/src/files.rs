//! Writing files that agents, editors and other trailnote processes may be using right now.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};

/// Keeps other trailnote processes out while a file is read, changed and written back.
/// Released when dropped. Not reentrant: never call it while holding one.
// shortcut: one lock for everything, and none between processes whose temp folders differ;
// use one lock per project if waiting ever shows.
pub(crate) fn lock() -> Result<File> {
    let path = std::env::temp_dir().join("trailnote.lock");
    // On Linux all users share the folder, and a file made by another user can only be read.
    File::open(&path)
        .or_else(|_| OpenOptions::new().create(true).truncate(false).write(true).open(&path))
        .and_then(|file| file.lock().map(|()| file))
        .with_context(|| format!("cannot lock {}, so another trailnote could write at the same time", path.display()))
}

/// Replaces a file in one step: a reader sees the old text or the new one, never a part,
/// and a failed write leaves the old text in place.
pub(crate) fn write(path: &Path, text: &str) -> Result<()> {
    replace(path, text).with_context(|| format!("cannot write {}", path.display()))
}

fn replace(path: &Path, text: &str) -> io::Result<()> {
    // Write to the file a link points at, so the link itself stays.
    let path = match fs::canonicalize(path) {
        Ok(real) => real,
        Err(e) if e.kind() == ErrorKind::NotFound => path.to_path_buf(),
        Err(e) => return Err(e),
    };
    // Renaming would get past a read-only file, so ask for write access first.
    let permissions = match OpenOptions::new().write(true).open(&path) {
        Ok(file) => Some(file.metadata()?.permissions()),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let temp = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    let written = File::create(&temp).and_then(|mut file| {
        file.write_all(text.as_bytes())?;
        if let Some(permissions) = permissions {
            file.set_permissions(permissions)?;
        }
        file.sync_all()
    });
    if let Err(e) = written {
        let _ = fs::remove_file(&temp);
        return Err(e);
    }
    // On Windows some programs open files in a way that blocks renaming over them, but not writing
    // to them. Most are done within milliseconds; for the rest, write in place.
    for _ in 0..10 {
        if fs::rename(&temp, &path).is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut file = match OpenOptions::new().write(true).open(&path) {
        Ok(file) => file,
        Err(e) => {
            let _ = fs::remove_file(&temp);
            return Err(e);
        }
    };
    // From here on a failure can leave a mix of old and new text, so the temporary file stays
    // until the new text is on the disk.
    file.write_all(text.as_bytes())
        .and_then(|()| file.set_len(text.len() as u64))
        .and_then(|()| file.sync_all())
        .map_err(|e| io::Error::new(e.kind(), format!("{e}; the whole new text is in {}", temp.display())))?;
    fs::remove_file(&temp)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::io::Read;
    use std::os::windows::fs::OpenOptionsExt;

    /// Opens a file the way Python does: others may write to it, but not rename over it.
    fn open_without_delete_sharing(path: &Path) -> File {
        const READ_WRITE: u32 = 1 | 2;
        OpenOptions::new().read(true).share_mode(READ_WRITE).open(path).unwrap()
    }

    #[test]
    fn a_reader_that_blocks_renaming_is_waited_for() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("n.md");
        fs::write(&path, "old").unwrap();
        let mut reader = open_without_delete_sharing(&path);
        let seen = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(30));
            let mut text = String::new();
            reader.read_to_string(&mut text).unwrap();
            text
        });
        write(&path, "new").unwrap();
        assert_eq!(seen.join().unwrap(), "old");
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
    }

    #[test]
    fn a_file_that_gets_blocked_keeps_its_text() {
        const READ: u32 = 1;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("n.md");
        fs::write(&path, "old").unwrap();
        let _reader = open_without_delete_sharing(&path);
        // Another program closes the file to writing while `write` still tries to rename.
        let blocked = path.clone();
        let blocker = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(30));
            OpenOptions::new().read(true).share_mode(READ).open(blocked).unwrap()
        });
        assert!(write(&path, "new").is_err());
        drop(blocker.join().unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1, "the temporary file is left behind");
    }

    #[test]
    fn a_file_kept_open_can_still_be_written() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("n.md");
        fs::write(&path, "old").unwrap();
        let _reader = open_without_delete_sharing(&path);
        write(&path, "new").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
