//! A touchpad's node as the kernel tells of it, for the recorder and for the
//! compositor's reader (T3195): what it is, and its state read back. The
//! requests are the kernel's public event interface (linux/input.h).

use std::{io, os::fd::RawFd};

use rouge_touchpad_trace::{Axes, Clock, Header, Origin, Prop, Range, VERSION};

use crate::{BUTTONS, Decoder, Has, TOOLS, code::*};

// The event interface's requests (linux/input.h): _IOC(dir, 'E', nr, size).
const fn ioc(dir: u64, nr: u64, size: u64) -> u64 {
    (dir << 30) | (size << 16) | ((b'E' as u64) << 8) | nr
}
const READ: u64 = 2;
const WRITE: u64 = 1;
fn eviocgbit(ev: u16, len: usize) -> u64 {
    ioc(READ, 0x20 + u64::from(ev), len as u64)
}
fn eviocgabs(abs: u16) -> u64 {
    ioc(READ, 0x40 + u64::from(abs), std::mem::size_of::<libc::input_absinfo>() as u64)
}
fn eviocgprop(len: usize) -> u64 {
    ioc(READ, 0x09, len as u64)
}
fn eviocgkey(len: usize) -> u64 {
    ioc(READ, 0x18, len as u64)
}
fn eviocgmtslots(len: usize) -> u64 {
    ioc(READ, 0x0a, len as u64)
}
const EVIOCSCLOCKID: u64 = ioc(WRITE, 0xa0, 4);

