//! Compositor state and Wayland protocol handlers.
//!
//! The protocol wiring follows Smithay's `smallvil` and `anvil` examples
//! (MIT, Copyright (c) 2017 Victor Berger and Smithay contributors).

use std::{
    collections::HashMap,
    ffi::OsString,
    sync::Arc,
    time::{Duration, Instant},
};

use smithay::{
    backend::{allocator::dmabuf::Dmabuf, renderer::utils::on_commit_buffer_handler},
    delegate_dispatch2,
    desktop::{
        LayerSurface, PopupKind, PopupManager, Space, Window, WindowSurfaceType, find_popup_root_surface,
        get_popup_toplevel_coords, layer_map_for_output,
    },
    input::{
        Seat, SeatHandler, SeatState,
        dnd::{DnDGrab, DndGrabHandler, GrabType, Source},
        keyboard::XkbConfig,
        pointer::{CursorImageStatus, Focus},
    },
    output::Output,
    reexports::{
        calloop::{LoopHandle, LoopSignal, timer::{Timer, TimeoutAction}, RegistrationToken},
        wayland_protocols::xdg::{
            decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode as DecorationMode,
            shell::server::xdg_toplevel,
        },
        wayland_server::{
            Client, DisplayHandle, Resource,
            backend::{ClientData, ClientId, DisconnectReason},
            protocol::{wl_buffer::WlBuffer, wl_output::WlOutput, wl_seat::WlSeat, wl_surface::WlSurface},
        },
    },
    utils::{Logical, Point, Rectangle, Serial, Size},
    wayland::{
        buffer::BufferHandler,
        compositor::{
            CompositorClientState, CompositorHandler, CompositorState, get_parent, is_sync_subsurface, with_states,
        },
        dmabuf::{DmabufGlobal, DmabufHandler, DmabufState, ImportNotifier},
        fractional_scale::{FractionalScaleHandler, FractionalScaleManagerState, with_fractional_scale},
        output::{OutputHandler, OutputManagerState},
        selection::{
            SelectionHandler,
            data_device::{DataDeviceHandler, DataDeviceState, WaylandDndGrabHandler, set_data_device_focus},
            ext_data_control::{DataControlHandler as ExtDataControlHandler, DataControlState as ExtDataControlState},
            primary_selection::{PrimarySelectionHandler, PrimarySelectionState, set_primary_focus},
            wlr_data_control::{DataControlHandler, DataControlState},
        },
        shell::{
            wlr_layer::{Layer, LayerSurface as WlrLayerSurface, LayerSurfaceData, WlrLayerShellHandler, WlrLayerShellState},
            xdg::{
                PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
                XdgToplevelSurfaceData,
                decoration::{XdgDecorationHandler, XdgDecorationState},
            },
        },
        shm::{ShmHandler, ShmState},
        single_pixel_buffer::SinglePixelBufferState,
        viewporter::ViewporterState,
    },
};

use crate::{
    anim::{Closing, OPEN_DURATION},
    control::ControlState,
    render::Gfx,
};

/// Per-window data the compositor keeps (stored in the window's user data).
pub struct WinData {
    pub id: u64,
    /// When the window first showed content; drives the open animation.
    pub mapped_at: Option<Instant>,
}

pub struct Config {
    pub size: Size<i32, smithay::utils::Physical>,
    pub scale: f64,
    pub effects: bool,
    pub single_app: bool,
    pub corner_radius: f64,
}

pub struct Comp {
    pub cfg: Config,
    pub start_time: Instant,
    pub socket_name: OsString,
    pub dh: DisplayHandle,
    pub handle: LoopHandle<'static, Comp>,
    pub loop_signal: LoopSignal,

    pub space: Space<Window>,
    pub popups: PopupManager,
    pub output: Output,
    pub closing: Vec<Closing>,

    pub compositor_state: CompositorState,
    pub xdg_shell_state: XdgShellState,
    pub layer_shell_state: WlrLayerShellState,
    pub xdg_decoration_state: XdgDecorationState,
    pub shm_state: ShmState,
    pub dmabuf_state: DmabufState,
    pub dmabuf_global: Option<DmabufGlobal>,
    pub output_manager_state: OutputManagerState,
    pub seat_state: SeatState<Comp>,
    pub data_device_state: DataDeviceState,
    pub primary_selection_state: PrimarySelectionState,
    pub data_control_state: DataControlState,
    pub ext_data_control_state: ExtDataControlState,
    pub fractional_scale_state: FractionalScaleManagerState,
    pub viewporter_state: ViewporterState,
    pub single_pixel_buffer_state: SinglePixelBufferState,
    pub seat: Seat<Comp>,

