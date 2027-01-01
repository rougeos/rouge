//! What a file has beside its content, mode and times, carried to its copy
//! (packages/fs/README.md, "What comes with a copy"): the attributes that people and apps attach,
//! and the access list, with a folder's default one.
//!
//! Read from the file that is open and set on the file that is open, names and values as bytes. What
//! the copy cannot take is told, never an error that loses the copy.
//!
//! On Linux the attributes named `user.*`: where a download came from, tags, a comment. `security.*`
//! and `trusted.*` are the system's own, and hold rights and labels that a copy must not be given.
//! The document portal's say where the file that it shows is, which is not true of a copy. macOS has
//! no such kinds of names, and every one is carried: the mark of a download among them.

use std::ffi::CStr;
use std::fs::{File, Permissions};
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd};
use std::os::unix::fs::PermissionsExt;

use super::Side;

/// The kernel's own limit for the list of names and for one value.
const LARGEST: usize = 64 << 10;

/// The most that all values of one file may take. macOS allows a value of any size.
const MOST: usize = 1 << 20;

/// The access list's name; macOS keeps its lists apart from the attributes and the mode.
const ACCESS_LIST: &CStr = c"system.posix_acl_access";
/// The list that a folder gives to what is made in it.
const DEFAULT_LIST: &CStr = c"system.posix_acl_default";

/// What did not come with a copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NotKept {
    /// An attribute that was attached to the file is not attached to the copy.
    pub attributes: bool,
    /// The copy has no access list like the file's: it is open to nobody more than the file was, and
    /// can be to fewer.
    pub access_list: bool,
}

/// Gives the folder `to` what the folder `from` has beside its content and its times: its
/// attributes, its permissions, its access list and its default one. Both are open for reading. The
/// bit that has new items take the folder's group stays as `to` has it: that group is not carried.
/// Permissions that the volume does not hold are left as they are, as for a file.
///
/// An error is a folder that could not be looked at, or an item that is not a folder.
pub fn copy_attributes(from: BorrowedFd<'_>, to: BorrowedFd<'_>) -> Result<NotKept, (Side, io::Error)> {
    let open = |side: Side, fd: BorrowedFd<'_>| {
        let file = File::from(fd.try_clone_to_owned().map_err(|e| (side, e))?);
        let facts = file.metadata().map_err(|e| (side, e))?;
        if !facts.is_dir() {
            return Err((side, io::Error::from_raw_os_error(libc::ENOTDIR)));
        }
        Ok((file, facts.permissions().mode()))
    };
    let (from, mode) = open(Side::Source, from)?;
    let (to, mode_there) = open(Side::Destination, to)?;
    let (not_kept, permissions) = carry(&from, &to, mode);
    // The sticky bit only takes rights away.
    let permissions = permissions | mode & 0o1000 | mode_there & 0o2000;
    let _ = to.set_permissions(Permissions::from_mode(permissions));
    Ok(not_kept)
}

/// Sets on `to`, which is still writable for its owner, the attributes and the access list of `from`,
/// whose mode is `mode`: what did not come, and the permissions that the copy is to have. A file
/// that has neither costs one call.
pub(super) fn carry(from: &File, to: &File, mode: u32) -> (NotKept, u32) {
    let mut not_kept = NotKept::default();
    let mode = mode & 0o777;
    let mut short = [0; 1024];
    let mut long = Vec::new();
    let listed = match sys::list(from, &mut short) {
        // More than fits in a short one.
        Err(e) if e.raw_os_error() == Some(libc::ERANGE) => {
            long.resize(LARGEST, 0);
            sys::list(from, &mut long).map(|n| &long[..n])
        }
        answer => answer.map(|n| &short[..n]),
    };
    // Whether the item may have each list: asked for if the names could not be read.
    let (has_list, has_default) = match listed {
        Ok(names) => {
            let mut value = Vec::new();
            let mut left = MOST;
            let (mut has_list, mut has_default) = (false, false);
            // Before the access list, which can take the owner's own right to write.
            for name in names.split_inclusive(|&b| b == 0).filter_map(|n| CStr::from_bytes_with_nul(n).ok()) {
                if name == ACCESS_LIST || name == DEFAULT_LIST {
                    has_list |= name == ACCESS_LIST;
                    has_default |= name == DEFAULT_LIST;
                    continue;
                }
                if !is_carried(name.to_bytes()) {
                    continue;
                }
                value.resize(LARGEST, 0);
                match sys::get(from, name, &mut value) {
                    Ok(n) if n <= left => {
                        left -= n;
                        not_kept.attributes |= sys::set(to, name, &value[..n]).is_err();
                    }
                    // Removed since the names were read: the file no longer has it.
                    Err(e) if e.raw_os_error() == Some(sys::GONE) => {}
                    _ => not_kept.attributes = true,
                }
            }
            (has_list, has_default)
        }
        // A file system that has neither.
        Err(e) if matches!(e.raw_os_error(), Some(libc::ENOTSUP | libc::ENOSYS)) => (false, false),
        Err(_) => {
            not_kept.attributes = true;
            // Only a folder has a default list.
            (true, from.metadata().is_ok_and(|facts| facts.is_dir()))
        }
    };
    if has_default {
        not_kept.access_list |= match list_of(from, DEFAULT_LIST) {
            Ok(None) => false,
            Ok(Some(list)) => sys::set(to, DEFAULT_LIST, &list).is_err(),
            Err(_) => true,
        };
    }
    if !has_list {
        return (not_kept, mode);
    }
    let permissions = match list_of(from, ACCESS_LIST) {
        Ok(None) => mode,
        Ok(Some(list)) => {
            if sys::set(to, ACCESS_LIST, &list).is_ok() {
                // The mode says the same as the list, so setting it changes nothing of it.
                mode
            } else {
                not_kept.access_list = true;
                without_list(&list, mode)
            }
        }
        // A list that cannot be read: for the owner alone.
        Err(_) => {
            not_kept.access_list = true;
            mode & 0o700
        }
    };
    (not_kept, permissions)
}

