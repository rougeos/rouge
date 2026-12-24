//! The screen: one DRM device, its first connected connector at its
//! preferred mode, frames driven by page flips; the seat from logind
//! through libseat; input from libinput.
//!
//! Follows the shape of Smithay's `anvil` example (`anvil/src/udev.rs`, MIT,
//! Copyright (c) 2017 Victor Berger and Smithay contributors) and of the
//! earlier proof, reduced to one output: no hot-plug, no second GPU.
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

use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::{
            Fourcc, Modifier,
            dumb::DumbAllocator,
            format::FormatSet,
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
        },
        drm::{
            DrmDevice, DrmDeviceFd, DrmEvent, DrmEventMetadata, DrmEventTime, DrmNode,
            NodeType,
            compositor::{FrameFlags, PrimaryPlaneElement},
            exporter::gbm::GbmFramebufferExporter,
            output::{DrmOutput, DrmOutputManager, DrmOutputRenderElements},
        },
        egl::{EGLContext, EGLDevice, EGLDisplay},
        input::{
            AbsolutePositionEvent, Axis, Event, GestureBeginEvent, GestureEndEvent, GesturePinchUpdateEvent, InputEvent, KeyboardKeyEvent,
            PointerAxisEvent, PointerButtonEvent, PointerMotionEvent, SwitchToggleEvent,
        },
        libinput::{LibinputInputBackend, LibinputSessionInterface},
        renderer::{ImportDma, gles::GlesRenderer, pixman::PixmanRenderer},
        session::{Event as SessionEvent, Session, libseat::LibSeatSession},
        udev::{all_gpus, primary_gpu},
    },
    desktop::utils::OutputPresentationFeedback,
    input::keyboard::FilterResult,
    output::Mode,
    reexports::{
        calloop::{
            LoopHandle, RegistrationToken,
            timer::{TimeoutAction, Timer},
        },
        drm::control::{Device as _, ModeTypeFlags, connector, crtc},
        input::Libinput,
        rustix::fs::OFlags,
        wayland_protocols::wp::presentation_time::server::wp_presentation_feedback,
    },
    utils::{DeviceFd, Physical, SERIAL_COUNTER, Size},
    wayland::presentation::Refresh,
};

use crate::{
    backend::{Backend, RendererChoice},
    render::{BG, OutElem, ShrinkCache, compose_gles, compose_pixman},
    scene_input,
    scroll::{Kind, Step},
    state::Comp,
};

type Feedback = Option<OutputPresentationFeedback>;
type GbmOut = DrmOutput<GbmAllocator<DrmDeviceFd>, GbmFramebufferExporter<DrmDeviceFd>, Feedback, DrmDeviceFd>;
type GbmManager = DrmOutputManager<GbmAllocator<DrmDeviceFd>, GbmFramebufferExporter<DrmDeviceFd>, Feedback, DrmDeviceFd>;
type DumbOut = DrmOutput<DumbAllocator, DrmDeviceFd, Feedback, DrmDeviceFd>;
type DumbManager = DrmOutputManager<DumbAllocator, DrmDeviceFd, Feedback, DrmDeviceFd>;

/// The screen's buffers: GBM for OpenGL ES; dumb buffers for pixman, which
/// are linear by definition (a plane that names no modifiers, as
/// virtio-gpu's, makes GBM allocate with an implicit one, which pixman
/// refuses to map).
pub enum Screen {
    Gbm { manager: GbmManager, output: GbmOut },
    Dumb { manager: DumbManager, output: DumbOut },
}

/// The same call on either kind of screen.
macro_rules! on_screen {
    ($screen:expr, |$m:ident, $o:ident| $body:expr) => {
        match $screen {
            Screen::Gbm { manager: $m, output: $o } => $body,
            Screen::Dumb { manager: $m, output: $o } => $body,
        }
    };
}

// One value for the life of the process: boxing a variant buys nothing.
#[allow(clippy::large_enum_variant)]
pub enum ScreenRenderer {
    Gles(GlesRenderer),
    Pixman(PixmanRenderer),
}