    pub gfx: Gfx,
    pub control: ControlState,

    pub next_window_id: u64,
    pub windows_placed: u32,
    /// A repaint is wanted (something committed or an animation runs).
    pub dirty: bool,
    pub redraw_timer: Option<RegistrationToken>,
    pub last_frame: Option<Instant>,
    pub stats: Stats,
    /// The DRM/KMS backend, when started with --kms.
    pub kms: Option<crate::drm::Kms>,
    /// Ids of the two elements of the on-screen cursor (KMS only).
    pub cursor_ids: (smithay::backend::renderer::element::Id, smithay::backend::renderer::element::Id),
}

#[derive(Default, Clone, serde::Serialize)]
pub struct Stats {
    /// Repaints attempted (the render loop ran).
    pub repaints: u64,
    /// Repaints in which the damage tracker found something to draw.
    pub frames_drawn: u64,
    pub damaged_pixels_total: u64,
    pub last_damage: Vec<[i32; 4]>,
    pub last_render_us: u64,
    pub total_render_us: u64,
    /// Part of total_render_us spent building the scene (buffer import/upload).
    pub total_build_us: u64,
    pub first_frame_ms: Option<f64>,
    /// First client commit with content (window mapped).
    pub first_client_frame_ms: Option<f64>,
    /// First output frame drawn that contains a client window.
    pub first_window_frame_ms: Option<f64>,
    pub commits: u64,
    /// Commits whose attached buffer is a dmabuf / shm / single-pixel buffer.
    pub commits_dmabuf: u64,
    pub commits_shm: u64,
    pub commits_single_pixel: u64,
    /// linux-dmabuf buffer creations the renderer accepted or refused.
    pub dmabuf_imports_ok: u64,
    pub dmabuf_imports_failed: u64,
}

