//! Requests about signals. What happens when one arrives is in ../signals.rs.
use crate::border::guest;
use crate::border::plain::{Plain, U64};
use crate::border::thread::Thread;
use crate::errno::{Answer, Errno, EINVAL};
use crate::layouts::signals::{Action32, OldAction32, SignalInfo32, SignalInfo64};
use crate::layouts::time::Timespec64;
use crate::numbers as n;
use crate::requests::time::{read_long_time, read_time};
use crate::requests::{halves, wide, Args};
use crate::signals::{
    change_action, change_mask, info_for_program, info_from_program, kept_set, set_alternate_stack,
    stack_for_program, take_kept, Action, LAST,
};
use crate::{ask, own};

/// How large the kernel's set of signals is, in bytes; the program says it too.
const SET_SIZE: u32 = LAST as u32 / 8;

fn has_right_size(size: u32) -> Result<(), Errno> {
    if size == SET_SIZE {
        Ok(())
    } else {
        Err(EINVAL)
    }
}

/// `signal`: the handler is good for one signal, and does not hold it back.
pub fn set_handler(thread: &'static Thread, [signal, handler, ..]: Args) -> Answer {
    const ONCE_AND_NESTING: u32 = 0xc000_0000;
    let action = Action { handler, flags: ONCE_AND_NESTING, restorer: 0, mask: 0 };
    change_action(thread, signal as i32, Some(action)).map(|before| before.handler as i64)
}

pub fn old_action(thread: &'static Thread, [signal, new, old, ..]: Args) -> Answer {
    let new = guest::read_if::<OldAction32>(new)?.map(|it| Action {
        handler: it.handler,
        flags: it.flags,
        restorer: it.restorer,
        mask: it.mask as u64,
    });
    let before = change_action(thread, signal as i32, new)?;
    let before = OldAction32 {
        handler: before.handler,
        mask: before.mask as u32,
        flags: before.flags,
        restorer: before.restorer,
    };
    guest::write_if(old, &before).map(|_| 0)
}

pub fn action(thread: &'static Thread, [signal, new, old, size, ..]: Args) -> Answer {
    has_right_size(size)?;
    let new = guest::read_if::<Action32>(new)?.map(|it| Action {
        handler: it.handler,
        flags: it.flags,
        restorer: it.restorer,
        mask: wide(it.mask[0], it.mask[1]),
    });
    let before = change_action(thread, signal as i32, new)?;
    let before = Action32 {
        handler: before.handler,
        flags: before.flags,
        restorer: before.restorer,
        mask: halves(before.mask),
    };
    guest::write_if(old, &before).map(|_| 0)
}

pub fn old_mask(thread: &'static Thread, [how, new, old, ..]: Args) -> Answer {
    let new = guest::read_if::<u32>(new)?.map(|set| set as u64);
    let before = match (how, new) {
        // The old set has 32 signals; the others stay as they are.
        (SET, Some(set)) => {
            let now = change_mask(thread, 0, None)?;
            change_mask(thread, SET, Some(set | now & !(u32::MAX as u64)))?
        }
        _ => change_mask(thread, how, new)?,
    };
    guest::write_if(old, &(before as u32)).map(|_| 0)
}

const SET: u32 = 2;

pub fn mask(thread: &'static Thread, [how, new, old, size, ..]: Args) -> Answer {
    has_right_size(size)?;
    let new = guest::read_if::<U64>(new)?.map(U64::get);
    let before = change_mask(thread, how, new)?;
    guest::write_if(old, &U64::from(before)).map(|_| 0)
}

/// `sgetmask` and `ssetmask`, older still.
pub fn oldest_mask(thread: &'static Thread, _: Args) -> Answer {
    change_mask(thread, 0, None).map(|mask| mask as u32 as i64)
}

pub fn set_oldest_mask(thread: &'static Thread, [mask, ..]: Args) -> Answer {
    change_mask(thread, SET, Some(mask as u64)).map(|before| before as u32 as i64)
}

pub fn old_pending(thread: &'static Thread, [to, ..]: Args) -> Answer {
    let mut set = 0u64;
    own!(n::RT_SIGPENDING, &mut set, SET_SIZE)?;
    set |= kept_set(thread);
    guest::write(to, &(set as u32)).map(|_| 0)
}

/// Those that the translator keeps itself are pending too.
pub fn pending(thread: &'static Thread, [to, size, ..]: Args) -> Answer {
    if size > SET_SIZE {
        return Err(EINVAL);
    }
    let mut set = 0u64;
    own!(n::RT_SIGPENDING, &mut set, SET_SIZE)?;
    set |= kept_set(thread);
    guest::write_bytes(to, &set.to_le_bytes()[..size as usize]).map(|_| 0)
}

/// The set is the third value; the first two mean nothing.
pub fn old_wait(thread: &'static Thread, [_, _, mask, ..]: Args) -> Answer {
    ask!(thread, n::RT_SIGSUSPEND, &(mask as u64), SET_SIZE)
}

fn wait_for(thread: &Thread, set: u32, info: u32, limit: Option<Timespec64>, size: u32) -> Answer {
    has_right_size(size)?;
    if kept_set(thread) != 0 {
        if let Some(kept) = take_kept(thread, guest::read::<U64>(set)?.get()) {
            guest::write_if(info, &info_for_program(&kept))?;
            return Ok(kept.signal as i64);
        }
    }
    let mut found = SignalInfo64::zero();
    let signal = ask!(thread, n::RT_SIGTIMEDWAIT, set, &mut found, limit.as_ref(), size)?;
    guest::write_if(info, &info_for_program(&found))?;
    Ok(signal)
}

pub fn timed_wait(thread: &'static Thread, [set, info, limit, size, ..]: Args) -> Answer {
    wait_for(thread, set, info, read_time(limit)?, size)
}

pub fn long_timed_wait(thread: &'static Thread, [set, info, limit, size, ..]: Args) -> Answer {
    wait_for(thread, set, info, read_long_time(limit)?, size)
}

pub fn send_to_process(_: &'static Thread, [process, signal, info, ..]: Args) -> Answer {
    let info = info_from_program(&guest::read::<SignalInfo32>(info)?);
    own!(n::RT_SIGQUEUEINFO, process, signal, &info)
}

pub fn send_to_thread(_: &'static Thread, [process, thread, signal, info, ..]: Args) -> Answer {
    let info = info_from_program(&guest::read::<SignalInfo32>(info)?);
    own!(n::RT_TGSIGQUEUEINFO, process, thread, signal, &info)
}

pub fn send_by_file(_: &'static Thread, [process, signal, info, flags, ..]: Args) -> Answer {
    let info = guest::read_if::<SignalInfo32>(info)?.map(|info| info_from_program(&info));
    own!(n::PIDFD_SEND_SIGNAL, process, signal, info.as_ref(), flags)
}

pub fn alternate_stack(thread: &'static Thread, [new, old, ..]: Args) -> Answer {
    let esp = thread.registers.esp.get();
    let before = thread.alternate_stack.get();
    let new = guest::read_if(new)?;
    if let Some(stack) = new {
        set_alternate_stack(thread, stack, esp)?;
    }
    guest::write_if(old, &stack_for_program(before, before.holds(esp))).map(|_| 0)
}
