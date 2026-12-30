//! Times. A 32-bit program has two forms: the first ends in 2038, the later one (`long…`) does not.
use crate::border::guest;
use crate::border::kernel::read_clock;
use crate::border::plain::Plain;
use crate::border::thread::Thread;
use crate::errno::{Answer, Errno, EFAULT, EINTR, EINVAL};
use crate::layouts::signals::{Notice32, Notice64};
use crate::layouts::time::{
    ClockChange32, ClockChange64, FileTimes32, FileTimes64, LongTimespec32, Times32, Times64, Timespec32,
    Timespec64, Timeval32, Timeval64,
};
use crate::numbers as n;
use crate::process::PROGRAM;
use crate::requests::{halves, wide, Args};
use crate::{ask, own};

// --- The two forms --------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Short,
    Long,
}
use Form::{Long, Short};

impl Form {
    pub fn size(self) -> u32 {
        match self {
            Short => size_of::<Timespec32>() as u32,
            Long => size_of::<LongTimespec32>() as u32,
        }
    }

    pub fn read(self, from: u32) -> Result<Timespec64, Errno> {
        Ok(match self {
            Short => {
                let time: Timespec32 = guest::read(from)?;
                Timespec64 { seconds: time.seconds as i64, nanoseconds: time.nanoseconds as i64 }
            }
            Long => {
                let time: LongTimespec32 = guest::read(from)?;
                let seconds = wide(time.seconds[0], time.seconds[1]) as i64;
                // The upper half is a gap that the program may have left as it was.
                Timespec64 { seconds, nanoseconds: time.nanoseconds[0] as i64 }
            }
        })
    }

    pub fn write(self, to: u32, time: &Timespec64) -> Result<(), Errno> {
        match self {
            Short => guest::write(
                to,
                &Timespec32 { seconds: time.seconds as i32, nanoseconds: time.nanoseconds as i32 },
            ),
            Long => guest::write(
                to,
                &LongTimespec32 {
                    seconds: halves(time.seconds as u64),
                    nanoseconds: [time.nanoseconds as i32, 0],
                },
            ),
        }
    }

    pub fn read_if(self, from: u32) -> Result<Option<Timespec64>, Errno> {
        if from == 0 {
            Ok(None)
        } else {
            self.read(from).map(Some)
        }
    }

    fn write_if(self, to: u32, time: &Timespec64) -> Result<(), Errno> {
        if to == 0 {
            Ok(())
        } else {
            self.write(to, time)
        }
    }

    /// Two, one behind the other: how often a timer rings, and when next.
    fn read_two(self, from: u32) -> Result<[Timespec64; 2], Errno> {
        Ok([self.read(from)?, self.read(from.wrapping_add(self.size()))?])
    }

    fn write_two(self, to: u32, [first, second]: &[Timespec64; 2]) -> Result<(), Errno> {
        self.write(to, first)?;
        self.write(to.wrapping_add(self.size()), second)
    }
}

/// The time at an address, or nothing when that is 0.
pub fn read_time(from: u32) -> Result<Option<Timespec64>, Errno> {
    Short.read_if(from)
}

pub fn read_long_time(from: u32) -> Result<Option<Timespec64>, Errno> {
    Long.read_if(from)
}

pub fn read_timeval(from: u32) -> Result<Option<Timeval64>, Errno> {
    let time = guest::read_if::<Timeval32>(from)?;
    Ok(time.map(|it| Timeval64 { seconds: it.seconds as i64, microseconds: it.microseconds as i64 }))
}

pub fn short_timeval(time: &Timeval64) -> Timeval32 {
    Timeval32 { seconds: time.seconds as i32, microseconds: time.microseconds as i32 }
}

// --- Clocks -----------------------------------------------------------------------------------------------

