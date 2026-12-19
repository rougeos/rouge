//! What both halves of the skeleton use: the socket's path, bounded
//! messages, a secret kept in a state folder, and an atomic write.

use hmac::{KeyInit, Mac};
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

#[allow(dead_code)] // the system half is given its socket by systemd
pub const SOCKET: &str = "/run/rouge-example/socket";
pub const INTERFACE: &str = "org.rouge.Example";
/// A request or a reply: a real one is under a hundred bytes.
pub const MESSAGE_MAX: usize = 4096;
pub const SECRET_LEN: usize = 32;

/// The folder systemd made for the unit's `StateDirectory=`.
pub fn state_dir() -> io::Result<PathBuf> {
    let d = std::env::var_os("STATE_DIRECTORY").ok_or_else(|| io::Error::other("STATE_DIRECTORY is not set: start me as a systemd unit"))?;
    // One folder only (no ':' list).
    Ok(PathBuf::from(d))
}

/// The service's secret: made once, 0600, in its own state folder; read
/// back with a bound. Never in /etc, never on the boot partition.
pub fn secret(dir: &Path) -> io::Result<Vec<u8>> {
    let p = dir.join("secret");
    match std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(&p) {
        Ok(mut f) => {
            let mut k = vec![0u8; SECRET_LEN];
            std::fs::File::open("/dev/urandom")?.read_exact(&mut k)?;
            f.write_all(&k)?;
            f.sync_all()?;
            std::fs::File::open(dir)?.sync_all()?;
            Ok(k)
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            let f = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(&p)?;
            let mut k = Vec::new();
            f.take(SECRET_LEN as u64 + 1).read_to_end(&mut k)?;
            if k.len() != SECRET_LEN {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "the secret has the wrong length"));
            }
            Ok(k)
        }
        Err(e) => Err(e),
    }
}

/// Replace `name` in `dir` with `data`, all or nothing.
pub fn write_atomic(dir: &Path, name: &str, data: &[u8]) -> io::Result<()> {
    let tmp = dir.join(format!(".{name}.tmp"));
    let _ = std::fs::remove_file(&tmp);
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(&tmp)?;
    f.write_all(data)?;
    f.sync_all()?;
    std::fs::rename(&tmp, dir.join(name))?;
    std::fs::File::open(dir)?.sync_all()
}

/// Read a small file of ours, bounded.
#[allow(dead_code)]
pub fn read_small(p: &Path, max: u64) -> io::Result<Vec<u8>> {
    let f = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(p)?;
    let mut v = Vec::new();
    f.take(max + 1).read_to_end(&mut v)?;
    if v.len() as u64 > max {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "too long"));
    }
    Ok(v)
}

pub fn mac(key: &[u8], text: &str) -> String {
    let mut m = <hmac::Hmac<sha2::Sha256> as KeyInit>::new_from_slice(key).expect("any key length");
    m.update(text.as_bytes());
    m.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect()
}