impl Comp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        dh: DisplayHandle,
        handle: LoopHandle<'static, Comp>,
        loop_signal: LoopSignal,
        socket_name: OsString,
        output: Output,
        gfx: Gfx,
        cfg: Config,
        control: ControlState,
        start_time: Instant,
    ) -> Self {
        let compositor_state = CompositorState::new::<Self>(&dh);
        let xdg_shell_state = XdgShellState::new::<Self>(&dh);
        let layer_shell_state = WlrLayerShellState::new::<Self>(&dh);
        let xdg_decoration_state = XdgDecorationState::new::<Self>(&dh);
        let shm_state = ShmState::new::<Self>(&dh, vec![]);
        let output_manager_state = OutputManagerState::new_with_xdg_output::<Self>(&dh);
        let data_device_state = DataDeviceState::new::<Self>(&dh);
        let primary_selection_state = PrimarySelectionState::new::<Self>(&dh);
        let data_control_state = DataControlState::new::<Self, _>(&dh, Some(&primary_selection_state), |_| true);
        let ext_data_control_state =
            ExtDataControlState::new::<Self, _>(&dh, Some(&primary_selection_state), |_| true);
        let fractional_scale_state = FractionalScaleManagerState::new::<Self>(&dh);
        let viewporter_state = ViewporterState::new::<Self>(&dh);
        let single_pixel_buffer_state = SinglePixelBufferState::new::<Self>(&dh);

        let mut seat_state = SeatState::new();
        let mut seat: Seat<Self> = seat_state.new_wl_seat(&dh, "seat0");
        seat.add_keyboard(XkbConfig::default(), 600, 25).expect("keyboard");
        seat.add_pointer();

        let _output_global = output.create_global::<Self>(&dh);
        let mut space = Space::default();
        space.map_output(&output, (0, 0));

        // linux-dmabuf: v4 with default feedback naming the render node when
        // rendering on a GPU (Mesa clients need it to pick their driver; with
        // v3 only they fall back to zink or software), else v3.
        let mut dmabuf_state = DmabufState::new();
        let formats = gfx.dmabuf_formats();
        // Only on a GPU: Mesa's llvmpipe accepts dmabufs it cannot map (from
        // a virtio-gpu client) and then crashes sampling them (SIGSEGV in
        // lp_rast_shade_quads_mask_sample, seen in the GPU VM). Software
        // paths offer shm only, as on a machine without /dev/dri.
        let software = gfx.render_node().is_none() && std::env::var_os("SPIKE_SOFTWARE_DMABUF").is_none();
        let dmabuf_global = if formats.iter().next().is_none() || software {
            None
        } else if let Some(node) = gfx.render_node()
            && let Ok(fb) = smithay::wayland::dmabuf::DmabufFeedbackBuilder::new(node, formats.clone()).build()
        {
            Some(dmabuf_state.create_global_with_default_feedback::<Self>(&dh, &fb))
        } else {
            Some(dmabuf_state.create_global::<Self>(&dh, formats))
        };

        Comp {
            cfg,
            start_time,
            socket_name,
            dh,
            handle,
            loop_signal,
            space,
            popups: PopupManager::default(),
            output,
            closing: Vec::new(),
            compositor_state,
            xdg_shell_state,
            layer_shell_state,
            xdg_decoration_state,
            shm_state,
            dmabuf_state,
            dmabuf_global,
            output_manager_state,
            seat_state,
            data_device_state,
            primary_selection_state,
            data_control_state,
            ext_data_control_state,
            fractional_scale_state,
            viewporter_state,
            single_pixel_buffer_state,
            seat,
            gfx,
            control,
            next_window_id: 1,
            windows_placed: 0,
            dirty: true,
            redraw_timer: None,
            last_frame: None,
            stats: Stats::default(),
            kms: None,
            cursor_ids: (smithay::backend::renderer::element::Id::new(), smithay::backend::renderer::element::Id::new()),
        }
    }

    pub fn output_logical_rect(&self) -> Rectangle<i32, Logical> {
        self.space.output_geometry(&self.output).unwrap_or_default()
    }

    /// Ask for a repaint. Repaints are paced to at most 60 per second and
    /// only happen when something asked for one: an idle desktop never wakes.
    pub fn schedule_redraw(&mut self) {
        self.dirty = true;
        if self.redraw_timer.is_some() {
            return;
        }
        if self.kms.as_ref().is_some_and(|k| k.flip_pending) {
            // Page-flip driven: the vblank handler repaints.
            return;
        }
        let frame = Duration::from_micros(16_667);
        let delay = match self.last_frame {
            Some(last) => frame.saturating_sub(last.elapsed()),
            None => Duration::ZERO,
        };
        let token = self
            .handle
            .insert_source(Timer::from_duration(delay), |_, _, state| {
                state.redraw_timer = None;
                if state.dirty {
                    state.repaint();
                }
                TimeoutAction::Drop
            })
            .expect("timer");
        self.redraw_timer = Some(token);
    }

    pub fn window_by_id(&self, id: u64) -> Option<Window> {
        self.space.elements().find(|w| win_id(w) == id).cloned()
    }

    pub fn window_for_surface(&self, surface: &WlSurface) -> Option<Window> {
        self.space
            .elements()
            .find(|w| w.toplevel().map(|t| t.wl_surface() == surface).unwrap_or(false))
            .cloned()
    }

    pub fn surface_under(&self, pos: Point<f64, Logical>) -> Option<(WlSurface, Point<f64, Logical>)> {
        let map = layer_map_for_output(&self.output);
        for layer in [Layer::Overlay, Layer::Top] {
            if let Some(l) = map.layer_under(layer, pos) {
                let geo = map.layer_geometry(l).unwrap();
                if let Some((s, p)) = l.surface_under(pos - geo.loc.to_f64(), WindowSurfaceType::ALL) {
                    return Some((s, (p + geo.loc).to_f64()));
                }
            }
        }
        if let Some(found) = self.space.element_under(pos).and_then(|(window, location)| {
            window
                .surface_under(pos - location.to_f64(), WindowSurfaceType::ALL)
                .map(|(s, p)| (s, (p + location).to_f64()))
        }) {
            return Some(found);
        }
        for layer in [Layer::Bottom, Layer::Background] {
            if let Some(l) = map.layer_under(layer, pos) {
                let geo = map.layer_geometry(l).unwrap();
                if let Some((s, p)) = l.surface_under(pos - geo.loc.to_f64(), WindowSurfaceType::ALL) {
                    return Some((s, (p + geo.loc).to_f64()));
                }
            }
        }
        None
    }

    pub fn focus_window(&mut self, window: &Window) {
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        self.space.raise_element(window, true);
        let surface = window.toplevel().unwrap().wl_surface().clone();
        let kb = self.seat.get_keyboard().unwrap();
        kb.set_focus(self, Some(surface), serial);
        for w in self.space.elements() {
            w.toplevel().unwrap().send_pending_configure();
        }
        self.schedule_redraw();
    }

    fn place_new_window(&mut self, window: &Window) {
        let out = self.output_logical_rect();
        if self.cfg.single_app {
            self.space.map_element(window.clone(), out.loc, true);
            return;
        }
        // Simple cascade from the top-left quarter.
        let n = self.windows_placed as i32 % 8;
        self.windows_placed += 1;
        let loc = Point::from((out.loc.x + out.size.w / 10 + 48 * n, out.loc.y + out.size.h / 10 + 40 * n));
        self.space.map_element(window.clone(), loc, true);
    }

    fn unconstrain_popup(&self, popup: &PopupSurface) {
        let Ok(root) = find_popup_root_surface(&PopupKind::Xdg(popup.clone())) else {
            return;
        };
        let Some(window) = self.window_for_surface(&root) else {
            // Layer-shell parent: constrain to the output.
            let out = self.output_logical_rect();
            popup.with_pending_state(|state| {
                state.geometry = state.positioner.get_unconstrained_geometry(out);
            });
            return;
        };
        let output_geo = self.output_logical_rect();
        let window_geo = self.space.element_geometry(&window).unwrap();
        let mut target = output_geo;
        target.loc -= get_popup_toplevel_coords(&PopupKind::Xdg(popup.clone()));
        target.loc -= window_geo.loc;
        popup.with_pending_state(|state| {
            state.geometry = state.positioner.get_unconstrained_geometry(target);
        });
    }
}