/// Without entering the kernel, where it lets us.
pub fn now(clock: i32) -> Result<Timespec64, Errno> {
    if let Some(function) = PROGRAM.get().clock {
        return read_clock(function, clock);
    }
    let mut time = Timespec64::zero();
    own!(n::CLOCK_GETTIME, clock, &mut time)?;
    Ok(time)
}

const WALL_CLOCK: i32 = 0;
pub const STEADY_CLOCK: i32 = 1;
/// As good as the last tick, which is all `time` promises.
const WALL_CLOCK_COARSE: i32 = 5;

pub fn seconds(_: &'static Thread, [to, ..]: Args) -> Answer {
    let seconds = now(WALL_CLOCK_COARSE)?.seconds as i32;
    guest::write_if(to, &seconds)?;
    Ok(seconds as i64)
}

pub fn time_of_day(_: &'static Thread, [to, zone, ..]: Args) -> Answer {
    if to != 0 {
        let time = now(WALL_CLOCK)?;
        let time = Timeval32 { seconds: time.seconds as i32, microseconds: (time.nanoseconds / 1000) as i32 };
        guest::write(to, &time)?;
    }
    if zone != 0 {
        own!(n::GETTIMEOFDAY, 0u32, zone)?;
    }
    Ok(0)
}

pub fn set_time_of_day(thread: &'static Thread, [from, zone, ..]: Args) -> Answer {
    let time = read_timeval(from)?;
    ask!(thread, n::SETTIMEOFDAY, time.as_ref(), zone)
}

pub fn set_seconds(thread: &'static Thread, [from, ..]: Args) -> Answer {
    let time = Timeval64 { seconds: guest::read::<i32>(from)? as i64, microseconds: 0 };
    ask!(thread, n::SETTIMEOFDAY, &time, 0u32)
}

pub fn clock(_: &'static Thread, [clock, to, ..]: Args) -> Answer {
    Short.write(to, &now(clock as i32)?).map(|_| 0)
}

pub fn long_clock(_: &'static Thread, [clock, to, ..]: Args) -> Answer {
    Long.write(to, &now(clock as i32)?).map(|_| 0)
}

fn set_clock_from(thread: &Thread, clock: u32, time: Timespec64) -> Answer {
    ask!(thread, n::CLOCK_SETTIME, clock, &time)
}

pub fn set_clock(thread: &'static Thread, [clock, from, ..]: Args) -> Answer {
    set_clock_from(thread, clock, Short.read(from)?)
}

pub fn long_set_clock(thread: &'static Thread, [clock, from, ..]: Args) -> Answer {
    set_clock_from(thread, clock, Long.read(from)?)
}

pub fn clock_step(_: &'static Thread, [clock, to, ..]: Args) -> Answer {
    let mut step = Timespec64::zero();
    own!(n::CLOCK_GETRES, clock, &mut step)?;
    Short.write_if(to, &step).map(|_| 0)
}

pub fn turn_length(_: &'static Thread, [process, to, ..]: Args) -> Answer {
    let mut length = Timespec64::zero();
    own!(n::SCHED_RR_GET_INTERVAL, process, &mut length)?;
    Short.write(to, &length).map(|_| 0)
}

fn change_clock_with(thread: &Thread, clock: Option<u32>, place: u32) -> Answer {
    let given: ClockChange32 = guest::read(place)?;
    let mut change = ClockChange64 {
        modes: given.modes,
        first: given.first.map(i64::from),
        status: given.status,
        second: given.second.map(i64::from),
        time: Timeval64 { seconds: given.time.seconds as i64, microseconds: given.time.microseconds as i64 },
        tick: given.tick as i64,
        frequency: given.frequency as i64,
        jitter: given.jitter as i64,
        shift: given.shift,
        third: given.third.map(i64::from),
        tai: given.tai,
        ..ClockChange64::zero()
    };
    let state = match clock {
        Some(clock) => ask!(thread, n::CLOCK_ADJTIME, clock, &mut change)?,
        None => ask!(thread, n::ADJTIMEX, &mut change)?,
    };
    let told = ClockChange32 {
        modes: change.modes,
        first: change.first.map(|it| it as i32),
        status: change.status,
        second: change.second.map(|it| it as i32),
        time: short_timeval(&change.time),
        tick: change.tick as i32,
        frequency: change.frequency as i32,
        jitter: change.jitter as i32,
        shift: change.shift,
        third: change.third.map(|it| it as i32),
        tai: change.tai,
        unused: [0; 11],
    };
    guest::write(place, &told)?;
    Ok(state)
}

