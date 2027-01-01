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
use std::fs::{File, Metadata, Permissions};
use std::io;
use std::os::fd::{AsRawFd, BorrowedFd};
use std::os::unix::fs::{MetadataExt, PermissionsExt};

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
    /// The copy has no access list like the file's: it is open to the person alone.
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
        Ok((file, facts))
    };
    let (from, facts) = open(Side::Source, from)?;
    let (to, facts_there) = open(Side::Destination, to)?;
    let (not_kept, permissions) = carry(&from, &to, &facts);
    // The sticky bit only takes rights away.
    let permissions = permissions | facts.mode() & 0o1000 | facts_there.mode() & 0o2000;
    let _ = to.set_permissions(Permissions::from_mode(permissions));
    Ok(not_kept)
}

/// Sets on `to`, which is still writable for its owner, the attributes and the access list of `from`,
/// whose facts are `facts`: what did not come, and the permissions that the copy is to have. A file
/// that has neither costs one call.
///
/// The copy's group is the person's, or the destination folder's. Where that is another than the
/// file's, the group and the others get what both had, in the mode and in a list alike: those of the
/// new group were others to the file, and those of the old one may be others to the copy.
pub(super) fn carry(from: &File, to: &File, facts: &Metadata) -> (NotKept, u32) {
    let mut not_kept = NotKept::default();
    let mode = facts.mode() & 0o777;
    let is_same_group = to.metadata().is_ok_and(|to| to.gid() == facts.gid());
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
    let is_default_lost = has_default
        && match list_of(from, DEFAULT_LIST) {
            Ok(None) => false,
            Ok(Some(list)) => !carried_list(list, is_same_group).is_some_and(|(list, _)| sys::set(to, DEFAULT_LIST, &list).is_ok()),
            Err(_) => true,
        };
    let without_list = if is_same_group { mode } else { for_another_group(mode) };
    // Nothing is asked of a file without a list.
    let list = if has_list { list_of(from, ACCESS_LIST) } else { Ok(None) };
    let permissions = match list {
        Ok(None) => without_list,
        Ok(Some(list)) => match carried_list(list, is_same_group) {
            // The mode's group bits are the list's mask, and its others' the list's.
            Some((list, others)) if sys::set(to, ACCESS_LIST, &list).is_ok() => mode & 0o770 | others,
            // The copy cannot say who may do what: it is the person's alone.
            _ => {
                not_kept.access_list = true;
                mode & 0o700
            }
        },
        Err(_) => {
            not_kept.access_list = true;
            mode & 0o700
        }
    };
    // What would have been made in the folder by its list is shut in with it.
    not_kept.access_list |= is_default_lost;
    (not_kept, if is_default_lost { permissions & 0o700 } else { permissions })
}

