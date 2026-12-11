//! The smallest DRM/KMS backend: one GPU, one connector, page-flip driven
//! frames, libinput for keyboard and pointer. Started with `--kms`.
//!
//! Follows the structure of Smithay's `anvil` example (`anvil/src/udev.rs`,
//! MIT, Copyright (c) 2017 Victor Berger and Smithay contributors), reduced
//! to a single output with no hot-plug, no multi-GPU, no cursor plane use
//! and no direct scan-out tuning.

use smithay::{
    backend::{
        allocator::{
            Fourcc,
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
        },
        drm::{
            DrmDevice, DrmDeviceFd, DrmEvent, DrmNode, NodeType,
            compositor::FrameFlags,
            exporter::gbm::GbmFramebufferExporter,
            output::{DrmOutput, DrmOutputManager, DrmOutputRenderElements},
        },
        egl::{EGLContext, EGLDevice, EGLDisplay},
        input::{
            AbsolutePositionEvent, Axis, ButtonState, Event, InputEvent, KeyboardKeyEvent,
            PointerAxisEvent, PointerButtonEvent, PointerMotionEvent,
        },
        libinput::{LibinputInputBackend, LibinputSessionInterface},
        renderer::gles::GlesRenderer,
        session::{Event as SessionEvent, Session, libseat::LibSeatSession},
        udev::{all_gpus, primary_gpu},
    },
    input::{
        keyboard::FilterResult,
        pointer::{AxisFrame, ButtonEvent, MotionEvent},
    },
    output::{Mode, Output},
    reexports::{
        calloop::LoopHandle,
        drm::control::{Device as _, ModeTypeFlags, connector, crtc},
        input::Libinput,
        rustix::fs::OFlags,
    },
    utils::{DeviceFd, Point, SERIAL_COUNTER},
};

use crate::{render::OutElem, state::Comp};

pub type Out = DrmOutput<GbmAllocator<DrmDeviceFd>, GbmFramebufferExporter<DrmDeviceFd>, (), DrmDeviceFd>;
type Manager = DrmOutputManager<GbmAllocator<DrmDeviceFd>, GbmFramebufferExporter<DrmDeviceFd>, (), DrmDeviceFd>;

/// Everything the running KMS backend keeps.
pub struct Kms {
    pub session: LibSeatSession,
    pub manager: Manager,
    pub output: Out,
    pub libinput: Libinput,
    /// A frame was queued and its page flip has not completed yet.
    pub flip_pending: bool,
    /// The session is active (we own the display).
    pub active: bool,
    pub connector_name: String,
    pub frames_flipped: u64,
}

/// What `open` finds before the compositor state exists.
pub struct KmsOpen {
    pub session: LibSeatSession,
    session_notifier: smithay::backend::session::libseat::LibSeatSessionNotifier,
    drm: DrmDevice,
    drm_notifier: smithay::backend::drm::DrmDeviceNotifier,
    gbm: GbmDevice<DrmDeviceFd>,
    render_node: Option<DrmNode>,
    crtc: crtc::Handle,
    connector: connector::Handle,
    drm_mode: smithay::reexports::drm::control::Mode,
    pub mode: Mode,
    pub connector_name: String,
}

