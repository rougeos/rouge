//! The screens: one DRM device, its connected connectors at their preferred
//! modes, frames driven by page flips; the seat from logind through libseat;
//! input from libinput.
//!
//! Follows the shape of Smithay's `anvil` example (`anvil/src/udev.rs`, MIT,
//! Copyright (c) 2017 Victor Berger and Smithay contributors) and of the
//! earlier proof, reduced: no second GPU.
//!
//! One screen, the first connector's, unless `SCREENS` is `all` (T985,
//! docs/proposals/several-screens.md): then every connector connected at the
//! start is a screen, the built-in panel first, the screens follow the
//! kernel's notices (`sync_screens`). A thread of its own asks the monitors
//! after a notice and lights each new screen (`work`, light.rs), one at a time;
//! each screen has a
//! `DrmCompositor` of its own where the one screen's is the library's output
//! manager's. The manager's way of making an output ends with a commit that
//! waits for the screen's next refresh, on the thread that draws every
//! screen; ours queues the first frame as any other.
//!
//! The hand-over from the start-up picture (spec 35 section 3): the device
//! is opened without resetting its connectors (`DrmDevice::new(fd, false)`),
//! and nothing is committed before the first frame, which is drawn in full.
//!
//! One rule for this file: no call on an output (`DrmOutput`, every one of
//! which takes the manager's lock for reading) while the manager's own
//! lock (`DrmOutputManager::lock`, the same lock for writing) is held. The
//! lock is not reentrant: a call made under it blocks the compositor for
//! ever. Bind what is done under `lock()` in a statement of its own, so the
//! guard ends there, never in the scrutinee of a `match` or an `if let`
//! (T443: the screen never came back after a pause).
//!
//! Started behind another session (T1324: a sign-in starts the desktop behind
//! the sign-in screen), the card and the renderer are taken and the screen is
//! read, but nothing of the output is made: a card may refuse even its
//! buffers to a session that is not in front. The output is set up, and the
//! input devices are opened, when the session first comes to the front.
//!
//! The card taken away (the firmware's framebuffer, when the real driver
//! arrives late) ends us, whatever state we are in: nothing comes back to a
//! card that is gone, and the unit starts us again on the one there is then
//! (T1511).

use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::{
            Allocator, Fourcc, Modifier,
            dmabuf::AsDmabuf,
            dumb::DumbAllocator,
            format::FormatSet,
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
        },
        drm::{
            DrmDevice, DrmDeviceFd, DrmEvent, DrmEventMetadata, DrmEventTime, DrmNode,
            NodeType,
            compositor::{DrmCompositor, FrameFlags, PrimaryPlaneElement},
            exporter::{ExportBuffer, ExportFramebuffer, gbm::GbmFramebufferExporter},
            output::{DrmOutput, DrmOutputManager, DrmOutputRenderElements},
        },
        egl::{EGLContext, EGLDevice, EGLDisplay},
        input::{
            AbsolutePositionEvent, Axis, Event, GestureBeginEvent, GestureEndEvent, GesturePinchUpdateEvent, InputEvent, KeyboardKeyEvent,
            PointerAxisEvent, PointerButtonEvent, PointerMotionEvent, SwitchToggleEvent,
        },
        libinput::LibinputInputBackend,
        renderer::{
            Bind, Color32F, Frame, ImportAll, ImportDma, ImportMem, Renderer, Texture,
            element::{self, Id, solid::SolidColorRenderElement},
            gles::GlesRenderer,
            pixman::PixmanRenderer,
            utils::CommitCounter,
        },
        session::{Event as SessionEvent, Session, libseat::LibSeatSession},
        udev::{UdevBackend, UdevEvent, all_gpus, primary_gpu},
    },
    desktop::utils::OutputPresentationFeedback,
    input::keyboard::FilterResult,
    output::Mode,
    reexports::{
        calloop::{
            EventLoop, LoopHandle, RegistrationToken,
            channel::{self, Sender},
            timer::{TimeoutAction, Timer},
        },
        drm::control::{Device as _, ModeTypeFlags, ResourceHandles, connector, crtc},
        input::Libinput,
        rustix::fs::OFlags,
        wayland_protocols::wp::presentation_time::server::wp_presentation_feedback,
    },
    utils::{DeviceFd, Physical, Rectangle, SERIAL_COUNTER, Size, Transform},
    wayland::presentation::Refresh,
};

use crate::{
    backend::{Backend, RendererChoice},
    blur::MaterialDraw,
    card_times,
    devices::{Devices, Registry},
    seat_input::SeatInput,
    early::Early,
    render::{BG, OutElem, RoundDraw, ShrinkCache, compose_gles, compose_pixman},
    scene_input,
    screens::ScreenId,
    scroll::{Kind, Step},
    state::Comp,
    test_hooks::{self, Hook},
};

type Feedback = Option<OutputPresentationFeedback>;
type GbmExporter = GbmFramebufferExporter<DrmDeviceFd>;
type GbmManager = DrmOutputManager<GbmAllocator<DrmDeviceFd>, GbmExporter, Feedback, DrmDeviceFd>;
type DumbManager = DrmOutputManager<DumbAllocator, DrmDeviceFd, Feedback, DrmDeviceFd>;

/// The environment's switch: `all` is a screen for every connected connector.
pub const SCREENS: &str = "ROUGE_COMPOSITOR_SCREENS";

/// How long a thread that asks or lights has before it is given up.
const WORK_TIMEOUT: Duration = Duration::from_secs(10);
/// How often it is looked whether every screen has shown its frame.
const PLANES_ASKED: Duration = Duration::from_millis(20);

/// Opaque first: nothing is behind the primary plane.
const COLOR_FORMATS: [Fourcc; 4] = [Fourcc::Xrgb8888, Fourcc::Xbgr8888, Fourcc::Argb8888, Fourcc::Abgr8888];

/// A screen's output, of either kind of buffers: the manager's (the switch off), or a compositor
/// of its own. Both are asked through `with_compositor`.
macro_rules! output_of {
    ($out:ident, $allocator:ty, $exporter:ty) => {
        pub enum $out {
            Managed(DrmOutput<$allocator, $exporter, Feedback, DrmDeviceFd>),
            Own(RefCell<Box<DrmCompositor<$allocator, $exporter, Feedback, DrmDeviceFd>>>),
        }

        impl $out {
            fn with_compositor<T>(&self, f: impl FnOnce(&mut DrmCompositor<$allocator, $exporter, Feedback, DrmDeviceFd>) -> T) -> T {
                match self {
                    Self::Managed(o) => o.with_compositor(f),
                    Self::Own(c) => f(&mut c.borrow_mut()),
                }
            }

            /// One of our own reads the card's state again at a session's return, as the
            /// manager does for its own when it is activated.
            fn reread(&self) {
                if let Self::Own(c) = self
                    && let Err(e) = c.borrow_mut().reset_state()
                {
                    tracing::warn!("reading a screen's state again: {e}");
                }
            }
        }
    };
}
output_of!(GbmOut, GbmAllocator<DrmDeviceFd>, GbmExporter);
output_of!(DumbOut, DumbAllocator, DrmDeviceFd);

/// The card's buffers: GBM for OpenGL ES; dumb buffers for pixman, which
/// are linear by definition (a plane that names no modifiers, as
/// virtio-gpu's, makes GBM allocate with an implicit one, which pixman
/// refuses to map). The manager owns the device; what else it was made of is
/// kept for the compositors of our own.
enum Card {
    Gbm { manager: GbmManager, gbm: GbmDevice<DrmDeviceFd>, node: Option<DrmNode>, formats: FormatSet },
    Dumb { manager: DumbManager, gbm: GbmDevice<DrmDeviceFd>, formats: FormatSet },
}

/// A screen's output. None until the session is in front (`Card::set_up`).
pub enum Screen {
    Gbm { output: Option<GbmOut> },
    Dumb { output: Option<DumbOut> },
}

/// The same call on either kind of card's manager.
macro_rules! on_manager {
    ($card:expr, |$m:ident| $body:expr) => {
        match $card {
            Card::Gbm { manager: $m, .. } => $body,
            Card::Dumb { manager: $m, .. } => $body,
        }
    };
}

/// The same call on either kind of screen's output: None if there is none.
macro_rules! on_output {
    ($screen:expr, |$o:ident| $body:expr) => {
        match $screen {
            Screen::Gbm { output, .. } => output.as_ref().map(|$o| $body),
            Screen::Dumb { output, .. } => output.as_ref().map(|$o| $body),
        }
    };
}

/// The connector we show on, the CRTC that drives it, and its mode.
#[derive(Clone, Copy)]
struct Found {
    connector: connector::Handle,
    crtc: crtc::Handle,
    mode: smithay::reexports::drm::control::Mode,
}

impl Found {
    /// As the card says now: the session that was in front may have driven
    /// the connector with another CRTC since, or its screen may be gone.
    fn again(self, drm: &DrmDevice, taken: &[crtc::Handle]) -> Result<Found, String> {
        let info = drm.get_connector(self.connector, false).map_err(|e| format!("the screen's connector cannot be read: {e}"))?;
        if info.state() != connector::State::Connected {
            return Err("no screen is connected to the connector that had one at the start".into());
        }
        if !info.modes().contains(&self.mode) {
            return Err(format!("the screen that is connected now has no mode {}", mode_name(&self.mode)));
        }
        let res = drm.resource_handles().map_err(|e| format!("DRM resources: {e}"))?;
        let crtc = crtc_for(drm, &res, &info, taken).ok_or("no CRTC can drive the screen")?;
        Ok(Found { crtc, ..self })
    }
}

/// The CRTC already driving this connector if there is one (keeps the
/// picture), else the first its encoders allow; never one of `taken`, which
/// drive other screens.
fn crtc_for(drm: &DrmDevice, res: &ResourceHandles, info: &connector::Info, taken: &[crtc::Handle]) -> Option<crtc::Handle> {
    let current = info.current_encoder().and_then(|e| drm.get_encoder(e).ok()).and_then(|e| e.crtc());
    current.filter(|c| !taken.contains(c)).or_else(|| {
        info.encoders()
            .iter()
            .filter_map(|&e| drm.get_encoder(e).ok())
            .flat_map(|e| res.filter_crtcs(e.possible_crtcs()))
            .find(|c| !taken.contains(c))
    })
}

/// The elements of an output's first commit.
enum Scene {
    Gles(Vec<OutElem<GlesRenderer>>),
    Pixman(Vec<OutElem<PixmanRenderer>>),
}

/// That of a start in front, which has no desktop yet: the early start's picture, and whether it is
/// that; or the cover's color (`OutElems::Solid` over the whole).
fn first_scene(renderer: &mut ScreenRenderer, output: &smithay::output::Output, early: Option<&Early>) -> (Scene, bool) {
    fn elems<R>(r: &mut R, output: &smithay::output::Output, early: Option<&Early>) -> (Vec<OutElem<R>>, bool)
    where
        R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
        R::TextureId: Clone + Texture + Send + 'static,
    {
        let Some(px) = output.current_mode().map(|m| m.size) else { return (Vec::new(), false) };
        match early.map(|e| crate::render::early(r, e, px, output.current_scale().fractional_scale())) {
            Some(Ok(elems)) => return (elems, true),
            Some(Err(e)) => tracing::warn!("the early start's picture cannot be drawn: {e}"),
            None => {}
        }
        let color = SolidColorRenderElement::new(Id::new(), Rectangle::from_size(px), CommitCounter::default(), crate::lock::COLOR, element::Kind::Unspecified);
        (vec![OutElem::Solid(color)], false)
    }
    match renderer {
        ScreenRenderer::Gles(r) => {
            let (elems, is_early) = elems(r, output, early);
            (Scene::Gles(elems), is_early)
        }
        ScreenRenderer::Pixman(r) => {
            let (elems, is_early) = elems(r, output, early);
            (Scene::Pixman(elems), is_early)
        }
    }
}

/// Say in the log whether the first commit sets a mode, and why: the kernel is asked, and the
/// reason read from what the card shows now. The commit itself lets the kernel set one only where
/// it has to.
fn say_mode(drm: &DrmDevice, found: &Found) {
    let ours = mode_name(&found.mode);
    if !drm.is_atomic() {
        return tracing::info!("the first commit sets the mode {ours}: the card has no way to be asked whether it needs to");
    }
    match crate::light::is_lit(drm.device_fd(), found.connector, found.crtc, &found.mode) {
        Ok(()) => tracing::info!("the first commit sets no mode: the screen is lit in ours, {ours}"),
        Err(e) => {
            let encoder = drm.get_connector(found.connector, false).ok().and_then(|c| c.current_encoder());
            let from = encoder.and_then(|e| drm.get_encoder(e).ok()).and_then(|e| e.crtc());
            let was = from.and_then(|c| drm.get_crtc(c).ok()).and_then(|c| c.mode());
            let why = match (from, was) {
                (Some(c), Some(was)) if c != found.crtc => format!("it is lit from another part of the card, in {}", mode_name(&was)),
                (_, Some(was)) if was != found.mode => format!("it is lit in {}", mode_name(&was)),
                (_, Some(_)) => "it is lit in that mode, and the card wants it set all the same".to_string(),
                _ => "it is dark".to_string(),
            };
            tracing::info!("the first commit sets the mode {ours}: {why} (the card's answer: {e})");
        }
    }
}

impl Screen {
    fn is_set_up(&self) -> bool {
        on_output!(self, |_o| ()).is_some()
    }
}

impl Card {
    /// A screen's output with the manager, the first time, while the session
    /// is in front: its buffers, the card's test of them, and a commit that
    /// shows `scene` and returns once it is on the screen. Without a scene
    /// that commit is black.
    fn set_up_managed(&mut self, screen: &mut Screen, renderer: &mut ScreenRenderer, found: &Found, output: &smithay::output::Output, scene: Option<Scene>) -> Result<(), String> {
        match (self, screen, renderer) {
            (Card::Gbm { manager, .. }, Screen::Gbm { output: made }, ScreenRenderer::Gles(r)) => {
                let mut first = DrmOutputRenderElements::default();
                if let Some(Scene::Gles(elems)) = scene {
                    first.add_output(&found.crtc, BG.into(), elems);
                }
                let new = manager
                    .lock()
                    .initialize_output::<_, OutElem<GlesRenderer>>(found.crtc, found.mode, &[found.connector], output, None, r, &first)
                    .map_err(|e| format!("DRM output: {e:?}"))?;
                *made = Some(GbmOut::Managed(new));
            }
            (Card::Dumb { manager, .. }, Screen::Dumb { output: made }, ScreenRenderer::Pixman(r)) => {
                let mut first = DrmOutputRenderElements::default();
                if let Some(Scene::Pixman(elems)) = scene {
                    first.add_output(&found.crtc, BG.into(), elems);
                }
                let new = manager
                    .lock()
                    .initialize_output::<_, OutElem<PixmanRenderer>>(found.crtc, found.mode, &[found.connector], output, None, r, &first)
                    .map_err(|e| format!("DRM output: {e:?}"))?;
                *made = Some(DumbOut::Managed(new));
            }
            _ => return Err("renderer and screen do not match".into()),
        }
        Ok(())
    }

