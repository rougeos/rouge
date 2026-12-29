//! The texts of `/proc` that are read, each a pure function.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use crate::unit::app_of;

/// Device numbers, major and minor.
pub type Dev = (u32, u32);

#[derive(Debug, PartialEq, Eq)]
pub struct Mount {
    pub id: u64,
    pub dev: Dev,
    /// The folder of the file system that is mounted: `/` for the whole of it.
    pub root: PathBuf,
    pub point: PathBuf,
    /// No mount or unmount elsewhere reaches it.
    pub is_private: bool,
    /// The document portal's view.
    pub is_documents: bool,
}

/// A line of `/proc/PID/mountinfo`.
pub fn mount(line: &[u8]) -> Option<Mount> {
    let mut fields = line.split(|b| *b == b' ');
    let id = number(fields.next()?)?;
    fields.next()?;
    let (major, minor) = std::str::from_utf8(fields.next()?).ok()?.split_once(':')?;
    let dev = (major.parse().ok()?, minor.parse().ok()?);
    let root = path(fields.next()?);
    let point = path(fields.next()?);
    fields.next()?;
    let mut is_private = true;
    for tag in fields.by_ref().take_while(|f| *f != b"-") {
        is_private &= !(tag.starts_with(b"shared:") || tag.starts_with(b"master:"));
    }
    let is_documents = fields.next()? == b"fuse.portal";
    Some(Mount { id, dev, root, point, is_private, is_documents })
}

/// A path with the list's `\ooo` put back.
fn path(field: &[u8]) -> PathBuf {
    let mut out = Vec::with_capacity(field.len());
    let mut at = 0;
    while at < field.len() {
        let digits = field.get(at + 1..at + 4).filter(|_| field[at] == b'\\');
        let byte = digits.and_then(|d| u8::from_str_radix(std::str::from_utf8(d).ok()?, 8).ok());
        out.push(byte.unwrap_or(field[at]));
        at += if byte.is_some() { 4 } else { 1 };
    }
    OsString::from_vec(out).into()
}

fn number(text: &[u8]) -> Option<u64> {
    std::str::from_utf8(text).ok()?.trim().parse().ok()
}

/// The mount and the flags of a descriptor, from its `fdinfo`.
pub fn descriptor(info: &[u8]) -> Option<(u64, u32)> {
    let value = |name: &[u8]| info.split(|b| *b == b'\n').find_map(|line| line.strip_prefix(name));
    let flags = std::str::from_utf8(value(b"flags:")?).ok()?;
    Some((number(value(b"mnt_id:")?)?, u32::from_str_radix(flags.trim(), 8).ok()?))
}

/// Whether a descriptor with these flags can change what is in the file.
pub fn can_write(flags: u32) -> bool {
    const ACCESS: u32 = 0o3;
    const PATH: u32 = 0o10_000_000; // O_PATH: the same number on x86_64 and aarch64.
    flags & PATH == 0 && flags & ACCESS != 0
}

/// A mapped file: its device, its path and whether a write to the memory reaches it.
pub fn mapping(line: &[u8]) -> Option<(Dev, PathBuf, bool)> {
    let mut rest = line.strip_suffix(b"\n").unwrap_or(line);
    let mut fields = [&[][..]; 5];
    for field in &mut fields {
        let end = rest.iter().position(|b| *b == b' ')?;
        (*field, rest) = (&rest[..end], &rest[end + 1..]);
    }
    let [_, perms, _, dev, inode] = fields;
    if number(inode)? == 0 {
        return None;
    }
    let (major, minor) = std::str::from_utf8(dev).ok()?.split_once(':')?;
    let dev = (u32::from_str_radix(major, 16).ok()?, u32::from_str_radix(minor, 16).ok()?);
    let start = rest.iter().position(|b| *b != b' ')?;
    let path = OsString::from_vec(rest[start..].to_vec()).into();
    Some((dev, path, perms.get(1) == Some(&b'w') && perms.get(3) == Some(&b's')))
}

/// The lines that are there to their end: the last one of a text that was cut is left out.
fn whole_lines(text: &str) -> impl Iterator<Item = &str> {
    text.split_inclusive('\n').filter_map(|line| line.strip_suffix('\n'))
}

