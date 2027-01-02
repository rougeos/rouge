//! rouge-touchpad-record: a touchpad's raw contacts recorded as a trace.
//!
//! A development tool, never a file of an image: it reads an input device's
//! raw events, which only a person recording their own strokes on a
//! development machine should do (README, "The recorder").
//!
//!   rouge-touchpad-record DEVICE OUT [--lib] [--tap on|off] [--tap-drag on|off]
//!                         [--natural on|off] [--speed S] [--seconds N]
//!
//! DEVICE is the one event node to read (`/dev/input/eventN`); nothing else is
//! opened. It is refused when it is not a multitouch touchpad: no slots or
//! positions, a touchscreen, or any key of a keyboard. It is read beside
//! whatever else has it open (the kernel gives each reader its own queue, and
//! the recorder does not grab it), so the session goes on unchanged. With
//! `--lib` the node is opened a second time for the stock input library of
//! the recorder's own, with the settings given, and its events go in the
//! trace too. A line typed on stdin is a mark at that time.
//!
//! The trace (docs/trace-format.md) holds the device's figures (its axes,
//! resolution and slots), never its name or numbers. It stays untracked.

#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    eprintln!("rouge-touchpad-record reads a Linux input device: Linux only");
    std::process::ExitCode::from(2)
}

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    match linux::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rouge-touchpad-record: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::{
        fs::{File, OpenOptions},
        io::{self, BufWriter, Read},
        os::{
            fd::{AsRawFd, OwnedFd, RawFd},
            unix::fs::OpenOptionsExt,
        },
        path::Path,
        time::Instant,
    };

    use input::{
        Libinput, LibinputInterface,
        event::{
            Event as LibEv,
            gesture::{GestureEndEvent, GestureEvent, GestureEventCoordinates, GestureEventTrait, GestureHoldEvent, GesturePinchEvent, GesturePinchEventTrait, GestureSwipeEvent},
            pointer::{Axis, ButtonState, PointerEvent, PointerEventTrait, PointerScrollEvent},
        },
    };
    use rouge_touchpad_record::{BUTTONS, Decoder, Event, Out, device::{describe, resync, set_monotonic}};
    use rouge_touchpad_trace::{Button, Lib, LibBy, LibEvent, LibInfo, Line, ScrollSource, Writer};

    const USAGE: &str = "usage: rouge-touchpad-record DEVICE OUT [--lib] [--tap on|off] [--tap-drag on|off] [--natural on|off] [--speed S] [--seconds N]