    /// A screen's compositor of our own: the card tests its buffers, and
    /// nothing is committed until its first frame is queued.
    fn set_up_own(&mut self, screen: &mut Screen, found: &Found, output: &smithay::output::Output) -> Result<(), String> {
        let failed = |e: String| format!("DRM output: {e}");
        match (self, screen) {
            (Card::Gbm { manager, gbm, node, formats }, Screen::Gbm { output: made }) => {
                let device = manager.device_mut();
                let surface = device.create_surface(found.crtc, found.mode, &[found.connector]).map_err(|e| failed(e.to_string()))?;
                let cursor = device.cursor_size();
                let allocator = GbmAllocator::new(gbm.clone(), GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT);
                let exporter = GbmFramebufferExporter::new(gbm.clone(), (*node).into());
                let new = DrmCompositor::new(output, surface, None, allocator, exporter, COLOR_FORMATS, formats.iter().copied(), cursor, Some(gbm.clone()))
                    .map_err(|e| failed(format!("{e:?}")))?;
                *made = Some(GbmOut::Own(RefCell::new(Box::new(new))));
            }
            (Card::Dumb { manager, gbm, formats }, Screen::Dumb { output: made }) => {
                let device = manager.device_mut();
                let surface = device.create_surface(found.crtc, found.mode, &[found.connector]).map_err(|e| failed(e.to_string()))?;
                let cursor = device.cursor_size();
                let allocator = DumbAllocator::new(device.device_fd().clone());
                let exporter = device.device_fd().clone();
                let new = DrmCompositor::new(output, surface, None, allocator, exporter, COLOR_FORMATS, formats.iter().copied(), cursor, Some(gbm.clone()))
                    .map_err(|e| failed(format!("{e:?}")))?;
                *made = Some(DumbOut::Own(RefCell::new(Box::new(new))));
            }
            _ => return Err("card and screen do not match".into()),
        }
        Ok(())
    }

    /// A black picture for a new screen of our own, in the format and layout its frames
    /// will have, so that the first of them changes neither; and what `light` is to do
    /// with it.
    fn black(&mut self, screen: &Screen, renderer: &mut ScreenRenderer, found: &Found) -> Result<(crate::light::Light, Box<dyn std::any::Any>), String> {
        let failed = |e: String| format!("a first picture: {e}");
        let (w, h) = found.mode.size();
        let (w, h) = (u32::from(w), u32::from(h));
        let (format, modifiers, plane) = on_output!(screen, |o| o.with_compositor(|c| (c.format(), c.modifiers().to_vec(), c.plane())))
            .ok_or_else(|| failed("no output".into()))?;
        // Zeroing 4K by the processor is several milliseconds: the renderer is asked to.
        let mut drawn = None;
        let (picture, kept): (_, Box<dyn std::any::Any>) = match self {
            Card::Gbm { manager, gbm, node, .. } => {
                let buffer = GbmAllocator::new(gbm.clone(), GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT)
                    .create_buffer(w, h, format, &modifiers)
                    .map_err(|e| failed(e.to_string()))?;
                let ScreenRenderer::Gles(r) = renderer else { return Err(failed("no renderer for it".into())) };
                let mut dmabuf = buffer.export().map_err(|e| failed(e.to_string()))?;
                let size: Size<i32, Physical> = (i32::from(found.mode.size().0), i32::from(found.mode.size().1)).into();
                let mut target = r.bind(&mut dmabuf).map_err(|e| failed(e.to_string()))?;
                let mut frame = r.render(&mut target, size, Transform::Normal).map_err(|e| failed(e.to_string()))?;
                frame.clear(Color32F::BLACK, &[Rectangle::from_size(size)]).map_err(|e| failed(e.to_string()))?;
                drawn = Some(frame.finish().map_err(|e| failed(e.to_string()))?);
                let exporter = GbmFramebufferExporter::new(gbm.clone(), (*node).into());
                let fb = exporter
                    .add_framebuffer(manager.device().device_fd(), ExportBuffer::Allocator(&buffer), true)
                    .map_err(|e| failed(e.to_string()))?
                    .ok_or_else(|| failed("no framebuffer".into()))?;
                (*fb.as_ref(), Box::new((fb, buffer)))
            }
            Card::Dumb { manager, .. } => {
                let fd = manager.device().device_fd();
                // (The kernel gives it zeroed.)
                let buffer = DumbAllocator::new(fd.clone()).create_buffer(w, h, format, &modifiers).map_err(|e| failed(e.to_string()))?;
                let fb = ExportFramebuffer::add_framebuffer(fd, fd, ExportBuffer::Allocator(&buffer), true)
                    .map_err(|e| failed(e.to_string()))?
                    .ok_or_else(|| failed("no framebuffer".into()))?;
                (*fb.as_ref(), Box::new((fb, buffer)))
            }
        };
        let light = crate::light::Light { connector: found.connector, crtc: found.crtc, plane, mode: found.mode, picture, drawn };
        Ok((light, kept))
    }

    /// An output that is not set up yet, of this card's kind.
    fn no_screen(&self) -> Screen {
        match self {
            Card::Gbm { .. } => Screen::Gbm { output: None },
            Card::Dumb { .. } => Screen::Dumb { output: None },
        }
    }
}

/// A connector with a monitor, as the card says.
pub struct Monitor {
    found: Found,
    pub connector_name: String,
    /// The panel's pixels, physical size (from the EDID, through the
    /// kernel) and kind, for the default scale (scale.rs).
    pub panel: crate::scale::Panel,
    /// Which screen it is, by what it says of itself (its EDID).
    pub screen: crate::places::Screen,
}

/// What becomes of a screen that cannot be set up as the session comes to the front.
#[derive(Debug, PartialEq)]
enum Unmade {
    /// The one screen there is: tried again, and at last the end of us.
    Fails,
    Dark,
    MainDark,
}

fn unmade(is_main: bool, own: bool) -> Unmade {
    match (is_main, own) {
        (false, _) => Unmade::Dark,
        (true, false) => Unmade::Fails,
        (true, true) => Unmade::MainDark,
    }
}

/// Whether the screens are made to match the connectors now: only with screens of
/// our own; not behind another session, when the card is not ours (they are read
/// at the return); and not before the main screen's first frame (`is_waiting`),
/// which waits for no other screen.
fn follows_screens(own: bool, active: bool, is_waiting: bool) -> bool {
    own && active && !is_waiting
}

/// What the monitor on a connector says of itself, and the connector.
fn said_by(drm: &DrmDevice, info: &connector::Info) -> crate::places::Screen {
    let said = crate::display_props::edid_of(drm, info.handle()).map(|b| crate::display_props::screen(&b)).unwrap_or_default();
    crate::places::Screen { connector: format!("{}-{}", info.interface().as_str(), info.interface_id()), ..said }
}

impl Monitor {
    fn of(drm: &DrmDevice, info: &connector::Info, crtc: crtc::Handle) -> Monitor {
        let mode = info.modes().iter().find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED)).copied().unwrap_or(info.modes()[0]);
        let connector_name = format!("{}-{}", info.interface().as_str(), info.interface_id());
        // A laptop's own panel: eDP, LVDS or DSI (D208's two densities).
        let internal = is_built_in(info.interface());
        let (w, h) = mode.size();
        let panel = crate::scale::Panel { px: (w as i32, h as i32), mm: info.size(), internal };
        let screen = said_by(drm, info);
        tracing::info!(connector = %connector_name, mm = ?info.size(), internal, "the panel");
        Monitor { found: Found { connector: info.handle(), crtc, mode }, connector_name, panel, screen }
    }

    pub fn mode(&self) -> Mode {
        Mode::from(self.found.mode)
    }
}

fn is_built_in(interface: connector::Interface) -> bool {
    matches!(interface, connector::Interface::EmbeddedDisplayPort | connector::Interface::LVDS | connector::Interface::DSI)
}

// One value for the life of the process: boxing a variant buys nothing.
#[allow(clippy::large_enum_variant)]
pub enum ScreenRenderer {
    Gles(GlesRenderer),
    Pixman(PixmanRenderer),
}

/// What the backend keeps for one screen.
pub struct Head {
    /// Which of the compositor's screens it is: what the card's events for it are passed on as.
    pub id: ScreenId,
    pub screen: Screen,
    pub connector_name: String,
    pub mode_size: Size<i32, Physical>,
    /// What the output is set up on.
    found: Found,
    /// Which monitor it is, by what it says of itself.
    said: crate::places::Screen,
    /// The frame in flight, and the session's return.
    flip: Flip,
    /// The timer that gives up on the frame in flight's completion: armed
    /// when the frame is queued, removed at its completion and at a pause.
    flip_watchdog: Option<RegistrationToken>,
    /// The shrink way's picture (render.rs).
    pub shrink: ShrinkCache,
    /// A compositor of our own that has queued no frame yet: its first is
    /// composed with no plane but the primary, so that the format of that one
    /// is one the card takes without the others' help.
    is_unshown: bool,
    /// The black picture it was lit with, on it until our first has taken its place.
    black: Option<Box<dyn std::any::Any>>,
}

impl Head {
    fn new(id: ScreenId, screen: Screen, monitor: &Monitor) -> Head {
        let (w, h) = monitor.found.mode.size();
        Head {
            id,
            screen,
            connector_name: monitor.connector_name.clone(),
            mode_size: Size::from((w as i32, h as i32)),
            found: monitor.found,
            said: monitor.screen.clone(),
            flip: Flip::default(),
            flip_watchdog: None,
            shrink: ShrinkCache::default(),
            is_unshown: true,
            black: None,
        }
    }
}

/// What the thread is at.
struct Work {
    /// A notice has come since it began: the monitors are asked again after it.
    is_old: bool,
    /// Neither this nor `off`: asking the monitors.
    lighting: Option<Box<Lighting>>,
    /// The screen that went, being switched off.
    off: Option<Box<Going>>,
    /// A page flip refused meanwhile has been told.
    has_said_busy: bool,
    /// Never joined: only asked whether it has ended.
    thread: std::thread::JoinHandle<()>,
    /// The timer that gives it up.
    give_up: Option<RegistrationToken>,
}

/// A new screen the card would not take, being tried with less. Step 1: the
/// screens' planes given up; from 2 on: the next smaller mode of the new one.
struct Retry {
    connector: connector::Handle,
    step: usize,
    /// Why the card would not take it, for the one line if nothing helps.
    why: String,
    /// The screens have yet to show a frame with no plane but their first.
    is_waiting: bool,
}

/// The modes smaller than `preferred`, the largest first, one of each size; `of` says a mode's
/// size and rate.
fn smaller_modes<M: Copy>(modes: &[M], preferred: (u16, u16), of: fn(&M) -> ((u16, u16), u32)) -> Vec<M> {
    let area = |(w, h): (u16, u16)| u32::from(w) * u32::from(h);
    let mut smaller: Vec<M> = modes.iter().copied().filter(|m| area(of(m).0) < area(preferred)).collect();
    smaller.sort_by_key(|m| std::cmp::Reverse((area(of(m).0), of(m))));
    smaller.dedup_by_key(|m| of(m).0);
    smaller
}

/// A screen made, waiting to be lit and then taken up.
struct Lighting {
    monitor: Monitor,
    screen: Screen,
    output: smithay::output::Output,
    id: ScreenId,
    /// The dark screen's own monitor is back: its output is lit again.
    is_same: bool,
    /// What it is lit with, kept until a picture of ours has taken its place.
    black: Box<dyn std::any::Any>,
    /// The session went behind meanwhile: the card was not ours to light, and
    /// the return begins anew.
    is_over: bool,
    /// For the checks: how many of the other screens' page flips are still to
    /// be refused as busy, which a virtual card never does.
    planted_busy: u32,
}

/// A screen that is no more, kept until the thread has switched it off: letting go of the
/// surface or of the black picture while it is lit would switch it off here, and wait a
/// refresh for it. (In this order, so that the surface goes first.)
struct Going {
    connector: connector::Handle,
    crtc: crtc::Handle,
    _screen: Screen,
    _black: Option<Box<dyn std::any::Any>>,
}

/// What becomes of a screen the thread was to light.
#[derive(Debug, PartialEq)]
enum Lit {
    TakeUp,
    Drop,
    StaysDark(String),
}

fn verdict(is_over: bool, lit: Result<(), String>) -> Lit {
    match lit {
        _ if is_over => Lit::Drop,
        Ok(()) => Lit::TakeUp,
        Err(e) => Lit::StaysDark(e),
    }
}

pub struct Udev {
    pub session: LibSeatSession,
    card: Card,
    /// Each screen's own, in the order of the compositor's screens: the main
    /// screen's first. Never empty: that of the last screen stays, with no
    /// output, when its monitor goes.
    pub heads: Vec<Head>,
    /// The monitors there at the start beside the main one are not screens
    /// yet: they are read after its first frame, so that it waits for none.
    is_waiting: bool,
    /// CRTCs whose screen went with a frame in flight: the word of its
    /// completion names the CRTC alone, and would be taken for a new
    /// screen's, so none is given one until it has come or been given up.
    /// With each, the timer that gives it up.
    late: Vec<(crtc::Handle, RegistrationToken)>,
    /// Screens that went and are still lit.
    going: Vec<Going>,
    /// The thread at work, if any. While there is one, no connector or property
    /// is read here: the kernel would have us wait for it.
    worker: Option<Work>,
    /// Where it says how it ended.
    done: Sender<Result<(), String>>,
    /// Connectors whose screen could not be set up or lit: left dark until a
    /// notice.
    dark: Vec<connector::Handle>,
    retry: Option<Retry>,
    /// For the checks, what a virtual card never does: how many times the card
    /// is still to refuse a new screen, and whether the next thread is to die.
    planted_refusals: u32,
    planted_panic: bool,
    /// `SCREENS` is `all`: every screen has a compositor of its own.
    own: bool,
    pub renderer: ScreenRenderer,
    /// The seat's input devices, as the input library has them (seat_input.rs).
    pub seat_input: SeatInput,
    /// The keyboards that are open, for their lights (Caps Lock, Num Lock).
    pub keyboards: Vec<smithay::reexports::input::Device>,
    /// Shift was held on one of the input devices as it was opened (devices.rs).
    pub is_shift_down: Rc<Cell<bool>>,
    /// The devices taken from the session (devices.rs).
    pub devices: crate::devices::Shared,
    /// The DRM render node of a hardware GPU; none on a software path.
    pub render_node: Option<DrmNode>,
    pub renderer_desc: String,
    pub device_path: String,
    /// The input devices are open.
    input: bool,
    /// For the check: how many times more a return's opening of them fails.
    planted_input_refusals: u32,
    /// Failed attempts to take the screen and input back after a pause, and
    /// the timer of the next one.
    resume_tries: u32,
    resume_timer: Option<RegistrationToken>,
    /// The session is active: we hold the screen.
    pub active: bool,
    shown: Shown,
}

impl Udev {
    /// Whether a frame of ours can come on a screen: we are in front, and one is lit.
    pub fn is_lit(&self) -> bool {
        self.active && self.heads.iter().any(|h| h.screen.is_set_up())
    }

    /// Whether the service manager was to be told that a frame is on the screen.
    pub fn has_shown(&self) -> bool {
        self.shown.said > 0
    }

    /// The main screen's head.
    pub fn main_head(&self) -> &Head {
        &self.heads[0]
    }

    pub fn head(&self, screen: ScreenId) -> Option<&Head> {
        self.heads.iter().find(|h| h.id == screen)
    }

    /// Every screen dark, or lit again. Lit: each is told that its CRTC is not as it was, so
    /// that its next picture, drawn whole (the caller asks), makes it active in the same commit,
    /// and no picture from before the dark is shown. (Behind another session the card is not
    /// ours.)
    pub fn set_screens_on(&mut self, on: bool) {
        if !self.active {
            return;
        }
        let t = Instant::now();
        if on {
            for head in &self.heads {
                if let Some(Err(e)) = on_output!(&head.screen, |o| o.with_compositor(|c| c.reset_state())) {
                    tracing::warn!(connector = %head.connector_name, "the screen is not lit: {e}");
                }
            }
        } else {
            let card = on_manager!(&self.card, |m| m.device().device_fd().clone());
            let crtcs: Vec<_> = self.heads.iter().filter(|h| h.screen.is_set_up()).map(|h| h.found.crtc).collect();
            if let Err(e) = crate::light::inactive(&card, &crtcs) {
                tracing::warn!("the screens are not dark: {e}");
            }
        }
        tracing::debug!(ms = t.elapsed().as_millis() as u64, on, "the screens' CRTCs");
    }

    pub fn head_mut(&mut self, screen: ScreenId) -> Option<&mut Head> {
        self.heads.iter_mut().find(|h| h.id == screen)
    }

