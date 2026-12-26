//! A trial for T985 (docs/proposals/several-screens.md, section 5), not for landing: on a virtual
//! card with two connectors, how long the thread that draws is held as a screen is taken up.
//!
//!   A  is drawn at each of its refreshes, all the time, by a `DrmCompositor` of its own.
//!   B  is lit by a thread with a black picture and then taken up: by the library's output manager
//!      (the control: its last call waits), or by a `DrmCompositor` of its own, made after the
//!      thread or before it (the question of whether the card takes the screen), whose first frame
//!      is queued and not committed.
//!
//! The folder of B's connector in configfs is the first argument (its `status` is written).

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::{Fourcc, Modifier, dumb::DumbAllocator, format::FormatSet},
        drm::{
            DrmDevice, DrmDeviceFd, DrmEvent, DrmEventTime,
            compositor::{DrmCompositor, FrameFlags},
            output::{DrmOutput, DrmOutputManager, DrmOutputRenderElements},
        },
        renderer::{
            Color32F, ImportDma,
            element::{
                Kind,
                solid::{SolidColorBuffer, SolidColorRenderElement},
            },
            pixman::PixmanRenderer,
        },
    },
    output::{Mode, Output, PhysicalProperties, Scale, Subpixel},
    reexports::{
        calloop::EventLoop,
        drm::{
            Device as _,
            control::{Device as _, Mode as DrmMode, ModeTypeFlags, connector, crtc},
        },
    },
    utils::{DeviceFd, Physical, Point, Transform},
};

type Managed = DrmOutput<DumbAllocator, DrmDeviceFd, (), DrmDeviceFd>;
type Own = DrmCompositor<DumbAllocator, DrmDeviceFd, (), DrmDeviceFd>;
type Manager = DrmOutputManager<DumbAllocator, DrmDeviceFd, (), DrmDeviceFd>;
const BG: Color32F = Color32F::new(0.1, 0.1, 0.3, 1.0);

enum Out {
    Managed(Managed),
    Own(Box<Own>),
}

struct Screen {
    out: Out,
    /// The library keeps only a weak link to it, for the mode.
    _output: Output,
    square: SolidColorBuffer,
    n: i32,
    /// When each of its frames was shown, by the card's clock.
    shown: Vec<Duration>,
    /// Draws no more: it is about to go.
    ends: bool,
}

struct Trial {
    manager: Manager,
    renderer: PixmanRenderer,
    formats: FormatSet,
    fd: DrmDeviceFd,
    screens: HashMap<crtc::Handle, Screen>,
}

impl Trial {
    /// Draw and queue: how long the two took, and whether a commit was still to be made (a mode
    /// to set, which the atomic commit of a queued frame waits for).
    fn draw(&mut self, crtc: crtc::Handle) -> Option<(Duration, Duration)> {
        let s = self.screens.get_mut(&crtc)?;
        if s.ends {
            return None;
        }
        s.n += 1;
        let at: Point<i32, Physical> = ((s.n * 8) % 600, 100).into();
        let elems = [SolidColorRenderElement::from_buffer(&s.square, at, 1.0, 1.0, Kind::Unspecified)];
        let from = Instant::now();
        let drawn = match &mut s.out {
            Out::Managed(o) => o.render_frame(&mut self.renderer, &elems, BG, FrameFlags::empty()).map(|f| f.is_empty).map_err(|e| format!("{e:?}")),
            Out::Own(o) => o.render_frame(&mut self.renderer, &elems, BG, FrameFlags::empty()).map(|f| f.is_empty).map_err(|e| format!("{e:?}")),
        };
        let drew = from.elapsed();
        match drawn {
            Ok(true) => println!("nothing drawn on {crtc:?}"),
            Ok(false) => {}
            Err(e) => println!("FAILED render on {crtc:?}: {e}"),
        }
        let from = Instant::now();
        let queued = match &mut s.out {
            Out::Managed(o) => o.queue_frame(()).map_err(|e| format!("{e:?}")),
            Out::Own(o) => o.queue_frame(()).map_err(|e| format!("{e:?}")),
        };
        if let Err(e) = queued {
            println!("FAILED queue on {crtc:?}: {e}");
        }
        Some((drew, from.elapsed()))
    }

