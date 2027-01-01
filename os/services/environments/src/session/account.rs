//! The person's account name in an environment's /etc/passwd: another name of
//! its root, with root's folder and a shell of the image. An app that is a
//! terminal asks for the shell of the person's account by that name. The entry
//! goes after the others, so that number 0 is still called root.

use std::fs::OpenOptions;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

/// More than any image's file: a longer one is left as it is.
const LONGEST: u64 = 4 << 20;

/// The line to add to `passwd` for `name`, where it should have one. `runs`
/// says whether a shell is there.
fn entry(passwd: &[u8], name: &str, runs: impl Fn(&[u8]) -> bool) -> Option<Vec<u8>> {
    // A field's end, a line's end, and the marks of entries from elsewhere.
    if name.is_empty() || name.starts_with(['+', '-']) || name.contains([':', '\n', '\0']) {
        return None;
    }
    let lines = || passwd.split(|&b| b == b'\n').map(|l| l.split(|&b| b == b':').collect::<Vec<_>>());
    if lines().any(|fields| fields[0] == name.as_bytes()) {
        return None;
    }
    let root = lines().find(|f| f.len() == 7 && f[2] == b"0")?;
    let shell = if runs(root[6]) { root[6] } else { b"/bin/sh" };
    let mut line = Vec::new();
    if !passwd.ends_with(b"\n") {
        line.push(b'\n');
    }
    for field in [name.as_bytes(), b"x", b"0", root[3], name.as_bytes(), root[5]] {
        line.extend_from_slice(field);
        line.push(b':');
    }
    line.extend_from_slice(shell);
    line.push(b'\n');
    Some(line)
}

/// Adds the entry to the file at `path`, once. No file is no fault.
pub fn add(path: &Path, name: &str) -> std::io::Result<()> {
    // Of an image: not waited for where it is no file.
    let read = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path);
    let mut file = match read {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        other => other?,
    };
    let about = file.metadata()?;
    if !about.is_file() || about.len() > LONGEST {
        return Ok(());
    }
    let mut passwd = Vec::new();
    (&mut file).take(LONGEST).read_to_end(&mut passwd)?;
    let runs = |shell: &[u8]| {
        let shell = Path::new(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(shell));
        shell.is_absolute() && shell.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    match entry(&passwd, name, runs) {
        // One write, at the end.
        Some(line) => OpenOptions::new().append(true).open(path)?.write_all(&line),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &[u8] = b"root:x:0:0:root:/root:/bin/bash\ndev:x:1000:1000::/tmp:/bin/sh\n";

    fn said(passwd: &[u8], name: &str, is_there: bool) -> Option<String> {
        entry(passwd, name, |_| is_there).map(|l| String::from_utf8(l).unwrap())
    }

    #[test]
    fn the_name_is_another_of_root_with_a_shell_that_is_there() {
        assert_eq!(said(ROOT, "ada", true).as_deref(), Some("ada:x:0:0:ada:/root:/bin/bash\n"));
        assert_eq!(said(ROOT, "ada", false).as_deref(), Some("ada:x:0:0:ada:/root:/bin/sh\n"));
        assert_eq!(said(b"root:x:0:0::/root:/bin/sh", "ada", true).as_deref(), Some("\nada:x:0:0:ada:/root:/bin/sh\n"));
    }

    #[test]
    fn an_entry_that_is_there_and_a_name_that_is_none_add_nothing() {
        for name in ["root", "dev", "", "a:b", "a\nb", "+a", "-a"] {
            assert_eq!(said(ROOT, name, true), None, "{name:?}");
        }
        // With no root an entry of number 0 would give it that name.
        assert_eq!(said(b"dev:x:1000:1000::/tmp:/bin/sh\n", "ada", true), None);
        assert_eq!(said(b"", "ada", true), None);
    }

    #[test]
    fn a_file_is_given_the_entry_once_and_no_file_is_left() {
        let path = std::env::temp_dir().join(format!("rouge-session-passwd-{}", std::process::id()));
        add(&path, "ada").unwrap();
        assert!(!path.exists());
        std::fs::write(&path, ROOT).unwrap();
        add(&path, "ada").unwrap();
        add(&path, "ada").unwrap();
        let now = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(now.lines().filter(|l| l.starts_with("ada:")).count(), 1);
        assert!(now.starts_with("root:"));
    }
}