    /// A thread does `work` and ends; `done` says how. Never waited for, and
    /// nothing is shared with it but the card's file. False: there is none.
    fn work(
        &mut self,
        handle: &LoopHandle<'static, Comp>,
        lighting: Option<Box<Lighting>>,
        work: impl FnOnce(DrmDeviceFd) -> Result<(), String> + Send + 'static,
    ) -> bool {
        let card = on_manager!(&self.card, |m| m.device().device_fd().clone());
        let done = self.done.clone();
        // For the checks: a slow monitor, which a virtual card does not have.
        let delay = test_hooks::parsed(Hook::ScreensDelayMs);
        let is_to_die = std::mem::take(&mut self.planted_panic);
        let thread = std::thread::Builder::new().name("screens".into()).spawn(move || {
            assert!(!is_to_die, "planted by the check");
            let result = work(card);
            // (After it, so that what comes meanwhile is news to what was asked.)
            if let Some(ms) = delay {
                std::thread::sleep(Duration::from_millis(ms));
            }
            // (No one listens once the compositor ends.)
            let _ = done.send(result);
        });
        match thread {
            Ok(thread) => {
                let timer = Timer::from_duration(WORK_TIMEOUT);
                let give_up = handle
                    .insert_source(timer, |_, _, state| {
                        state.work_overdue();
                        TimeoutAction::Drop
                    })
                    .ok();
                self.worker = Some(Work { is_old: false, lighting, off: None, has_said_busy: false, thread, give_up });
            }
            Err(e) => tracing::warn!("no thread for the screens: {e}"),
        }
        self.worker.is_some()
    }

    /// The thread asks every connector's monitor. What it is told stays in the
    /// kernel, to be read at once from then on.
    fn ask_screens(&mut self, handle: &LoopHandle<'static, Comp>) -> bool {
        // News: what was refused or left dark is tried anew.
        self.dark.clear();
        self.retry = None;
        self.work(handle, None, |card| {
            let res = card.resource_handles().map_err(|e| format!("the screens cannot be read: {e}"))?;
            for &connector in res.connectors() {
                if let Err(e) = card.get_connector(connector, true) {
                    tracing::warn!("a monitor cannot be asked: {e}");
                }
            }
            Ok(())
        })
    }

    /// The thread switches off one of the screens that went. False: none is left to it.
    fn switch_off(&mut self, handle: &LoopHandle<'static, Comp>) -> bool {
        let Some(going) = self.going.pop() else { return false };
        let (connector, crtc) = (going.connector, going.crtc);
        // (With no thread, `going` ends here and its surface switches it off.)
        if !self.work(handle, None, move |card| crate::light::dark(&card, connector, crtc)) {
            return false;
        }
        if let Some(work) = &mut self.worker {
            work.off = Some(Box::new(going));
        }
        true
    }

    /// The CRTCs that a screen other than `screen` cannot have.
    fn taken_crtcs(&self, screen: Option<ScreenId>) -> Vec<crtc::Handle> {
        let driven = self.heads.iter().filter(|h| Some(h.id) != screen && h.screen.is_set_up()).map(|h| h.found.crtc);
        let going = self.going.iter().map(|g| g.crtc);
        driven.chain(self.late.iter().map(|(c, _)| *c)).chain(going).collect()
    }

    /// The layouts the screen's buffers may have, for the format they are made in: taken by the
    /// renderer and the primary plane both, or by one of the two alone; and the planes there
    /// are (cost.rs).
    pub fn formats(&self) -> serde_json::Value {
        self.formats_of(self.main_head())
    }

    fn formats_of(&self, head: &Head) -> serde_json::Value {
        let ScreenRenderer::Gles(r) = &self.renderer else { return serde_json::Value::Null };
        let renderer = r.egl_context().dmabuf_render_formats();
        on_output!(&head.screen, |o| o.with_compositor(|c| {
            let code = c.format();
            let of = |set: &FormatSet| set.iter().filter(|f| f.code == code).map(|f| format!("{:#x}", u64::from(f.modifier))).collect::<std::collections::BTreeSet<_>>();
            let (ours, plane) = (of(renderer), of(&c.surface().plane_info().formats));
            let planes = c.surface().planes();
            let both: Vec<_> = ours.intersection(&plane).collect();
            // 0 is the plain (linear) layout; the other says none was named.
            let plain = both.iter().all(|m| *m == "0x0" || *m == "0xffffffffffffff");
            serde_json::json!({
                "format": format!("{code:?}"),
                "plain_only": plain,
                "both": both,
                "renderer_only": ours.difference(&plane).collect::<Vec<_>>(),
                "plane_only": plane.difference(&ours).collect::<Vec<_>>(),
                "offered": c.modifiers().iter().map(|m| format!("{:#x}", u64::from(*m))).collect::<Vec<_>>(),
                "overlay_planes": planes.overlay.len(),
                "cursor_planes": planes.cursor.len(),
            })
        }))
        .unwrap_or_default()
    }

    /// Said once the screen is set up, when its buffers can only be in the plain layout: every
    /// pixel then costs the memory the most it can, and nothing else shows it.
    fn say_plain_layout(&self, head: &Head) {
        let v = self.formats_of(head);
        if self.render_node.is_some() && v["plain_only"] == true {
            tracing::warn!("the screen's buffers are in the plain layout: the renderer and the screen share no other ({v})");
        }
    }

    /// What an app's picture may be to be shown on the screen's own plane and still be
    /// composed when it is not (scanout.rs).
    pub fn scanout_formats(&self, renderer: &FormatSet) -> Option<FormatSet> {
        on_output!(&self.main_head().screen, |o| o.with_compositor(|c| c.surface().plane_info().formats.intersection(renderer).copied().collect()))
    }

    /// Every connector's display properties, with the CRTC and plane we
    /// drive named (display_props.rs). Queries only.
    pub fn display_properties(&self) -> serde_json::Value {
        // The kernel would have us wait for what the screens' thread is at, a
        // monitor that is slow to answer included (and one given up stays so).
        if self.worker.is_some() {
            let why = "the screens are being read or set: ask again";
            return serde_json::json!({"connectors": [], "why": why, "active": self.active});
        }
        let ours = on_output!(&self.main_head().screen, |o| o.with_compositor(|c| (c.crtc(), c.plane())));
        let mut v = on_manager!(&self.card, |m| crate::display_props::report(m.device(), ours));
        v["active"] = serde_json::json!(self.active);
        v
    }

    /// The card takes our commits now. The login service says that a session
    /// is in front just before it gives the card back, and what is asked of
    /// the card in between is refused. Only the one who may set the screen
    /// may authenticate a token: with our own, that changes nothing.
    #[allow(deprecated)] // (Meant for those who use it in place of a render node.)
    fn has_card(&self) -> bool {
        use smithay::reexports::drm::Device;
        let asked = on_manager!(&self.card, |m| m.device().generate_auth_token().and_then(|t| m.device().authenticate_auth_token(t)));
        !matches!(asked, Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied)
    }

    /// Open the input devices (again). Not before the session is in front: a
    /// device opened behind another session is dead, and the library would
    /// keep it.
    fn take_input(&mut self, handle: &LoopHandle<'static, Comp>) -> bool {
        if self.planted_input_refusals > 0 {
            self.planted_input_refusals -= 1;
            return false;
        }
        self.seat_input.start(handle).is_ok()
    }
}

/// How long a queued frame's page flip may take before it is given up.
const FLIP_TIMEOUT: Duration = Duration::from_secs(1);

/// How often the output's first setup is tried once the session is in front
/// (at 0, 0.2, 0.6 and 1.4 s): then the compositor ends, in words.
const SET_UP_TRIES: u32 = 4;

/// How long the card may take to be ours once the session is said to be in
/// front, and how often it is asked. After it the return counts as failed.
const CARD_WAIT: Duration = Duration::from_millis(200);
const CARD_ASKED: Duration = Duration::from_millis(1);

/// The session's return to the front, for the one line that says when its
/// first frame was on the screen and where the time before it went.
struct Back {
    at: Instant,
    /// The card is ours again.
    taken: Option<Instant>,
    /// The output was set up in this return, for the first time.
    set_up: bool,
    /// The first frame was queued (none again if it was lost), and shown.
    queued: Option<Instant>,
    shown: Option<Instant>,
    /// The input devices were opened from here to here, and whether they were.
    input: Option<(Instant, Instant, bool)>,
    /// A pass found nothing to draw (its line written).
    empty: bool,
}

/// The word that a frame of ours is on the screen, `STATUS=shown N` to the service manager:
/// the account service takes a sign-in back if it reads no new N soon after bringing us
/// forward (T1276). N is one higher each time, and the count is the program's, not a screen's:
/// the first screen that shows a frame speaks for a return. One is owed from the start and
/// from each return. None is said while the session is behind: the pause drops the frames in
/// flight (`Flip::paused`), and only a frame in flight counts.
struct Shown {
    said: u64,
    is_owed: bool,
    /// The early start's picture still stands (early.rs): a frame with it is not the one meant.
    is_early: bool,
}

impl Default for Shown {
    fn default() -> Self {
        Shown { said: 0, is_owed: true, is_early: false }
    }
}

impl Shown {
    /// The session is in front again.
    fn returned(&mut self) {
        self.is_owed = true;
    }

    /// A frame is on the screen: the N to say now, if one is owed.
    fn frame(&mut self) -> Option<u64> {
        if self.is_early || !std::mem::take(&mut self.is_owed) {
            return None;
        }
        self.said += 1;
        Some(self.said)
    }
}

/// What we keep of the frame in flight across frames and across a pause
/// (T443), apart from the screen so that it is checked without one. Smithay
/// keeps its own pending frame: each change here goes with the same call
/// there (`queue_frame`, `frame_submitted`).
#[derive(Default)]
struct Flip {
    /// A frame is queued and its page flip has not completed.
    pending: bool,
    /// When it was queued.
    queued_at: Option<Instant>,
    /// Until the first frame after the session's return is on the screen and
    /// its line is written.
    back: Option<Back>,
}

impl Flip {
    /// A frame was queued for a page flip now.
    fn queued(&mut self, now: Instant) {
        self.pending = true;
        self.queued_at = Some(now);
        if let Some(b) = &mut self.back {
            b.queued.get_or_insert(now);
        }
    }

    /// The page flip completed, and the frame was on the screen at `shown`. The N to say,
    /// if this was a frame in flight and one is owed.
    fn completed(&mut self, shown: Instant, word: &mut Shown) -> Option<u64> {
        let was = std::mem::replace(&mut self.pending, false);
        self.queued_at = None;
        if let Some(b) = self.back.as_mut().filter(|b| b.queued.is_some()) {
            b.shown.get_or_insert(shown);
        }
        was.then(|| word.frame()).flatten()
    }

    /// A pass found nothing to draw. The line to write, once, if no frame
    /// has been queued since the session's return.
    fn empty_pass(&mut self) -> Option<String> {
        let b = self.back.as_mut().filter(|b| b.queued.is_none() && !b.empty)?;
        b.empty = true;
        Some("a pass after the session's return found nothing to draw".to_string())
    }

    /// The frame in flight will not complete. False if there was none.
    fn lost(&mut self) -> bool {
        let was = self.pending;
        self.pending = false;
        self.queued_at = None;
        // The next frame queued is the first after the return again.
        if let Some(b) = self.back.as_mut().filter(|b| b.shown.is_none()) {
            b.queued = None;
        }
        was
    }

    /// The session is paused: a frame in flight is dropped with it, not
    /// waited for after (its completion may never come once the console
    /// has the screen). True if there was one.
    fn paused(&mut self) -> bool {
        let was = self.pending;
        *self = Flip::default();
        was
    }

    /// The session is in front again since now.
    fn returned(&mut self, at: Instant) {
        *self = Flip { back: Some(Back { at, taken: None, set_up: false, queued: None, shown: None, input: None, empty: false }), ..Flip::default() };
    }

    /// How long ago the session came back; for ever, with no return open.
    fn since_return(&self) -> Duration {
        self.back.as_ref().map_or(Duration::MAX, |b| b.at.elapsed())
    }

    /// The card is ours again.
    fn taken(&mut self, now: Instant) {
        if let Some(b) = &mut self.back {
            b.taken.get_or_insert(now);
        }
    }

    /// The output was set up, its first commit on the screen now. The N to say, if one is
    /// owed.
    fn set_up(&mut self, now: Instant, word: &mut Shown) -> Option<u64> {
        if let Some(b) = &mut self.back {
            b.set_up = true;
            b.queued = Some(now);
            b.shown = Some(now);
        }
        word.frame()
    }

    /// The input devices were opened, or could not be: the first try counts.
    fn input(&mut self, from: Instant, to: Instant, ok: bool) {
        if let Some(b) = &mut self.back {
            b.input.get_or_insert((from, to, ok));
        }
    }

    /// The return's line, once: when its first frame has been shown and the
    /// input devices have been asked for.
    fn line(&mut self) -> Option<String> {
        let b = self.back.as_ref()?;
        let (shown, (from, to, ok)) = (b.shown?, b.input?);
        let at = |t: Instant| ms(t, b.at);
        let drawn = match (b.set_up, b.queued) {
            (true, _) => "the output set up with it for the first time".to_string(),
            (false, q) => format!("the frame queued at {}", at(q.unwrap_or(shown))),
        };
        let line = format!(
            "the first frame after the session's return is on the screen, {} ms after it (the card taken at {}, {drawn}; the input devices opened from {} to {}{})",
            at(shown),
            at(b.taken.unwrap_or(shown)),
            at(from),
            at(to),
            if ok { "" } else { ", which FAILED" }
        );
        self.back = None;
        Some(line)
    }

    /// How long the watchdog of the frame in flight waits from now.
    fn watchdog_wait(&self, now: Instant) -> Duration {
        FLIP_TIMEOUT.saturating_sub(self.queued_at.map_or(Duration::ZERO, |t| now.saturating_duration_since(t)))
    }
}

/// A mode as `WxH@Hz`, for the log.
fn mode_name(m: &smithay::reexports::drm::control::Mode) -> String {
    let (w, h) = m.size();
    format!("{w}x{h}@{}", m.vrefresh())
}

fn ms(now: Instant, then: Instant) -> u128 {
    now.saturating_duration_since(then).as_millis()
}

/// Arm the watchdog of a screen's frame in flight, if it is not armed.
fn arm_flip_watchdog(u: &mut Udev, screen: ScreenId, handle: &LoopHandle<'static, Comp>) {
    let Some(head) = u.head_mut(screen) else { return };
    if head.flip_watchdog.is_some() || !head.flip.pending {
        return;
    }
    head.flip_watchdog = handle
        .insert_source(Timer::from_duration(head.flip.watchdog_wait(Instant::now())), move |_, _, state| {
            if let Backend::Udev(u) = &mut state.backend
                && let Some(head) = u.head_mut(screen)
            {
                head.flip_watchdog = None;
            }
            state.flip_lost(screen, "no page flip completion in 1 s");
            TimeoutAction::Drop
        })
        .ok();
    if head.flip_watchdog.is_none() {
        tracing::warn!("cannot arm the page flip watchdog: tried again at the next frame asked for");
    }
}

/// Whether a word from udev is that the card we draw on is gone. By its
/// device number: the card that comes in its place can have its path.
fn takes_away(event: &UdevEvent, card: libc::dev_t) -> bool {
    matches!(event, UdevEvent::Removed { device_id } if *device_id == card)
}

/// What `open` finds before the compositor's state exists.
pub struct UdevOpen {
    session: LibSeatSession,
    session_notifier: smithay::backend::session::libseat::LibSeatSessionNotifier,
    drm: DrmDevice,
    drm_notifier: smithay::backend::drm::DrmDeviceNotifier,
    gbm: GbmDevice<DrmDeviceFd>,
    renderer: ScreenRenderer,
    render_node: Option<DrmNode>,
    renderer_desc: String,
    device_path: String,
    /// The main screen's monitor.
    pub main: Monitor,
    own: bool,
}

/// GL_RENDERER of a GLES renderer ("llvmpipe (LLVM ...)", a GPU's name).
pub fn gl_name(renderer: &mut GlesRenderer) -> String {
    use smithay::backend::renderer::gles::ffi;
    renderer.with_context(|gl| unsafe {
        let p = gl.GetString(ffi::RENDERER);
        if p.is_null() { "unknown".to_string() } else { std::ffi::CStr::from_ptr(p as *const _).to_string_lossy().into_owned() }
    })
    .unwrap_or_default()
}