pub fn win_id(w: &Window) -> u64 {
    w.user_data().get::<std::cell::RefCell<WinData>>().map(|d| d.borrow().id).unwrap_or(0)
}

pub fn win_mapped_at(w: &Window) -> Option<Instant> {
    w.user_data().get::<std::cell::RefCell<WinData>>().and_then(|d| d.borrow().mapped_at)
}

/// Data associated with each Wayland client.
#[derive(Default)]
pub struct ClientState {
    pub compositor_state: CompositorClientState,
}

impl ClientData for ClientState {
    fn initialized(&self, _client_id: ClientId) {}
    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {}
}

// ---------------------------------------------------------------------------
// Compositor and buffers

impl CompositorHandler for Comp {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client.get_data::<ClientState>().unwrap().compositor_state
    }

    fn commit(&mut self, surface: &WlSurface) {
        self.stats.commits += 1;
        on_commit_buffer_handler::<Self>(surface);
        {
            use smithay::backend::renderer::{BufferType, buffer_type, utils::with_renderer_surface_state};
            match with_renderer_surface_state(surface, |s| s.buffer().and_then(|b| buffer_type(b))).flatten() {
                Some(BufferType::Dma) => self.stats.commits_dmabuf += 1,
                Some(BufferType::Shm) => self.stats.commits_shm += 1,
                Some(BufferType::SinglePixel) => self.stats.commits_single_pixel += 1,
                _ => {}
            }
        }
        if !is_sync_subsurface(surface) {
            let mut root = surface.clone();
            while let Some(parent) = get_parent(&root) {
                root = parent;
            }
            if let Some(window) = self.window_for_surface(&root) {
                window.on_commit();
                // Start the open animation on the first commit with content.
                let has_content = window.geometry().size.w > 0;
                if has_content {
                    let data = window.user_data().get::<std::cell::RefCell<WinData>>().unwrap();
                    let mut d = data.borrow_mut();
                    if d.mapped_at.is_none() {
                        d.mapped_at = Some(Instant::now());
                        if self.stats.first_client_frame_ms.is_none() {
                            self.stats.first_client_frame_ms =
                                Some(self.start_time.elapsed().as_secs_f64() * 1000.0);
                        }
                    }
                }
            }
        }
        self.popups.commit(surface);
        ensure_initial_configure(self, surface);
        self.schedule_redraw();
    }
}