pub fn change_clock(thread: &'static Thread, [place, ..]: Args) -> Answer {
    change_clock_with(thread, None, place)
}

pub fn change_this_clock(thread: &'static Thread, [clock, place, ..]: Args) -> Answer {
    change_clock_with(thread, Some(clock), place)
}

// --- Sleeping -------------------------------------------------------------------------------------------------

/// A sleep that a signal breaks off tells how much was left, unless it was to end at a fixed time.
fn sleep_on(thread: &Thread, clock: u32, flags: u32, time: Timespec64, form: Form, rest: u32) -> Answer {
    const TO_A_FIXED_TIME: u32 = 1;
    let mut left = Timespec64::zero();
    let answer = ask!(thread, n::CLOCK_NANOSLEEP, clock, flags, &time, &mut left);
    if answer == Err(EINTR) && flags & TO_A_FIXED_TIME == 0 {
        form.write_if(rest, &left)?;
    }
    answer
}

pub fn sleep(thread: &'static Thread, [time, rest, ..]: Args) -> Answer {
    sleep_on(thread, STEADY_CLOCK as u32, 0, Short.read(time)?, Short, rest)
}

pub fn clock_sleep(thread: &'static Thread, [clock, flags, time, rest, ..]: Args) -> Answer {
    sleep_on(thread, clock, flags, Short.read(time)?, Short, rest)
}

pub fn long_clock_sleep(thread: &'static Thread, [clock, flags, time, rest, ..]: Args) -> Answer {
    sleep_on(thread, clock, flags, Long.read(time)?, Long, rest)
}

// --- Timers ------------------------------------------------------------------------------------------------------

/// How a timer or a queue shall tell of itself.
pub fn read_notice(from: u32) -> Result<Option<Notice64>, Errno> {
    let notice = guest::read_if::<Notice32>(from)?;
    Ok(notice.map(|it| Notice64 {
        value: it.value as u64,
        signal: it.signal,
        how: it.how,
        thread: it.thread,
        ..Notice64::zero()
    }))
}

pub fn make_timer(thread: &'static Thread, [clock, notice, id, ..]: Args) -> Answer {
    let notice = read_notice(notice)?;
    ask!(thread, n::TIMER_CREATE, clock, notice.as_ref(), id)
}

/// Sets a timer, or one behind a file; answers how it was set until now.
fn set_any(thread: &Thread, number: u16, [timer, flags, new, old, ..]: Args, form: Form) -> Answer {
    if new == 0 {
        // A file's timer is given the address as it is, a program's is asked about first.
        return Err(if number == n::TIMERFD_SETTIME { EFAULT } else { EINVAL });
    }
    let new = form.read_two(new)?;
    let mut before = [Timespec64::zero(); 2];
    let answer = ask!(thread, number, timer, flags, &new, &mut before)?;
    if old != 0 {
        form.write_two(old, &before)?;
    }
    Ok(answer)
}

fn look_at_any(thread: &Thread, number: u16, [timer, to, ..]: Args) -> Answer {
    let mut now = [Timespec64::zero(); 2];
    ask!(thread, number, timer, &mut now)?;
    Short.write_two(to, &now).map(|_| 0)
}

pub fn set_timer(thread: &'static Thread, args: Args) -> Answer {
    set_any(thread, n::TIMER_SETTIME, args, Short)
}

