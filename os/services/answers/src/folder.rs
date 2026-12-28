//! Which folder an account has now: the UUID of the btrfs file system in the
//! person's own encrypted image, made with the account. An account that is
//! made later and gets the same number has another one, so the answers of the
//! first are never its own.
//!
//! No file of the person's is opened and nothing of theirs is mounted here.
//! The account service says the name of the number; the kernel says, in /sys,
//! which file system is on that account's device-mapper device. Any program
//! may read both.

use serde_json::Value;
use std::io;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

const ACCOUNTS: &str = "/run/systemd/userdb/com.rougeos.Accounts";
const RECORD_MAX: usize = 64 << 10;
/// The account service answers from memory. The receiver waits 5 s in all.
const TIME: Duration = Duration::from_secs(2);

#[derive(Debug, PartialEq, Eq)]
pub enum Account {
    Named(String),
    /// The account service says that nobody has this number.
    Gone,
}

pub struct Folders {
    pub accounts: PathBuf,
    pub sys: PathBuf,
}

impl Default for Folders {
    fn default() -> Folders {
        Folders { accounts: ACCOUNTS.into(), sys: "/sys".into() }
    }
}

fn cannot_tell(why: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why.into())
}

impl Folders {
    pub fn account(&self, uid: u32) -> io::Result<Account> {
        let mut s = UnixStream::connect(&self.accounts)?;
        let call = serde_json::json!({"method": "io.systemd.UserDatabase.GetUserRecord",
                                      "parameters": {"uid": uid, "service": "com.rougeos.Accounts"}});
        rouge_peer::write_message(&mut s, call.to_string().as_bytes(), TIME)?;
        let reply = rouge_peer::read_message(&mut s, RECORD_MAX, TIME).map_err(|e| cannot_tell(format!("the account service: {e:?}")))?;
        account_of(&reply, uid).ok_or_else(|| cannot_tell("the account service gave no record that can be used"))
    }

    /// The UUID of the open folder of this account. An error when it is not
    /// open, or when it cannot be told.
    pub fn uuid(&self, uid: u32) -> io::Result<String> {
        let Account::Named(user) = self.account(uid)? else {
            return Err(cannot_tell("this number is nobody's account"));
        };
        let mut found = None;
        for fs in std::fs::read_dir(self.sys.join("fs/btrfs"))? {
            let fs = fs?.path();
            if !is_on(&self.sys, &fs, &user)? {
                continue;
            }
            // Not the folder's name in /sys: while an earlier mount of the same
            // file system is held, the kernel gives the new one a random name.
            // This file has the UUID that is on the disk.
            let uuid = std::fs::read_to_string(fs.join("metadata_uuid"))?.trim_end().to_string();
            if !is_uuid(&uuid) {
                return Err(cannot_tell("a file system's UUID is not one"));
            }
            if found.as_ref().is_some_and(|f| *f != uuid) {
                return Err(cannot_tell("two folders are open for this account"));
            }
            found = Some(uuid);
        }
        found.ok_or_else(|| cannot_tell("this account's folder is not open"))
    }
}

/// The record's name, if the reply is one record for this number.
fn account_of(reply: &[u8], uid: u32) -> Option<Account> {
    let v: Value = serde_json::from_slice(reply).ok()?;
    if let Some(e) = v.get("error") {
        return (e == "io.systemd.UserDatabase.NoRecordFound").then_some(Account::Gone);
    }
    let r = v.get("parameters")?.get("record")?;
    let name = r.get("userName")?.as_str()?;
    // As the account service makes them: no dot, so that `home-NAME.2` is
    // NAME's and nobody else's.
    let good = !name.is_empty() && name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_' || c == b'-');
    (good && r.get("uid")?.as_u64()? == u64::from(uid)).then(|| Account::Named(name.into()))
}

