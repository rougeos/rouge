//! What is kept of an environment, and what a folder has to be to be one of
//! its folders.

use std::fs::File;
use std::io::{Error, ErrorKind, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};

pub type Res<T> = Result<T, String>;

/// An environment's record, `environment.json`.
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Record {
    pub id: String,
    pub name: String,
    pub image: String,
    pub folders: Vec<PathBuf>,
    /// The home of the user that commands run as in it: kept (kept.rs).
    #[serde(default = "root_home")]
    pub home: PathBuf,
    /// As written: empty in a record of before. Read it with `color`.
    #[serde(default)]
    pub color: String,
}

pub fn root_home() -> PathBuf {
    "/root".into()
}

/// The colors an environment can have. The words are all that is kept here: the
/// shades are the desktop's.
pub const COLORS: [&str; 8] = ["red", "orange", "yellow", "green", "teal", "blue", "purple", "pink"];

impl Record {
    /// The environment's color. Where the record has none, or a word that is not
    /// one of ours, one worked out from the id: the same at every read, and
    /// nothing is written.
    pub fn color(&self) -> &'static str {
        let own = COLORS.iter().find(|c| **c == self.color);
        let by_id = || &COLORS[(u64::from_str_radix(&self.id, 16).unwrap_or_default() % 8) as usize];
        own.unwrap_or_else(by_id)
    }
}

/// One of the colors that are not `taken`, by `random`; any, where all are.
fn pick(taken: &[&str], random: u8) -> &'static str {
    let free: Vec<_> = COLORS.into_iter().filter(|c| !taken.contains(c)).collect();
    let from = if free.is_empty() { &COLORS[..] } else { &free };
    from[usize::from(random) % from.len()]
}

/// The person whose environments these are.
pub struct Person {
    pub uid: u32,
    /// Their folder, with no symbolic link in the path.
    pub home: PathBuf,
    pub runtime: PathBuf,
}

impl Person {
    /// `uid`: the person's own number, also where this runs as the root of
    /// their user namespace.
    pub fn of(uid: u32) -> Res<Person> {
        let var = |name: &str| {
            std::env::var_os(name)
                .map(PathBuf::from)
                .ok_or(format!("no {name}"))
        };
        let home = var("HOME")?;
        let home = home
            .canonicalize()
            .map_err(|e| format!("{}: {e}", home.display()))?;
        Ok(Person {
            uid,
            home,
            runtime: var("XDG_RUNTIME_DIR")?,
        })
    }

    /// `~/config/environments`.
    pub fn environments(&self) -> PathBuf {
        self.home.join("config/environments")
    }

    pub fn folder_of(&self, id: &str) -> PathBuf {
        self.environments().join(id)
    }

    /// The engine's own state while it runs, emptied at each start.
    pub fn run_of(&self, id: &str) -> PathBuf {
        self.runtime.join(format!("rouge-environments/run-{id}"))
    }

    /// Where an engine that did not start leaves why.
    pub fn why_of(&self, id: &str) -> PathBuf {
        self.run_of(id).with_file_name(format!("why-{id}"))
    }

    /// There while the engine has ended for want of containers.
    pub fn idle_of(&self, id: &str) -> PathBuf {
        self.run_of(id).with_file_name(format!("idle-{id}"))
    }

    /// The folders that the engine was started with.
    pub fn view_of(&self, id: &str) -> PathBuf {
        self.run_of(id).with_file_name(format!("view-{id}"))
    }

    /// The engine's socket, which the person's service manager listens on.
    pub fn socket_of(&self, id: &str) -> PathBuf {
        self.runtime
            .join(format!("rouge-environments/engine-{id}.sock"))
    }

