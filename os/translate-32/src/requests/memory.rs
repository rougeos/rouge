//! The program's memory. Where things go is chosen in address_space.rs.
use crate::address_space::{PAGE, SPACE};
use crate::border::guest;
use crate::border::thread::Thread;
use crate::errno::{Answer, EINVAL};
use crate::requests::Args;

pub fn set_break(_: &'static Thread, [wish, ..]: Args) -> Answer {
    Ok(SPACE.take().set_break(wish) as i64)
}

/// The oldest form has its six values in memory.
pub fn map_from_list(_: &'static Thread, [list, ..]: Args) -> Answer {
    let [wish, length, protection, flags, file, offset]: [u32; 6] = guest::read(list)?;
    if !(offset as u64).is_multiple_of(PAGE) {
        return Err(EINVAL);
    }
    SPACE.take().map(wish, length, protection, flags, file as i32, offset as u64)
}

pub fn map(_: &'static Thread, [wish, length, protection, flags, file, page]: Args) -> Answer {
    SPACE.take().map(wish, length, protection, flags, file as i32, page as u64 * PAGE)
}

pub fn unmap(_: &'static Thread, [address, length, ..]: Args) -> Answer {
    SPACE.take().unmap(address, length)
}

pub fn remap(_: &'static Thread, [old, old_length, new_length, flags, new, _]: Args) -> Answer {
    SPACE.take().remap(old, old_length, new_length, flags, new)
}

pub fn protect(_: &'static Thread, [address, length, protection, ..]: Args) -> Answer {
    SPACE.take().protect(address, length, protection)
}

pub fn protect_with_key(_: &'static Thread, [address, length, protection, key, ..]: Args) -> Answer {
    SPACE.take().protect_with_key(address, length, protection, key)
}
