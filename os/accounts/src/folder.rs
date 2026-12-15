//! Opening and closing a folder in the kernel (spec 26 sections 2, 6.5 and
//! 6.6), and the folder images on /home (the `Images` of steps.rs).
//!
//! Inside the image, btrfs's top level holds `home` (mounted at
//! /home/<user>: root-owned, group the user, 0750, always read-only) with
//! `apps`, `config` and `user` in it, and `rouge/record.json`, the in-folder
//! copy of the record. The top level is mounted only for a moment, at a
//! root-only path, by the service.

use crate::luks::{self, Device};
use crate::mounts;
use crate::record::Record;
use crate::steps::{Images, Keys, Res};
use crate::store;
use std::ffi::CString;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const STAGE: &str = "/run/rouge/accounts/mnt";
const OPTIONS: &str = "compress=zstd:1,discard=async";
/// The LUKS2 header and key-slot area: allocated before formatting, so that
/// header writes never need new space on the partition.
const HEADER_BYTES: i64 = 16 << 20;
const FS_IOC_GETFLAGS: libc::c_ulong = 0x8008_6601;
const FS_IOC_SETFLAGS: libc::c_ulong = 0x4008_6602;
const FS_NOCOW_FL: libc::c_long = 0x0080_0000;

pub fn dm_name(user: &str) -> String {
    format!("home-{user}")
}

pub fn home_of(user: &str) -> String {
    format!("/home/{user}")
}

fn stage_of(user: &str) -> String {
    format!("{STAGE}/{user}")
}

fn c(s: &str) -> Res<CString> {
    CString::new(s).map_err(|_| format!("{s:?}: NUL in path"))
}

fn mount(src: Option<&str>, target: &str, fstype: Option<&str>, flags: libc::c_ulong, data: Option<&str>) -> Res<()> {
    let (s, t, f, d) = (src.map(c).transpose()?, c(target)?, fstype.map(c).transpose()?, data.map(c).transpose()?);
    let p = |x: &Option<CString>| x.as_ref().map(|v| v.as_ptr()).unwrap_or(std::ptr::null());
    // SAFETY: valid C strings or NULL, as mount(2) accepts.
    let r = unsafe { libc::mount(p(&s), t.as_ptr(), p(&f), flags, p(&d).cast()) };
    if r != 0 {
        return Err(format!("mount {} on {target}: {}", src.unwrap_or("-"), std::io::Error::last_os_error()));
    }
    Ok(())
}