fn ioctl_buf(fd: RawFd, req: u64, buf: &mut [u8]) -> io::Result<()> {
    // SAFETY: the request reads at most `buf.len()` bytes, the length it carries.
    let r = unsafe { libc::ioctl(fd, req as _, buf.as_mut_ptr()) };
    if r < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

fn bits(fd: RawFd, req: u64, len: usize) -> io::Result<Vec<u8>> {
    let mut b = vec![0u8; len];
    ioctl_buf(fd, req, &mut b)?;
    Ok(b)
}

fn bit(b: &[u8], i: u16) -> bool {
    b.get(usize::from(i) / 8).is_some_and(|v| v & (1 << (i % 8)) != 0)
}

fn absinfo(fd: RawFd, abs: u16) -> io::Result<libc::input_absinfo> {
    let mut a = libc::input_absinfo { value: 0, minimum: 0, maximum: 0, fuzz: 0, flat: 0, resolution: 0 };
    // SAFETY: the request writes one input_absinfo.
    let r = unsafe { libc::ioctl(fd, eviocgabs(abs) as _, &mut a) };
    if r < 0 { Err(io::Error::last_os_error()) } else { Ok(a) }
}

/// Each slot's value of `code` (EVIOCGMTSLOTS).
fn mt_slots(fd: RawFd, code: u16, slots: usize) -> io::Result<Vec<i32>> {
    let mut req = vec![0i32; 1 + slots];
    req[0] = i32::from(code);
    // SAFETY: the request reads the code and writes `slots` values, the length it carries.
    let r = unsafe { libc::ioctl(fd, eviocgmtslots(req.len() * 4) as _, req.as_mut_ptr()) };
    if r < 0 { Err(io::Error::last_os_error()) } else { Ok(req[1..].to_vec()) }
}

/// The device's events carry the monotonic clock's time from now on.
pub fn set_monotonic(fd: RawFd) -> io::Result<()> {
    let clock = libc::CLOCK_MONOTONIC;
    // SAFETY: the request reads one int.
    if unsafe { libc::ioctl(fd, EVIOCSCLOCKID as _, &clock) } < 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

/// An error with what was being read.
fn e(what: &'static str) -> impl Fn(io::Error) -> String {
    move |err| format!("{what}: {err}")
}

/// What the device is, or why it is refused.
pub fn describe(fd: RawFd) -> Result<(Header, Has, usize), String> {
    let types = bits(fd, eviocgbit(0, 4), 4).map_err(e("its event types"))?;
    let keys = bits(fd, eviocgbit(EV_KEY, 96), 96).map_err(e("its keys"))?;
    let abs = bits(fd, eviocgbit(EV_ABS, 8), 8).map_err(e("its axes"))?;
    let props = bits(fd, eviocgprop(4), 4).map_err(e("its properties"))?;
    let msc = bits(fd, eviocgbit(EV_MSC, 4), 4).unwrap_or_default();
    if (KEYBOARD_KEYS.0..=KEYBOARD_KEYS.1).any(|k| bit(&keys, k)) {
        return Err("it has keys of a keyboard: only touchpads are read".into());
    }
    if bit(&props, 1) {
        return Err("it is a touchscreen (a direct device): only touchpads are read".into());
    }
    if ![ABS_MT_SLOT, ABS_MT_TRACKING_ID, ABS_MT_POSITION_X, ABS_MT_POSITION_Y].iter().all(|c| bit(&abs, *c)) {
        return Err("it is not a multitouch device with slots (the kernel's protocol B)".into());
    }
    let ax = |c: u16| absinfo(fd, c).map_err(e("an axis"));
    let axis = |a: libc::input_absinfo| rouge_touchpad_trace::Axis { min: a.minimum, max: a.maximum, res: a.resolution };
    let range = |a: libc::input_absinfo| Range { min: a.minimum, max: a.maximum };
    let has = Has {
        pressure: bit(&abs, ABS_MT_PRESSURE),
        touch_major: bit(&abs, ABS_MT_TOUCH_MAJOR),
        touch_minor: bit(&abs, ABS_MT_TOUCH_MINOR),
        orientation: bit(&abs, ABS_MT_ORIENTATION),
        tool_type: bit(&abs, ABS_MT_TOOL_TYPE),
        msc: bit(&types, EV_MSC) && bit(&msc, MSC_TIMESTAMP),
    };
    let slots = usize::try_from(ax(ABS_MT_SLOT)?.maximum + 1).ok().filter(|s| (1..=64).contains(s)).ok_or("its slots are out of range")?;
    let axes = Axes {
        x: axis(ax(ABS_MT_POSITION_X)?),
        y: axis(ax(ABS_MT_POSITION_Y)?),
        pressure: if has.pressure { Some(range(ax(ABS_MT_PRESSURE)?)) } else { None },
        touch_major: if has.touch_major { Some(axis(ax(ABS_MT_TOUCH_MAJOR)?)) } else { None },
        touch_minor: if has.touch_minor { Some(axis(ax(ABS_MT_TOUCH_MINOR)?)) } else { None },
        orientation: if has.orientation { Some(range(ax(ABS_MT_ORIENTATION)?)) } else { None },
    };
    let names = [(0, Prop::Pointer), (1, Prop::Direct), (2, Prop::Buttonpad), (3, Prop::SemiMt), (4, Prop::Topbuttonpad), (7, Prop::Pressurepad)];
    let fingers = TOOLS.iter().rposition(|t| bit(&keys, *t)).map_or(slots.min(5) as u32, |i| i as u32 + 1);
    let header = Header {
        v: VERSION,
        clock: Clock::Monotonic,
        origin: Origin::Recorder,
        invented: false,
        axes,
        slots: slots as u32,
        props: names.iter().filter(|(i, _)| bit(&props, *i)).map(|(_, p)| *p).collect(),
        buttons: BUTTONS.iter().filter(|(c, _)| bit(&keys, *c)).map(|(_, b)| *b).collect(),
        fingers,
        msc: has.msc,
        haptic: bit(&types, EV_FF),
        lib: None,
    };
    Ok((header, has, slots))
}

/// The pad's state read back after the kernel dropped events.
pub fn resync(fd: RawFd, d: &mut Decoder, has: Has, slots: usize) -> io::Result<()> {
    let mut codes = vec![ABS_MT_TRACKING_ID, ABS_MT_POSITION_X, ABS_MT_POSITION_Y];
    for (on, c) in [(has.pressure, ABS_MT_PRESSURE), (has.touch_major, ABS_MT_TOUCH_MAJOR), (has.touch_minor, ABS_MT_TOUCH_MINOR), (has.orientation, ABS_MT_ORIENTATION), (has.tool_type, ABS_MT_TOOL_TYPE)] {
        if on {
            codes.push(c);
        }
    }
    let values = codes.into_iter().map(|c| mt_slots(fd, c, slots).map(|v| (c, v))).collect::<io::Result<Vec<_>>>()?;
    let cur = absinfo(fd, ABS_MT_SLOT)?.value;
    let keys = bits(fd, eviocgkey(96), 96)?;
    d.resync(&values, cur, |k| bit(&keys, k));
    Ok(())
}