fn ensure_initial_configure(state: &mut Comp, surface: &WlSurface) {
    if let Some(window) = state.window_for_surface(surface) {
        let toplevel = window.toplevel().unwrap();
        let sent = with_states(surface, |states| {
            states.data_map.get::<XdgToplevelSurfaceData>().unwrap().lock().unwrap().initial_configure_sent
        });
        if !sent {
            toplevel.send_configure();
        }
        return;
    }

    if let Some(popup) = state.popups.find_popup(surface) {
        if let PopupKind::Xdg(ref xdg) = popup
            && !xdg.is_initial_configure_sent()
        {
            let _ = xdg.send_configure();
        }
        return;
    }

    let output = state.output.clone();
    let mut map = layer_map_for_output(&output);
    if map.layer_for_surface(surface, WindowSurfaceType::TOPLEVEL).is_some() {
        let sent = with_states(surface, |states| {
            states.data_map.get::<LayerSurfaceData>().unwrap().lock().unwrap().initial_configure_sent
        });
        map.arrange();
        if !sent {
            map.layer_for_surface(surface, WindowSurfaceType::TOPLEVEL)
                .unwrap()
                .layer_surface()
                .send_configure();
        }
    }
}

impl BufferHandler for Comp {
    fn buffer_destroyed(&mut self, _buffer: &WlBuffer) {}
}

impl ShmHandler for Comp {
    fn shm_state(&self) -> &ShmState {
        &self.shm_state
    }
}

impl DmabufHandler for Comp {
    fn dmabuf_state(&mut self) -> &mut DmabufState {
        &mut self.dmabuf_state
    }

    fn dmabuf_imported(&mut self, _global: &DmabufGlobal, dmabuf: Dmabuf, notifier: ImportNotifier) {
        if self.gfx.import_dmabuf(&dmabuf) {
            self.stats.dmabuf_imports_ok += 1;
            let _ = notifier.successful::<Comp>();
        } else {
            self.stats.dmabuf_imports_failed += 1;
            { use smithay::backend::allocator::Buffer; tracing::warn!(format = ?dmabuf.format(), "dmabuf import failed"); }
            notifier.failed();
        }
    }
}

// ---------------------------------------------------------------------------
// Shells