/// The first card with a connected connector, read from sysfs.
fn card_with_screen(cards: &[PathBuf]) -> Option<PathBuf> {
    cards
        .iter()
        .find(|card| {
            let Some(name) = card.file_name().and_then(|n| n.to_str()) else { return false };
            std::fs::read_dir("/sys/class/drm").into_iter().flatten().flatten().any(|e| {
                let f = e.file_name();
                let f = f.to_string_lossy();
                f.starts_with(&format!("{name}-"))
                    && std::fs::read_to_string(e.path().join("status")).is_ok_and(|s| s.trim() == "connected")
            })
        })
        .cloned()
}

/// How long a start waits for a card where the seat has none. A driver takes
/// its time from taking the firmware's card away to bringing its own, and
/// three starts that end at once leave the unit failed.
const CARD_COMES: Duration = Duration::from_secs(10);

/// The seat's cards, waited for where there is none (none still when the
/// time is up). None: we were ordered to end while we waited.
fn wait_for_cards(seat: &str) -> Result<Option<Vec<PathBuf>>, String> {
    let look = || all_gpus(seat).unwrap_or_default();
    let cards = look();
    if !cards.is_empty() {
        return Ok(Some(cards));
    }
    // A loop of its own, the compositor's not running yet: udev's word, and
    // the signals, which are blocked and would wait unread otherwise.
    let mut wait: EventLoop<'static, bool> = EventLoop::try_new().map_err(|e| e.to_string())?;
    crate::session::on_signals(&wait.handle(), true, |ordered, sig| *ordered |= sig != libc::SIGHUP).map_err(|e| format!("signals: {e}"))?;
    let watch = UdevBackend::new(seat).map_err(|e| format!("udev: {e}"))?;
    wait.handle().insert_source(watch, |_, _, _| {}).map_err(|e| format!("udev events: {e}"))?;
    tracing::info!("no graphics card yet: waiting {CARD_COMES:?} at most for one");
    let until = Instant::now() + CARD_COMES;
    let mut ordered = false;
    loop {
        // Looked at with the watch there, so that none comes unseen.
        let cards = look();
        let left = until.saturating_duration_since(Instant::now());
        if ordered {
            return Ok(None);
        }
        if !cards.is_empty() || left.is_zero() {
            return Ok(Some(cards));
        }
        wait.dispatch(left, &mut ordered).map_err(|e| format!("waiting for a card: {e}"))?;
    }
}

/// Take the seat from logind, open the screen's card and pick its first
/// connected connector at its preferred mode; when `SCREENS` is `all`, the
/// built-in panel's if there is one. None: we were ordered to end
/// while we waited for a card.
pub fn open(choice: RendererChoice, device: Option<&Path>) -> Result<Option<UdevOpen>, crate::Failure> {
    let (mut session, session_notifier) = LibSeatSession::new().map_err(|e| crate::Failure {
        code: crate::EXIT_NO_SEAT,
        msg: format!("cannot take the seat from logind through libseat: {e}"),
    })?;
    let seat = session.seat();
    let path = match device {
        Some(p) => p.to_path_buf(),
        None => {
            let Some(cards) = wait_for_cards(&seat)? else { return Ok(None) };
            card_with_screen(&cards)
                .or_else(|| primary_gpu(&seat).ok().flatten())
                .or_else(|| cards.first().cloned())
                .ok_or("no DRM card found by udev")?
        }
    };
    tracing::info!(?path, seat, "taking the screen's card through the seat");
    let fd = session
        .open(&path, OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK)
        .map_err(|e| format!("open {}: {e}", path.display()))?;
    let fd = DrmDeviceFd::new(DeviceFd::from(fd));
    // false: do not reset the connectors and CRTCs (that blanks the screen);
    // start from the state the kernel has.
    let (mut drm, drm_notifier) = DrmDevice::new(fd.clone(), false).map_err(|e| format!("DRM device: {e}"))?;
    let behind = !session.is_active();
    if behind {
        // Not ours to set, nor to set back if we leave before it is.
        drm.pause();
    }
    let gbm = GbmDevice::new(fd).map_err(|e| format!("GBM device: {e}"))?;

    // The EGL display and whether its device is a software one, without a
    // context: a context on llvmpipe costs about 70 MB that stays after it
    // is dropped (measured in T236), so the choice is made before one exists.
    let probe = || -> Result<(EGLDisplay, EGLDevice, bool), String> {
        let display = unsafe { EGLDisplay::new(gbm.clone()) }.map_err(|e| format!("EGL display on GBM: {e}"))?;
        let device = EGLDevice::device_for_display(&display).map_err(|e| format!("EGL device: {e}"))?;
        let software = device.is_software();
        Ok((display, device, software))
    };
    let gles = |(display, device, software): (EGLDisplay, EGLDevice, bool)| -> Result<(GlesRenderer, Option<DrmNode>, String), String> {
        let context = EGLContext::new(&display).map_err(|e| format!("EGL context: {e}"))?;
        let mut renderer = crate::backend::gles_renderer(context).map_err(|e| format!("GLES renderer: {e}"))?;
        let name = gl_name(&mut renderer);
        // A software EGL device (llvmpipe) is allowed on purpose: a VM has
        // no other. It has no render node, so dmabuf is not offered.
        #[cfg(feature = "scanout-check")]
        let stand_in = software && crate::scanout_check::is_set(Hook::ScanoutCardNode);
        #[cfg(not(feature = "scanout-check"))]
        let stand_in = false;
        // The check's build alone: the card's own node where a software device has none.
        let node = if stand_in {
            DrmNode::from_path(&path).ok()
        } else if software {
            None
        } else {
            device
                .try_get_render_node()
                .ok()
                .flatten()
                .or_else(|| DrmNode::from_path(&path).ok().and_then(|n| n.node_with_type(NodeType::Render)?.ok()))
        };
        let kind = if software { "software EGL device" } else { "GPU" };
        Ok((renderer, node, format!("OpenGL ES on {name} ({kind})")))
    };
    let (renderer, render_node, renderer_desc) = match choice {
        RendererChoice::Pixman => (ScreenRenderer::Pixman(pixman()?), None, "pixman".to_string()),
        RendererChoice::Gles => {
            let (r, n, d) = gles(probe()?)?;
            (ScreenRenderer::Gles(r), n, d)
        }
        RendererChoice::Auto => match probe().and_then(|p| {
            // A software EGL device: our own choice between llvmpipe and
            // pixman (SOFTWARE_DEFAULT says which, and why).
            if p.2 && SOFTWARE_DEFAULT == RendererChoice::Pixman { Ok(None) } else { gles(p).map(Some) }
        }) {
            Ok(None) => {
                tracing::info!("the EGL device is a software one: drawing with pixman");
                (ScreenRenderer::Pixman(pixman()?), None, "pixman (software EGL device found)".to_string())
            }
            Ok(Some((r, n, d))) => (ScreenRenderer::Gles(r), n, d),
            Err(e) => {
                tracing::warn!("OpenGL ES unavailable ({e}); drawing with pixman");
                (ScreenRenderer::Pixman(pixman()?), None, "pixman".to_string())
            }
        },
    };

    let own = std::env::var(SCREENS).is_ok_and(|v| v == "all");
    let res = drm.resource_handles().map_err(|e| format!("DRM resources: {e}"))?;
    let mut connected: Vec<connector::Info> = Vec::new();
    for &conn in res.connectors() {
        let Ok(info) = drm.get_connector(conn, false) else { continue };
        if info.state() == connector::State::Connected && !info.modes().is_empty() {
            connected.push(info);
        }
    }
    if own {
        // The built-in panel is the main screen.
        connected.sort_by_key(|i| !is_built_in(i.interface()));
    }
    let main = connected
        .iter()
        .find_map(|info| crtc_for(&drm, &res, info, &[]).map(|crtc| Monitor::of(&drm, info, crtc)))
        .ok_or("no connected connector with a usable CRTC")?;
    tracing::info!(connector = %main.connector_name, mode = ?main.found.mode, renderer = %renderer_desc, "the screen");
    if behind {
        tracing::info!(renderer = %renderer_desc, "another session is in front: the renderer is made; the screen is set up and the input devices are opened when ours comes to the front");
    }

    Ok(Some(UdevOpen {
        session,
        session_notifier,
        drm,
        drm_notifier,
        gbm,
        renderer,
        render_node,
        renderer_desc,
        device_path: path.display().to_string(),
        main,
        own,
    }))
}

/// What to draw with when the only EGL device is a software one (a VM).
/// Measured in T236 (see README.md, "Software rendering").
const SOFTWARE_DEFAULT: RendererChoice = RendererChoice::Pixman;

fn pixman() -> Result<PixmanRenderer, String> {
    PixmanRenderer::new().map_err(|e| format!("pixman: {e}"))
}

impl UdevOpen {
    /// Whether every connected connector is to be a screen (`SCREENS`).
    pub fn is_every_screen(&self) -> bool {
        self.own
    }

    /// Set up the DRM output, if the session is in front, and the event
    /// sources (page flips, the session, libinput).
    /// In front, the first commit shows `early`, the early start's picture, or the
    /// cover's plain color without one: never black, which would be seen (early.rs).
    pub fn start(self, output: &smithay::output::Output, handle: &LoopHandle<'static, Comp>, early: Option<&Early>) -> Result<Udev, String> {
        let UdevOpen {
            session,
            session_notifier,
            drm,
            drm_notifier,
            gbm,
            mut renderer,
            render_node,
            renderer_desc,
            device_path,
            main,
            own,
        } = self;
        let card = drm.device_id();
        let mut card_of = match &mut renderer {
            ScreenRenderer::Gles(r) => {
                let allocator = GbmAllocator::new(gbm.clone(), GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT);
                let exporter = GbmFramebufferExporter::new(gbm.clone(), render_node.into());
                // Without a hardware render node, linear buffers only: the
                // software device maps them.
                let formats: FormatSet = r
                    .egl_context()
                    .dmabuf_render_formats()
                    .iter()
                    .filter(|f| render_node.is_some() || f.modifier == Modifier::Linear)
                    .copied()
                    .collect();
                let manager = DrmOutputManager::new(drm, allocator, exporter, Some(gbm.clone()), COLOR_FORMATS, formats.clone());
                Card::Gbm { manager, gbm, node: render_node, formats }
            }
            ScreenRenderer::Pixman(r) => {
                let allocator = DumbAllocator::new(drm.device_fd().clone());
                let exporter = drm.device_fd().clone();
                let formats: FormatSet = r
                    .dmabuf_formats()
                    .iter()
                    .map(|f| smithay::backend::allocator::Format { code: f.code, modifier: Modifier::Linear })
                    .collect();
                let manager = DrmOutputManager::new(drm, allocator, exporter, Some(gbm.clone()), COLOR_FORMATS, formats.clone());
                Card::Dumb { manager, gbm, formats }
            }
        };
        let mut screen = card_of.no_screen();
        // In front, what the card refuses ends us. Only a session that is
        // behind by now, by the login service's record and not by the
        // error, waits for its turn like one that was started there.
        let mut active = session.is_active();
        // For the check, what a virtual card never does: how many first commits it refuses.
        let mut refusals: u32 = test_hooks::parsed(Hook::FirstRefuse).unwrap_or(0);
        let mut set_up = || {
            on_manager!(&card_of, |m| say_mode(m.device(), &main.found));
            if own {
                return card_of.set_up_own(&mut screen, &main.found, output);
            }
            let from = Instant::now();
            let first = first_scene(&mut renderer, output, early);
            let what = if first.1 { "the early start's picture" } else { "the cover's color" };
            let mut commit = |scene| match refusals {
                0 => card_of.set_up_managed(&mut screen, &mut renderer, &main.found, output, scene),
                _ => {
                    refusals -= 1;
                    Err("refused by the check".to_string())
                }
            };
            let set = commit(Some(first.0)).or_else(|e| {
                // A start is not lost for a picture.
                tracing::warn!("the first commit with {what} is refused ({e}): tried with nothing in it");
                commit(None)
            });
            if set.is_ok() {
                tracing::info!("the first commit is on the screen, with {what}, in {:.1} ms", from.elapsed().as_secs_f64() * 1e3);
            }
            set
        };
        if active && let Err(e) = set_up() {
            if !crate::session::went_behind() {
                return Err(e);
            }
            tracing::warn!("another session came to the front while the screen was set up: it is set up when ours comes back ({e})");
            on_manager!(&mut card_of, |m| m.pause());
            active = false;
        }

        handle
            .insert_source(drm_notifier, move |event, meta, state| match event {
                DrmEvent::VBlank(crtc) => {
                    let Backend::Udev(u) = &state.backend else { return };
                    // With the one screen of the manager's, what the card says
                    // is said of it.
                    let of = match u.own {
                        false => Some(u.heads[0].id),
                        true => u.heads.iter().find(|h| h.found.crtc == crtc && h.screen.is_set_up()).map(|h| h.id),
                    };
                    match of {
                        Some(id) => state.on_vblank(id, meta),
                        None => state.crtc_free(crtc, true),
                    }
                }
                DrmEvent::Error(e) => {
                    tracing::error!("DRM: {e:?}");
                    // A completion may never come for a frame in flight.
                    let Backend::Udev(u) = &state.backend else { return };
                    for id in u.heads.iter().map(|h| h.id).collect::<Vec<_>>() {
                        state.flip_lost(id, "a DRM error");
                    }
                }
            })
            .map_err(|e| format!("DRM events: {e}"))?;

        let is_shift_down = Rc::new(Cell::new(false));
        let devices: crate::devices::Shared = Rc::new(RefCell::new(Registry::new(session.clone().into(), is_shift_down.clone())));
        // The path backend: the devices are followed here (seat_input.rs).
        let libinput = Libinput::new_from_path(Devices(devices.clone()));
        let mut seat_input = SeatInput::new(libinput.clone(), devices.clone(), session.seat());
        if active {
            seat_input.start(handle).map_err(|e| format!("input devices: {e}"))?;
        }
        handle
            .insert_source(LibinputInputBackend::new(libinput.clone()), |event, _, state| state.on_input(event))
            .map_err(|e| format!("libinput events: {e}"))?;
        handle
            .insert_source(session_notifier, |event, _, state| state.on_session(event))
            .map_err(|e| format!("session events: {e}"))?;
        let gone = format!("the graphics card {device_path} is gone: ending, to start again on the card there is then");
        let cards = UdevBackend::new(session.seat()).map_err(|e| format!("udev: {e}"))?;
        // Looked at once the watch is there, so that a card taken away before
        // it is not missed: no word comes of that one.
        if !Path::new(&format!("/sys/dev/char/{}:{}", libc::major(card), libc::minor(card))).exists() {
            return Err(gone);
        }
        handle
            .insert_source(cards, move |event, _, state| {
                if takes_away(&event, card) {
                    state.failure = Some(gone.clone());
                    state.loop_signal.stop();
                } else if matches!(event, UdevEvent::Changed { device_id } if device_id == card) {
                    // A connector may have changed: the card is asked again.
                    state.sync_screens(true);
                }
            })
            .map_err(|e| format!("udev events: {e}"))?;

        let (done, answers) = channel::channel();
        handle
            .insert_source(answers, |event, _, state| {
                if let channel::Event::Msg(result) = event {
                    state.work_done(result);
                }
            })
            .map_err(|e| format!("the screens' thread: {e}"))?;

        let udev = Udev {
            session,
            card: card_of,
            heads: vec![Head::new(ScreenId::FIRST, screen, &main)],
            is_waiting: own,
            late: Vec::new(),
            going: Vec::new(),
            worker: None,
            done,
            dark: Vec::new(),
            retry: None,
            planted_refusals: test_hooks::parsed(Hook::ScreensRefuse).unwrap_or(0),
            planted_panic: test_hooks::var_os(Hook::ScreensPanic).is_some(),
            own,
            renderer,
            seat_input,
            keyboards: Vec::new(),
            is_shift_down,
            devices,
            render_node,
            renderer_desc,
            device_path,
            input: active,
            planted_input_refusals: test_hooks::parsed(Hook::InputRefuse).unwrap_or(0),
            resume_tries: 0,
            resume_timer: None,
            // Started behind another session, the screen is not ours yet:
            // the session's activation draws the first frame.
            active,
            shown: Shown::default(),
        };
        if active {
            udev.say_plain_layout(udev.main_head());
        }
        Ok(udev)
    }
}