/// Open a seat session, the primary GPU, an EGL renderer on it, and pick the
/// first connected connector, its preferred mode and a CRTC for it.
/// Returns the renderer (it moves into the compositor state), its
/// description, and the rest for `KmsOpen::start`.
pub fn open() -> Result<(GlesRenderer, String, KmsOpen), String> {
    let (mut session, session_notifier) = LibSeatSession::new().map_err(|e| format!("libseat session: {e}"))?;
    let seat = session.seat();
    let path = primary_gpu(&seat)
        .ok()
        .flatten()
        .or_else(|| all_gpus(&seat).ok().and_then(|v| v.into_iter().next()))
        .ok_or("no GPU found by udev")?;
    tracing::info!(?path, "KMS: using GPU");
    let fd = session
        .open(&path, OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK)
        .map_err(|e| format!("open {}: {e}", path.display()))?;
    let fd = DrmDeviceFd::new(DeviceFd::from(fd));
    let (drm, drm_notifier) = DrmDevice::new(fd.clone(), true).map_err(|e| format!("DRM device: {e}"))?;
    let gbm = GbmDevice::new(fd).map_err(|e| format!("GBM device: {e}"))?;

    let display = unsafe { EGLDisplay::new(gbm.clone()) }.map_err(|e| format!("EGL display on GBM: {e}"))?;
    let egl_device = EGLDevice::device_for_display(&display).map_err(|e| format!("EGL device: {e}"))?;
    let render_node = egl_device
        .try_get_render_node()
        .ok()
        .flatten()
        .or_else(|| DrmNode::from_path(&path).ok().and_then(|n| n.node_with_type(NodeType::Render)?.ok()));
    let context = EGLContext::new(&display).map_err(|e| format!("EGL context: {e}"))?;
    let mut renderer = unsafe { GlesRenderer::new(context) }.map_err(|e| format!("GLES renderer: {e}"))?;
    let gl_name = crate::render::gl_renderer_name(&mut renderer);

    // One connected connector, its preferred mode, a CRTC its encoders allow.
    let res = drm.resource_handles().map_err(|e| format!("DRM resources: {e}"))?;
    let mut found = None;
    for &conn in res.connectors() {
        let Ok(info) = drm.get_connector(conn, false) else { continue };
        if info.state() != connector::State::Connected || info.modes().is_empty() {
            continue;
        }
        let crtc = info
            .encoders()
            .iter()
            .filter_map(|&e| drm.get_encoder(e).ok())
            .flat_map(|e| res.filter_crtcs(e.possible_crtcs()))
            .next();
        if let Some(crtc) = crtc {
            found = Some((info, crtc));
            break;
        }
    }
    let (info, crtc) = found.ok_or("no connected connector with a usable CRTC")?;
    let drm_mode = info
        .modes()
        .iter()
        .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
        .copied()
        .unwrap_or(info.modes()[0]);
    let connector_name = format!("{}-{}", info.interface().as_str(), info.interface_id());
    tracing::info!(connector = %connector_name, mode = ?drm_mode, "KMS: output");

    let desc = format!("OpenGL ES on {gl_name} (KMS, {connector_name})");
    Ok((renderer, desc, KmsOpen {
        session,
        session_notifier,
        drm,
        drm_notifier,
        gbm,
        render_node,
        crtc,
        connector: info.handle(),
        drm_mode,
        mode: Mode::from(drm_mode),
        connector_name,
    }))
}

impl KmsOpen {
    pub fn render_node(&self) -> Option<libc::dev_t> {
        self.render_node.map(|n| n.dev_id())
    }

    /// Set up the DRM output for `output` and register the event sources
    /// (page flips, session, libinput). Needs the renderer, which by now
    /// lives inside the compositor state.
    pub fn start(
        self,
        output: &Output,
        renderer: &mut GlesRenderer,
        handle: &LoopHandle<'static, Comp>,
    ) -> Result<Kms, String> {
        let KmsOpen {
            session,
            session_notifier,
            drm,
            drm_notifier,
            gbm,
            render_node,
            crtc,
            connector,
            drm_mode,
            connector_name,
            ..
        } = self;
        let allocator = GbmAllocator::new(gbm.clone(), GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT);
        let exporter = GbmFramebufferExporter::new(gbm.clone(), render_node.into());
        let render_formats = renderer.egl_context().dmabuf_render_formats().clone();
        let mut manager: Manager = DrmOutputManager::new(
            drm,
            allocator,
            exporter,
            Some(gbm),
            // Opaque formats first: the primary plane has nothing behind it.
            [Fourcc::Xrgb8888, Fourcc::Xbgr8888, Fourcc::Argb8888, Fourcc::Abgr8888],
            render_formats,
        );
        let out = manager
            .lock()
            .initialize_output::<GlesRenderer, OutElem<GlesRenderer>>(
                crtc,
                drm_mode,
                &[connector],
                output,
                None,
                renderer,
                &DrmOutputRenderElements::default(),
            )
            .map_err(|e| format!("initialize DRM output: {e:?}"))?;

        handle
            .insert_source(drm_notifier, |event, _meta, state| match event {
                DrmEvent::VBlank(_crtc) => state.on_vblank(),
                DrmEvent::Error(e) => tracing::error!("DRM: {e:?}"),
            })
            .map_err(|e| format!("DRM event source: {e}"))?;

        let mut libinput = Libinput::new_with_udev::<LibinputSessionInterface<LibSeatSession>>(session.clone().into());
        libinput
            .udev_assign_seat(&session.seat())
            .map_err(|_| "libinput: could not assign seat".to_string())?;
        handle
            .insert_source(LibinputInputBackend::new(libinput.clone()), |event, _, state| {
                state.on_input(event)
            })
            .map_err(|e| format!("libinput source: {e}"))?;

        handle
            .insert_source(session_notifier, |event, _, state| state.on_session(event))
            .map_err(|e| format!("session source: {e}"))?;

        Ok(Kms { session, manager, output: out, libinput, flip_pending: false, active: true, connector_name, frames_flipped: 0 })
    }
}