impl XdgShellHandler for Comp {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell_state
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        let window = Window::new_wayland_window(surface);
        let id = self.next_window_id;
        self.next_window_id += 1;
        window.user_data().insert_if_missing(|| std::cell::RefCell::new(WinData { id, mapped_at: None }));
        if self.cfg.single_app {
            // Full-size, no shell: set before anything sends the first configure.
            let size = self.output_logical_rect().size;
            window.toplevel().unwrap().with_pending_state(|s| {
                s.size = Some(size);
                s.states.set(xdg_toplevel::State::Maximized);
                s.states.set(xdg_toplevel::State::TiledLeft);
                s.states.set(xdg_toplevel::State::TiledRight);
                s.states.set(xdg_toplevel::State::TiledTop);
                s.states.set(xdg_toplevel::State::TiledBottom);
            });
        }
        self.place_new_window(&window);
        self.focus_window(&window);
    }

    fn toplevel_destroyed(&mut self, surface: ToplevelSurface) {
        let Some(window) = self.window_for_surface(surface.wl_surface()) else {
            return;
        };
        // Snapshot the last picture for the close animation before unmapping.
        if self.cfg.effects
            && !self.cfg.single_app
            && let Some(loc) = self.space.element_location(&window)
            && let Some(closing) = self.gfx.snapshot_window(&window, loc, self.cfg.scale)
        {
            self.closing.push(closing);
        }
        self.space.unmap_elem(&window);
        // Focus the next window, if any.
        if let Some(next) = self.space.elements().last().cloned() {
            self.focus_window(&next);
        } else {
            let serial = smithay::utils::SERIAL_COUNTER.next_serial();
            let kb = self.seat.get_keyboard().unwrap();
            kb.set_focus(self, Option::<WlSurface>::None, serial);
        }
        self.schedule_redraw();
    }

    fn new_popup(&mut self, surface: PopupSurface, _positioner: PositionerState) {
        self.unconstrain_popup(&surface);
        let _ = self.popups.track_popup(PopupKind::Xdg(surface));
    }

    fn reposition_request(&mut self, surface: PopupSurface, positioner: PositionerState, token: u32) {
        surface.with_pending_state(|state| {
            state.geometry = positioner.get_geometry();
            state.positioner = positioner;
        });
        self.unconstrain_popup(&surface);
        surface.send_repositioned(token);
    }

    fn grab(&mut self, surface: PopupSurface, seat: WlSeat, serial: Serial) {
        // Popup grab, as in anvil: keyboard and pointer go to the popup; a
        // click outside dismisses it (popup_done).
        use smithay::desktop::{PopupKeyboardGrab, PopupPointerGrab, PopupUngrabStrategy};
        let Some(seat) = Seat::<Self>::from_resource(&seat) else { return };
        let kind = PopupKind::Xdg(surface);
        let Ok(root) = find_popup_root_surface(&kind) else { return };
        let root_is_known = self.window_for_surface(&root).is_some()
            || layer_map_for_output(&self.output).layer_for_surface(&root, WindowSurfaceType::TOPLEVEL).is_some();
        if !root_is_known {
            return;
        }
        let Ok(mut grab) = self.popups.grab_popup(root, kind, &seat, serial) else { return };
        if let Some(keyboard) = seat.get_keyboard() {
            if keyboard.is_grabbed()
                && !(keyboard.has_grab(serial) || keyboard.has_grab(grab.previous_serial().unwrap_or(serial)))
            {
                grab.ungrab(PopupUngrabStrategy::All);
                return;
            }
            keyboard.set_focus(self, grab.current_grab(), serial);
            keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), serial);
        }
        if let Some(pointer) = seat.get_pointer() {
            if pointer.is_grabbed()
                && !(pointer.has_grab(serial) || pointer.has_grab(grab.previous_serial().unwrap_or_else(|| grab.serial())))
            {
                grab.ungrab(PopupUngrabStrategy::All);
                return;
            }
            pointer.set_grab(self, PopupPointerGrab::new(&grab), serial, Focus::Keep);
        }
    }

    fn move_request(&mut self, _surface: ToplevelSurface, _seat: WlSeat, _serial: Serial) {}

    fn maximize_request(&mut self, surface: ToplevelSurface) {
        let out = self.output_logical_rect();
        if let Some(w) = self.window_for_surface(surface.wl_surface()) {
            self.space.map_element(w, out.loc, true);
        }
        surface.with_pending_state(|s| {
            s.size = Some(out.size);
            s.states.set(xdg_toplevel::State::Maximized);
        });
        if surface.is_initial_configure_sent() {
            surface.send_pending_configure();
        }
    }

    fn unmaximize_request(&mut self, surface: ToplevelSurface) {
        if self.cfg.single_app {
            // The app always fills the output in single-app mode. GNOME
            // Calculator asks to unmaximize at start (it restores its saved
            // window state); honouring that dropped the size to 0x0 and the
            // app chose its own 360x616. Answer with the full-size state.
            if surface.is_initial_configure_sent() {
                surface.send_pending_configure();
            }
            return;
        }
        surface.with_pending_state(|s| {
            s.size = None;
            s.states.unset(xdg_toplevel::State::Maximized);
        });
        if surface.is_initial_configure_sent() {
            surface.send_pending_configure();
        }
    }

    fn title_changed(&mut self, _surface: ToplevelSurface) {}
}

impl WlrLayerShellHandler for Comp {
    fn shell_state(&mut self) -> &mut WlrLayerShellState {
        &mut self.layer_shell_state
    }

    fn new_layer_surface(&mut self, surface: WlrLayerSurface, wl_output: Option<WlOutput>, _layer: Layer, namespace: String) {
        let output = wl_output.as_ref().and_then(Output::from_resource).unwrap_or_else(|| self.output.clone());
        let mut map = layer_map_for_output(&output);
        map.map_layer(&LayerSurface::new(surface, namespace)).unwrap();
    }