pub struct Udev {
    pub session: LibSeatSession,
    pub screen: Screen,
    pub renderer: ScreenRenderer,
    pub libinput: Libinput,
    /// The DRM render node of a hardware GPU; none on a software path.
    pub render_node: Option<DrmNode>,
    pub renderer_desc: String,
    pub device_path: String,
    pub connector_name: String,
    pub mode_size: Size<i32, Physical>,
    /// The frame in flight, and the session's return.
    flip: Flip,
    /// The timer that gives up on the frame in flight's completion: armed
    /// when the frame is queued, removed at its completion and at a pause.
    flip_watchdog: Option<RegistrationToken>,
    /// Failed attempts to take the screen and input back after a pause.
    resume_tries: u32,
    /// The session is active: we hold the screen.
    pub active: bool,
    /// The shrink way's picture (render.rs).
    pub shrink: ShrinkCache,
}

impl Udev {
    /// Every connector's display properties, with the CRTC and plane we
    /// drive named (display_props.rs). Queries only.
    pub fn display_properties(&self) -> serde_json::Value {
        on_screen!(&self.screen, |m, o| {
            let ours = (o.crtc(), o.with_compositor(|c| c.plane()));
            let mut v = crate::display_props::report(m.device(), Some(ours));
            v["active"] = serde_json::json!(self.active);
            v
        })
    }
}

/// How long a queued frame's page flip may take before it is given up.
const FLIP_TIMEOUT: Duration = Duration::from_secs(1);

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
    /// The session came back at this time; cleared when the first frame
    /// after it is on the screen.
    resumed: Option<Instant>,
    /// The first frame after the return has been queued (its line written).
    resumed_queued: bool,
    /// A pass after the return found nothing to draw (its line written).
    resumed_empty: bool,
}

impl Flip {
    /// A frame was queued for a page flip now. The line to write if it is
    /// the first after the session's return.
    fn queued(&mut self, now: Instant) -> Option<String> {
        self.pending = true;
        self.queued_at = Some(now);
        let at = self.resumed.filter(|_| !self.resumed_queued)?;
        self.resumed_queued = true;
        Some(format!("the first frame after the session's return is queued, {} ms after it", ms(now, at)))
    }

    /// The page flip completed. The line to write if it was the first frame
    /// after the session's return.
    fn completed(&mut self, now: Instant) -> Option<String> {
        self.pending = false;
        self.queued_at = None;
        let at = self.resumed.filter(|_| self.resumed_queued)?;
        *self = Flip::default();
        Some(format!("the first frame after the session's return is on the screen, {} ms after it", ms(now, at)))
    }

    /// A pass found nothing to draw. The line to write, once, if no frame
    /// has been queued since the session's return.
    fn empty_pass(&mut self) -> Option<String> {
        if self.resumed.is_none() || self.resumed_queued || self.resumed_empty {
            return None;
        }
        self.resumed_empty = true;
        Some("a pass after the session's return found nothing to draw".to_string())
    }