impl Udev {
    /// The session is in front, and its input devices are open.
    pub fn has_input(&self) -> bool {
        self.active && self.input
    }

    /// The next frame drawn in full (a change of scale).
    pub fn redraw_all(&mut self) {
        for head in &mut self.heads {
            on_output!(&head.screen, |o| o.with_compositor(|c| c.reset_buffers()));
            head.shrink.reset();
        }
    }
}

impl Comp {
    /// The connectors read again, and the screens made to match them: one
    /// whose monitor is gone, or is another now, goes; a monitor with no
    /// screen gets one. Only what the card says now counts, so notices may
    /// follow each other in any number and order. `ask`: the card asks the
    /// monitors themselves first (after a notice), which takes tens of
    /// milliseconds or more on real ones, so a thread does it and this is run
    /// again with its answer. A connector with no mode is not a screen.
    pub fn sync_screens(&mut self, ask: bool) {
        let Backend::Udev(u) = &mut self.backend else { return };
        if !follows_screens(u.own, u.active, u.is_waiting) {
            return;
        }
        if let Some(work) = &mut u.worker {
            work.is_old |= ask;
            return;
        }
        if ask && u.ask_screens(&self.handle) {
            return;
        }
        let connected = on_manager!(&u.card, |m| {
            let drm = m.device();
            drm.resource_handles().map(|res| {
                let read = res.connectors().iter().filter_map(|&c| drm.get_connector(c, false).ok());
                let mut connected: Vec<connector::Info> =
                    read.filter(|i| i.state() == connector::State::Connected && !i.modes().is_empty()).collect();
                connected.sort_by_key(|i| !is_built_in(i.interface()));
                connected
            })
        });
        let connected = match connected {
            Ok(connected) => connected,
            Err(e) => {
                tracing::warn!("the screens cannot be read: {e}");
                return;
            }
        };
        // Those that stay: the same connector, its mode still there, the same monitor on it.
        let is_same = |head: &Head, info: &connector::Info| {
            info.handle() == head.found.connector
                && info.modes().contains(&head.found.mode)
                && on_manager!(&u.card, |m| said_by(m.device(), info)) == head.said
        };
        let live = u.heads.iter().filter(|h| h.screen.is_set_up());
        let (there, gone): (Vec<_>, Vec<_>) = live.map(|h| (h.id, connected.iter().any(|i| is_same(h, i)))).partition(|(_, is_there)| *is_there);
        for (id, _) in there {
            // A held one that is back: a full commit again, so that the link is made
            // with the monitor there. (Dark, the lighting makes it.)
            if self.held_back(id)
                && !self.unused.is_off()
                && let Backend::Udev(u) = &mut self.backend
                && let Some(head) = u.head_mut(id)
            {
                if let Some(Err(e)) = on_output!(&head.screen, |o| o.with_compositor(|c| c.reset_state())) {
                    tracing::warn!(connector = %head.connector_name, "the screen is not lit: {e}");
                }
                self.backend.redraw_all();
                self.schedule_redraw();
            }
        }
        for (id, _) in gone {
            // (Held: one that left while dark, held_screens.rs.)
            if self.held_gone(id) {
                continue;
            }
            if let Err(e) = self.remove_screen(id) {
                tracing::warn!("a screen that is gone stays: {e}");
            }
        }
        // Off before another is lit: it may be its CRTC that the next one gets.
        if let Backend::Udev(u) = &mut self.backend
            && u.worker.is_none()
            && u.switch_off(&self.handle)
        {
            return;
        }
        // A new monitor waits while one is held and the screens are dark (held_screens.rs), and
        // while they are dark for a sleep, which only the person ends: its lighting would light it.
        let is_waiting_lit = self.unused.is_off() && (self.is_holding() || self.unused.is_for_sleep());
        for info in connected.iter().filter(|_| !is_waiting_lit) {
            let Backend::Udev(u) = &mut self.backend else { return };
            // One at a time: the next when the thread is done with this one.
            if u.worker.is_some() {
                break;
            }
            if u.dark.contains(&info.handle()) || u.heads.iter().any(|h| h.screen.is_set_up() && h.found.connector == info.handle()) {
                continue;
            }
            if u.retry.as_ref().is_some_and(|r| r.connector == info.handle() && r.is_waiting) {
                break;
            }
            let taken = u.taken_crtcs(None);
            let monitor = on_manager!(&u.card, |m| {
                let drm = m.device();
                drm.resource_handles().ok().and_then(|res| crtc_for(drm, &res, info, &taken)).map(|crtc| Monitor::of(drm, info, crtc))
            });
            // Refused before: in a smaller mode, or no more.
            let monitor = monitor.and_then(|mut monitor| {
                let Some(retry) = u.retry.as_ref().filter(|r| r.connector == info.handle() && r.step >= 2) else { return Some(monitor) };
                let preferred = monitor.found.mode.size();
                let Some(&mode) = smaller_modes(info.modes(), preferred, |m| (m.size(), m.vrefresh())).get(retry.step - 2) else {
                    tracing::warn!("the screen on {} stays dark: {}", monitor.connector_name, retry.why);
                    u.dark.push(info.handle());
                    u.retry = None;
                    return None;
                };
                let (w, h) = mode.size();
                monitor.found.mode = mode;
                monitor.panel.px = (w.into(), h.into());
                Some(monitor)
            });
            if u.dark.contains(&info.handle()) {
                continue;
            }
            match monitor {
                Some(monitor) => self.light_monitor(monitor),
                None => tracing::warn!("no CRTC is free for the screen on {}-{}: it stays dark", info.interface().as_str(), info.interface_id()),
            }
        }
        let main = self.main_screen();
        if let Backend::Udev(u) = &self.backend {
            debug_assert!(u.heads[0].id == main, "the main screen's head is the first");
        }
    }

    /// The thread is done: with asking the monitors, or with lighting a screen.
    fn work_done(&mut self, result: Result<(), String>) {
        let Backend::Udev(u) = &mut self.backend else { return };
        let Some(work) = u.worker.take() else { return };
        if let Some(timer) = work.give_up {
            self.handle.remove(timer);
        }
        if let Some(going) = work.off {
            if u.active {
                // Off already: what its surface asks of the card as it ends changes
                // nothing. (If the thread could not, it is switched off here.)
                let from = Instant::now();
                drop(going);
                tracing::info!("a screen that went is off, its surface ended in {:.1} ms", from.elapsed().as_secs_f64() * 1e3);
            } else {
                // The card was not ours: again at the return.
                u.going.push(*going);
            }
        }
        match work.lighting {
            None => {
                if let Err(e) = result {
                    tracing::warn!("{e}");
                }
            }
            Some(lit) => match verdict(lit.is_over, result) {
                Lit::TakeUp => self.take_up(*lit),
                // The thread may have lit it: the thread switches it off.
                Lit::Drop => {
                    let found = lit.monitor.found;
                    u.going.push(Going { connector: found.connector, crtc: found.crtc, _screen: lit.screen, _black: Some(lit.black) });
                }
                Lit::StaysDark(e) => self.refused(&lit.monitor, e),
            },
        }
        self.sync_screens(false);
        if work.is_old {
            self.sync_screens(true);
        }
    }

    /// The thread has had its time. One that died says nothing, and the screens
    /// are followed again. One that is stuck in the kernel is left: it is never
    /// joined and shares nothing; what it was lighting stays dark, and no other
    /// thread is started while it lives.
    fn work_overdue(&mut self) {
        let Backend::Udev(u) = &mut self.backend else { return };
        let Some(work) = &mut u.worker else { return };
        work.give_up = None;
        let lighting = work.lighting.as_mut().map(|lit| {
            lit.is_over = true;
            (lit.monitor.connector_name.clone(), lit.monitor.found.connector)
        });
        if let Some((name, connector)) = &lighting {
            tracing::warn!("the screen on {name} stays dark");
            u.dark.push(*connector);
        }
        if !work.thread.is_finished() {
            tracing::warn!("the screens' thread has not ended in {} s: given up", WORK_TIMEOUT.as_secs());
            return;
        }
        tracing::warn!("the screens' thread ended with no word");
        let is_old = work.is_old;
        u.worker = None;
        self.sync_screens(false);
        if is_old {
            self.sync_screens(true);
        }
    }

    /// The card would not take a new screen, beside those that run: tried again
    /// with their planes given up, then in each smaller mode of its own.
    fn refused(&mut self, monitor: &Monitor, why: String) {
        let Backend::Udev(u) = &mut self.backend else { return };
        let connector = monitor.found.connector;
        let step = u.retry.as_ref().filter(|r| r.connector == connector).map_or(1, |r| r.step + 1);
        tracing::debug!("the screen on {} is refused at step {step}: {why}", monitor.connector_name);
        u.retry = Some(Retry { connector, step, why, is_waiting: step == 1 });
        if step == 1 {
            // Their next frames are on their first planes alone (`render_udev`).
            self.backend.redraw_all();
            self.schedule_redraw();
            let timer = Timer::from_duration(PLANES_ASKED);
            if let Err(e) = self.handle.insert_source(timer, |_, _, state| state.planes_given()) {
                tracing::warn!("a new screen cannot be tried again: {e}");
            }
        }
    }

    /// Whether every screen has shown what it was handed since its planes were to be given up.
    fn planes_given(&mut self) -> TimeoutAction {
        let Backend::Udev(u) = &mut self.backend else { return TimeoutAction::Drop };
        if u.heads.iter().any(|h| h.flip.pending) {
            return TimeoutAction::ToDuration(PLANES_ASKED);
        }
        if let Some(retry) = &mut u.retry {
            retry.is_waiting = false;
        }
        self.sync_screens(false);
        TimeoutAction::Drop
    }

    /// A screen for a monitor that has none: made here, which commits nothing, and
    /// lit by the thread. One that cannot be set up stays dark.
    fn light_monitor(&mut self, monitor: Monitor) {
        let main = self.main_screen();
        // With no screen at all, the dark one is taken over: by its own monitor as it is,
        // by another with a new output, after which the dark one's goes.
        let dark = self.screens[main].is_dark.then_some(main);
        let same = dark.filter(|&d| self.screens[d].output.user_data().get::<crate::places::Screen>() == Some(&monitor.screen));
        let Some(id) = same.or_else(|| self.screens.free_id()) else {
            tracing::warn!("at most {} screens: {} stays dark", crate::screens::SCREENS_MAX, monitor.connector_name);
            return;
        };
        let mode = monitor.mode();
        let output = match same {
            Some(d) => self.screens[d].output.clone(),
            None => {
                let (default, why) = crate::scale::default_for(&monitor.panel);
                let too_large = crate::scale::logical_refused((mode.size.w, mode.size.h), default, crate::scale::LOGICAL_MAX_SIDE).is_some();
                let scale = if too_large { 1.0 } else { default };
                tracing::info!("the default scale of {}: {why}", monitor.connector_name);
                crate::backend::new_output(monitor.connector_name.clone(), monitor.panel, mode, scale, (default, why), &monitor.screen)
            }
        };
        let Backend::Udev(u) = &mut self.backend else { return };
        let mut screen = u.card.no_screen();
        // (Both on this thread: how long they take is said, to be read on a real card.)
        let from = Instant::now();
        let made = u.card.set_up_own(&mut screen, &monitor.found, &output).and_then(|()| {
            let set_up = from.elapsed();
            let black = u.card.black(&screen, &mut u.renderer, &monitor.found);
            let (set_up, picture) = (set_up.as_secs_f64() * 1e3, (from.elapsed() - set_up).as_secs_f64() * 1e3);
            tracing::info!("the screen on {}: set up in {set_up:.1} ms, its first picture in {picture:.1} ms", monitor.connector_name);
            black
        });
        match made {
            Ok((light, black)) => {
                let planted_busy = test_hooks::parsed(Hook::ScreensBusy).unwrap_or(0);
                let is_refused = u.planted_refusals > 0;
                u.planted_refusals = u.planted_refusals.saturating_sub(1);
                let lit = Lighting { monitor, screen, output, id, is_same: same.is_some(), black, is_over: false, planted_busy };
                let connector = lit.monitor.found.connector;
                let work = move |card| if is_refused { Err("refused by the check".to_string()) } else { crate::light::light(&card, &light) };
                if !u.work(&self.handle, Some(Box::new(lit)), work) {
                    u.dark.push(connector);
                }
            }
            // (The library's test commits are refused here, beside the running screens.)
            Err(e) => {
                self.refused(&monitor, e);
                self.sync_screens(false);
            }
        }
    }

    /// A screen the thread has lit becomes one of ours: its first frame is a page flip.
    fn take_up(&mut self, lit: Lighting) {
        let Lighting { monitor, screen, output, id, is_same, black, .. } = lit;
        let main = self.main_screen();
        let dark = self.screens[main].is_dark.then_some(main);
        let mode = monitor.mode();
        let Backend::Udev(u) = &mut self.backend else { return };
        // What the thread set is what the card is at now.
        on_output!(&screen, |o| o.reread());
        // Our first frame must be a page flip: a mode set is waited for, and never here.
        let state = on_output!(&screen, |o| o.with_compositor(|c| {
            let s = c.surface();
            (s.commit_pending(), s.current_mode(), s.pending_mode())
        }));
        if let Some((true, lit, ours)) = state {
            tracing::warn!(
                "the screen on {} stays dark: lit in mode {}, set up in {}",
                monitor.connector_name,
                mode_name(&lit),
                mode_name(&ours)
            );
            u.dark.push(monitor.found.connector);
            return;
        }
        let mut head = Head::new(id, screen, &monitor);
        head.black = Some(black);
        match u.heads.iter_mut().find(|h| h.id == id) {
            Some(dark) => *dark = head,
            None => u.heads.push(head),
        }
        if let Some(head) = u.head(id) {
            u.say_plain_layout(head);
        }
        // It is in: the other screens may have their planes again.
        u.retry = None;
        self.scanout.screen_changed();
        tracing::info!("a screen is added: {}, mode {}", monitor.connector_name, mode_name(&monitor.found.mode));
        if is_same {
            if let Err(e) = self.relight(id, self.scale(id), mode) {
                tracing::warn!("{e}");
            }
            return;
        }
        self.add_output(id, output);
        if let Some(why) = self.logical_refusal(id, self.scale(id)) {
            tracing::warn!("{why}: 1 instead");
            let _ = self.set_scale(id, 1.0, None);
        }
        self.start_way(id, self.scale_way(main));
        self.apply_kept_size(id);
        if let Some(d) = dark {
            // The head first: `remove_screen` asks the new one to draw.
            if let Err(e) = self.remove_screen(d) {
                tracing::warn!("a screen that is gone stays: {e}");
            }
        }
    }

    /// A screen's output let go, with its buffers and planes. `is_last`: its head stays, dark.
    pub fn let_go_head(&mut self, screen: ScreenId, is_last: bool) {
        let Backend::Udev(u) = &mut self.backend else { return };
        let Some(at) = u.heads.iter().position(|h| h.id == screen) else { return };
        let head = &mut u.heads[at];
        if let Some(t) = head.flip_watchdog.take() {
            self.handle.remove(t);
        }
        // No output any more: the thread switches the connector and the CRTC off. (The
        // manager's one screen, as before: its surface's end does.)
        let was_pending = head.flip.pending && head.screen.is_set_up();
        let crtc = head.found.crtc;
        head.flip = Flip::default();
        head.shrink = ShrinkCache::default();
        let from = Instant::now();
        let screen = std::mem::replace(&mut head.screen, u.card.no_screen());
        if u.own && u.active && screen.is_set_up() {
            u.going.push(Going { connector: head.found.connector, crtc, _screen: screen, _black: head.black.take() });
        } else {
            drop(screen);
        }
        tracing::info!("the screen on {} is let go in {:.1} ms", head.connector_name, from.elapsed().as_secs_f64() * 1e3);
        if !is_last {
            u.heads.remove(at);
        }
        self.scanout.screen_changed();
        if was_pending {
            let timer = Timer::from_duration(FLIP_TIMEOUT);
            if let Ok(token) = self.handle.insert_source(timer, move |_, _, state| {
                state.crtc_free(crtc, false);
                TimeoutAction::Drop
            }) {
                u.late.push((crtc, token));
            }
        }
    }