Records a touchpad's contacts as a trace (desktop/touchpad/docs/trace-format.md).
Type a line and Return to mark a moment (\"stroke 3: 80 mm up, fast\"). Type nothing
private: a trace may be shared between people and agents. Ctrl-C or --seconds ends it;
every line is written as it comes.";

    fn monotonic_us() -> u64 {
        let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        // SAFETY: clock_gettime writes the struct given.
        unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
        ts.tv_sec as u64 * 1_000_000 + ts.tv_nsec as u64 / 1000
    }

    struct Options {
        device: String,
        out: String,
        lib: bool,
        tap: Option<bool>,
        tap_drag: Option<bool>,
        natural: Option<bool>,
        speed: Option<f64>,
        seconds: Option<f64>,
    }

    fn options() -> Result<Options, String> {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let mut o = Options { device: String::new(), out: String::new(), lib: false, tap: None, tap_drag: None, natural: None, speed: None, seconds: None };
        let mut free = Vec::new();
        let mut it = args.into_iter();
        let onoff = |v: Option<String>| match v.as_deref() {
            Some("on") => Ok(Some(true)),
            Some("off") => Ok(Some(false)),
            _ => Err(USAGE.to_string()),
        };
        while let Some(a) = it.next() {
            match a.as_str() {
                "--lib" => o.lib = true,
                "--tap" => o.tap = onoff(it.next())?,
                "--tap-drag" => o.tap_drag = onoff(it.next())?,
                "--natural" => o.natural = onoff(it.next())?,
                "--speed" => o.speed = Some(it.next().and_then(|v| v.parse().ok()).filter(|v: &f64| (-1.0..=1.0).contains(v)).ok_or(USAGE)?),
                "--seconds" => o.seconds = Some(it.next().and_then(|v| v.parse().ok()).filter(|v: &f64| *v > 0.0).ok_or(USAGE)?),
                "-h" | "--help" => return Err(USAGE.to_string()),
                _ if !a.starts_with("--") => free.push(a),
                _ => return Err(USAGE.to_string()),
            }
        }
        let [device, out] = <[String; 2]>::try_from(free).map_err(|_| USAGE.to_string())?;
        if !o.lib && (o.tap.is_some() || o.tap_drag.is_some() || o.natural.is_some() || o.speed.is_some()) {
            return Err("the library's settings go with --lib".into());
        }
        o.device = device;
        o.out = out;
        Ok(o)
    }

    struct Opener;

    impl LibinputInterface for Opener {
        fn open_restricted(&mut self, path: &Path, flags: i32) -> Result<OwnedFd, i32> {
            OpenOptions::new()
                .read(true)
                .custom_flags(flags & !libc::O_ACCMODE)
                .open(path)
                .map(OwnedFd::from)
                .map_err(|e| e.raw_os_error().unwrap_or(libc::EIO))
        }

        fn close_restricted(&mut self, fd: OwnedFd) {
            drop(File::from(fd));
        }
    }

    /// The stock library's own reading of the same node, set as asked.
    fn library(o: &Options) -> Result<Libinput, String> {
        let mut li = Libinput::new_from_path(Opener);
        let mut dev = li.path_add_device(&o.device).ok_or("the stock input library could not open the device")?;
        let said = |r: Result<(), _>, what: &str| r.map_err(|e| format!("the library refused {what}: {e:?}"));
        if let Some(v) = o.tap {
            said(dev.config_tap_set_enabled(v), "tap to click")?;
        }
        if let Some(v) = o.tap_drag {
            said(dev.config_tap_set_drag_enabled(v), "tap and drag")?;
        }
        if let Some(v) = o.natural {
            said(dev.config_scroll_set_natural_scroll_enabled(v), "natural scrolling")?;
        }
        if let Some(v) = o.speed {
            said(dev.config_accel_set_speed(v), "the speed")?;
        }
        Ok(li)
    }

    fn button(code: u32) -> Option<Button> {
        BUTTONS.iter().find(|(c, _)| u32::from(*c) == code).map(|(_, b)| *b)
    }

    fn scroll<E: PointerScrollEvent>(source: ScrollSource, e: &E) -> LibEvent {
        LibEvent::Scroll {
            source,
            dx: e.has_axis(Axis::Horizontal).then(|| e.scroll_value(Axis::Horizontal)),
            dy: e.has_axis(Axis::Vertical).then(|| e.scroll_value(Axis::Vertical)),
            v120_x: None,
            v120_y: None,
        }
    }

    /// A library event as the trace has it.
    fn lib_event(ev: LibEv) -> Option<Lib> {
        let (t, ev) = match ev {
            LibEv::Pointer(p) => {
                let t = p.time_usec();
                let ev = match p {
                    PointerEvent::Motion(m) => LibEvent::Motion { dx: m.dx(), dy: m.dy(), ux: m.dx_unaccelerated(), uy: m.dy_unaccelerated() },
                    PointerEvent::Button(b) => LibEvent::Button { button: button(b.button())?, pressed: b.button_state() == ButtonState::Pressed },
                    PointerEvent::ScrollFinger(s) => scroll(ScrollSource::Finger, &s),
                    PointerEvent::ScrollContinuous(s) => scroll(ScrollSource::Continuous, &s),
                    PointerEvent::ScrollWheel(s) => {
                        let mut e = scroll(ScrollSource::Wheel, &s);
                        if let LibEvent::Scroll { v120_x, v120_y, .. } = &mut e {
                            *v120_x = s.has_axis(Axis::Horizontal).then(|| s.scroll_value_v120(Axis::Horizontal));
                            *v120_y = s.has_axis(Axis::Vertical).then(|| s.scroll_value_v120(Axis::Vertical));
                        }
                        e
                    }
                    _ => return None,
                };
                (t, ev)
            }
            LibEv::Gesture(g) => {
                let t = g.time_usec();
                let fingers = g.finger_count() as u32;
                let ev = match g {
                    GestureEvent::Hold(GestureHoldEvent::Begin(_)) => LibEvent::HoldBegin { fingers },
                    GestureEvent::Hold(GestureHoldEvent::End(e)) => LibEvent::HoldEnd { cancelled: e.cancelled() },
                    GestureEvent::Pinch(GesturePinchEvent::Begin(_)) => LibEvent::PinchBegin { fingers },
                    GestureEvent::Pinch(GesturePinchEvent::Update(e)) => LibEvent::PinchUpdate { dx: e.dx(), dy: e.dy(), scale: e.scale(), angle: e.angle_delta() },
                    GestureEvent::Pinch(GesturePinchEvent::End(e)) => LibEvent::PinchEnd { cancelled: e.cancelled() },
                    GestureEvent::Swipe(GestureSwipeEvent::Begin(_)) => LibEvent::SwipeBegin { fingers },
                    GestureEvent::Swipe(GestureSwipeEvent::Update(e)) => LibEvent::SwipeUpdate { dx: e.dx(), dy: e.dy() },
                    GestureEvent::Swipe(GestureSwipeEvent::End(e)) => LibEvent::SwipeEnd { cancelled: e.cancelled() },
                    _ => return None,
                };
                (t, ev)
            }
            _ => return None,
        };
        Some(Lib { t, ev })
    }

    pub fn run() -> Result<(), String> {
        let o = options()?;
        let dev = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(&o.device)
            .map_err(|e| format!("{}: {e}", o.device))?;
        let fd = dev.as_raw_fd();
        let (mut header, has, slots) = describe(fd).map_err(|e| format!("{}: {e}", o.device))?;
        header.lib = o.lib.then_some(LibInfo { by: LibBy::Library, tap_to_click: o.tap, tap_and_drag: o.tap_drag, natural_scrolling: o.natural, speed: o.speed });
        set_monotonic(fd).map_err(|e| format!("{}: the monotonic clock: {e}", o.device))?;
        let mut lib = if o.lib { Some(library(&o)?) } else { None };
        let out = OpenOptions::new().write(true).create_new(true).open(&o.out).map_err(|e| format!("{}: {e}", o.out))?;
        let mut w = Writer::new(BufWriter::new(out), header).map_err(|e| e.to_string())?;
        let mut d = Decoder::new(slots, has);
        resync(fd, &mut d, has, slots).map_err(|e| format!("its state: {e}"))?;
        eprintln!("recording {} to {}; type a line to mark a moment (nothing private), Ctrl-C to end", o.device, o.out);

        let started = Instant::now();
        let (mut frames, mut libs, mut marks) = (0u64, 0u64, 0u64);
        let mut stdin_open = true;
        let mut typed = Vec::new();
        let mut buf = vec![0u8; std::mem::size_of::<libc::input_event>() * 64];
        loop {
            if o.seconds.is_some_and(|s| started.elapsed().as_secs_f64() >= s) {
                break;
            }
            let mut pfds = vec![libc::pollfd { fd, events: libc::POLLIN, revents: 0 }];
            if let Some(li) = &lib {
                pfds.push(libc::pollfd { fd: li.as_raw_fd(), events: libc::POLLIN, revents: 0 });
            }
            if stdin_open {
                pfds.push(libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 });
            }
            // SAFETY: poll on descriptors we hold, for at most 100 ms.
            let n = unsafe { libc::poll(pfds.as_mut_ptr(), pfds.len() as _, 100) };
            if n < 0 {
                let e = io::Error::last_os_error();
                if e.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(format!("poll: {e}"));
            }
            if pfds[0].revents & (libc::POLLERR | libc::POLLHUP) != 0 {
                eprintln!("the device went away");
                break;
            }
            // The device's events, a read at a time.
            loop {
                match (&dev).read(&mut buf) {
                    Ok(0) => break,
                    Ok(got) => {
                        let size = std::mem::size_of::<libc::input_event>();
                        for chunk in buf[..got - got % size].chunks_exact(size) {
                            // SAFETY: the kernel writes whole input_event structs.
                            let ie: libc::input_event = unsafe { std::ptr::read_unaligned(chunk.as_ptr().cast()) };
                            let e = Event { t: ie.time.tv_sec as u64 * 1_000_000 + ie.time.tv_usec as u64, kind: ie.type_, code: ie.code, value: ie.value };
                            let line = match d.feed(&e) {
                                None => continue,
                                Some(Out::Frame(f)) => Line::F(f),
                                Some(Out::Dropped { t }) => Line::Drop { t },
                                Some(Out::Resync { t }) => {
                                    resync(fd, &mut d, has, slots).map_err(|e| format!("its state after a drop: {e}"))?;
                                    Line::F(d.frame(t))
                                }
                            };
                            frames += u64::from(matches!(line, Line::F(_)));
                            w.line(&line).map_err(|e| format!("{}: {e}", o.out))?;
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(e) => return Err(format!("{}: {e}", o.device)),
                }
            }
            if let Some(li) = &mut lib {
                li.dispatch().map_err(|e| format!("the library: {e}"))?;
                for ev in li.by_ref() {
                    if let Some(l) = lib_event(ev) {
                        libs += 1;
                        w.line(&Line::Lib(l)).map_err(|e| format!("{}: {e}", o.out))?;
                    }
                }
            }
            if stdin_open && pfds.last().is_some_and(|p| p.fd == 0 && p.revents != 0) {
                let mut chunk = [0u8; 512];
                // SAFETY: a read into our buffer.
                let got = unsafe { libc::read(0, chunk.as_mut_ptr().cast(), chunk.len()) };
                if got <= 0 {
                    stdin_open = false;
                } else {
                    typed.extend_from_slice(&chunk[..got as usize]);
                    while let Some(i) = typed.iter().position(|b| *b == b'\n') {
                        let text = String::from_utf8_lossy(&typed[..i]).trim().to_string();
                        typed.drain(..=i);
                        if !text.is_empty() {
                            marks += 1;
                            w.line(&Line::Mark { t: monotonic_us(), text }).map_err(|e| format!("{}: {e}", o.out))?;
                        }
                    }
                }
            }
        }
        eprintln!("{frames} frames, {libs} library events, {marks} marks in {:.1} s", started.elapsed().as_secs_f64());
        Ok(())
    }
}