/// Whether the file system `fs` is on the open device of `user`'s folder.
fn is_on(sys: &Path, fs: &Path, user: &str) -> io::Result<bool> {
    let devices = match std::fs::read_dir(fs.join("devices")) {
        Ok(d) => d,
        // `features`, or a file system that went away meanwhile.
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    for d in devices {
        let name = match std::fs::read_to_string(sys.join("block").join(d?.file_name()).join("dm/name")) {
            Ok(n) => n,
            // Not a device-mapper device.
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        if is_folder_of(name.trim_end(), user) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The account service's names for a folder's device (os/accounts/src/
/// folder.rs, `is_live_name`): `home-NAME`, or `home-NAME.N` while an earlier
/// one is still held. One that was retired is `home-NAME.retired-...`.
fn is_folder_of(device: &str, user: &str) -> bool {
    device.strip_prefix("home-").and_then(|d| d.strip_prefix(user)).is_some_and(|rest| {
        rest.is_empty() || rest.strip_prefix('.').is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
    })
}

pub fn is_uuid(s: &str) -> bool {
    s.len() == 36 && s.bytes().enumerate().all(|(i, c)| if matches!(i, 8 | 13 | 18 | 23) { c == b'-' } else { c.is_ascii_digit() || (b'a'..=b'f').contains(&c) })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    pub const ONE: &str = "11111111-2222-3333-4444-555555555555";
    pub const TWO: &str = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";

    /// A /sys with file systems: the folder's name there, the UUID on the
    /// disk, the device, and the device-mapper name if it has one.
    pub fn sys(at: &Path, all: &[(&str, &str, &str, Option<&str>)]) {
        let _ = std::fs::remove_dir_all(at);
        std::fs::create_dir_all(at.join("fs/btrfs/features")).unwrap();
        for (name, uuid, device, dm) in all {
            let fs = at.join("fs/btrfs").join(name);
            std::fs::create_dir_all(fs.join("devices").join(device)).unwrap();
            std::fs::write(fs.join("metadata_uuid"), format!("{uuid}\n")).unwrap();
            let block = at.join("block").join(device);
            std::fs::create_dir_all(&block).unwrap();
            if let Some(dm) = dm {
                std::fs::create_dir_all(block.join("dm")).unwrap();
                std::fs::write(block.join("dm/name"), format!("{dm}\n")).unwrap();
            }
        }
    }

    /// An account service that knows these people.
    pub fn accounts(at: &Path, people: &'static [(u32, &'static str)]) {
        let _ = std::fs::remove_file(at);
        let l = UnixListener::bind(at).unwrap();
        std::thread::spawn(move || {
            for s in l.incoming() {
                let mut s = s.unwrap();
                let Ok(b) = rouge_peer::read_message(&mut s, 4096, TIME) else { continue };
                let v: Value = serde_json::from_slice(&b).unwrap();
                let uid = v["parameters"]["uid"].as_u64().unwrap();
                let r = match people.iter().find(|p| u64::from(p.0) == uid) {
                    Some((uid, name)) => serde_json::json!({"parameters": {"record": {"userName": name, "uid": uid}, "incomplete": false}}),
                    None => serde_json::json!({"error": "io.systemd.UserDatabase.NoRecordFound", "parameters": {}}),
                };
                let _ = rouge_peer::write_message(&mut s, r.to_string().as_bytes(), TIME);
            }
        });
    }

    fn at(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rouge-answers-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_folder_is_its_own_accounts() {
        let d = at("folder");
        let f = Folders { accounts: d.join("accounts"), sys: d.join("sys") };
        accounts(&f.accounts, &[(1000, "ann"), (1001, "ann-2"), (1002, "bob")]);
        sys(&f.sys, &[
            ("root", TWO, "nvme0n1p3", None),
            (ONE, ONE, "dm-3", Some("home-ann")),
            (TWO, TWO, "dm-4", Some("home-ann-2")),
        ]);
        assert_eq!(f.uuid(1000).unwrap(), ONE);
        assert_eq!(f.uuid(1001).unwrap(), TWO);
        // Known, and not signed in; and nobody at all.
        assert!(f.uuid(1002).is_err());
        assert!(f.uuid(1003).is_err());
        assert_eq!(f.account(1003).unwrap(), Account::Gone);
    }

    #[test]
    fn opened_again_while_the_first_is_held() {
        let d = at("again");
        let f = Folders { accounts: d.join("accounts"), sys: d.join("sys") };
        accounts(&f.accounts, &[(1000, "ann")]);
        // The kernel's random name for the second mount, the same UUID on disk.
        sys(&f.sys, &[(ONE, ONE, "dm-3", Some("home-ann.retired-12")), (TWO, ONE, "dm-5", Some("home-ann.2"))]);
        assert_eq!(f.uuid(1000).unwrap(), ONE);
        // Two different ones: it cannot tell.
        sys(&f.sys, &[(ONE, ONE, "dm-3", Some("home-ann")), (TWO, TWO, "dm-5", Some("home-ann.2"))]);
        assert!(f.uuid(1000).is_err());
    }

    #[test]
    fn only_a_whole_record_names_an_account() {
        let named = |r: &str| account_of(r.as_bytes(), 1000);
        assert_eq!(named(r#"{"parameters":{"record":{"userName":"ann","uid":1000}}}"#), Some(Account::Named("ann".into())));
        assert_eq!(named(r#"{"error":"io.systemd.UserDatabase.NoRecordFound","parameters":{}}"#), Some(Account::Gone));
        for bad in [
            r#"{"parameters":{"record":{"userName":"ann","uid":1001}}}"#,
            r#"{"parameters":{"record":{"userName":"ann.2","uid":1000}}}"#,
            r#"{"parameters":{"record":{"userName":"","uid":1000}}}"#,
            r#"{"parameters":{}}"#,
            r#"{"error":"io.systemd.UserDatabase.ServiceNotAvailable"}"#,
            "",
        ] {
            assert_eq!(named(bad), None, "{bad}");
        }
    }

    #[test]
    fn device_names() {
        for (device, user, is) in [
            ("home-ann", "ann", true),
            ("home-ann.2", "ann", true),
            ("home-ann-2", "ann", false),
            ("home-ann.", "ann", false),
            ("home-ann.retired-12", "ann", false),
            ("home-ann", "an", false),
            ("swap", "ann", false),
        ] {
            assert_eq!(is_folder_of(device, user), is, "{device} {user}");
        }
    }
}