fn umount_once(target: &str) -> std::io::Result<()> {
    let t = CString::new(target).map_err(|_| std::io::Error::from_raw_os_error(libc::EINVAL))?;
    // SAFETY: a valid path.
    if unsafe { libc::umount2(t.as_ptr(), 0) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Unmount everything at `target`, retrying while it is busy, up to `limit`.
fn umount_all(target: &str, limit: Duration) -> Res<()> {
    let t0 = Instant::now();
    while mounts::is_mounted(target) {
        match umount_once(target) {
            Ok(()) => {}
            Err(e) if e.raw_os_error() == Some(libc::EBUSY) && t0.elapsed() < limit => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => return Err(format!("unmount {target}: {e}")),
        }
    }
    Ok(())
}

const BIND_RW: libc::c_ulong = libc::MS_REMOUNT | libc::MS_BIND | libc::MS_NODEV | libc::MS_NOSUID;

/// Mount the top level of the open device at the staging path.
pub fn mount_top(user: &str) -> Res<PathBuf> {
    let st = stage_of(user);
    std::fs::create_dir_all(&st).map_err(|e| format!("mkdir {st}: {e}"))?;
    let _ = std::fs::set_permissions(STAGE, std::fs::Permissions::from_mode(0o700));
    if !mounts::is_mounted(&st) {
        let dev = format!("/dev/mapper/{}", dm_name(user));
        mount(Some(&dev), &st, Some("btrfs"), libc::MS_NODEV | libc::MS_NOSUID, Some(OPTIONS))?;
    }
    // Private: /run is a shared mount, so without this /home/<user> (bound
    // from here) would join this mount's peer group, the folders' own binds
    // would propagate back under it, and it could not be unmounted.
    mount(None, &st, None, libc::MS_PRIVATE, None)?;
    Ok(PathBuf::from(st))
}

pub fn unmount_top(user: &str) -> Res<()> {
    let st = stage_of(user);
    umount_all(&st, Duration::from_secs(5))?;
    let _ = std::fs::remove_dir(&st);
    Ok(())
}

/// With the top level mounted: `home` onto /home/<user>, each of the three
/// folders bound onto itself read-write, the root read-only.
pub fn attach(user: &str) -> Res<()> {
    let home = home_of(user);
    std::fs::create_dir_all(&home).map_err(|e| format!("mkdir {home}: {e}"))?;
    if !mounts::is_mounted(&home) {
        mount(Some(&format!("{}/home", stage_of(user))), &home, None, libc::MS_BIND, None)?;
    }
    ensure_locked(&home)
}

/// The lock of spec 26 section 2: every folder bound read-write onto itself,
/// the root's mount read-only. Also used at start-up on folders that were
/// open when the service stopped.
pub fn ensure_locked(home: &str) -> Res<()> {
    if !mounts::is_mounted(home) {
        return Err(format!("{home} is not mounted"));
    }
    for d in mounts::FOLDERS {
        let p = format!("{home}/{d}");
        if !Path::new(&p).is_dir() {
            continue;
        }
        if !mounts::is_mounted(&p) {
            mount(Some(&p), &p, None, libc::MS_BIND, None)?;
        }
        // Always, not only for a bind made here: a bind made under the
        // read-only root starts read-only, and a repair cut short between
        // the two calls leaves it so.
        mount(None, &p, None, BIND_RW, None)?;
    }
    if !mounts::locked(home) {
        mount(None, home, None, BIND_RW | libc::MS_RDONLY, None)?;
    }
    if !mounts::locked(home) {
        return Err(format!("{home}: the root is still writable after locking"));
    }
    Ok(())
}

/// Close the folder: unmount the folders and the root, then the device.
/// Returns how long the device took to close.
pub fn close(user: &str) -> Res<f64> {
    let home = home_of(user);
    for d in ["user", "config", "apps"] {
        umount_all(&format!("{home}/{d}"), Duration::from_secs(5))?;
    }
    umount_all(&home, Duration::from_secs(5))?;
    unmount_top(user)?;
    let t0 = Instant::now();
    let dm = dm_name(user);
    loop {
        if !luks::is_active(&dm) {
            break;
        }
        match luks::deactivate(&dm) {
            Ok(()) => break,
            Err(e) if t0.elapsed() < Duration::from_secs(10) => {
                eprintln!("{user}: {e}; retrying");
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(format!("{e} (still in use after 10 s; holders: {})", holders(user))),
        }
    }
    Ok(t0.elapsed().as_secs_f64())
}

/// Processes whose mount namespace still has the folder mounted (to say
/// why a device does not close).
fn holders(user: &str) -> String {
    let dev = format!("/dev/mapper/{}", dm_name(user));
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir("/proc") {
        for e in rd.flatten() {
            let pid = e.file_name().to_string_lossy().into_owned();
            if !pid.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if let Ok(mi) = std::fs::read_to_string(format!("/proc/{pid}/mountinfo")) {
                if mi.lines().any(|l| l.contains(&dev) || l.contains(&format!(" /home/{user} "))) {
                    let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default();
                    out.push(format!("{pid}:{}", comm.trim()));
                }
            }
            if out.len() >= 10 {
                break;
            }
        }
    }
    if out.is_empty() { "none found".into() } else { out.join(" ") }
}

/// Give the partition back the blocks the folder freed and has not
/// discarded yet (btrfs's async discard waits a while before it does):
/// FITRIM on the open folder. Returns the bytes trimmed. Best effort.
pub fn trim(user: &str) -> Res<u64> {
    use std::os::unix::io::AsRawFd;
    #[repr(C)]
    struct Range {
        start: u64,
        len: u64,
        minlen: u64,
    }
    const FITRIM: libc::c_ulong = 0xC018_5879;
    let p = format!("{}/user", home_of(user));
    let f = std::fs::File::open(&p).map_err(|e| format!("{p}: {e}"))?;
    let mut r = Range { start: 0, len: u64::MAX, minlen: 0 };
    // SAFETY: FITRIM reads and writes one fstrim_range.
    if unsafe { libc::ioctl(f.as_raw_fd(), FITRIM, &mut r) } != 0 {
        return Err(format!("trim {p}: {}", std::io::Error::last_os_error()));
    }
    Ok(r.len)
}

pub fn is_open(user: &str) -> bool {
    luks::is_active(&dm_name(user)) || mounts::is_mounted(&home_of(user))
}

/// What an interrupted sign-in or sign-out leaves: the device open with the
/// folder not mounted. Taken down. Returns whether anything was.
pub fn clear_stale(user: &str) -> Res<bool> {
    let home = home_of(user);
    if mounts::is_mounted(&home) || !luks::is_active(&dm_name(user)) {
        return Ok(false);
    }
    close(user)?;
    Ok(true)
}

// --- the in-folder copy -------------------------------------------------------

fn folder_copy_path(top: &Path) -> PathBuf {
    top.join("rouge").join("record.json")
}

pub fn read_folder_copy(top: &Path) -> Option<Record> {
    let b = std::fs::read(folder_copy_path(top)).ok()?;
    Record::from_json(&serde_json::from_slice(&b).ok()?).ok()
}

pub fn write_folder_copy(top: &Path, rec: &Record) -> Res<()> {
    let dir = top.join("rouge");
    std::fs::create_dir_all(&dir).map_err(|e| format!("mkdir {}: {e}", dir.display()))?;
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    let data = serde_json::to_vec_pretty(&rec.to_json()).map_err(|e| e.to_string())?;
    store::write_atomic(&folder_copy_path(top), &data, 0o600)
}

// --- the images ---------------------------------------------------------------

pub struct Disk {
    pub home: PathBuf,
}

impl Disk {
    fn image(&self, user: &str) -> PathBuf {
        self.home.join(format!("{user}.home"))
    }

    fn unfinished_image(&self, user: &str) -> PathBuf {
        self.home.join(format!("{user}.home.new"))
    }

    pub fn image_path(&self, user: &str) -> String {
        self.image(user).to_string_lossy().into_owned()
    }

    /// Open the image's device and check the secret by opening it.
    pub fn activate(&self, user: &str, secret: &[u8]) -> Res<u32> {
        Device::open(&self.image_path(user))?.activate(&dm_name(user), secret)
    }

    fn list(&self, suffix: &str) -> Res<Vec<String>> {
        let mut v: Vec<String> = std::fs::read_dir(&self.home)
            .map_err(|e| format!("{}: {e}", self.home.display()))?
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
            .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(suffix)).map(String::from))
            .filter(|n| crate::util::valid_name(n))
            .collect();
        v.sort();
        Ok(v)
    }
}

fn set_nocow(f: &std::fs::File) -> Res<()> {
    use std::os::unix::io::AsRawFd;
    let mut flags: libc::c_long = 0;
    // SAFETY: FS_IOC_GETFLAGS/SETFLAGS read and write one long.
    unsafe {
        if libc::ioctl(f.as_raw_fd(), FS_IOC_GETFLAGS, &mut flags) != 0 {
            return Err(format!("get file flags: {}", std::io::Error::last_os_error()));
        }
        flags |= FS_NOCOW_FL;
        if libc::ioctl(f.as_raw_fd(), FS_IOC_SETFLAGS, &flags) != 0 {
            return Err(format!("set no copy-on-write: {}", std::io::Error::last_os_error()));
        }
    }
    Ok(())
}

impl Images for Disk {
    fn names(&self) -> Res<Vec<String>> {
        self.list(".home")
    }

    fn unfinished(&self) -> Res<Vec<String>> {
        self.list(".home.new")
    }

    fn exists(&self, user: &str) -> Res<bool> {
        let p = self.image(user);
        match std::fs::symlink_metadata(&p) {
            Ok(m) if m.file_type().is_file() => Ok(true),
            Ok(_) => Err(format!("{} is not a regular file", p.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(format!("{}: {e}", p.display())),
        }
    }

    fn open(&self, user: &str) -> Res<Box<dyn Keys>> {
        Ok(Box::new(Device::open(&self.image_path(user))?))
    }

    fn begin(&self, user: &str, size: u64) -> Res<()> {
        use std::os::unix::fs::OpenOptionsExt;
        use std::os::unix::io::AsRawFd;
        let p = self.unfinished_image(user);
        let _ = std::fs::remove_file(&p);
        let f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&p)
            .map_err(|e| format!("create {}: {e}", p.display()))?;
        set_nocow(&f)?;
        f.set_len(size).map_err(|e| format!("size {}: {e}", p.display()))?;
        // SAFETY: fallocate on an open file descriptor.
        if unsafe { libc::fallocate(f.as_raw_fd(), 0, 0, HEADER_BYTES) } != 0 {
            return Err(format!("allocate the header of {}: {}", p.display(), std::io::Error::last_os_error()));
        }
        f.sync_all().map_err(|e| format!("fsync {}: {e}", p.display()))
    }

    fn format(&self, user: &str, volume_key: &[u8]) -> Res<Box<dyn Keys>> {
        Ok(Box::new(Device::format(&self.unfinished_image(user).to_string_lossy(), volume_key, user)?))
    }

    fn populate(&self, user: &str, rec: &Record, secret: &[u8]) -> Res<Vec<String>> {
        let dm = dm_name(user);
        Device::open(&self.unfinished_image(user).to_string_lossy())?.activate(&dm, secret)?;
        let r = (|| -> Res<Vec<String>> {
            crate::util::must("mkfs.btrfs", &["-q", "-f", "-L", user, &format!("/dev/mapper/{dm}")])?;
            let top = mount_top(user)?;
            let r = layout(&top, rec);
            let u = unmount_top(user);
            let entries = r?;
            u?;
            Ok(entries)
        })();
        let d = luks::deactivate(&dm);
        let entries = r?;
        d?;
        Ok(entries)
    }

    fn commit(&self, user: &str) -> Res<()> {
        let (from, to) = (self.unfinished_image(user), self.image(user));
        std::fs::File::open(&from).and_then(|f| f.sync_all()).map_err(|e| format!("fsync {}: {e}", from.display()))?;
        std::fs::rename(&from, &to).map_err(|e| format!("rename {}: {e}", from.display()))?;
        let mp = self.home.join(user);
        if !mp.exists() {
            std::fs::create_dir(&mp).map_err(|e| format!("mkdir {}: {e}", mp.display()))?;
        }
        std::fs::set_permissions(&mp, std::fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
        store::fsync_dir(&self.home)
    }

    fn remove(&self, user: &str) -> Res<()> {
        for p in [self.unfinished_image(user), self.image(user)] {
            match std::fs::remove_file(&p) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("remove {}: {e}", p.display())),
            }
        }
        let mp = self.home.join(user);
        if mp.is_dir() && !mounts::is_mounted(&mp.to_string_lossy()) {
            let _ = std::fs::remove_dir(&mp);
        }
        store::fsync_dir(&self.home)
    }

    fn remove_unfinished(&self, user: &str) -> Res<bool> {
        store::remove_durable(&self.unfinished_image(user))
    }

    fn close(&self, user: &str) -> Res<bool> {
        clear_stale(user)
    }
}

/// The inside of a new folder, its top level mounted at `top`.
fn layout(top: &Path, rec: &Record) -> Res<Vec<String>> {
    let (uid, gid) = (rec.uid, rec.gid);
    let home = top.join("home");
    let sub = |p: &Path| crate::util::must("btrfs", &["-q", "subvolume", "create", &p.to_string_lossy()]).map(|_| ());
    sub(&home)?;
    let own = |p: &Path, u: u32, g: u32, mode: u32| -> Res<()> {
        std::os::unix::fs::chown(p, Some(u), Some(g)).map_err(|e| format!("chown {}: {e}", p.display()))?;
        std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).map_err(|e| format!("chmod {}: {e}", p.display()))
    };
    // The root: root's, group the user; the user can list it, not change it.
    own(&home, 0, gid, 0o750)?;
    for d in mounts::FOLDERS {
        let p = home.join(d);
        sub(&p)?;
        own(&p, uid, gid, 0o700)?;
    }
    // git uses $XDG_CONFIG_HOME/git/config only if it exists (spec 04
    // section 9.3); the XDG folders live in config/xdg.
    for d in ["config/xdg", "config/xdg/config", "config/xdg/config/git", "config/xdg/data", "config/xdg/state"] {
        let p = home.join(d);
        std::fs::create_dir_all(&p).map_err(|e| format!("mkdir {}: {e}", p.display()))?;
        own(&p, uid, gid, 0o700)?;
    }
    let git = home.join("config/xdg/config/git/config");
    std::fs::write(&git, b"").map_err(|e| format!("{}: {e}", git.display()))?;
    own(&git, uid, gid, 0o600)?;
    write_folder_copy(top, rec)?;
    let entries = mounts::root_entries(&home.to_string_lossy());
    if entries != ["apps", "config", "user"] {
        return Err(format!("unexpected entries in the root: {entries:?}"));
    }
    crate::util::must("sync", &["-f", &home.to_string_lossy()])?;
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Review finding 2: an image lookup that fails (here ENOTDIR) is an
    // error, not "no image".
    #[test]
    fn a_failed_image_lookup_is_an_error_not_absent() {
        let d = store::temp_dir("exists");
        let f = d.join("not-a-dir");
        std::fs::write(&f, b"").unwrap();
        assert_ne!(format!("{:?}", Disk { home: f }.exists("u")), "false", "a lookup that failed read as absent");
        let disk = Disk { home: d.clone() };
        assert_eq!(format!("{:?}", disk.exists("u")), "Ok(false)");
        std::fs::write(d.join("u.home"), b"").unwrap();
        assert_eq!(format!("{:?}", disk.exists("u")), "Ok(true)");
        std::fs::remove_dir_all(&d).unwrap();
    }

    fn read_only(p: &str) -> bool {
        let c = CString::new(p).unwrap();
        let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
        // SAFETY: valid path and output struct.
        assert_eq!(unsafe { libc::statvfs(c.as_ptr(), &mut st) }, 0);
        st.f_flag & libc::ST_RDONLY != 0
    }

    // Review finding 7: a sign-out cut after unmounting a folder, then a
    // start-up killed after binding it again (a bind made under the
    // read-only root starts read-only): the next repair makes it writable.
    #[test]
    #[ignore = "needs root in a private mount namespace: sudo unshare -m --propagation private <test binary> --ignored"]
    fn lock_repair_makes_a_read_only_folder_writable() {
        let base = store::temp_dir("lock");
        let b = base.to_string_lossy().into_owned();
        mount(Some("tmpfs"), &b, Some("tmpfs"), 0, None).unwrap();
        let home = format!("{b}/home");
        for d in mounts::FOLDERS {
            std::fs::create_dir_all(format!("{home}/{d}")).unwrap();
        }
        mount(Some(&home), &home, None, libc::MS_BIND, None).unwrap();
        ensure_locked(&home).unwrap();
        assert!(read_only(&home) && !read_only(&format!("{home}/user")));
        let user = format!("{home}/user");
        umount_once(&user).unwrap();
        mount(Some(&user), &user, None, libc::MS_BIND, None).unwrap();
        assert!(read_only(&user), "the scenario: the new bind starts read-only");
        let r = ensure_locked(&home);
        assert!(r.is_ok() && !read_only(&user) && mounts::locked(&home), "not repaired: {r:?}");
        std::fs::write(format!("{user}/f"), b"x").unwrap();
        let t = CString::new(b.as_str()).unwrap();
        // SAFETY: a valid path.
        unsafe { libc::umount2(t.as_ptr(), libc::MNT_DETACH) };
        let _ = std::fs::remove_dir_all(&base);
    }
}