    fn connector(&self, name: &str) -> Option<connector::Info> {
        // true: ask the connector itself, as after the kernel's notice.
        self.fd.resource_handles().ok()?.connectors().iter().filter_map(|&c| self.fd.get_connector(c, true).ok()).find(|i| format!("{}-{}", i.interface().as_str(), i.interface_id()) == name)
    }

    fn output(info: &connector::Info, crtc: crtc::Handle) -> Output {
        let output = Output::new(format!("{crtc:?}"), PhysicalProperties { size: (0, 0).into(), subpixel: Subpixel::Unknown, make: "Trial".into(), model: "Trial".into(), serial_number: "0".into() });
        output.change_current_state(Some(Mode::from(preferred(info))), Some(Transform::Normal), Some(Scale::Integer(1)), Some((0, 0).into()));
        output
    }

    fn keep(&mut self, crtc: crtc::Handle, out: Out, output: Output) {
        self.screens.insert(crtc, Screen { out, _output: output, square: SolidColorBuffer::new((80, 80), [0.9, 0.7, 0.2, 1.0]), n: 0, shown: Vec::new(), ends: false });
    }

    /// The control: the output manager takes the screen up.
    fn take_managed(&mut self, info: &connector::Info, crtc: crtc::Handle) -> Result<Duration, String> {
        let output = Self::output(info, crtc);
        let t = Instant::now();
        let out = self
            .manager
            .lock()
            .initialize_output::<_, SolidColorRenderElement>(crtc, preferred(info), &[info.handle()], &output, None, &mut self.renderer, &DrmOutputRenderElements::default())
            .map_err(|e| format!("initialize_output: {e:?}"))?;
        let took = t.elapsed();
        self.keep(crtc, Out::Managed(out), output);
        Ok(took)
    }

    /// A surface and a compositor of its own, on the manager's device: test commits alone.
    fn make_own(&mut self, info: &connector::Info, crtc: crtc::Handle) -> Result<(Own, Output, Duration), String> {
        let output = Self::output(info, crtc);
        let t = Instant::now();
        let device = self.manager.device_mut();
        let surface = device.create_surface(crtc, preferred(info), &[info.handle()]).map_err(|e| format!("surface: {e:?}"))?;
        let cursor = device.cursor_size();
        let own = Own::new(
            &output,
            surface,
            None,
            DumbAllocator::new(self.fd.clone()),
            self.fd.clone(),
            [Fourcc::Xrgb8888, Fourcc::Argb8888],
            self.formats.iter().copied(),
            cursor,
            None,
        )
        .map_err(|e| format!("compositor: {e:?}"))?;
        Ok((own, output, t.elapsed()))
    }

    /// Its first frame queued, and what that held us for.
    fn first_frame(&mut self, own: Own, output: Output, crtc: crtc::Handle) -> String {
        let pending = own.surface().commit_pending();
        self.keep(crtc, Out::Own(Box::new(own)), output);
        let (drew, queued) = self.draw(crtc).unwrap_or_default();
        format!("mode to set: {pending}, drawn in {} ms, queued in {} ms", ms(drew), ms(queued))
    }
}

fn preferred(info: &connector::Info) -> DrmMode {
    info.modes().iter().find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED)).copied().unwrap_or(info.modes()[0])
}

/// Set a CRTC's mode with a black picture, or switch it off, by itself.
fn light(fd: &DrmDeviceFd, crtc: crtc::Handle, on: Option<(connector::Handle, DrmMode)>) -> Result<Duration, String> {
    let Some((conn, mode)) = on else {
        let t = Instant::now();
        fd.set_crtc(crtc, None, (0, 0), &[], None).map_err(|e| format!("switch off: {e}"))?;
        return Ok(t.elapsed());
    };
    let (w, h) = mode.size();
    let db = fd.create_dumb_buffer((w as u32, h as u32), Fourcc::Xrgb8888, 32).map_err(|e| format!("buffer: {e}"))?;
    // Kept for the life of the trial: a picture taken away while shown switches its screen off.
    let fb = fd.add_framebuffer(&db, 24, 32).map_err(|e| format!("framebuffer: {e}"))?;
    let t = Instant::now();
    fd.set_crtc(crtc, Some(fb), (0, 0), &[conn], Some(mode)).map_err(|e| format!("set the mode: {e}"))?;
    Ok(t.elapsed())
}

