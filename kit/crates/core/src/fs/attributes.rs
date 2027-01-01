//! What a file has beside its content, mode and times, as far as its copy takes it
//! (packages/fs/README.md, "What comes with a copy"). Read from the file that is open.

use std::fs::File;

/// The permissions of a copy of `file`, whose own are `mode`. With an access list, the group bits of
/// a mode are the list's mask and not what the owning group has: the copy's come from the list.
pub(super) fn permissions(file: &File, mode: u32) -> u32 {
    let mode = mode & 0o777;
    match sys::access_list(file) {
        Ok(None) => mode,
        Ok(Some(list)) => without_list(&list, mode),
        // A list that cannot be read: for the owner alone.
        Err(_) => mode & 0o700,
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
mod sys {
    use std::fs::File;
    use std::io;
    use std::os::fd::AsRawFd;

    /// The access list of `file`; None where it has none, or its file system keeps none.
    pub fn access_list(file: &File) -> io::Result<Option<Vec<u8>>> {
        let mut list = vec![0; 64 << 10];
        // SAFETY: the name is NUL-terminated, the buffer has the length given, and the descriptor is
        // open and borrowed.
        let n = unsafe { libc::fgetxattr(file.as_raw_fd(), c"system.posix_acl_access".as_ptr(), list.as_mut_ptr().cast(), list.len()) };
        if n >= 0 {
            list.truncate(n as usize);
            return Ok(Some(list));
        }
        let e = io::Error::last_os_error();
        match e.raw_os_error() {
            Some(libc::ENODATA | libc::ENOTSUP | libc::ENOSYS) => Ok(None),
            _ => Err(e),
        }
    }
}

/// macOS keeps its access lists apart from the mode.
#[cfg(not(target_os = "linux"))]
mod sys {
    use std::fs::File;
    use std::io;

    pub fn access_list(_file: &File) -> io::Result<Option<Vec<u8>>> {
        Ok(None)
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