    /// The word of a gone screen's last frame has come (`is_heard`), or is given up: its CRTC
    /// can drive another, and a monitor may be waiting for it.
    fn crtc_free(&mut self, crtc: crtc::Handle, is_heard: bool) {
        let Backend::Udev(u) = &mut self.backend else { return };
        let Some(at) = u.late.iter().position(|(c, _)| *c == crtc) else { return };
        let (_, timer) = u.late.remove(at);
        if is_heard {
            // (Or it would give up a later frame of the same CRTC.)
            self.handle.remove(timer);
            tracing::info!("the last frame of a screen that went has ended");
        } else {
            tracing::warn!("the last frame of a screen that went was not heard of: given up");
        }
        self.sync_screens(false);
    }

    pub fn render_udev(&mut self, screen: ScreenId) {
        let Backend::Udev(u) = &mut self.backend else { return };
        if !u.active {
            // The session's return draws it.
            return;
        }
        if u.head(screen).is_none_or(|h| !h.screen.is_set_up()) {
            return;
        }
        if u.head(screen).is_some_and(|h| h.flip.pending) {
            // The page flip's completion draws it; if none comes, the
            // watchdog does (armed when the frame was queued).
            arm_flip_watchdog(u, screen, &self.handle);
            return;
        }
        let t = Instant::now();
        if !self.pass_draws(screen) {
            return;
        }
        self.early_look();
        self.cost_step("before (callbacks)", t);
        let t = Instant::now();
        let pointer = self.scene_pointer(screen);
        let flags = self.scanout_flags(screen);
        let is_first = matches!(&self.backend, Backend::Udev(u) if u.own && u.head(screen).is_some_and(|h| h.is_unshown));
        // A screen's first frame is all on its primary plane (`is_unshown`).
        // And no screen has another plane while a new one is being fitted in.
        let is_spared = is_first || matches!(&self.backend, Backend::Udev(u) if u.retry.is_some());
        let flags = if is_spared { FrameFlags::empty() } else { flags };
        #[cfg(feature = "scanout-check")]
        self.scanout_check_pass();
        let input = scene_input!(self, screen, pointer);
        crate::cost::step(input.cost, "scene input", t);
        let Backend::Udev(u) = &mut self.backend else { return };
        let (mut failed, mut spared, mut fence) = (None, None, None);
        let mut layout = None;
        // Whether an app's own picture is the screen's: then we drew nothing into it.
        let mut direct = false;
        let Some(head) = u.heads.iter_mut().find(|h| h.id == screen) else { return };
        let result = match (&mut u.renderer, &mut head.screen) {
            (ScreenRenderer::Gles(r), Screen::Gbm { output: Some(output), .. }) => {
                let times = card_times::frame_begin(r);
                let from = Instant::now();
                let mut c = compose_gles(r, &input, &mut head.shrink, true);
                crate::cost::step(input.cost, "compose", from);
                let from = Instant::now();
                failed = c.failed.take();
                let inner = c.inner.take();
                if c.whole {
                    output.with_compositor(|c| c.reset_buffers());
                }
                #[cfg(feature = "scanout-check")]
                self.scanout.check.fault(&mut c.elems);
                if let Some(t) = &times {
                    t.begin_on(r, card_times::Step::Frame);
                }
                let res;
                (res, spared) = crate::render::draw_sparing(&mut c.elems, |elems| {
                    output.with_compositor(|compositor| {
                        compositor
                            .render_frame(r, elems, BG, flags)
                            .map(|f| {
                                direct = flags.contains(FrameFlags::ALLOW_PRIMARY_PLANE_SCANOUT_ANY) && matches!(f.primary_element, PrimaryPlaneElement::Element(_));
                                // Without usable fences, the frame must be finished
                                // before it is queued for scan-out.
                                if f.needs_sync()
                                    && let PrimaryPlaneElement::Swapchain(e) = &f.primary_element
                                    && e.sync.wait().is_err()
                                {
                                    tracing::warn!("waiting for the frame's rendering was interrupted");
                                }
                                // When the card is done with it (pace.rs).
                                if let PrimaryPlaneElement::Swapchain(e) = &f.primary_element {
                                    fence = e.sync.export();
                                    use smithay::backend::allocator::Buffer;
                                    let made = e.buffer().format();
                                    layout = Some((made.code, made.modifier));
                                }
                                (!f.is_empty, f.states)
                            })
                            .map_err(|e| format!("{e:?}"))
                    })
                });
                crate::cost::step(input.cost, "render (damage and drawing)", from);
                #[cfg(feature = "scanout-check")]
                if crate::scanout_check::is_set(Hook::ScanoutSee) {
                    let scale = input.output.current_scale().fractional_scale();
                    let pixels = crate::render::snapshot::<_, smithay::backend::renderer::gles::GlesRenderbuffer>(r, head.mode_size, scale, &c.elems);
                    crate::scanout_check::seen(&input.output.name(), self.lock.is_said(), pixels);
                }
                if let Some(t) = &times {
                    card_times::frame_end(r, t, matches!(res, Ok((true, _))));
                }
                res.map(|(d, st)| {
                    let st = crate::render::merged(st, inner, &c.elems, &input, &mut head.shrink);
                    let (size, scale) = (head.mode_size, input.output.current_scale().fractional_scale());
                    crate::cost::pass(input.cost, r, "output", &c.elems, (size.w, size.h).into(), scale, &st);
                    (d, st)
                })
            }
            (ScreenRenderer::Pixman(r), Screen::Dumb { output: Some(output), .. }) => {
                // SAFETY: `c` lives only in this arm: its elements go to this
                // frame's `render_frame`, which keeps no texture of them
                // (the picture's element has no storage to scan out; the
                // damage tracker keeps ids and commits), and it is dropped
                // before `head.shrink` is used again.
                let from = Instant::now();
                let mut c = unsafe { compose_pixman(r, &input, &mut head.shrink, true) };
                crate::cost::step(input.cost, "compose", from);
                let from = Instant::now();
                failed = c.failed.take();
                let inner = c.inner.take();
                if c.whole {
                    output.with_compositor(|c| c.reset_buffers());
                }
                let res;
                (res, spared) = crate::render::draw_sparing(&mut c.elems, |elems| {
                    output.with_compositor(|c| c.render_frame(r, elems, BG, flags & FrameFlags::DEFAULT).map(|f| (!f.is_empty, f.states)).map_err(|e| format!("{e:?}")))
                });
                crate::cost::step(input.cost, "render (damage and drawing)", from);
                #[cfg(feature = "scanout-check")]
                if crate::scanout_check::is_set(Hook::ScanoutSee) {
                    let scale = input.output.current_scale().fractional_scale();
                    let pixels = crate::render::snapshot::<_, smithay::reexports::pixman::Image<'static, 'static>>(r, head.mode_size, scale, &c.elems);
                    crate::scanout_check::seen(&input.output.name(), self.lock.is_said(), pixels);
                }
                res.map(|(d, st)| {
                    let st = crate::render::merged(st, inner, &c.elems, &input, &mut head.shrink);
                    let (size, scale) = (head.mode_size, input.output.current_scale().fractional_scale());
                    crate::cost::pass(input.cost, r, "output", &c.elems, (size.w, size.h).into(), scale, &st);
                    (d, st)
                })
            }
            _ => Err("no output, or renderer and screen do not match".to_string()),
        };
        self.screens[screen].frames.sharp = head.shrink.sharp_seen();
        if let (Some(cost), Some((code, modifier))) = (&self.cost, layout) {
            cost.borrow_mut().buffer = Some(format!("{code:?} {:#x}", u64::from(modifier)));
        }
        if let Some(why) = spared {
            self.frame_spared(screen, &why);
        }
        if let Some(why) = failed {
            self.shrink_failed(screen, why);
            // The next frame, at the exact scale; a failed frame's own retry
            // keeps its backoff (frame_failed).
            if result.is_ok() {
                self.schedule_redraw();
            }
        }
        let (drawn, states) = match result {
            Ok(v) => v,
            Err(e) => {
                self.frame_failed(screen, &format!("render: {e}"));
                return;
            }
        };
        let after = Instant::now();
        self.update_primary_outputs(screen, &states);
        if drawn {
            let feedback = self.take_feedback(screen, &states);
            self.cost_step("feedback", after);
            let from = Instant::now();
            let Backend::Udev(u) = &mut self.backend else { return };
            let planted = match &mut u.worker {
                Some(Work { lighting: Some(lit), .. }) if lit.planted_busy > 0 => {
                    lit.planted_busy -= 1;
                    true
                }
                _ => false,
            };
            let Some(head) = u.head_mut(screen) else { return };
            // The check's build alone: the card's "no" at the commit, on demand. As with the real
            // one, nothing is handed over and the feedback is dropped.
            #[cfg(feature = "scanout-check")]
            let refuse = self.scanout.check.queued(direct);
            #[cfg(not(feature = "scanout-check"))]
            let refuse = false;
            let queued = if refuse || planted {
                drop(feedback);
                Some(Err(if planted { "busy, planted" } else { "refused by the check" }.to_string()))
            } else {
                on_output!(&head.screen, |o| o.with_compositor(|c| c.queue_frame(Some(feedback))).map_err(|e| format!("{e:?}")))
            };
            self.cost_step("hand-over (queue_frame)", from);
            let Backend::Udev(u) = &mut self.backend else { return };
            // Some while a mode is set on a screen: whether a refusal is the first of it.
            let lighting = match (&queued, &mut u.worker) {
                (Some(Err(_)), Some(work)) if work.off.is_some() || work.lighting.as_ref().is_some_and(|lit| !lit.is_over) => {
                    Some(!std::mem::replace(&mut work.has_said_busy, true))
                }
                _ => None,
            };
            let Some(head) = u.head_mut(screen) else { return };
            match queued.unwrap_or_else(|| Err("no output".into())) {
                Ok(()) => {
                    head.flip.queued(Instant::now());
                    head.is_unshown = false;
                    self.note_seen(screen, &states);
                    self.launcher.queued(&states);
                    self.lock.queued(screen);
                    self.ready_queued(screen);
                    // An app's picture shown says nothing of how long our drawing takes:
                    // pace.rs goes on from the frames we composed.
                    if !direct {
                        self.pass_took(screen, t, fence);
                    }
                    // Armed now, not at the next frame asked for: on an idle
                    // screen there may be none, and a completion that never
                    // comes would leave the screen as it is, without a word.
                    let Backend::Udev(u) = &mut self.backend else { return };
                    arm_flip_watchdog(u, screen, &self.handle);
                }
                // A mode being set on another screen can have the card busy with all of
                // them: the frame is asked for again, and nothing has failed.
                Err(e) if lighting.is_some() => {
                    if lighting == Some(true) {
                        tracing::info!("a page flip is refused while a screen is lit or put out: asked again ({e})");
                    }
                    let _ = on_output!(&head.screen, |o| o.with_compositor(|c| c.reset_buffers()));
                    self.screens[screen].pace.drew_nothing();
                    self.screens[screen].dirty = true;
                    let delay = self.frame_duration(screen);
                    if !self.render_after(screen, delay) {
                        tracing::error!("cannot schedule a retry: the next event draws");
                    }
                    self.after_pass(screen, false);
                    return;
                }
                Err(e) => {
                    // The screen may have been turned off since its state was
                    // read (the process whose picture it showed has ended):
                    // it is read again, or every page flip would be refused.
                    let _ = on_output!(&head.screen, |o| o.with_compositor(|c| c.reset_state()));
                    // The card took an app's picture at its test and not now: composed at
                    // once, and that window composed from then on (scanout.rs). `after_frame` is
                    // left to that frame, as after `frame_failed`.
                    if direct && self.scanout_refused() {
                        tracing::warn!("queue frame: {e}: an app's picture was refused; composing instead");
                        self.schedule_redraw();
                        return;
                    }
                    self.frame_failed(screen, &format!("queue frame: {e}"));
                    return;
                }
            }
        }
        if drawn {
            let (ms, hw) = (self.ms_since_start(), self.has_window());
            self.screens[screen].frames.drawn(ms, t.elapsed(), hw);
        } else {
            self.screens[screen].frames.empty += 1;
            if let Backend::Udev(u) = &mut self.backend
                && let Some(line) = u.head_mut(screen).and_then(|h| h.flip.empty_pass())
            {
                tracing::info!("{line}");
            }
            self.ready_shown("the screen shows it already");
        }
        let from = Instant::now();
        self.after_frame(screen, drawn);
        self.cost_step("after (callbacks)", from);
    }

    fn on_vblank(&mut self, screen: ScreenId, meta: &mut Option<DrmEventMetadata>) {
        let frame = self.frame_duration(screen);
        // With no time from the hardware, when the frame's pass began: not
        // now, which some virtual screens make the moment its drawing ended.
        let began = self.screens[screen].pass_began;
        let (time, flags) = match meta.as_ref().map(|m| m.time) {
            Some(DrmEventTime::Monotonic(tp)) if !tp.is_zero() => (
                tp.into(),
                wp_presentation_feedback::Kind::Vsync
                    | wp_presentation_feedback::Kind::HwClock
                    | wp_presentation_feedback::Kind::HwCompletion,
            ),
            _ => (began, wp_presentation_feedback::Kind::Vsync),
        };
        self.screens[screen].last_refresh_us = flags.contains(wp_presentation_feedback::Kind::HwClock).then(|| std::time::Duration::from(time).as_micros() as u64);
        let seq = meta.as_ref().map(|m| m.sequence).unwrap_or(0) as u64;
        // When it was shown, on our own clock: this may be read later.
        let now = Instant::now();
        let ago = match flags.contains(wp_presentation_feedback::Kind::HwClock) {
            true => Duration::from(self.clock.now()).saturating_sub(time.into()),
            false => Duration::ZERO,
        };
        let shown = now.checked_sub(ago).unwrap_or(now);
        let Backend::Udev(u) = &mut self.backend else { return };
        let Some(head) = u.heads.iter_mut().find(|h| h.id == screen) else { return };
        match on_output!(&head.screen, |o| o.with_compositor(|c| c.frame_submitted()).map_err(|e| format!("{e:?}"))).unwrap_or(Ok(None)) {
            Ok(fb) => {
                if let Some(Some(mut fb)) = fb {
                    fb.presented(time, Refresh::fixed(frame), seq, flags);
                }
                self.launcher.on_screen(time.into());
                self.lock.on_screen(screen);
            }
            Err(e) => tracing::warn!("frame submitted: {e:?}"),
        }
        u.shown.is_early = self.early.is_some();
        let word = head.flip.completed(shown, &mut u.shown);
        head.black = None;
        if let Some(line) = head.flip.line() {
            tracing::info!("{line}");
        }
        if let Some(t) = head.flip_watchdog.take() {
            self.handle.remove(t);
        }
        self.say_shown(word);
        self.ready_shown("its first frame is on the screen");
        self.ready_on_screen(screen);
        self.unused_shown();
        self.screens[screen].frames.flips += 1;
        #[cfg(feature = "scanout-check")]
        self.scanout.check.shown(time.into());
        if self.screens[screen].frames.first_flip_ms.is_none() {
            self.screens[screen].frames.first_flip_ms = Some(self.ms_since_start());
        }
        self.refreshed(screen, shown, flags.contains(wp_presentation_feedback::Kind::HwClock));
        // The main screen has shown a frame: the others may be set up.
        if screen == self.main_screen()
            && let Backend::Udev(u) = &mut self.backend
            && std::mem::take(&mut u.is_waiting)
        {
            // (Notices before now were dropped.)
            self.sync_screens(true);
        }
    }