    /// The frame in flight will not complete. False if there was none.
    fn lost(&mut self) -> bool {
        let was = self.pending;
        self.pending = false;
        self.queued_at = None;
        // The next frame queued is the first after the return again.
        self.resumed_queued = false;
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

    /// The session is ours again now.
    fn resumed(&mut self, now: Instant) {
        *self = Flip { resumed: Some(now), ..Flip::default() };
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

/// Arm the watchdog of the frame in flight, if it is not armed.
fn arm_flip_watchdog(u: &mut Udev, handle: &LoopHandle<'static, Comp>) {
    if u.flip_watchdog.is_some() || !u.flip.pending {
        return;
    }
    u.flip_watchdog = handle
        .insert_source(Timer::from_duration(u.flip.watchdog_wait(Instant::now())), |_, _, state| {
            if let Backend::Udev(u) = &mut state.backend {
                u.flip_watchdog = None;
            }
            state.flip_lost("no page flip completion in 1 s");
            TimeoutAction::Drop
        })
        .ok();
    if u.flip_watchdog.is_none() {
        tracing::warn!("cannot arm the page flip watchdog: tried again at the next frame asked for");
    }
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
    crtc: crtc::Handle,
    connector: connector::Handle,
    drm_mode: smithay::reexports::drm::control::Mode,
    pub mode: Mode,
    pub connector_name: String,
    /// The panel's pixels, physical size (from the EDID, through the
    /// kernel) and kind, for the default scale (scale.rs).
    pub panel: crate::scale::Panel,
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

/// Take the seat from logind, open the screen's card and pick its first
/// connected connector at its preferred mode.
pub fn open(choice: RendererChoice, device: Option<&Path>) -> Result<UdevOpen, crate::Failure> {
    let (mut session, session_notifier) = LibSeatSession::new().map_err(|e| crate::Failure {
        code: crate::EXIT_NO_SEAT,
        msg: format!("cannot take the seat from logind through libseat: {e}"),
    })?;
    let seat = session.seat();
    let path = match device {
        Some(p) => p.to_path_buf(),
        None => {
            let cards = all_gpus(&seat).unwrap_or_default();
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
    let (drm, drm_notifier) = DrmDevice::new(fd.clone(), false).map_err(|e| format!("DRM device: {e}"))?;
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
        let mut renderer = unsafe { GlesRenderer::new(context) }.map_err(|e| format!("GLES renderer: {e}"))?;
        let name = gl_name(&mut renderer);
        // A software EGL device (llvmpipe) is allowed on purpose: a VM has
        // no other. It has no render node, so dmabuf is not offered.
        let node = if software {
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

    let res = drm.resource_handles().map_err(|e| format!("DRM resources: {e}"))?;
    let mut found = None;
    for &conn in res.connectors() {
        let Ok(info) = drm.get_connector(conn, false) else { continue };
        if info.state() != connector::State::Connected || info.modes().is_empty() {
            continue;
        }
        // The CRTC already driving this connector if there is one (keeps
        // the picture), else the first its encoders allow.
        let current = info.current_encoder().and_then(|e| drm.get_encoder(e).ok()).and_then(|e| e.crtc());
        let crtc = current.or_else(|| {
            info.encoders()
                .iter()
                .filter_map(|&e| drm.get_encoder(e).ok())
                .flat_map(|e| res.filter_crtcs(e.possible_crtcs()))
                .next()
        });
        if let Some(crtc) = crtc {
            found = Some((info, crtc));
            break;
        }
    }
    let (info, crtc) = found.ok_or("no connected connector with a usable CRTC")?;
    let drm_mode =
        info.modes().iter().find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED)).copied().unwrap_or(info.modes()[0]);
    let connector_name = format!("{}-{}", info.interface().as_str(), info.interface_id());
    // A laptop's own panel: eDP, LVDS or DSI (D208's two densities).
    let internal = matches!(info.interface(), connector::Interface::EmbeddedDisplayPort | connector::Interface::LVDS | connector::Interface::DSI);
    let (w, h) = drm_mode.size();
    let panel = crate::scale::Panel { px: (w as i32, h as i32), mm: info.size(), internal };
    tracing::info!(connector = %connector_name, mm = ?info.size(), internal, "the panel");
    tracing::info!(connector = %connector_name, mode = ?drm_mode, renderer = %renderer_desc, "the screen");

    Ok(UdevOpen {
        session,
        session_notifier,
        drm,
        drm_notifier,
        gbm,
        renderer,
        render_node,
        renderer_desc,
        device_path: path.display().to_string(),
        crtc,
        connector: info.handle(),
        drm_mode,
        mode: Mode::from(drm_mode),
        connector_name,
        panel,
    })
}

impl UdevOpen {
    /// Which screen it is, by what it says of itself (its EDID).
    pub fn screen(&self) -> crate::places::Screen {
        crate::display_props::edid_of(&self.drm, self.connector).map(|b| crate::display_props::screen(&b)).unwrap_or_default()
    }
}

/// What to draw with when the only EGL device is a software one (a VM).
/// Measured in T236 (see README.md, "Software rendering").
const SOFTWARE_DEFAULT: RendererChoice = RendererChoice::Pixman;

fn pixman() -> Result<PixmanRenderer, String> {
    PixmanRenderer::new().map_err(|e| format!("pixman: {e}"))
}

impl UdevOpen {
    /// Set up the DRM output and the event sources (page flips, the
    /// session, libinput).
    pub fn start(self, output: &smithay::output::Output, handle: &LoopHandle<'static, Comp>) -> Result<Udev, String> {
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
            crtc,
            connector,
            drm_mode,
            connector_name,
            ..
        } = self;
        // Opaque first: nothing is behind the primary plane.
        let color_formats = [Fourcc::Xrgb8888, Fourcc::Xbgr8888, Fourcc::Argb8888, Fourcc::Abgr8888];
        let screen = match &mut renderer {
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
                let mut manager: GbmManager = DrmOutputManager::new(drm, allocator, exporter, Some(gbm), color_formats, formats);
                let output = manager
                    .lock()
                    .initialize_output::<_, OutElem<GlesRenderer>>(crtc, drm_mode, &[connector], output, None, r, &DrmOutputRenderElements::default())
                    .map_err(|e| format!("DRM output: {e:?}"))?;
                Screen::Gbm { manager, output }
            }
            ScreenRenderer::Pixman(r) => {
                let allocator = DumbAllocator::new(drm.device_fd().clone());
                let exporter = drm.device_fd().clone();
                let formats: FormatSet = r
                    .dmabuf_formats()
                    .iter()
                    .map(|f| smithay::backend::allocator::Format { code: f.code, modifier: Modifier::Linear })
                    .collect();
                let mut manager: DumbManager = DrmOutputManager::new(drm, allocator, exporter, Some(gbm), color_formats, formats);
                let output = manager
                    .lock()
                    .initialize_output::<_, OutElem<PixmanRenderer>>(crtc, drm_mode, &[connector], output, None, r, &DrmOutputRenderElements::default())
                    .map_err(|e| format!("DRM output: {e:?}"))?;
                Screen::Dumb { manager, output }
            }
        };

        handle
            .insert_source(drm_notifier, |event, meta, state| match event {
                DrmEvent::VBlank(_) => state.on_vblank(meta),
                DrmEvent::Error(e) => {
                    tracing::error!("DRM: {e:?}");
                    // A completion may never come for the frame in flight.
                    state.flip_lost("a DRM error");
                }
            })
            .map_err(|e| format!("DRM events: {e}"))?;

        let mut libinput = Libinput::new_with_udev::<LibinputSessionInterface<LibSeatSession>>(session.clone().into());
        libinput.udev_assign_seat(&session.seat()).map_err(|_| "libinput: cannot assign the seat".to_string())?;
        handle
            .insert_source(LibinputInputBackend::new(libinput.clone()), |event, _, state| state.on_input(event))
            .map_err(|e| format!("libinput events: {e}"))?;
        handle
            .insert_source(session_notifier, |event, _, state| state.on_session(event))
            .map_err(|e| format!("session events: {e}"))?;

        let mode_size = Size::from((drm_mode.size().0 as i32, drm_mode.size().1 as i32));
        let active = session.is_active();
        Ok(Udev {
            session,
            screen,
            renderer,
            libinput,
            render_node,
            renderer_desc,
            device_path,
            connector_name,
            mode_size,
            flip: Flip::default(),
            flip_watchdog: None,
            resume_tries: 0,
            // Started on another VT, the session is not ours yet: its
            // activation draws the first frame.
            active,
            shrink: ShrinkCache::default(),
        })
    }
}

impl Udev {
    /// The next frame drawn in full (a change of scale).
    pub fn redraw_all(&mut self) {
        on_screen!(&mut self.screen, |_m, o| o.reset_buffers());
        self.shrink.reset();
    }
}

impl Comp {
    pub fn render_udev(&mut self) {
        let Backend::Udev(u) = &mut self.backend else { return };
        if !u.active {
            // The session's return draws it.
            return;
        }
        if u.flip.pending {
            // The page flip's completion draws it; if none comes, the
            // watchdog does (armed when the frame was queued).
            arm_flip_watchdog(u, &self.handle);
            return;
        }
        // Before the scene is prepared: what asks for another frame meanwhile
        // (the painter's new set, taken up as the pieces shown change) is not
        // undone (T867).
        self.dirty = false;
        let t = Instant::now();
        self.before_frame();
        let pointer = self.scene_pointer();
        let input = scene_input!(self, pointer);
        let Backend::Udev(u) = &mut self.backend else { return };
        let (mut failed, mut spared) = (None, None);
        let result = match (&mut u.renderer, &mut u.screen) {
            (ScreenRenderer::Gles(r), Screen::Gbm { output, .. }) => {
                let mut c = compose_gles(r, &input, &mut u.shrink, true);
                failed = c.failed.take();
                let inner = c.inner.take();
                if c.whole {
                    output.reset_buffers();
                }
                let res;
                (res, spared) = crate::render::draw_sparing(&mut c.elems, |elems| {
                    output
                        .render_frame(r, elems, BG, FrameFlags::DEFAULT)
                        .map(|f| {
                            // Without usable fences, the frame must be finished
                            // before it is queued for scan-out.
                            if f.needs_sync()
                                && let PrimaryPlaneElement::Swapchain(e) = &f.primary_element
                                && e.sync.wait().is_err()
                            {
                                tracing::warn!("waiting for the frame's rendering was interrupted");
                            }
                            (!f.is_empty, f.states)
                        })
                        .map_err(|e| format!("{e:?}"))
                });
                res.map(|(d, st)| (d, crate::render::merged(st, inner)))
            }
            (ScreenRenderer::Pixman(r), Screen::Dumb { output, .. }) => {
                // SAFETY: `c` lives only in this arm: its elements go to this
                // frame's `render_frame`, which keeps no texture of them
                // (the picture's element has no storage to scan out; the
                // damage tracker keeps ids and commits), and it is dropped
                // before `u.shrink` is used again.
                let mut c = unsafe { compose_pixman(r, &input, &mut u.shrink, true) };
                failed = c.failed.take();
                let inner = c.inner.take();
                if c.whole {
                    output.reset_buffers();
                }
                let res;
                (res, spared) = crate::render::draw_sparing(&mut c.elems, |elems| {
                    output.render_frame(r, elems, BG, FrameFlags::DEFAULT).map(|f| (!f.is_empty, f.states)).map_err(|e| format!("{e:?}"))
                });
                res.map(|(d, st)| (d, crate::render::merged(st, inner)))
            }
            _ => Err("renderer and screen do not match".to_string()),
        };
        self.frames.sharp = u.shrink.sharp_seen();
        if let Some(why) = spared {
            self.frame_spared(&why);
        }
        if let Some(why) = failed {
            self.shrink_failed(why);
            // The next frame, at the exact scale; a failed frame's own retry
            // keeps its backoff (frame_failed).
            if result.is_ok() {
                self.schedule_redraw();
            }
        }
        let (drawn, states) = match result {
            Ok(v) => v,
            Err(e) => {
                self.frame_failed(&format!("render: {e}"));
                return;
            }
        };
        self.update_primary_outputs(&states);
        if drawn {
            let feedback = self.take_feedback(&states);
            let Backend::Udev(u) = &mut self.backend else { return };
            match on_screen!(&mut u.screen, |_m, o| o.queue_frame(Some(feedback)).map_err(|e| format!("{e:?}"))) {
                Ok(()) => {
                    if let Some(line) = u.flip.queued(Instant::now()) {
                        tracing::info!("{line}");
                    }
                    self.launcher.queued(&states);
                    // Armed now, not at the next frame asked for: on an idle
                    // screen there may be none, and a completion that never
                    // comes would leave the screen as it is, without a word.
                    arm_flip_watchdog(u, &self.handle);
                }
                Err(e) => {
                    self.frame_failed(&format!("queue frame: {e}"));
                    return;
                }
            }
        }
        if drawn {
            let (ms, hw) = (self.ms_since_start(), self.has_window());
            self.frames.drawn(ms, t.elapsed(), hw);
        } else {
            self.frames.empty += 1;
            if let Backend::Udev(u) = &mut self.backend
                && let Some(line) = u.flip.empty_pass()
            {
                tracing::info!("{line}");
            }
        }
        self.after_frame(drawn);
    }

    fn on_vblank(&mut self, meta: &mut Option<DrmEventMetadata>) {
        let frame = self.frame_duration();
        // With no time from the hardware, when the frame's pass began: not
        // now, which some virtual screens make the moment its drawing ended.
        let began = self.pass_began;
        let (time, flags) = match meta.as_ref().map(|m| m.time) {
            Some(DrmEventTime::Monotonic(tp)) if !tp.is_zero() => (
                tp.into(),
                wp_presentation_feedback::Kind::Vsync
                    | wp_presentation_feedback::Kind::HwClock
                    | wp_presentation_feedback::Kind::HwCompletion,
            ),
            _ => (began, wp_presentation_feedback::Kind::Vsync),
        };
        self.last_refresh_us = flags.contains(wp_presentation_feedback::Kind::HwClock).then(|| std::time::Duration::from(time).as_micros() as u64);
        let seq = meta.as_ref().map(|m| m.sequence).unwrap_or(0) as u64;
        let Backend::Udev(u) = &mut self.backend else { return };
        match on_screen!(&mut u.screen, |_m, o| o.frame_submitted().map_err(|e| format!("{e:?}"))) {
            Ok(fb) => {
                if let Some(Some(mut fb)) = fb {
                    fb.presented(time, Refresh::fixed(frame), seq, flags);
                }
                self.launcher.on_screen(time.into());
            }
            Err(e) => tracing::warn!("frame submitted: {e:?}"),
        }
        if let Some(line) = u.flip.completed(Instant::now()) {
            tracing::info!("{line}");
        }
        if let Some(t) = u.flip_watchdog.take() {
            self.handle.remove(t);
        }
        self.frames.flips += 1;
        if self.frames.first_flip_ms.is_none() {
            self.frames.first_flip_ms = Some(self.ms_since_start());
        }
        if self.dirty {
            self.render();
        }
    }

    /// The frame in flight will not complete (an error, or no completion
    /// in time): count it as done, reset the CRTC's state so the next
    /// commit sets it again, and draw.
    fn flip_lost(&mut self, why: &str) {
        let Backend::Udev(u) = &mut self.backend else { return };
        let after_return = u.flip.resumed.is_some();
        if !u.flip.lost() {
            return;
        }
        let which = if after_return { ", the first frame after the session's return" } else { "" };
        tracing::warn!("page flip lost ({why}{which}): drawing again");
        if let Some(t) = u.flip_watchdog.take() {
            self.handle.remove(t);
        }
        let done = on_screen!(&mut u.screen, |_m, o| o.with_compositor(|c| {
            let _ = c.reset_state();
            c.frame_submitted().map_err(|e| format!("{e:?}"))
        }));
        if let Ok(Some(Some(mut fb))) = done {
            fb.discarded();
        }
        self.schedule_redraw();
    }

    fn on_session(&mut self, event: SessionEvent) {
        match event {
            SessionEvent::PauseSession => {
                // Held keys and grabs end with the pause: their releases
                // would never come.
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
                self.key_fates.clear();
                self.key_repeat_stop();
                // Caps Lock as the keyboard holds it after those releases.
                let caps = kb.modifier_state().caps_lock;
                self.feed_caps_lock(caps);
                kb.unset_grab(self);
                self.opening_over("the session pauses");
                let pointer = self.seat.get_pointer().unwrap();
                pointer.unset_grab(self, SERIAL_COUNTER.next_serial(), time);
                // A hold in progress too, its end would never come
                // (scroll.rs): after the grab, through the default one.
                self.cancel_hold();
                let Backend::Udev(u) = &mut self.backend else { return };
                u.active = false;
                u.resume_tries = 0;
                u.libinput.suspend();
                on_screen!(&mut u.screen, |m, _o| m.pause());
                // A frame in flight is dropped with the pause, in Smithay
                // too: its completion may never come once the console has
                // the screen, and Smithay would hold the first frame after
                // the return back until it did (T443). A completion that
                // does come in the pause then finds nothing pending.
                let in_ours = u.flip.paused();
                if let Some(t) = u.flip_watchdog.take() {
                    self.handle.remove(t);
                }
                let pending = on_screen!(&mut u.screen, |_m, o| o.frame_submitted().map_err(|e| format!("{e:?}")));
                let in_smithay = matches!(pending, Ok(Some(_)));
                if let Ok(Some(Some(mut fb))) = pending {
                    fb.discarded();
                }
                tracing::info!(
                    frame_in_flight_dropped = in_ours || in_smithay,
                    "session paused: the screen and input are given back"
                );
                self.keep_awake_look();
            }
            SessionEvent::ActivateSession => {
                tracing::info!("session active again");
                self.resume();
            }
        }
    }

    /// Take the screen and input back. What fails is tried again, after
    /// 100 ms, doubling to 2 s, while the session stays active.
    fn resume(&mut self) {
        let Backend::Udev(u) = &mut self.backend else { return };
        if !u.session.is_active() || u.active {
            return;
        }
        let input = u.libinput.resume().is_ok();
        // Activating re-reads the CRTC's state from the kernel (the console
        // may have changed it) and makes the next frame a full commit.
        //
        // The manager's lock (`m.lock()`) holds the write side of the lock
        // every output call takes for reading (`with_compositor`): it must
        // end before any call on `o`, so its result is bound first. Held
        // through a `match` on it, it blocked the compositor for ever at
        // every return of the session (T443).
        let screen = on_screen!(&mut u.screen, |m, o| {
            let activated = m.lock().activate(false);
            activated.map_err(|e| e.to_string()).map(|()| {
                o.reset_buffers();
                o.with_compositor(|c| {
                    let s = c.surface();
                    (s.commit_pending(), s.current_mode(), s.pending_mode())
                })
            })
        });
        if input && let Ok((modeset, kernel, ours)) = &screen {
            let kernel_state = if *modeset {
                format!("differs from ours (its mode {}, ours {}): the first frame sets the mode", mode_name(kernel), mode_name(ours))
            } else {
                "is ours: the first frame is a page flip".to_string()
            };
            tracing::info!(
                "session taken back: input resumed, the screen activated, every buffer drawn again; the kernel's state of {} {kernel_state}",
                u.connector_name
            );
            // The shrink way's picture drawn whole at the first frame back,
            // as the screen's buffers are.
            u.shrink.reset();
            u.active = true;
            u.resume_tries = 0;
            u.flip.resumed(Instant::now());
            if let Some(t) = u.flip_watchdog.take() {
                self.handle.remove(t);
            }
            self.schedule_redraw();
            // Not the person's input (idle.rs): a service can bring this
            // console back, at a wake for one. The first device event is.
            return;
        }
        u.resume_tries = u.resume_tries.saturating_add(1);
        let delay = (Duration::from_millis(100) * (1u32 << u.resume_tries.min(5))).min(Duration::from_secs(2));
        tracing::warn!(
            "taking the session back failed (input {}, screen {:?}); again in {delay:?}",
            if input { "ok" } else { "failed" },
            screen
        );
        let _ = self.handle.insert_source(Timer::from_duration(delay), |_, _, state| {
            state.resume();
            TimeoutAction::Drop
        });
    }

    fn on_input(&mut self, event: InputEvent<LibinputInputBackend>) {
        if of_the_person(&event) {
            self.person_input();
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
                let vt = self.key_input(event.key_code(), event.state(), event.time());
                if let Some(vt) = vt.filter(|v| *v > 0)
                    && let Backend::Udev(u) = &mut self.backend
                    && let Err(e) = u.session.change_vt(vt)
                {
                    tracing::warn!("switch to VT {vt}: {e}");
                }
            }
            InputEvent::PointerMotion { event } => {
                let out = self.output_rect();
                let pointer = self.seat.get_pointer().unwrap();
                let mut pos = pointer.current_location() + event.delta();
                pos.x = pos.x.clamp(0.0, (out.size.w - 1).max(0) as f64);
                pos.y = pos.y.clamp(0.0, (out.size.h - 1).max(0) as f64);
                self.pointer_to(pos, event.time());
            }
            InputEvent::PointerMotionAbsolute { event } => {
                let out = self.output_rect();
                let pos = event.position_transformed(out.size) + out.loc.to_f64();
                self.pointer_to(pos, event.time());
            }
            InputEvent::PointerButton { event } => {
                self.button_input(event.button_code(), event.state(), event.time());
            }
            InputEvent::PointerAxis { event } => {
                let axes = [Axis::Horizontal, Axis::Vertical];
                self.scroll_input(crate::scroll::Scroll {
                    source: event.source(),
                    amount: axes.map(|a| event.amount(a)),
                    v120: axes.map(|a| event.amount_v120(a)),
                    time: event.time(),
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
            // A touchpad gets the values in force now (touchpad.rs, Pads).
            InputEvent::DeviceAdded { device } => {
                if let Some(applied) = self.touchpads.add(device) {
                    tracing::info!("touchpad added: {:?}", applied);
                }
            }
            InputEvent::DeviceRemoved { device } => {
                // A key held on it never sends its release: a system key's
                // repeat ends now (state.rs, `key_repeat_start`).
                if device.has_capability(smithay::reexports::input::DeviceCapability::Keyboard) {
                    self.key_repeat_stop();
                }
                self.hold_device_removed(device.sysname());
                self.touchpads.remove(&device);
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

    /// T443: a frame in flight when the pause comes is dropped with it, so
    /// that after the return nothing waits for its completion, and the
    /// first frame after the return is reported when it is queued and when
    /// it is on the screen, once each.
    #[test]
    fn a_frame_in_flight_is_dropped_with_the_pause() {
        let t = Instant::now();
        let mut f = Flip::default();
        assert!(f.queued(t).is_none(), "no line before any return");
        assert!(f.pending);
        assert!(f.paused(), "the frame in flight is reported dropped");
        assert!(!f.pending && f.queued_at.is_none());
        assert!(!f.paused(), "nothing is left to drop");

        let back = t + Duration::from_secs(2);
        f.resumed(back);
        assert!(!f.pending, "nothing is waited for after the return");
        let line = f.queued(back + Duration::from_millis(16)).expect("the first frame queued is reported");
        assert!(line.contains("queued, 16 ms after it"), "{line}");
        assert!(f.queued(back + Duration::from_millis(20)).is_none(), "once");
        let line = f.completed(back + Duration::from_millis(33)).expect("its completion is reported");
        assert!(line.contains("on the screen, 33 ms after it"), "{line}");
        assert!(!f.pending && f.resumed.is_none());
        assert!(f.queued(back + Duration::from_millis(50)).is_none());
        assert!(f.completed(back + Duration::from_millis(66)).is_none());
    }

    /// The first frame after the return lost (no completion): the next one
    /// queued is reported as the first again.
    #[test]
    fn a_lost_first_frame_is_reported_again() {
        let t = Instant::now();
        let mut f = Flip::default();
        f.resumed(t);
        assert!(f.queued(t).is_some());
        assert!(f.lost());
        assert!(!f.pending && f.resumed.is_some());
        assert!(f.queued(t + FLIP_TIMEOUT).is_some(), "the next frame is the first again");
        assert!(f.completed(t + FLIP_TIMEOUT * 2).is_some());
        assert!(!f.lost(), "nothing in flight");
    }

    /// A pass that draws nothing after the return is reported once, and
    /// not after a frame has been queued.
    #[test]
    fn an_empty_pass_after_the_return_is_reported_once() {
        let t = Instant::now();
        let mut f = Flip::default();
        assert!(f.empty_pass().is_none(), "not before any return");
        f.resumed(t);
        assert!(f.empty_pass().is_some());
        assert!(f.empty_pass().is_none());
        f.resumed(t);
        assert!(f.queued(t).is_some());
        assert!(f.empty_pass().is_none());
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