/// The mode of a file without a list, for a copy of another group.
fn for_another_group(mode: u32) -> u32 {
    let both = mode >> 3 & mode & 7;
    mode & 0o700 | both << 3 | both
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
const OWNING_GROUP: u16 = 0x04;
const NAMED_GROUP: u16 = 0x08;
const MASK: u16 = 0x10;
const OTHERS: u16 = 0x20;

/// `list` as the copy takes it (linux/posix_acl_xattr.h: the version 2, then each entry's tag,
/// rights and number), and what it gives the others. For a copy of another group, the owning group
/// and the others get what both had. Named entries stay: one who is in a named group and in the new
/// one has the rights of either, so the owning group gets no more than every named group has. None for
/// a list that cannot be read.
fn carried_list(mut list: Vec<u8>, is_same_group: bool) -> Option<(Vec<u8>, u32)> {
    let (version, entries) = list.split_first_chunk_mut::<4>()?;
    let (entries, rest) = entries.as_chunks_mut::<8>();
    if u32::from_le_bytes(*version) != 2 || !rest.is_empty() {
        return None;
    }
    let entry = |e: &[u8; 8]| (u16::from_le_bytes([e[0], e[1]]), u32::from(e[2] & 7));
    let found = |tag| entries.iter().map(entry).find(|e| e.0 == tag).map(|e| e.1);
    let (group, others) = (found(OWNING_GROUP)?, found(OTHERS)?);
    if is_same_group {
        return Some((list, others));
    }
    let mask = found(MASK).unwrap_or(7);
    let both = group & mask & others;
    let named = entries.iter().map(entry).filter(|e| e.0 == NAMED_GROUP).fold(7, |all, e| all & e.1);
    for e in entries {
        match entry(e).0 {
            OWNING_GROUP => e[2] = (both & named) as u8,
            OTHERS => e[2] = both as u8,
            _ => {}
        }
    }
    Some((list, both))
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

    const NAMED_PERSON: u16 = 0x02;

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

    fn entries(list: &[u8]) -> Vec<(u16, u32)> {
        list[4..].chunks(8).map(|e| (u16::from_le_bytes([e[0], e[1]]), u32::from(e[2]))).collect()
    }

    /// One who is not the owner.
    #[derive(Debug, Clone, Copy)]
    struct Who {
        is_named_person: bool,
        is_in_owning_group: bool,
        is_in_named_group: bool,
    }

    /// What the system gives `who`: by the list, or by the mode where there is none. Of several
    /// matching groups, every right that one of them has: more than the system gives at once.
    fn rights(mode: u32, list: Option<&[(u16, u32)]>, who: Who) -> u32 {
        let Some(list) = list else {
            return if who.is_in_owning_group { mode >> 3 & 7 } else { mode & 7 };
        };
        let has = |tag| list.iter().find(|e| e.0 == tag).map(|e| e.1);
        let mask = has(MASK).unwrap_or(7);
        if who.is_named_person && let Some(rights) = has(NAMED_PERSON) {
            return rights & mask;
        }
        let groups = [who.is_in_owning_group.then(|| has(OWNING_GROUP)), who.is_in_named_group.then(|| has(NAMED_GROUP))];
        let matched: Vec<u32> = groups.into_iter().flatten().flatten().collect();
        if matched.is_empty() { has(OTHERS).unwrap() } else { matched.into_iter().fold(0, |a, r| a | r) & mask }
    }

    #[test]
    fn a_copy_is_open_to_nobody_more_than_the_file() {
        let optional = || std::iter::once(None).chain((0..8).map(Some));
        let mut lists = 0;
        for group in 0..8 {
            for others in 0..8 {
                for mask in optional() {
                    for person in optional() {
                        for named in optional() {
                            // A list that names anybody has a mask.
                            if mask.is_none() && (person.is_some() || named.is_some()) {
                                continue;
                            }
                            let all: Vec<(u16, u32)> = [(OWNING_GROUP, Some(group)), (OTHERS, Some(others)), (MASK, mask), (NAMED_PERSON, person), (NAMED_GROUP, named)]
                                .into_iter()
                                .filter_map(|(tag, rights)| Some((tag, rights?)))
                                .collect();
                            // As the system keeps it: the mode's group bits are the mask. Without a
                            // mask there is no list, only the mode.
                            let mode = 0o600 | mask.unwrap_or(group) << 3 | others;
                            let had_list = mask.map(|_| all.as_slice());
                            for is_same_group in [true, false] {
                                // With the list carried over, and where the copy takes none.
                                let (copy_mode, copy_list) = match had_list {
                                    Some(_) => {
                                        let (carried, others) = carried_list(list(&all), is_same_group).unwrap();
                                        (mode & 0o770 | others, Some(entries(&carried)))
                                    }
                                    None => (if is_same_group { mode } else { for_another_group(mode) }, None),
                                };
                                let refused = had_list.map(|_| (mode & 0o700, None));
                                for (copy_mode, copy_list) in [(copy_mode, copy_list)].into_iter().chain(refused) {
                                    assert_eq!(copy_mode & 0o700, 0o600, "the owner");
                                    for who in 0..16 {
                                        let (is_named_person, is_in_old, is_in_new, is_in_named_group) = (who & 1 != 0, who & 2 != 0, who & 4 != 0, who & 8 != 0);
                                        if is_same_group && is_in_old != is_in_new {
                                            continue;
                                        }
                                        let had = rights(mode, had_list, Who { is_named_person, is_in_owning_group: is_in_old, is_in_named_group });
                                        let has = rights(copy_mode, copy_list.as_deref(), Who { is_named_person, is_in_owning_group: is_in_new, is_in_named_group });
                                        assert_eq!(has & !had, 0, "{all:?}, same group: {is_same_group}, {who}: {copy_mode:o} {copy_list:?}");
                                    }
                                }
                                // With the same group, nothing is changed.
                                if is_same_group && let Some(list_had) = had_list {
                                    assert_eq!(carried_list(list(list_had), true), Some((list(list_had), others)));
                                }
                            }
                            lists += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(lists, 8 * 8 * (1 + 8 * 9 * 9));
    }

    #[test]
    fn another_group_gets_what_the_group_and_the_others_both_had() {
        for (mode, copy) in [(0o640, 0o600), (0o664, 0o644), (0o644, 0o644), (0o604, 0o600), (0o755, 0o755), (0o070, 0o000)] {
            assert_eq!(for_another_group(mode), copy, "{mode:o}");
        }
    }

    #[test]
    fn a_list_that_cannot_be_read_is_not_carried() {
        let whole = list(&[(OWNING_GROUP, 7), (OTHERS, 7)]);
        for broken in [&whole[..0], &whole[..3], &whole[..7], &list(&[(OTHERS, 7)]), &list(&[(OWNING_GROUP, 7)]), &[3, 0, 0, 0]] {
            assert_eq!(carried_list(broken.to_vec(), true), None, "{broken:?}");
        }
    }
}