/// The unit of a process, from its `cgroup` file, and the app it is of. In the person's `app.slice`
/// it is the first unit that is named after an app, so that what an app makes below its own unit does
/// not name another. Elsewhere the innermost unit, of no app.
pub fn unit(cgroup: &str, uid: u32) -> (Option<String>, Option<String>) {
    let Some(group) = whole_lines(cgroup).find_map(|line| line.strip_prefix("0::")) else { return (None, None) };
    if let Some((_, below)) = group.split_once(&format!("/user@{uid}.service/app.slice/")) {
        if let Some((unit, app)) = below.split('/').find_map(|unit| Some((unit, app_of(unit)?))) {
            return (Some(unit.to_string()), Some(app));
        }
    }
    let unit = group.rsplit('/').find(|part| part.ends_with(".service") || part.ends_with(".scope"));
    (unit.map(str::to_string), None)
}

/// The dev environment that a Flatpak app was started in, as its `.flatpak-info` records it.
pub fn environment(info: &str) -> Option<String> {
    let mut section = "";
    for line in whole_lines(info) {
        if line.starts_with('[') {
            section = line;
        } else if let Some(id) = line.strip_prefix("ROUGE_ENVIRONMENT=").filter(|_| section == "[Environment]") {
            let is_fit = !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
            return is_fit.then(|| id.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mount() {
        let line = b"97 30 0:43 / /run/media/ann/My\\040Disk rw,nosuid shared:5 master:1 - vfat /dev/sda1 rw";
        let m = mount(line).unwrap();
        assert_eq!((m.id, m.dev, m.root, m.point), (97, (0, 43), "/".into(), "/run/media/ann/My Disk".into()));
        assert!(!m.is_private && !m.is_documents);
        let m = mount(b"98 30 8:1 /a /mnt rw - fuse.portal portal rw").unwrap();
        assert!(m.is_private && m.is_documents);
        assert_eq!(mount(b"98 30 8:1 /a /mnt rw"), None);
    }

    #[test]
    fn descriptors_and_mappings() {
        assert_eq!(descriptor(b"pos:\t0\nflags:\t0100002\nmnt_id:\t31\nino:\t5\n"), Some((31, 0o100002)));
        assert!(can_write(0o100002) && can_write(0o1) && !can_write(0o100000) && !can_write(0o10000002));
        let line = b"7f00-7f01 rw-s 00000000 00:2a 12                         /mnt/a b\n";
        assert_eq!(mapping(line), Some(((0, 42), "/mnt/a b".into(), true)));
        assert!(!mapping(b"7f00-7f01 rw-p 00000000 08:01 12 /a\n").unwrap().2);
        assert_eq!(mapping(b"7f00-7f01 rw-p 00000000 00:00 0 \n"), None);
    }

    #[test]
    fn the_unit_of_a_group() {
        let own = "0::/user.slice/user-1000.slice/user@1000.service";
        let of = |below: &str| unit(&format!("{own}/{below}\n"), 1000);
        let some = |unit: &str, app: Option<&str>| (Some(unit.to_string()), app.map(str::to_string));
        assert_eq!(of("app.slice/app-org.example.Files.service"), some("app-org.example.Files.service", Some("org.example.Files")));
        assert_eq!(of("app.slice/app-org.example.Files.slice/app-org.example.Files@2.service"), some("app-org.example.Files@2.service", Some("org.example.Files")));
        assert_eq!(of("app.slice/app-org.example.Files.service/app-org.example.Bank.service"), some("app-org.example.Files.service", Some("org.example.Files")));
        assert_eq!(of("session.slice/app-org.example.Files.service"), some("app-org.example.Files.service", None));
        assert_eq!(unit("0::/user.slice/user-1000.slice/session-2.scope\n", 1000), some("session-2.scope", None));
        assert_eq!(unit(&format!("{own}/app.slice/app-org.example.Files.service\n"), 1001).1, None);
        // Cut: no line's end.
        assert_eq!(unit(&format!("{own}/app.slice/app-org.example.Files.service"), 1000), (None, None));
    }

    #[test]
    fn the_environment_of_a_start() {
        assert_eq!(environment("[Application]\nname=a.b\n[Environment]\nROUGE_ENVIRONMENT=9c1e44\n"), Some("9c1e44".into()));
        assert_eq!(environment("[Application]\nROUGE_ENVIRONMENT=9c1e44\n"), None);
        assert_eq!(environment("[Environment]\nROUGE_ENVIRONMENT=../x\n"), None);
        assert_eq!(environment("[Environment]\nROUGE_ENVIRONMENT=9c1"), None);
    }
}