/// The access list of `file` of this name; None where it has none, or its file system keeps none.
fn list_of(file: &File, name: &CStr) -> io::Result<Option<Vec<u8>>> {
    let mut list = vec![0; LARGEST];
    match sys::get(file, name, &mut list) {
        Ok(n) => {
            list.truncate(n);
            Ok(Some(list))
        }
        Err(e) if matches!(e.raw_os_error(), Some(code) if code == sys::GONE || code == libc::ENOTSUP || code == libc::ENOSYS) => Ok(None),
        Err(e) => Err(e),
    }
}

/// An entry's tag, as linux/posix_acl.h has them.
const NAMED_PERSON: u16 = 0x02;
const OWNING_GROUP: u16 = 0x04;
const NAMED_GROUP: u16 = 0x08;
const MASK: u16 = 0x10;
const OTHERS: u16 = 0x20;

/// The permissions of a file that has no list, which give nobody more than `list` does (as
/// linux/posix_acl_xattr.h has it: the version 2, then each entry's tag, rights and number). A named
/// person or group may have fewer rights than the group or the others: without the entry they would
/// fall under one of those, so each is cut down to what every named entry has. One that cannot be
/// read leaves the owner's rights alone.
fn without_list(list: &[u8], mode: u32) -> u32 {
    let owner = mode & 0o700;
    let Some((version, entries)) = list.split_first_chunk::<4>() else { return owner };
    if u32::from_le_bytes(*version) != 2 || entries.len() % 8 != 0 {
        return owner;
    }
    let (entries, _) = entries.as_chunks::<8>();
    let entry = |e: &[u8; 8]| (u16::from_le_bytes([e[0], e[1]]), u32::from(e[2] & 7));
    let found = |tag| entries.iter().map(entry).find(|e| e.0 == tag).map(|e| e.1);
    let (Some(group), Some(others)) = (found(OWNING_GROUP), found(OTHERS)) else { return owner };
    let mask = found(MASK).unwrap_or(7);
    let named = entries.iter().map(entry).filter(|e| matches!(e.0, NAMED_PERSON | NAMED_GROUP)).fold(7, |all, e| all & e.1 & mask);
    owner | (group & mask & named) << 3 | (others & named)
}

#[cfg(target_os = "linux")]
fn is_carried(name: &[u8]) -> bool {
    name.starts_with(b"user.") && !name.starts_with(b"user.document-portal.")
}

#[cfg(not(target_os = "linux"))]
fn is_carried(_name: &[u8]) -> bool {
    true
}

/// The length the system answered, or its error.
fn answered(n: isize) -> io::Result<usize> {
    if n < 0 { Err(io::Error::last_os_error()) } else { Ok(n as usize) }
}

#[cfg(target_os = "linux")]
mod sys {
    use super::*;

    pub const GONE: i32 = libc::ENODATA;

    pub fn list(file: &File, into: &mut [u8]) -> io::Result<usize> {
        // SAFETY: the buffer has the length given, and the descriptor is open and borrowed.
        answered(unsafe { libc::flistxattr(file.as_raw_fd(), into.as_mut_ptr().cast(), into.len()) })
    }

    pub fn get(file: &File, name: &CStr, into: &mut [u8]) -> io::Result<usize> {
        // SAFETY: as for `list`, and the name is NUL-terminated and lives through the call.
        answered(unsafe { libc::fgetxattr(file.as_raw_fd(), name.as_ptr(), into.as_mut_ptr().cast(), into.len()) })
    }

    pub fn set(file: &File, name: &CStr, value: &[u8]) -> io::Result<()> {
        // SAFETY: as for `get`.
        let r = unsafe { libc::fsetxattr(file.as_raw_fd(), name.as_ptr(), value.as_ptr().cast(), value.len(), 0) };
        answered(r as isize).map(drop)
    }
}

#[cfg(target_vendor = "apple")]
mod sys {
    use super::*;

    pub const GONE: i32 = libc::ENOATTR;