fn ms(d: Duration) -> f64 {
    (d.as_secs_f64() * 10_000.0).round() / 10.0
}

struct Run {
    ev: EventLoop<'static, Trial>,
    t: Trial,
    a: crtc::Handle,
    refresh: f64,
}

impl Run {
    fn go(&mut self, d: Duration) {
        let end = Instant::now() + d;
        while let Some(left) = end.checked_duration_since(Instant::now()).filter(|l| !l.is_zero()) {
            self.ev.dispatch(Some(left), &mut self.t).expect("dispatch");
        }
    }

    /// A status written, A drawn for half a second, and what notices came of it.
    fn notice(&mut self, folder: &Path, connected: bool) -> Result<String, String> {
        let before = notices();
        status(folder, connected)?;
        self.go(Duration::from_millis(500));
        Ok(match (before, notices()) {
            (Some(b), Some(a)) => format!("status written ({}): HOTPLUG notices, kernel {}, udev {}", if connected { "plugged" } else { "unplugged" }, a.0 - b.0, a.1 - b.1),
            _ => "status written: NOT MEASURED, no monitor's log".into(),
        })
    }

    /// Do something to B while A is drawn: what it returns, and A's longest time between two
    /// frames shown from just before it to a tenth of a second after.
    fn during(&mut self, what: &str, f: impl FnOnce(&mut Run) -> Result<String, String>) {
        let from = self.t.screens[&self.a].shown.len().saturating_sub(1);
        let said = f(self);
        self.go(Duration::from_millis(100));
        let s = &self.t.screens[&self.a].shown[from..];
        if s.len() < 3 {
            println!("{what}: NOT MEASURED, A showed {} frames", s.len());
            return;
        }
        let gap = s.windows(2).map(|w| w[1].saturating_sub(w[0])).max().unwrap_or_default();
        let missed = (gap.as_secs_f64() / self.refresh).round() as i64 - 1;
        println!("{what}: {} | A's longest wait {} ms, refreshes missed {missed}", said.unwrap_or_else(|e| format!("FAILED {e}")), ms(gap));
    }

    /// A thread's work, A drawn meanwhile.
    fn aside(&mut self, crtc: crtc::Handle, on: Option<(connector::Handle, DrmMode)>) -> Result<Duration, String> {
        let (tx, rx) = mpsc::channel();
        let fd = self.t.fd.clone();
        std::thread::spawn(move || tx.send(light(&fd, crtc, on)));
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            match rx.try_recv() {
                Ok(r) => return r,
                Err(mpsc::TryRecvError::Empty) if Instant::now() < end => self.go(Duration::from_millis(2)),
                Err(e) => return Err(format!("given up: {e}")),
            }
        }
    }
}

/// How many notices with HOTPLUG=1 the host's monitor has written so far: the kernel's, udev's.
fn notices() -> Option<(usize, usize)> {
    let log = std::fs::read_to_string("/src/build/udev.log").ok()?;
    let count = |who: &str| log.split("\n\n").filter(|b| b.trim_start().starts_with(who) && b.contains("HOTPLUG=1")).count();
    Some((count("KERNEL"), count("UDEV")))
}

fn status(folder: &Path, connected: bool) -> Result<(), String> {
    std::fs::write(folder.join("status"), if connected { "1" } else { "2" }).map_err(|e| format!("{}: {e}", folder.display()))
}