    /// The service manager is told that a frame is on the screen (`Shown`).
    fn say_shown(&mut self, word: Option<u64>) {
        if let Some(n) = word {
            self.unit_says(&[("STATUS", &format!("shown {n}"))]);
        }
    }

    /// The frame in flight will not complete (an error, or no completion
    /// in time): count it as done, reset the CRTC's state so the next
    /// commit sets it again, and draw.
    fn flip_lost(&mut self, screen: ScreenId, why: &str) {
        let Backend::Udev(u) = &mut self.backend else { return };
        let Some(head) = u.head_mut(screen) else { return };
        let after_return = head.flip.back.is_some();
        if !head.flip.lost() {
            return;
        }
        let which = if after_return { ", the first frame after the session's return" } else { "" };
        tracing::warn!("page flip lost ({why}{which}): drawing again");
        if let Some(t) = head.flip_watchdog.take() {
            self.handle.remove(t);
        }
        let done = on_output!(&head.screen, |o| o.with_compositor(|c| {
            let _ = c.reset_state();
            c.frame_submitted().map_err(|e| format!("{e:?}"))
        }));
        if let Some(Ok(Some(Some(mut fb)))) = done {
            fb.discarded();
        }
        self.screens[screen].pace.forget();
        self.schedule_redraw();
    }

    fn on_session(&mut self, event: SessionEvent) {
        match event {
            SessionEvent::PauseSession => {
                if let Backend::Udev(u) = &mut self.backend
                    && let Some(Work { lighting: Some(lit), .. }) = &mut u.worker
                {
                    lit.is_over = true;
                }
                self.typing_settles();
                self.release_comes();
                self.hold_leaves();
                // Held keys and grabs end with the pause: their releases
                // would never come.
                self.switcher_cancel();
                let time = smithay::backend::input::InputTime::now();
                let kb = self.seat.get_keyboard().unwrap();
                for code in kb.pressed_keys() {
                    let serial = SERIAL_COUNTER.next_serial();
                    // Each release goes where its press went, as in
                    // `key_input`: a key kept (a VT key, a system key) was
                    // never the client's, and its release is not either.
                    kb.input::<(), _>(self, code, smithay::backend::input::KeyState::Released, serial, time, |data, _, keysym| {
                        if data.release_is_kept(keysym.raw_code()) { FilterResult::Intercept(()) } else { FilterResult::Forward }
                    });
                }
                self.translate_sync();
                self.key_fates.clear();
                self.reader.keys_up();
                self.key_repeat_stop();
                self.activation.presses.all_up(std::time::Instant::now());
                // Caps Lock as the keyboard holds it after those releases.
                let caps = kb.modifier_state().caps_lock;
                self.feed_caps_lock(caps);
                // (A menu ends as at the lock, and what is left of a grab after it.)
                self.finished_goes();
                let menu = self.client_grab.as_ref().and_then(|g| Some((g.serial, g.popup.clone()?)));
                if let Some((serial, menu)) = menu {
                    self.end_menus(serial, menu);
                }
                kb.unset_grab(self);
                self.opening_over("the session pauses");
                let pointer = self.seat.get_pointer().unwrap();
                pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), time);
                // A hold in progress too, its end would never come
                // (scroll.rs): after the grab, through the default one.
                self.cancel_hold();
                let Backend::Udev(u) = &mut self.backend else { return };
                u.active = false;
                u.input = false;
                u.resume_tries = 0;
                if let Some(t) = u.resume_timer.take() {
                    self.handle.remove(t);
                }
                // Every device is given up, which releases every key and button
                // still held, as unplugging does: those events come at the loop's
                // next turn, so no button stays down in our list.
                u.seat_input.stop();
                on_manager!(&mut u.card, |m| m.pause());
                // A frame in flight is dropped with the pause, in Smithay
                // too: its completion may never come once the console has
                // the screen, and Smithay would hold the first frame after
                // the return back until it did (T443). A completion that
                // does come in the pause then finds nothing pending.
                let mut dropped = false;
                for head in &mut u.heads {
                    dropped |= head.flip.paused();
                    if let Some(t) = head.flip_watchdog.take() {
                        self.handle.remove(t);
                    }
                    let pending = on_output!(&head.screen, |o| o.with_compositor(|c| c.frame_submitted()).map_err(|e| format!("{e:?}")));
                    dropped |= matches!(pending, Some(Ok(Some(_))));
                    if let Some(Ok(Some(Some(mut fb)))) = pending {
                        fb.discarded();
                    }
                }
                tracing::info!(frame_in_flight_dropped = dropped, "session paused: the screen and input are given back");
                self.ready_unseen("another session is in front");
                self.unused_away();
                self.lock_on(crate::lock::Event::Away, "another session is in front");
            }
            SessionEvent::ActivateSession => {
                tracing::info!("session active again");
                if let Backend::Udev(u) = &mut self.backend
                    && !u.active
                {
                    u.heads[0].flip.returned(Instant::now());
                    u.shown.returned();
                }
                self.resume();
                self.unused_wake();
            }
        }
    }

    /// Take the screen and input back, the screen and its first frame first:
    /// opening the input devices can take many frames' time. What fails is
    /// tried again, after 200 ms, doubling to 2 s, while the session stays
    /// active; but an output that has never been set up ends us after
    /// `SET_UP_TRIES`.
    ///
    /// Not the person's input (idle.rs): a service can bring this console
    /// back, at a wake for one. The first device event is.
    fn resume(&mut self) {
        let Backend::Udev(u) = &mut self.backend else { return };
        if !u.session.is_active() || (u.active && u.input) {
            return;
        }
        let screen = if u.active {
            Ok(())
        } else if u.has_card() {
            self.take_screen()
        } else if u.resume_tries == 0 && u.heads[0].flip.since_return() < CARD_WAIT {
            self.resume_after(CARD_ASKED);
            return;
        } else {
            Err("the card is not given to the session".to_string())
        };
        let Backend::Udev(u) = &mut self.backend else { return };
        if !u.input {
            let from = Instant::now();
            u.input = u.take_input(&self.handle);
            u.heads[0].flip.input(from, Instant::now(), u.input);
        }
        if let Some(line) = u.heads[0].flip.line() {
            tracing::info!("{line}");
        }
        if u.active && u.input {
            u.resume_tries = 0;
            return self.restore_in_front();
        }
        u.resume_tries = u.resume_tries.saturating_add(1);
        if let Err(e) = &screen
            && !u.heads[0].screen.is_set_up()
            && u.resume_tries >= SET_UP_TRIES
        {
            self.failure = Some(format!("the session is in front and its screen cannot be set up, after {SET_UP_TRIES} tries: {e}"));
            self.loop_signal.stop();
            return;
        }
        let delay = (Duration::from_millis(100) * (1u32 << u.resume_tries.min(5))).min(Duration::from_secs(2));
        tracing::warn!(
            "taking the session back failed (input {}, screen {screen:?}); again in {delay:?}",
            if u.input { "ok" } else { "failed" },
        );
        self.resume_after(delay);
    }

    /// `resume` again after `delay`, one at a time.
    fn resume_after(&mut self, delay: Duration) {
        let next = self.handle.insert_source(Timer::from_duration(delay), |_, _, state| {
            if let Backend::Udev(u) = &mut state.backend {
                u.resume_timer = None;
            }
            state.resume();
            TimeoutAction::Drop
        });
        let Backend::Udev(u) = &mut self.backend else { return };
        if let Some(t) = std::mem::replace(&mut u.resume_timer, next.ok()) {
            self.handle.remove(t);
        }
    }

    /// The card taken back and the next frame drawn on it now, whole.
    fn take_screen(&mut self) -> Result<(), String> {
        self.scanout.screen_changed();
        self.between_sets_up();
        let Backend::Udev(u) = &mut self.backend else { return Ok(()) };
        // Activating re-reads the CRTC's state from the kernel (the console
        // may have changed it) and makes the next frame a full commit.
        //
        // The manager's lock (`m.lock()`) holds the write side of the lock
        // every output call takes for reading (`with_compositor`): it must
        // end before any call on an output, so it has a statement of its
        // own. Held through a `match` on it, it blocked the compositor for
        // ever at every return of the session (T443).
        on_manager!(&mut u.card, |m| m.lock().activate(false).map_err(|e| e.to_string()))?;
        let mut has_states = Vec::new();
        for head in &mut u.heads {
            let state = on_output!(&head.screen, |o| {
                o.reread();
                o.with_compositor(|c| {
                    c.reset_buffers();
                    let s = c.surface();
                    (s.commit_pending(), s.current_mode(), s.pending_mode())
                })
            });
            has_states.push((head.id, state));
        }
        u.heads[0].flip.taken(Instant::now());
        if has_states[0].1.is_none() && !u.own {
            // Before the scene of its first commit is made. (If that fails, the
            // permission to open is used up all the same, and the password is
            // asked.)
            self.lock_on(crate::lock::Event::Front, "the session is in front");
            return self.set_up_screen();
        }
        for (id, state) in &has_states {
            let Backend::Udev(u) = &mut self.backend else { return Ok(()) };
            if state.is_some() {
                continue;
            }
            // (A dark screen has no monitor to be set up for.)
            if self.screens[*id].is_dark {
                continue;
            }
            // A compositor of our own, not made yet: its first frame is drawn as any other.
            let main = u.heads[0].id == *id;
            let taken = u.taken_crtcs(Some(*id));
            let Some(head) = u.heads.iter().position(|h| h.id == *id) else { continue };
            let found = on_manager!(&u.card, |m| u.heads[head].found.again(m.device(), &taken));
            let output = self.screens[*id].output.clone();
            let made = found.and_then(|found| {
                u.heads[head].found = found;
                u.card.set_up_own(&mut u.heads[head].screen, &found, &output)
            });
            match (made, main, u.own) {
                (Ok(()), ..) => {
                    u.say_plain_layout(&u.heads[head]);
                    // (One can take a second. Whoever brought us forward waits for a word of each.)
                    self.between_sets_up();
                }
                (Err(e), is_main, own) => match unmade(is_main, own) {
                    Unmade::Fails => return Err(e),
                    Unmade::Dark => tracing::warn!("the screen on {} stays dark: {e}", u.heads[head].connector_name),
                    // The main monitor is gone and another may be there: its
                    // screen is dark until then, and the others wait for no
                    // first frame of it.
                    Unmade::MainDark => {
                        tracing::warn!("the main screen's monitor is gone: {e}");
                        u.is_waiting = false;
                        self.darken_screen(*id);
                    }
                },
            }
        }
        let Backend::Udev(u) = &mut self.backend else { return Ok(()) };
        for (id, state) in &has_states {
            let Some((modeset, kernel, ours)) = state else { continue };
            let kernel_state = if *modeset {
                format!("differs from ours (its mode {}, ours {}): the first frame sets the mode", mode_name(kernel), mode_name(ours))
            } else {
                "is ours: the first frame is a page flip".to_string()
            };
            let Some(head) = u.head_mut(*id) else { continue };
            tracing::info!(
                "session taken back: the screen activated, every buffer drawn again; the kernel's state of {} {kernel_state}",
                head.connector_name
            );
            // The shrink way's picture drawn whole at the first frame back,
            // as the screen's buffers are.
            head.shrink.reset();
        }
        // The card is ours. Before the frame is made: whether it shows the
        // desktop or the cover.
        self.lock_on(crate::lock::Event::Front, "the session is in front");
        let Backend::Udev(u) = &mut self.backend else { return Ok(()) };
        u.active = true;
        for head in &mut u.heads {
            if let Some(t) = head.flip_watchdog.take() {
                self.handle.remove(t);
            }
        }
        // Monitors may have come and gone while another session had the card:
        // before a frame is handed to one that is not there.
        self.sync_screens(true);
        for (id, _) in has_states {
            if self.screens.has(id) {
                self.screens[id].dirty = true;
                self.render(id);
            }
        }
        Ok(())
    }

    /// The manager's output set up when the session first comes to the front.
    /// The scene is the picture of its first commit: Smithay commits one as it
    /// sets an output up, and black would be seen between two sessions.
    /// (Reached through `take_screen`, which has the advice to apps made anew: another way here
    /// has to call `scanout.screen_changed` itself.)
    fn set_up_screen(&mut self) -> Result<(), String> {
        let t = Instant::now();
        let Backend::Udev(u) = &self.backend else { return Ok(()) };
        let screen = u.heads[0].id;
        self.before_frame(screen);
        let pointer = self.scene_pointer(screen);
        let input = scene_input!(self, screen, pointer);
        let Backend::Udev(u) = &mut self.backend else { return Ok(()) };
        let head = &mut u.heads[0];
        // Tried again without the scene, in case it is one of its elements
        // that cannot be drawn (`draw_sparing` finds which in a frame).
        let scene = (u.resume_tries == 0).then(|| match &mut u.renderer {
            ScreenRenderer::Gles(r) => Scene::Gles(compose_gles(r, &input, &mut head.shrink, true).elems),
            // SAFETY: the elements go to `set_up_managed`, whose one frame keeps
            // no texture of them, and are dropped there, before `head.shrink` is
            // used again.
            ScreenRenderer::Pixman(r) => Scene::Pixman(unsafe { compose_pixman(r, &input, &mut head.shrink, true) }.elems),
        });
        let found = on_manager!(&u.card, |m| head.found.again(m.device(), &[]))?;
        let is_scene = scene.is_some();
        u.card.set_up_managed(&mut head.screen, &mut u.renderer, &found, input.output, scene)?;
        head.found = found;
        let word = head.flip.set_up(Instant::now(), &mut u.shown);
        u.active = true;
        u.say_plain_layout(u.main_head());
        if is_scene {
            self.lock.queued(screen);
            self.lock.on_screen(screen);
        }
        tracing::info!("the session is in front for the first time: the screen is set up on {}", u.heads[0].connector_name);
        self.say_shown(word);
        self.unused_shown();
        let (at, has_window) = (self.ms_since_start(), self.has_window());
        self.screens[screen].frames.drawn(at, t.elapsed(), has_window);
        self.screens[screen].frames.first_flip_ms.get_or_insert(at);
        self.after_frame(screen, true);
        // The next pass tells the clients what is shown where.
        self.schedule_redraw();
        Ok(())
    }

    /// A key asked for another terminal.
    pub fn change_vt(&mut self, vt: i32) {
        if let Backend::Udev(u) = &mut self.backend
            && let Err(e) = u.session.change_vt(vt)
        {
            tracing::warn!("switch to VT {vt}: {e}");
        }
    }

    fn on_input(&mut self, event: InputEvent<LibinputInputBackend>) {
        if of_the_person(&event) {
            self.person_input(matches!(event, InputEvent::Keyboard { .. }));
        }
        match event {
            InputEvent::Keyboard { event } => {
                // Several keyboards share the seat: a key goes on with its
                // first press and its last release (libinput's seat count).
                let count = event.count();
                let pressed = event.state() == smithay::backend::input::KeyState::Pressed;
                if (pressed && count != 1) || (!pressed && count != 0) {
                    return;
                }
                self.key_input(event.key_code(), event.state(), event.time());
                if pressed {
                    self.pads_key(event.device().sysname(), event.key_code().raw().saturating_sub(8));
                }
            }
            // (A screen that was dark is only lit: the pointer stays.)
            InputEvent::PointerMotion { .. } | InputEvent::PointerMotionAbsolute { .. } if self.unused.only_lights => {}
            InputEvent::PointerMotion { event } => {
                self.pointer_moves(event.delta(), event.delta_unaccel(), event.time());
            }
            InputEvent::PointerMotionAbsolute { event } => {
                let out = self.output_rect(self.main_screen());
                let pos = event.position_transformed(out.size) + out.loc.to_f64();
                // (What waits to be held is, before this motion, as before one by an amount.)
                self.hold_follow();
                self.pointer_to(pos, event.time());
            }
            InputEvent::PointerButton { event } => {
                if let Backend::Udev(u) = &mut self.backend {
                    let is_down = event.state() == smithay::backend::input::ButtonState::Pressed;
                    u.seat_input.button(event.device().sysname(), event.button_code(), is_down);
                }
                self.button_input(event.button_code(), event.state(), event.time());
            }
            InputEvent::PointerAxis { event } => {
                let axes = [Axis::Horizontal, Axis::Vertical];
                let device = event.device();
                let pad = (event.source() == smithay::backend::input::AxisSource::Finger).then(|| crate::edge_swipe::Pad {
                    device: device.sysname().to_string(),
                    is_natural: device.config_scroll_natural_scroll_enabled(),
                    said: None,
                });
                self.scroll_input(crate::scroll::Scroll {
                    pad,
                    source: event.source(),
                    amount: axes.map(|a| event.amount(a)),
                    v120: axes.map(|a| event.amount_v120(a)),
                    time: event.time(),
                    pace: event.time(),
                    is_cancelled: false,
                });
            }
            // Fingers resting on a touchpad (T449), or that spread, close or
            // turn (T1025; scroll.rs, Holds).
            InputEvent::GestureHoldBegin { event } => {
                self.gesture_input(event.device().sysname(), Kind::Hold, Step::Begin { fingers: event.fingers() }, event.time());
            }
            InputEvent::GestureHoldEnd { event } => {
                self.gesture_input(event.device().sysname(), Kind::Hold, Step::End { cancelled: event.cancelled() }, event.time());
            }
            InputEvent::GesturePinchBegin { event } => {
                self.gesture_input(event.device().sysname(), Kind::Pinch, Step::Begin { fingers: event.fingers() }, event.time());
            }
            InputEvent::GesturePinchUpdate { event } => {
                let step = Step::Change { by: [event.delta_x(), event.delta_y()], scale: event.scale(), turn: event.rotation() };
                self.gesture_input(event.device().sysname(), Kind::Pinch, step, event.time());
            }
            InputEvent::GesturePinchEnd { event } => {
                self.gesture_input(event.device().sysname(), Kind::Pinch, Step::End { cancelled: event.cancelled() }, event.time());
            }
            // Without the pointer's acceleration: the row goes with the fingers.
            InputEvent::GestureSwipeBegin { event } => self.swipe_begins(event.device().sysname(), event.fingers()),
            InputEvent::GestureSwipeUpdate { event } => {
                use smithay::reexports::input::event::gesture::GestureEventCoordinates;
                let by = [event.dx_unaccelerated(), event.dy_unaccelerated()].map(|v| v / crate::touchpad::UNITS_PER_MM);
                self.swipe_moves(event.device().sysname(), by, event.time());
            }
            InputEvent::GestureSwipeEnd { event } => self.swipe_lifts(event.device().sysname(), event.cancelled(), event.time()),
            // Our pads are off while the lid is shut (seat_input.rs).
            InputEvent::SwitchToggle { event } => {
                if SwitchToggleEvent::switch(&event) == Some(smithay::backend::input::Switch::Lid)
                    && let Backend::Udev(u) = &mut self.backend
                {
                    u.seat_input.lid(SwitchToggleEvent::state(&event) == smithay::backend::input::SwitchState::On);
                }
            }
            // A touchpad gets the values in force now (touchpad.rs, Pads).
            InputEvent::DeviceAdded { mut device } => {
                // A keyboard shows what is locked from the start, however late it comes.
                if device.has_capability(smithay::reexports::input::DeviceCapability::Keyboard)
                    && let Backend::Udev(u) = &mut self.backend
                {
                    device.led_update(self.seat.get_keyboard().unwrap().led_state().into());
                    u.keyboards.push(device.clone());
                }
                if let Some(applied) = self.touchpads.add(device) {
                    tracing::info!("touchpad added: {:?}", applied);
                }
            }
            InputEvent::DeviceRemoved { device } => {
                // A key held on it never sends its release: a system key's
                // repeat ends now (keys.rs, `key_repeat_start`), and so does
                // a choice of an app, with nothing switched (switcher.rs).
                if device.has_capability(smithay::reexports::input::DeviceCapability::Keyboard) {
                    self.key_repeat_stop();
                    self.switcher_cancel();
                }
                if let Backend::Udev(u) = &mut self.backend {
                    u.keyboards.retain(|k| *k != device);
                }
                self.activation.presses.all_up(std::time::Instant::now());
                self.hold_device_removed(device.sysname());
                self.touchpads.remove(&device);
                // A button held on a touchpad that is handed to our reader.
                if let Backend::Udev(u) = &mut self.backend {
                    for button in u.seat_input.gone(device.sysname()) {
                        let (state, time) = (smithay::backend::input::ButtonState::Released, smithay::backend::input::InputTime::now());
                        self.button_input(button, state, time);
                    }
                }
            }
            _ => {}
        }
    }

}

