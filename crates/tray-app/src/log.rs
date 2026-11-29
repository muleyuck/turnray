//! The app's log file, `~/Library/Logs/turnray/turnray.log`: where macOS apps keep theirs,
//! and what Console.app lists under Log Reports. A `.app` started from Finder or at login
//! has its stderr on /dev/null, so without the file nothing is kept.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// The log is kept under this: a write that would pass it moves the log aside first.
const MAX_BYTES: u64 = 1024 * 1024;

pub fn path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join("Library/Logs/turnray/turnray.log"))
}

/// The open log. The app runs for weeks, so the size is checked on every write, not just
/// at launch. Moved aside, it becomes `turnray.log.old`, replacing the one before it.
pub struct Log {
    path: PathBuf,
    file: File,
    len: u64,
    max_bytes: u64,
}

impl Log {
    /// Opens the log for appending, creating its folder.
    pub fn open(path: &Path) -> std::io::Result<Log> {
        Log::open_with(path, MAX_BYTES)
    }

    fn open_with(path: &Path, max_bytes: u64) -> std::io::Result<Log> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        let len = file.metadata()?.len();
        Ok(Log {
            path: path.to_path_buf(),
            file,
            len,
            max_bytes,
        })
    }

    fn move_aside(&mut self) -> std::io::Result<()> {
        let mut old = self.path.as_os_str().to_owned();
        old.push(".old");
        std::fs::rename(&self.path, old)?;
        self.file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        self.len = 0;
        Ok(())
    }
}

impl Write for Log {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.len > 0 && self.len + buf.len() as u64 > self.max_bytes {
            self.move_aside()?;
        }
        let n = self.file.write(buf)?;
        self.len += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A temp dir, removed on drop.
    struct Dir(PathBuf);

    impl Dir {
        fn new(name: &str) -> Dir {
            let dir =
                std::env::temp_dir().join(format!("turnray-log-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            Dir(dir)
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    fn old(path: &Path) -> PathBuf {
        path.with_file_name("turnray.log.old")
    }

    #[test]
    fn the_folder_is_created_and_lines_are_appended() {
        let dir = Dir::new("append");
        let path = dir.0.join("Logs/turnray/turnray.log");
        writeln!(Log::open_with(&path, 100).unwrap(), "one").unwrap();
        writeln!(Log::open_with(&path, 100).unwrap(), "two").unwrap();
        assert_eq!(read(&path), "one\ntwo\n");
    }

    #[test]
    fn a_log_that_would_pass_the_limit_while_running_is_moved_aside() {
        let dir = Dir::new("running");
        let path = dir.0.join("turnray.log");
        let mut log = Log::open_with(&path, 10).unwrap();
        log.write_all(b"0123456\n").unwrap();
        log.write_all(b"abc\n").unwrap();
        log.write_all(b"def\n").unwrap();
        assert_eq!(read(&old(&path)), "0123456\n");
        assert_eq!(read(&path), "abc\ndef\n");
    }

    #[test]
    fn a_log_already_full_at_launch_is_moved_aside_replacing_the_old_one() {
        let dir = Dir::new("launch");
        let path = dir.0.join("turnray.log");
        std::fs::create_dir_all(&dir.0).unwrap();
        std::fs::write(old(&path), "older\n").unwrap();
        std::fs::write(&path, "012345678\n").unwrap();

        writeln!(Log::open_with(&path, 10).unwrap(), "new").unwrap();

        assert_eq!(read(&path), "new\n");
        assert_eq!(read(&old(&path)), "012345678\n");
    }

    #[test]
    fn a_write_that_fits_exactly_is_kept() {
        let dir = Dir::new("exact");
        let path = dir.0.join("turnray.log");
        let mut log = Log::open_with(&path, 10).unwrap();
        log.write_all(b"01234\n").unwrap();
        log.write_all(b"abc\n").unwrap();
        assert_eq!(read(&path), "01234\nabc\n");
        assert!(!old(&path).exists());
    }
}