fn main() -> Result<(), String> {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::from_default_env()).init();
    let folder = PathBuf::from(std::env::args().nth(1).ok_or("B's connector folder")?);
    let mut cards: Vec<PathBuf> = std::fs::read_dir("/dev/dri").map_err(|e| e.to_string())?.flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().contains("card")).collect();
    cards.sort();
    let mut found = None;
    for p in cards {
        let f = match std::fs::OpenOptions::new().read(true).write(true).open(&p) {
            Ok(f) => f,
            Err(e) => {
                println!("{}: {e}", p.display());
                continue;
            }
        };
        let fd = DrmDeviceFd::new(DeviceFd::from(std::os::fd::OwnedFd::from(f)));
        let name = fd.get_driver().map(|d| d.name().to_string_lossy().into_owned()).unwrap_or_default();
        let n = fd.resource_handles().map(|r| r.connectors().len()).unwrap_or(0);
        println!("{}: {name}, {n} connectors", p.display());
        if name.contains("vkms") && n >= 2 && found.is_none() {
            found = Some(fd);
        }
    }
    let fd = found.ok_or("no virtual card with two connectors")?;
    status(&folder, false)?;
    let (drm, notifier) = DrmDevice::new(fd.clone(), false).map_err(|e| format!("device: {e}"))?;
    println!("atomic: {}", drm.is_atomic());
    let renderer = PixmanRenderer::new().map_err(|e| format!("{e:?}"))?;
    let formats: FormatSet = renderer.dmabuf_formats().iter().map(|f| smithay::backend::allocator::Format { code: f.code, modifier: Modifier::Linear }).collect();
    let colors = [Fourcc::Xrgb8888, Fourcc::Argb8888];
    let manager: Manager = DrmOutputManager::new(drm, DumbAllocator::new(fd.clone()), fd.clone(), None, colors, formats.clone());
    let t = Trial { manager, renderer, formats, fd: fd.clone(), screens: HashMap::new() };

    // A is what is connected, B the other; each its own CRTC.
    let res = fd.resource_handles().map_err(|e| e.to_string())?;
    let all: Vec<connector::Info> = res.connectors().iter().filter_map(|&c| fd.get_connector(c, true).ok()).collect();
    let crtcs = |i: &connector::Info| -> Vec<crtc::Handle> { i.encoders().iter().filter_map(|&e| fd.get_encoder(e).ok()).flat_map(|e| res.filter_crtcs(e.possible_crtcs())).collect() };
    for i in &all {
        println!("connector {}-{}: {:?}, {} modes, CRTCs {:?}", i.interface().as_str(), i.interface_id(), i.state(), i.modes().len(), crtcs(i));
    }
    let a = all.iter().find(|i| i.state() == connector::State::Connected).ok_or("nothing connected")?;
    let b = all.iter().find(|i| i.state() != connector::State::Connected).ok_or("nothing to connect")?;
    let ca = *crtcs(a).first().ok_or("A has no CRTC")?;
    let cb = *crtcs(b).iter().find(|c| **c != ca).ok_or("B has no CRTC of its own")?;
    let b_name = format!("{}-{}", b.interface().as_str(), b.interface_id());
    let mode = preferred(a);
    println!("A: {:?} at {} Hz", mode.size(), mode.vrefresh());

    let ev: EventLoop<Trial> = EventLoop::try_new().map_err(|e| e.to_string())?;
    ev.handle()
        .insert_source(notifier, |event, meta, t: &mut Trial| match event {
            DrmEvent::VBlank(c) => {
                if let Some(s) = t.screens.get_mut(&c) {
                    if let Some(DrmEventTime::Monotonic(at)) = meta.as_ref().map(|m| m.time) {
                        s.shown.push(at);
                    }
                    let _ = match &mut s.out {
                        Out::Managed(o) => o.frame_submitted().map(|_| ()).map_err(|e| format!("{e:?}")),
                        Out::Own(o) => o.frame_submitted().map(|_| ()).map_err(|e| format!("{e:?}")),
                    }
                    .map_err(|e| println!("FAILED frame submitted: {e}"));
                }
                t.draw(c);
            }
            DrmEvent::Error(e) => println!("DRM: {e:?}"),
        })
        .map_err(|e| e.to_string())?;
    let mut r = Run { ev, t, a: ca, refresh: 1.0 / mode.vrefresh().max(1) as f64 };

    // Can the first screen be taken this way? Once off (the first frame has the mode to set), and
    // once already lit with its mode, as a start-up picture leaves it.
    for (what, lit) in [("switched off before", false), ("lit before", true)] {
        for i in 1..=3 {
            light(&fd, ca, lit.then(|| (a.handle(), mode)))?;
            let (own, output, made) = r.t.make_own(a, ca)?;
            let said = r.t.first_frame(own, output, ca);
            r.go(Duration::from_millis(300));
            println!("A {what}, {i}: compositor made in {} ms; {said}; {} frames shown in 0.3 s", ms(made), r.t.screens[&ca].shown.len());
            if (lit, i) != (true, 3) {
                // Its frame in flight ends first: left unread, its notice is taken for one of the
                // screen that has the CRTC next (seen: one busy commit each time).
                r.t.screens.get_mut(&ca).unwrap().ends = true;
                r.go(Duration::from_millis(60));
                drop(r.t.screens.remove(&ca));
            }
        }
    }
    r.go(Duration::from_secs(1));
    r.during("nothing happens", |r| {
        r.go(Duration::from_secs(1));
        Ok("1 s".into())
    });

    for case in ["manager", "own, made after lit", "own, made before"] {
        for i in 1..=10 {
            r.during(&format!("{case} {i}: B plugged"), |r| r.notice(&folder, true));
            let Some(info) = r.t.connector(&b_name).filter(|c| c.state() == connector::State::Connected && !c.modes().is_empty()) else {
                println!("FAILED {case} {i}: the connector does not say connected");
                break;
            };
            r.during(&format!("{case} {i}: B lit"), |r| {
                let mut early = None;
                let mut asked = String::new();
                if case == "own, made before" {
                    let (own, output, made) = r.t.make_own(&info, cb)?;
                    asked = format!("made before in {} ms, ", ms(made));
                    early = Some((own, output));
                }
                let lit = r.aside(cb, Some((info.handle(), preferred(&info))))?;
                let from = Instant::now();
                let said = match case {
                    "manager" => {
                        let took = r.t.take_managed(&info, cb)?;
                        r.t.draw(cb);
                        format!("initialize_output {} ms", ms(took))
                    }
                    "own, made after lit" => {
                        let (own, output, made) = r.t.make_own(&info, cb)?;
                        format!("made in {} ms, {}", ms(made), r.t.first_frame(own, output, cb))
                    }
                    _ => {
                        let (mut own, output) = early.take().ok_or("nothing made")?;
                        own.reset_state().map_err(|e| format!("reset: {e:?}"))?;
                        r.t.first_frame(own, output, cb)
                    }
                };
                Ok(format!("{asked}the thread {} ms, HELD {} ms ({said})", ms(lit), ms(from.elapsed())))
            });
            r.during(&format!("{case} {i}: both"), |r| {
                r.go(Duration::from_millis(500));
                Ok(format!("B showed {} frames in 0.6 s", r.t.screens[&cb].shown.len()))
            });
            r.t.screens.get_mut(&cb).unwrap().ends = true;
            r.go(Duration::from_millis(60));
            // Off by the thread first on odd turns; on even ones the drop alone, as a pulled cable
            // would leave it to the drop.
            let aside = i % 2 == 1;
            r.during(&format!("{case} {i}: B off"), |r| {
                let off = if aside { Some(r.aside(cb, None)?) } else { None };
                let t = Instant::now();
                drop(r.t.screens.remove(&cb));
                Ok(format!("{}the drop held {} ms", off.map_or(String::new(), |l| format!("the thread {} ms, ", ms(l))), ms(t.elapsed())))
            });
            r.during(&format!("{case} {i}: B unplugged"), |r| r.notice(&folder, false));
        }
    }
    println!("A showed {} frames", r.t.screens[&ca].shown.len());
    Ok(())
}