    fn new_popup(&mut self, _parent: WlrLayerSurface, popup: PopupSurface) {
        self.unconstrain_popup(&popup);
    }

    fn layer_destroyed(&mut self, surface: WlrLayerSurface) {
        let mut map = layer_map_for_output(&self.output);
        let layer = map.layers().find(|l| l.layer_surface() == &surface).cloned();
        if let Some(layer) = layer {
            map.unmap_layer(&layer);
        }
        drop(map);
        self.schedule_redraw();
    }
}

impl XdgDecorationHandler for Comp {
    fn new_decoration(&mut self, toplevel: ToplevelSurface) {
        // Prefer server-side: the compositor draws corners and shadow; the
        // spike draws no title bar.
        toplevel.with_pending_state(|state| state.decoration_mode = Some(DecorationMode::ServerSide));
    }

    fn request_mode(&mut self, toplevel: ToplevelSurface, mode: DecorationMode) {
        toplevel.with_pending_state(|state| state.decoration_mode = Some(mode));
        if toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
        }
    }

    fn unset_mode(&mut self, toplevel: ToplevelSurface) {
        toplevel.with_pending_state(|state| state.decoration_mode = Some(DecorationMode::ServerSide));
        if toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
        }
    }

    fn decoration_destroyed(&mut self, _toplevel: ToplevelSurface) {}
}

impl FractionalScaleHandler for Comp {
    fn new_fractional_scale(&mut self, surface: WlSurface) {
        let scale = self.output.current_scale().fractional_scale();
        with_states(&surface, |states| {
            with_fractional_scale(states, |fs| fs.set_preferred_scale(scale));
        });
    }
}

// ---------------------------------------------------------------------------
// Seat and selections

impl SeatHandler for Comp {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Comp> {
        &mut self.seat_state
    }

    fn cursor_image(&mut self, _seat: &Seat<Self>, _image: CursorImageStatus) {}

    fn focus_changed(&mut self, seat: &Seat<Self>, focused: Option<&WlSurface>) {
        let dh = &self.dh;
        let client = focused.and_then(|s| dh.get_client(s.id()).ok());
        set_data_device_focus(dh, seat, client.clone());
        set_primary_focus(dh, seat, client);
    }
}

impl SelectionHandler for Comp {
    type SelectionUserData = ();
}

impl DataDeviceHandler for Comp {
    fn data_device_state(&mut self) -> &mut DataDeviceState {
        &mut self.data_device_state
    }
}

impl PrimarySelectionHandler for Comp {
    fn primary_selection_state(&mut self) -> &mut PrimarySelectionState {
        &mut self.primary_selection_state
    }
}

impl DataControlHandler for Comp {
    fn data_control_state(&mut self) -> &mut DataControlState {
        &mut self.data_control_state
    }
}

impl ExtDataControlHandler for Comp {
    fn data_control_state(&mut self) -> &mut ExtDataControlState {
        &mut self.ext_data_control_state
    }
}

impl DndGrabHandler for Comp {}
impl WaylandDndGrabHandler for Comp {
    fn dnd_requested<S: Source>(
        &mut self,
        source: S,
        _icon: Option<WlSurface>,
        seat: Seat<Self>,
        serial: Serial,
        type_: GrabType,
    ) {
        match type_ {
            GrabType::Pointer => {
                let ptr = seat.get_pointer().unwrap();
                let Some(start_data) = ptr.grab_start_data() else {
                    source.cancel();
                    return;
                };
                let grab = DnDGrab::new_pointer(&self.dh, start_data, source, seat);
                ptr.set_grab(self, grab, serial, Focus::Keep);
            }
            GrabType::Touch => source.cancel(),
        }
    }
}

impl OutputHandler for Comp {}
impl smithay::wayland::pointer_constraints::PointerConstraintsHandler for Comp {}

delegate_dispatch2!(Comp);

pub fn open_progress(w: &Window) -> Option<f64> {
    let t = win_mapped_at(w)?;
    let p = t.elapsed().as_secs_f64() / (OPEN_DURATION.as_secs_f64() * crate::anim::slowmo());
    Some(p.min(1.0))
}

#[allow(dead_code)]
pub type ClientMap = HashMap<u64, Arc<ClientState>>;