    pub fn list(file: &File, into: &mut [u8]) -> io::Result<usize> {
        // SAFETY: the buffer has the length given, and the descriptor is open and borrowed.
        answered(unsafe { libc::flistxattr(file.as_raw_fd(), into.as_mut_ptr().cast(), into.len(), 0) })
    }

    pub fn get(file: &File, name: &CStr, into: &mut [u8]) -> io::Result<usize> {
        // SAFETY: as for `list`, and the name is NUL-terminated and lives through the call.
        answered(unsafe { libc::fgetxattr(file.as_raw_fd(), name.as_ptr(), into.as_mut_ptr().cast(), into.len(), 0, 0) })
    }

    pub fn set(file: &File, name: &CStr, value: &[u8]) -> io::Result<()> {
        // SAFETY: as for `get`.
        let r = unsafe { libc::fsetxattr(file.as_raw_fd(), name.as_ptr(), value.as_ptr().cast(), value.len(), 0, 0) };
        answered(r as isize).map(drop)
    }
}

#[cfg(not(any(target_os = "linux", target_vendor = "apple")))]
mod sys {
    use super::*;

    pub const GONE: i32 = libc::ENOENT;

    pub fn list(_file: &File, _into: &mut [u8]) -> io::Result<usize> {
        Ok(0)
    }

    pub fn get(_file: &File, _name: &CStr, _into: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::from_raw_os_error(libc::ENOSYS))
    }

    pub fn set(_file: &File, _name: &CStr, _value: &[u8]) -> io::Result<()> {
        Err(io::Error::from_raw_os_error(libc::ENOSYS))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list of these entries: tag and rights. The numbers of named ones are not read.
    fn list(entries: &[(u16, u32)]) -> Vec<u8> {
        let mut list = 2u32.to_le_bytes().to_vec();
        for &(tag, rights) in entries {
            list.extend(tag.to_le_bytes());
            list.extend((rights as u16).to_le_bytes());
            list.extend(1000u32.to_le_bytes());
        }
        list
    }

    /// What the system gives, by `list`, to one who is not the owner: the named person or not, in
    /// the owning group or not, in the named group or not.
    fn by_list(entries: &[(u16, u32)], is_person: bool, is_in_group: bool, is_in_named: bool) -> u32 {
        let has = |tag| entries.iter().find(|e| e.0 == tag).map(|e| e.1);
        let mask = has(MASK).unwrap_or(7);
        if is_person && let Some(rights) = has(NAMED_PERSON) {
            return rights & mask;
        }
        let groups = [is_in_group.then(|| has(OWNING_GROUP)), is_in_named.then(|| has(NAMED_GROUP))];
        let matched: Vec<u32> = groups.into_iter().flatten().flatten().collect();
        if matched.is_empty() { has(OTHERS).unwrap() } else { matched.into_iter().fold(0, |a, r| a | r) & mask }
    }

    #[test]
    fn without_its_list_a_copy_is_open_to_nobody_more_than_the_file() {
        let optional = || std::iter::once(None).chain((0..8).map(Some));
        let mut lists = 0;
        for group in 0..8 {
            for others in 0..8 {
                for mask in optional() {
                    for person in optional() {
                        for named in optional() {
                            let entries: Vec<(u16, u32)> = [(OWNING_GROUP, Some(group)), (OTHERS, Some(others)), (MASK, mask), (NAMED_PERSON, person), (NAMED_GROUP, named)]
                                .into_iter()
                                .filter_map(|(tag, rights)| Some((tag, rights?)))
                                .collect();
                            // As the system keeps it: the mode's group bits are the mask.
                            let mode = 0o600 | mask.unwrap_or(group) << 3 | others;
                            let copy = without_list(&list(&entries), mode);
                            assert_eq!(copy & 0o700, 0o600);
                            for who in 0..8 {
                                let (is_person, is_in_group, is_in_named) = (who & 1 != 0, who & 2 != 0, who & 4 != 0);
                                let had = by_list(&entries, is_person, is_in_group, is_in_named);
                                let has = if is_in_group { copy >> 3 & 7 } else { copy & 7 };
                                assert_eq!(has & !had, 0, "{entries:?}, {who}: {copy:o}");
                            }
                            // With nobody named, nothing is lost either.
                            if person.is_none() && named.is_none() {
                                assert_eq!(copy, 0o600 | (group & mask.unwrap_or(7)) << 3 | others);
                            }
                            lists += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(lists, 8 * 8 * 9 * 9 * 9);
    }

    #[test]
    fn a_list_that_cannot_be_read_leaves_the_owner_alone() {
        let whole = list(&[(OWNING_GROUP, 7), (OTHERS, 7)]);
        assert_eq!(without_list(&whole, 0o777), 0o777);
        for broken in [&whole[..0], &whole[..3], &whole[..7], &list(&[(OTHERS, 7)]), &list(&[(OWNING_GROUP, 7)]), &[3, 0, 0, 0]] {
            assert_eq!(without_list(broken, 0o777), 0o700, "{broken:?}");
        }
    }
}