impl Kms {
    /// Render the scene to the screen and queue a page flip. Returns whether
    /// anything was drawn.
    pub fn render(&mut self, renderer: &mut GlesRenderer, elems: &[OutElem<GlesRenderer>]) -> Result<bool, String> {
        if !self.active || self.flip_pending {
            return Ok(false);
        }
        let res = self
            .output
            .render_frame(renderer, elems, crate::render::BG, FrameFlags::DEFAULT)
            .map_err(|e| format!("render_frame: {e:?}"))?;
        if res.is_empty {
            return Ok(false);
        }
        self.output.queue_frame(()).map_err(|e| format!("queue_frame: {e:?}"))?;
        self.flip_pending = true;
        Ok(true)
    }
}

impl Comp {
    fn on_vblank(&mut self) {
        if let Some(k) = self.kms.as_mut() {
            if let Err(e) = k.output.frame_submitted() {
                tracing::warn!("frame_submitted: {e:?}");
            }
            k.flip_pending = false;
            k.frames_flipped += 1;
        }
        if self.dirty {
            self.repaint();
        }
    }

    fn on_session(&mut self, event: SessionEvent) {
        let Some(k) = self.kms.as_mut() else { return };
        match event {
            SessionEvent::PauseSession => {
                tracing::info!("session paused");
                k.active = false;
                k.libinput.suspend();
                k.manager.pause();
            }
            SessionEvent::ActivateSession => {
                tracing::info!("session resumed");
                if k.libinput.resume().is_err() {
                    tracing::warn!("libinput resume failed");
                }
                if let Err(e) = k.manager.lock().activate(false) {
                    tracing::warn!("DRM activate: {e}");
                }
                k.output.reset_buffers();
                k.active = true;
                k.flip_pending = false;
                self.schedule_redraw();
            }
        }
    }

    fn on_input(&mut self, event: InputEvent<LibinputInputBackend>) {
        match event {
            InputEvent::Keyboard { event } => {
                let st = event.state();
                let kb = self.seat.get_keyboard().unwrap();
                kb.input::<(), _>(self, event.key_code(), st, SERIAL_COUNTER.next_serial(), event.time(), |_, _, _| {
                    FilterResult::Forward
                });
            }
            InputEvent::PointerMotion { event } => {
                let out = self.output_logical_rect();
                let pointer = self.seat.get_pointer().unwrap();
                let mut pos = pointer.current_location() + event.delta();
                pos.x = pos.x.clamp(0.0, (out.size.w - 1) as f64);
                pos.y = pos.y.clamp(0.0, (out.size.h - 1) as f64);
                self.local_pointer_to(pos, event.time());
            }
            InputEvent::PointerMotionAbsolute { event } => {
                let out = self.output_logical_rect();
                let pos = event.position_transformed(out.size);
                self.local_pointer_to(pos, event.time());
            }
            InputEvent::PointerButton { event } => {
                let pointer = self.seat.get_pointer().unwrap();
                let state = event.state();
                if state == ButtonState::Pressed && !pointer.is_grabbed() {
                    let pos = pointer.current_location();
                    if let Some(w) = self.space.element_under(pos).map(|(w, _)| w.clone()) {
                        self.focus_window(&w);
                    }
                }
                pointer.button(
                    self,
                    &ButtonEvent { button: event.button_code(), state, serial: SERIAL_COUNTER.next_serial(), time: event.time() },
                );
                pointer.frame(self);
            }
            InputEvent::PointerAxis { event } => {
                let mut frame = AxisFrame::new(event.time()).source(event.source());
                for axis in [Axis::Horizontal, Axis::Vertical] {
                    if let Some(v) = event.amount(axis) {
                        frame = frame.value(axis, v);
                    } else if let Some(v) = event.amount_v120(axis) {
                        frame = frame.value(axis, v * 15.0 / 120.0).v120(axis, v as i32);
                    }
                }
                let pointer = self.seat.get_pointer().unwrap();
                pointer.axis(self, frame);
                pointer.frame(self);
            }
            _ => {}
        }
    }

    fn local_pointer_to(&mut self, pos: Point<f64, smithay::utils::Logical>, time: smithay::backend::input::InputTime) {
        let under = self.surface_under(pos);
        let pointer = self.seat.get_pointer().unwrap();
        pointer.motion(self, under, &MotionEvent { location: pos, serial: SERIAL_COUNTER.next_serial(), time });
        pointer.frame(self);
        self.cursor_pos = pos;
        self.schedule_redraw();
    }
}