/// Whether an event is the person's doing (idle.rs), what we do nothing with
/// included. No `_` here: a kind the library adds is decided on first. (The
/// input library drops the kernel's repeats of a held key, and our own
/// repeat of a system key comes from no device.)
fn of_the_person(event: &InputEvent<LibinputInputBackend>) -> bool {
    use InputEvent as E;
    match event {
        E::DeviceAdded { .. } | E::DeviceRemoved { .. } | E::Special(_) => false,
        // (The input library's own type has a `switch` too.)
        E::SwitchToggle { event } => crate::idle::switch_counts(SwitchToggleEvent::switch(event), SwitchToggleEvent::state(event)),
        E::Keyboard { .. }
        | E::PointerMotion { .. }
        | E::PointerMotionAbsolute { .. }
        | E::PointerButton { .. }
        | E::PointerAxis { .. }
        | E::GestureSwipeBegin { .. }
        | E::GestureSwipeUpdate { .. }
        | E::GestureSwipeEnd { .. }
        | E::GesturePinchBegin { .. }
        | E::GesturePinchUpdate { .. }
        | E::GesturePinchEnd { .. }
        | E::GestureHoldBegin { .. }
        | E::GestureHoldEnd { .. }
        | E::TouchDown { .. }
        | E::TouchMotion { .. }
        | E::TouchUp { .. }
        | E::TouchCancel { .. }
        | E::TouchFrame { .. }
        | E::TabletToolAxis { .. }
        | E::TabletToolProximity { .. }
        | E::TabletToolTip { .. }
        | E::TabletToolButton { .. }
        | E::TabletPadButton { .. }
        | E::TabletPadRing { .. }
        | E::TabletPadStrip { .. } => true,
    }
}

impl Comp {
    /// The touchpads' settings changed now (the control socket's
    /// `set_touchpad`), applied to every touchpad there is.
    pub fn set_touchpad(&mut self, settings: crate::touchpad::Settings) {
        self.touchpads.set(settings);
        if let Backend::Udev(u) = &mut self.backend {
            u.seat_input.set_settings(crate::seat_input::pad_settings(settings));
        }
        tracing::info!("touchpad settings: {:?}", settings);
    }

    /// What the touchpads' settings did on each touchpad: its name, and for
    /// each setting true (taken), false (refused) or null (not offered).
    pub fn touchpad_devices(&self) -> Vec<(String, crate::touchpad::Applied)> {
        self.touchpads.each().map(|(d, a)| (d.name().to_string(), *a)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(t: Instant, ms: u64) -> Instant {
        t + Duration::from_millis(ms)
    }

    /// Only the removal of the card we opened ends us.
    #[test]
    fn only_our_own_card_going_takes_it_away() {
        let (ours, other) = (libc::makedev(226, 0), libc::makedev(226, 1));
        assert!(takes_away(&UdevEvent::Removed { device_id: ours }, ours));
        assert!(!takes_away(&UdevEvent::Removed { device_id: other }, ours));
        // The card that came in its place at the same path, coming and going.
        let path = PathBuf::from("/dev/dri/card0");
        assert!(!takes_away(&UdevEvent::Added { device_id: other, path }, ours));
        assert!(!takes_away(&UdevEvent::Changed { device_id: ours }, ours));
    }

    /// T443: a frame in flight when the pause comes is dropped with it, so
    /// that after the return nothing waits for its completion, and the
    /// first frame after the return is reported once, when it has been on
    /// the screen.
    #[test]
    fn a_frame_in_flight_is_dropped_with_the_pause() {
        let t = Instant::now();
        let mut f = Flip::default();
        f.queued(t);
        assert!(f.pending && f.line().is_none(), "no line before any return");
        assert!(f.paused(), "the frame in flight is reported dropped");
        assert!(!f.pending && f.queued_at.is_none());
        assert!(!f.paused(), "nothing is left to drop");

        f.returned(t);
        assert!(!f.pending, "nothing is waited for after the return");
        f.taken(at(t, 1));
        f.queued(at(t, 9));
        f.input(at(t, 10), at(t, 95), true);
        assert!(f.line().is_none(), "not before it is on the screen");
        f.completed(at(t, 16), &mut Shown::default());
        assert_eq!(
            f.line().as_deref(),
            Some(
                "the first frame after the session's return is on the screen, 16 ms after it \
                 (the card taken at 1, the frame queued at 9; the input devices opened from 10 to 95)"
            )
        );
        f.queued(at(t, 26));
        f.completed(at(t, 33), &mut Shown::default());
        assert!(f.line().is_none(), "once");
    }

    #[test]
    fn a_main_monitor_gone_while_behind_leaves_its_screen_dark_and_us_running() {
        use super::{Unmade, unmade};
        assert_eq!(unmade(true, true), Unmade::MainDark);
        assert_eq!(unmade(true, false), Unmade::Fails, "the manager's one screen: as before");
        assert_eq!(unmade(false, true), Unmade::Dark);
    }

    #[test]
    fn a_screen_is_tried_in_each_smaller_size_once_the_largest_first() {
        let modes = [((800, 600), 60), ((1920, 1080), 60), ((1024, 768), 60), ((2560, 1440), 60), ((1024, 768), 75)];
        let smaller = super::smaller_modes(&modes, (1920, 1080), |m| *m);
        assert_eq!(smaller, [((1024, 768), 75), ((800, 600), 60)]);
    }

    #[test]
    fn a_screen_lit_while_the_session_went_behind_is_neither_taken_up_nor_left_dark() {
        use super::{Lit, verdict};
        assert_eq!(verdict(true, Ok(())), Lit::Drop);
        assert_eq!(verdict(true, Err("not ours".into())), Lit::Drop);
        assert_eq!(verdict(false, Ok(())), Lit::TakeUp);
        assert_eq!(verdict(false, Err("no".into())), Lit::StaysDark("no".into()));
    }

    #[test]
    fn no_other_screen_is_set_up_before_the_main_ones_first_frame() {
        // A session started behind another, come to the front: the first frame is still to show.
        assert!(!super::follows_screens(true, true, true));
        assert!(super::follows_screens(true, true, false));
        assert!(!super::follows_screens(true, false, false), "behind, the card is not ours");
        assert!(!super::follows_screens(false, true, false), "the manager's one screen");
    }

    /// The output set up in the return: its first commit is the first frame
    /// (T1324). The line waits for the input devices, which come after it,
    /// and says so when they cannot be opened.
    #[test]
    fn the_first_setup_is_the_first_frame() {
        let t = Instant::now();
        let mut f = Flip::default();
        f.returned(t);
        f.taken(t);
        f.set_up(at(t, 20), &mut Shown::default());
        assert!(!f.pending, "its commit has been waited for");
        assert!(f.line().is_none(), "not before the input devices were asked for");
        f.input(at(t, 21), at(t, 22), false);
        let line = f.line().unwrap();
        assert!(line.contains("on the screen, 20 ms after it (the card taken at 0, the output set up with it for the first time;"), "{line}");
        assert!(line.contains("from 21 to 22, which FAILED"), "{line}");
    }

    /// The first frame after the return lost (no completion): the next one
    /// queued is the first again.
    #[test]
    fn a_lost_first_frame_is_reported_again() {
        let t = Instant::now();
        let mut f = Flip::default();
        f.returned(t);
        f.input(t, t, true);
        f.queued(t);
        assert!(f.lost());
        assert!(!f.pending && f.line().is_none());
        f.queued(t + FLIP_TIMEOUT);
        f.completed(t + FLIP_TIMEOUT * 2, &mut Shown::default());
        let line = f.line().unwrap();
        assert!(line.contains("2000 ms after it") && line.contains("queued at 1000"), "{line}");
        assert!(!f.lost(), "nothing in flight");
    }

    /// A pass that draws nothing after the return is reported once, and
    /// not after a frame has been queued.
    #[test]
    fn an_empty_pass_after_the_return_is_reported_once() {
        let t = Instant::now();
        let mut f = Flip::default();
        assert!(f.empty_pass().is_none(), "not before any return");
        f.returned(t);
        assert!(f.empty_pass().is_some());
        assert!(f.empty_pass().is_none());
        f.returned(t);
        f.queued(t);
        assert!(f.empty_pass().is_none());
    }

    /// The account service's word (T1276): at a start in front, after the first flip that
    /// completes and not when it is queued, and once.
    #[test]
    fn a_start_in_front_says_shown_1_once_its_frame_is_on_the_screen() {
        let t = Instant::now();
        let (mut f, mut word) = (Flip::default(), Shown::default());
        f.queued(t);
        assert_eq!(word.said, 0, "nothing at the queueing");
        assert_eq!(f.completed(t, &mut word), Some(1));
        f.queued(t);
        assert_eq!(f.completed(t, &mut word), None, "once");
    }

    /// T1631: the second buffer is filled with the early start's picture too, and that frame
    /// is not the finished one.
    #[test]
    fn nothing_is_said_while_the_early_picture_stands() {
        let t = Instant::now();
        let (mut f, mut word) = (Flip::default(), Shown::default());
        word.is_early = true;
        f.queued(t);
        assert_eq!(f.completed(t, &mut word), None, "the picture again");
        word.is_early = false;
        f.queued(t);
        assert_eq!(f.completed(t, &mut word), Some(1));
    }

    #[test]
    fn each_return_says_the_next_n_and_nothing_is_said_behind() {
        let t = Instant::now();
        let (mut f, mut word) = (Flip::default(), Shown::default());
        f.queued(t);
        assert_eq!(f.completed(t, &mut word), Some(1));
        for n in 2..4 {
            f.queued(t);
            assert!(f.paused());
            assert_eq!(word.said, n - 1, "nothing at the pause");
            assert_eq!(f.completed(t, &mut word), None, "a completion that comes behind");
            f.returned(t);
            word.returned();
            assert_eq!(f.completed(t, &mut word), None, "a completion with nothing queued since the return");
            f.queued(t);
            assert_eq!(f.completed(t, &mut word), Some(n));
        }
        // The output set up in a return, for a session started behind.
        word.returned();
        assert_eq!(f.set_up(t, &mut word), Some(4));
    }

    #[test]
    fn a_lost_frame_says_nothing_and_the_next_one_does() {
        let t = Instant::now();
        let (mut f, mut word) = (Flip::default(), Shown::default());
        f.queued(t);
        assert!(f.lost());
        assert_eq!(f.completed(t, &mut word), None);
        f.queued(t);
        assert_eq!(f.completed(t, &mut word), Some(1));
    }

    #[test]
    fn of_two_screens_the_first_to_show_a_frame_speaks_for_both() {
        let t = Instant::now();
        let (mut one, mut two, mut word) = (Flip::default(), Flip::default(), Shown::default());
        one.queued(t);
        two.queued(t);
        assert_eq!(two.completed(t, &mut word), Some(1));
        assert_eq!(one.completed(t, &mut word), None);
    }

    /// The watchdog waits out what is left of the timeout from the queue,
    /// and nothing once it has passed.
    #[test]
    fn the_watchdog_counts_from_the_queue() {
        let t = Instant::now();
        let mut f = Flip::default();
        assert_eq!(f.watchdog_wait(t), FLIP_TIMEOUT);
        f.queued(t);
        assert_eq!(f.watchdog_wait(t + Duration::from_millis(400)), Duration::from_millis(600));
        assert_eq!(f.watchdog_wait(t + FLIP_TIMEOUT * 2), Duration::ZERO);
    }
}