    pub fn load(&self, id: &str) -> Res<Record> {
        check_id(id)?;
        let path = self.folder_of(id).join("environment.json");
        let text = std::fs::read(&path).map_err(|e| match e.kind() {
            ErrorKind::NotFound => format!("there is no environment {id}"),
            _ => format!("{}: {e}", path.display()),
        })?;
        let record: Record =
            serde_json::from_slice(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        if record.id != id {
            return Err(format!(
                "{}: is another environment's record",
                path.display()
            ));
        }
        Ok(record)
    }

    /// Held while an environment is started or removed, so that the two do not
    /// cross: one command waits for the other. Let go when dropped, or at exec.
    pub fn lock(&self, id: &str) -> Res<File> {
        self.flock(id, 0)?.ok_or_else(|| format!("{id}: not locked"))
    }

    /// The same without waiting: `None` while another holds it.
    pub fn try_lock(&self, id: &str) -> Res<Option<File>> {
        self.flock(id, libc::LOCK_NB)
    }

    fn flock(&self, id: &str, how: libc::c_int) -> Res<Option<File>> {
        check_id(id)?;
        let path = self.folder_of(id);
        let folder = File::open(&path).map_err(|e| match e.kind() {
            ErrorKind::NotFound => format!("there is no environment {id}"),
            _ => format!("{}: {e}", path.display()),
        })?;
        // SAFETY: a descriptor that is open.
        if unsafe { libc::flock(folder.as_raw_fd(), libc::LOCK_EX | how) } < 0 {
            let error = Error::last_os_error();
            if error.kind() == ErrorKind::WouldBlock {
                return Ok(None);
            }
            return Err(format!("{}: {error}", path.display()));
        }
        Ok(Some(folder))
    }

    /// A random color that no environment of the person has, where one is left.
    /// Asked with the environments' folder locked.
    pub fn new_color(&self) -> Res<&'static str> {
        let entries = std::fs::read_dir(self.environments()).into_iter().flatten();
        let taken: Vec<_> = entries
            .filter_map(|e| Some(self.load(e.ok()?.file_name().to_str()?).ok()?.color()))
            .collect();
        let mut byte = [0];
        std::io::Read::read_exact(&mut File::open("/dev/urandom").map_err(|e| e.to_string())?, &mut byte)
            .map_err(|e| e.to_string())?;
        Ok(pick(&taken, byte[0]))
    }

    /// Makes the folders of a new environment and writes its record.
    pub fn save(&self, record: &Record) -> Res<()> {
        let folder = self.folder_of(&record.id);
        let made = |e: Error| format!("{}: {e}", folder.display());
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(self.environments())
            .map_err(made)?;
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&folder)
            .map_err(made)?;
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(folder.join("store"))
            .map_err(made)?;
        self.replace(record)
    }

    /// Writes the record of an environment that has its folder.
    pub fn replace(&self, record: &Record) -> Res<()> {
        let folder = self.folder_of(&record.id);
        let made = |e: Error| format!("{}: {e}", folder.display());
        let text = serde_json::to_vec_pretty(record).map_err(|e| e.to_string())?;
        let new = folder.join("environment.json.new");
        // What a write that was cut off left.
        let _ = std::fs::remove_file(&new);
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&new)
            .and_then(|mut f| f.write_all(&text).and_then(|()| f.sync_all()))
            .and_then(|()| std::fs::rename(&new, folder.join("environment.json")))
            .and_then(|()| File::open(&folder)?.sync_all())
            .map_err(made)
    }

    /// `folder` as an environment may have it: a folder at or under `~/files`,
    /// reached through no symbolic link. Opened, so that what is mounted is
    /// what was looked at.
    pub fn open_folder(&self, folder: &Path) -> Res<OwnedFd> {
        let shown = folder.display();
        let plain = folder.is_absolute()
            && folder
                .components()
                .all(|c| matches!(c, Component::RootDir | Component::Normal(_)))
            && folder.components().collect::<PathBuf>().as_os_str() == folder.as_os_str();
        if !plain {
            return Err(format!("{shown}: not a plain absolute path"));
        }
        // Podman's `-v` parts its argument there.
        if folder
            .as_os_str()
            .as_bytes()
            .iter()
            .any(|b| matches!(b, b':' | b'\n'))
            || folder.to_str().is_none()
        {
            return Err(format!(
                "{shown}: a folder of an environment has no colon or line break in its path"
            ));
        }
        if !folder.starts_with(self.home.join("files")) {
            return Err(format!(
                "{shown}: a folder of an environment is inside {}",
                self.home.join("files").display()
            ));
        }
        open_directory(folder).map_err(|e| match e.raw_os_error() {
            Some(libc::ELOOP) => format!("{shown}: there is a symbolic link in this path"),
            _ => format!("{shown}: {e}"),
        })
    }
}

/// A folder by its path, with no symbolic link anywhere in it.
pub fn open_directory(path: &Path) -> std::io::Result<OwnedFd> {
    #[repr(C)]
    struct OpenHow {
        flags: u64,
        mode: u64,
        resolve: u64,
    }
    const RESOLVE_NO_SYMLINKS: u64 = 0x04;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes())
        .map_err(|_| Error::from(ErrorKind::InvalidInput))?;
    let how = OpenHow {
        flags: (libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC) as u64,
        mode: 0,
        resolve: RESOLVE_NO_SYMLINKS,
    };
    let fd = unsafe {
        libc::syscall(
            libc::SYS_openat2,
            libc::AT_FDCWD,
            path.as_ptr(),
            &how as *const OpenHow,
            std::mem::size_of::<OpenHow>(),
        )
    };
    if fd < 0 {
        return Err(Error::last_os_error());
    }
    // SAFETY: a descriptor that the call has just made.
    Ok(unsafe { OwnedFd::from_raw_fd(fd as i32) })
}

/// Where an open folder can be named for as long as it is open.
pub fn by_fd(fd: &OwnedFd) -> PathBuf {
    format!("/proc/self/fd/{}", fd.as_raw_fd()).into()
}