pub fn long_set_timer(thread: &'static Thread, args: Args) -> Answer {
    set_any(thread, n::TIMER_SETTIME, args, Long)
}

pub fn look_at_timer(thread: &'static Thread, args: Args) -> Answer {
    look_at_any(thread, n::TIMER_GETTIME, args)
}

pub fn set_file_timer(thread: &'static Thread, args: Args) -> Answer {
    set_any(thread, n::TIMERFD_SETTIME, args, Short)
}

pub fn long_set_file_timer(thread: &'static Thread, args: Args) -> Answer {
    set_any(thread, n::TIMERFD_SETTIME, args, Long)
}

pub fn look_at_file_timer(thread: &'static Thread, args: Args) -> Answer {
    look_at_any(thread, n::TIMERFD_GETTIME, args)
}

pub fn set_alarm(thread: &'static Thread, [which, new, old, ..]: Args) -> Answer {
    let long = |it: Timeval32| Timeval64 { seconds: it.seconds as i64, microseconds: it.microseconds as i64 };
    let new = guest::read_if::<[Timeval32; 2]>(new)?.map(|two| two.map(long));
    let mut before = [Timeval64::zero(); 2];
    let answer = ask!(thread, n::SETITIMER, which, new.as_ref(), &mut before)?;
    guest::write_if(old, &before.map(|it| short_timeval(&it)))?;
    Ok(answer)
}

pub fn look_at_alarm(thread: &'static Thread, [which, to, ..]: Args) -> Answer {
    let mut now = [Timeval64::zero(); 2];
    ask!(thread, n::GETITIMER, which, &mut now)?;
    guest::write(to, &now.map(|it| short_timeval(&it))).map(|_| 0)
}

/// What the program and its children used of the processor, in ticks.
pub fn used(_: &'static Thread, [to, ..]: Args) -> Answer {
    let mut times = Times64::zero();
    let ticks = own!(n::TIMES, &mut times)?;
    guest::write_if(to, &Times32 { all: times.all.map(|it| it as i32) })?;
    // So many that they pass for an error now and then, as for any 32-bit program.
    Ok(ticks as i32 as i64)
}

// --- When a file was read and changed -------------------------------------------------------------------------------

pub fn set_file_times(thread: &'static Thread, [path, times, ..]: Args) -> Answer {
    let times = guest::read_if::<FileTimes32>(times)?
        .map(|it| FileTimes64 { read_at: it.read_at as i64, changed_at: it.changed_at as i64 });
    ask!(thread, n::UTIME, path, times.as_ref())
}

fn read_two_timevals(from: u32) -> Result<Option<[Timeval64; 2]>, Errno> {
    let long = |it: Timeval32| Timeval64 { seconds: it.seconds as i64, microseconds: it.microseconds as i64 };
    Ok(guest::read_if::<[Timeval32; 2]>(from)?.map(|two| two.map(long)))
}

pub fn set_file_times_finer(thread: &'static Thread, [path, times, ..]: Args) -> Answer {
    let times = read_two_timevals(times)?;
    ask!(thread, n::UTIMES, path, times.as_ref())
}

pub fn set_file_times_in(thread: &'static Thread, [folder, path, times, ..]: Args) -> Answer {
    let times = read_two_timevals(times)?;
    ask!(thread, n::FUTIMESAT, folder, path, times.as_ref())
}

fn set_finest(thread: &Thread, [folder, path, times, flags, ..]: Args, form: Form) -> Answer {
    let times = if times == 0 { None } else { Some(form.read_two(times)?) };
    ask!(thread, n::UTIMENSAT, folder, path, times.as_ref(), flags)
}

pub fn set_file_times_finest(thread: &'static Thread, args: Args) -> Answer {
    set_finest(thread, args, Short)
}

pub fn long_set_file_times_finest(thread: &'static Thread, args: Args) -> Answer {
    set_finest(thread, args, Long)
}
