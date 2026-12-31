//! Accounts and groups by their numbers of 16 bits, as the first programs have them.
use crate::border::guest;
use crate::border::thread::Thread;
use crate::errno::{Answer, EINVAL};
use crate::numbers as n;
use crate::requests::Args;
use crate::{ask, own};

/// "Leave it as it is" is the largest number in both sizes.
fn long(short: u32) -> u32 {
    match short as u16 {
        u16::MAX => u32::MAX,
        number => number as u32,
    }
}

/// A number too large for 16 bits is told as the one that means "nobody".
fn short(long: u32) -> u16 {
    const NOBODY: u16 = 65534;
    u16::try_from(long).unwrap_or(NOBODY)
}

pub fn change_owner(thread: &'static Thread, [path, user, group, ..]: Args) -> Answer {
    ask!(thread, n::CHOWN, path, long(user), long(group))
}

pub fn change_owner_of_link(thread: &'static Thread, [path, user, group, ..]: Args) -> Answer {
    ask!(thread, n::LCHOWN, path, long(user), long(group))
}

pub fn change_owner_of_open(thread: &'static Thread, [file, user, group, ..]: Args) -> Answer {
    ask!(thread, n::FCHOWN, file, long(user), long(group))
}

macro_rules! tells {
    ($($name:ident: $number:ident),*) => { $(
        pub fn $name(_: &'static Thread, _: Args) -> Answer {
            own!(n::$number).map(|id| short(id as u32) as i64)
        }
    )* };
}
tells!(user: GETUID, group: GETGID, effective_user: GETEUID, effective_group: GETEGID);

macro_rules! sets {
    ($($name:ident: $number:ident),*) => { $(
        pub fn $name(thread: &'static Thread, [a, b, c, ..]: Args) -> Answer {
            ask!(thread, n::$number, long(a), long(b), long(c))
        }
    )* };
}
sets!(set_user: SETUID, set_group: SETGID, set_two_users: SETREUID, set_two_groups: SETREGID,
    set_three_users: SETRESUID, set_three_groups: SETRESGID, set_file_user: SETFSUID, set_file_group: SETFSGID);

fn three(number: u16, places: Args) -> Answer {
    let (mut a, mut b, mut c) = (0u32, 0u32, 0u32);
    own!(number, &mut a, &mut b, &mut c)?;
    for (place, id) in places.into_iter().zip([a, b, c]) {
        guest::write(place, &short(id))?;
    }
    Ok(0)
}

pub fn three_users(_: &'static Thread, places: Args) -> Answer {
    three(n::GETRESUID, places)
}

pub fn three_groups(_: &'static Thread, places: Args) -> Answer {
    three(n::GETRESGID, places)
}

/// More groups than anybody is in; the kernel itself allows 65,536.
const MOST_GROUPS: usize = 1024;

pub fn groups(_: &'static Thread, [count, list, ..]: Args) -> Answer {
    let mut ids = [0u32; MOST_GROUPS];
    if count as i32 == 0 {
        return own!(n::GETGROUPS, 0u32, 0u32);
    }
    if (count as i32) < 0 {
        return Err(EINVAL);
    }
    let found = own!(n::GETGROUPS, (count as usize).min(MOST_GROUPS), &mut ids)?;
    for (i, &id) in ids[..found as usize].iter().enumerate() {
        guest::write_at(list, i, &short(id))?;
    }
    Ok(found)
}

pub fn set_groups(thread: &'static Thread, [count, list, ..]: Args) -> Answer {
    let mut ids = [0u32; MOST_GROUPS];
    let count = count as usize;
    for (i, id) in ids.get_mut(..count).ok_or(EINVAL)?.iter_mut().enumerate() {
        *id = long(guest::read_at::<u16>(list, i)? as u32);
    }
    ask!(thread, n::SETGROUPS, count, &ids)
}