/// An id is part of unit names and paths.
pub fn check_id(id: &str) -> Res<()> {
    if id.len() == 12 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        Ok(())
    } else {
        Err("not an environment's id".into())
    }
}

pub fn new_id() -> Res<String> {
    let mut bytes = [0u8; 6];
    std::io::Read::read_exact(
        &mut File::open("/dev/urandom").map_err(|e| e.to_string())?,
        &mut bytes,
    )
    .map_err(|e| e.to_string())?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Whether dev mode is on for `uid` now.
pub fn dev_mode_of(uid: u32) -> Option<bool> {
    std::fs::read(format!("/run/rouge/accounts-list/{uid}.json"))
        .ok()
        .as_deref()
        .and_then(dev_mode)
}

/// Whether dev mode is on, by the account's own row of the file that the
/// account service writes (spec 43 section 1). `None`: not known.
pub fn dev_mode(file: &[u8]) -> Option<bool> {
    let list: serde_json::Value = serde_json::from_slice(file).ok()?;
    let own = list
        .get("accounts")?
        .as_array()?
        .iter()
        .find(|a| a.get("own") == Some(&true.into()))?;
    Some(own.get("dev_mode") == Some(&true.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_mode_is_the_own_rows_and_unknown_without_one() {
        let own = |v: &str| {
            format!(r#"{{"version":1,"accounts":[{{"own":false,"dev_mode":true}},{v}]}}"#)
        };
        assert_eq!(
            dev_mode(own(r#"{"own":true,"dev_mode":true}"#).as_bytes()),
            Some(true)
        );
        assert_eq!(
            dev_mode(own(r#"{"own":true,"dev_mode":false}"#).as_bytes()),
            Some(false)
        );
        assert_eq!(dev_mode(own(r#"{"own":true}"#).as_bytes()), Some(false));
        assert_eq!(dev_mode(own(r#"{"own":false}"#).as_bytes()), None);
        assert_eq!(dev_mode(b"{"), None);
    }

    #[test]
    fn a_record_without_a_color_has_one_by_its_id_and_a_new_one_is_free() {
        let of = |id: &str, color: &str| {
            let text = format!(r#"{{"id":"{id}","name":"n","image":"i","folders":[]{color}}}"#);
            serde_json::from_str::<Record>(&text).unwrap()
        };
        let old = of("0123456789ab", "");
        assert_eq!((old.color(), old.color()), (COLORS[3], COLORS[3]));
        assert_eq!(of("0123456789ab", r#","color":"mauve""#).color(), COLORS[3]);
        assert_eq!(of("0123456789ab", r#","color":"pink""#).color(), "pink");
        // Another id, another color.
        assert_ne!(of("0123456789ac", "").color(), old.color());
        for random in 0..=255 {
            assert_eq!(pick(&COLORS[..7], random), "pink");
            assert!(!["red", "blue"].contains(&pick(&["red", "blue"], random)));
        }
        assert_eq!(pick(&COLORS, 9), "orange");
    }

    #[test]
    fn an_id_is_twelve_hex_digits() {
        assert!(check_id(&new_id().unwrap()).is_ok());
        for bad in [
            "",
            "0123456789a",
            "0123456789abc",
            "0123456789AB",
            "../../../etc",
            "0123456789a@",
        ] {
            assert!(check_id(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_folder_is_under_files_and_has_no_link_in_it() {
        let top = std::env::temp_dir().join(format!("rouge-env-test-{}", new_id().unwrap()));
        std::fs::create_dir_all(top.join("files/work/in")).unwrap();
        std::fs::create_dir_all(top.join("config")).unwrap();
        std::fs::create_dir_all(top.join("apps")).unwrap();
        std::fs::create_dir_all(top.join("trash/files")).unwrap();
        std::os::unix::fs::symlink(top.join("config"), top.join("files/out")).unwrap();
        std::os::unix::fs::symlink(top.join("files/work"), top.join("files/alias")).unwrap();
        let home = top.canonicalize().unwrap();
        let person = Person {
            uid: 0,
            home: home.clone(),
            runtime: home.clone(),
        };
        for good in ["files", "files/work", "files/work/in"] {
            assert!(person.open_folder(&home.join(good)).is_ok(), "{good}");
        }
        for bad in [
            "config",
            "apps",
            "trash",
            "trash/files",
            "files/../trash",
            "",
            "files/out",
            "files/alias",
            "files/alias/in",
            "files/../config",
            "files/work/",
            "files/./work",
            "files/none",
        ] {
            let path = PathBuf::from(format!("{}/{bad}", home.display()));
            assert!(person.open_folder(&path).is_err(), "{bad:?}");
        }
        assert!(person.open_folder(Path::new("files/work")).is_err());
        std::fs::remove_dir_all(top).unwrap();
    }
}
