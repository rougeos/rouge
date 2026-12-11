//! A Wayland host for a Masonry widget tree, on smithay-client-toolkit, with no winit.
//!
//! One surface per process: an xdg-toplevel window or a layer-shell surface. The host
//! translates Wayland input into Masonry events, renders only when Masonry asks for it
//! (paced by `wl_surface.frame`), and serves the window's AccessKit tree to agents
//! (a Unix socket) and to screen readers (AT-SPI through accesskit_unix).

pub mod driver;
pub mod keys;
pub mod render;

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use accesskit::{ActionData, ActionRequest, NodeId, TreeId, TreeUpdate};
use masonry::app::{RenderRoot, RenderRootOptions, RenderRootSignal, WindowSizePolicy};
use masonry::core::keyboard::KeyState;
use masonry::core::{
    Ime, PointerButton, PointerButtonEvent, PointerEvent, PointerId, PointerInfo,
    PointerScrollEvent, PointerState, PointerType, PointerUpdate, ScrollDelta, TextEvent,
    WidgetId, WindowEvent,
};
use masonry::core::pointer::PointerButtons;
use masonry::dpi::{PhysicalPosition, PhysicalSize};
use masonry::kurbo::{Affine, Rect};
use masonry::peniko::Color;
use masonry::widgets::{TextAction, TextArea, TextInput};
use serde_json::{Value, json};
use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState, FrameCallbackData};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::reexports::calloop::channel::{self, Event as ChannelEvent};
use smithay_client_toolkit::reexports::calloop::generic::Generic;
use smithay_client_toolkit::reexports::calloop::{EventLoop, Interest, LoopHandle, Mode, PostAction};
use smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource;
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::seat::keyboard::{KeyEvent, KeyboardHandler, Keysym, Modifiers, RawModifiers};
use smithay_client_toolkit::seat::pointer::{PointerEvent as SctkPointerEvent, PointerEventKind, PointerHandler};
use smithay_client_toolkit::seat::{Capability, SeatHandler, SeatState};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shell::wlr_layer::{
    Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
    LayerSurfaceConfigure,
};
use smithay_client_toolkit::shell::xdg::XdgShell;
use smithay_client_toolkit::shell::xdg::window::{Window, WindowConfigure, WindowDecorations, WindowHandler};
use smithay_client_toolkit::shm::{Shm, ShmHandler};
use smithay_client_toolkit::{delegate_dispatch2, delegate_registry, registry_handlers};
use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::{wl_keyboard, wl_output, wl_pointer, wl_seat, wl_surface};
use wayland_client::{Connection, Proxy, QueueHandle};
use wayland_protocols::wp::fractional_scale::v1::client::{
    wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1,
    wp_fractional_scale_v1::{self, WpFractionalScaleV1},
};
use wayland_protocols::wp::text_input::zv3::client::{
    zwp_text_input_manager_v3::ZwpTextInputManagerV3,
    zwp_text_input_v3::{self, ZwpTextInputV3},
};
use wayland_protocols::wp::viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter};

use crate::kit::agent::{AccessTree, action_from_name};
use driver::{App, HostMsg, Waker};
use render::{Backend, CpuBackend, GpuBackend, RendererKind};

pub enum SurfaceSpec {
    Toplevel { title: String, app_id: String, width: u32, height: u32 },
    /// A layer-shell bar along one edge of the output.
    Panel { namespace: String, edge: Anchor, thickness: u32 },
}

pub struct HostConfig {
    pub surface: SurfaceSpec,
    /// Colour under the widget tree; alpha < 1 makes the surface translucent.
    pub base_color: Color,
    /// Name of the agent socket: `$XDG_RUNTIME_DIR/kit-<name>.sock`.
    pub agent_name: String,
}

pub fn socket_path(name: &str) -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_else(|| "/tmp".into());
    PathBuf::from(dir).join(format!("kit-{name}.sock"))
}

/// Rolling frame statistics, read and reset by the `stats` agent command.
#[derive(Default)]
struct Stats {
    frames: u64,
    passes_ms: f64,
    compose_ms: f64,
    render_ms: f64,
    finish_ms: f64,
    max_total_ms: f64,
    first: Option<Instant>,
    last: Option<Instant>,
}

#[derive(Default)]
struct ImeState {
    /// Masonry wants text input (a text field is focused).
    allowed: bool,
    /// The compositor sent text_input.enter for our surface.
    entered: bool,
    /// Pending state between text_input events and `done`.
    preedit: Option<(String, i32, i32)>,
    commit: Option<String>,
    serial: u32,
    cursor: Option<Rect>,
}

struct Host {
    conn: Connection,
    qh: QueueHandle<Host>,
    loop_handle: LoopHandle<'static, Host>,
    registry_state: RegistryState,
    seat_state: SeatState,
    output_state: OutputState,
    compositor: CompositorState,
    shm: Shm,
    window: Option<Window>,
    layer: Option<LayerSurface>,
    surface: wl_surface::WlSurface,
    viewport: Option<WpViewport>,
    has_fractional: bool,
    text_input_manager: Option<ZwpTextInputManagerV3>,
    text_input: Option<ZwpTextInputV3>,
    keyboard: Option<wl_keyboard::WlKeyboard>,
    pointer: Option<wl_pointer::WlPointer>,

    kind: RendererKind,
    transparent: bool,
    backend: Option<Box<dyn Backend>>,
    base_color: Color,

    rr: RenderRoot,
    signals: Rc<RefCell<VecDeque<RenderRootSignal>>>,
    app: Box<dyn App>,

    logical: (u32, u32),
    scale: f64,
    configured: bool,
    needs_redraw: bool,
    frame_pending: Option<Instant>,
    last_anim: Option<Instant>,

    pointer_pos: PhysicalPosition<f64>,
    buttons: PointerButtons,
    mods: masonry::core::keyboard::Modifiers,
    last_click: Option<(Instant, u8)>,
    ime: ImeState,

    tree: AccessTree,
    pending_tree: Vec<(UnixStream, bool)>,
    atspi: Option<accesskit_unix::Adapter>,
    atspi_needs_full: Arc<std::sync::atomic::AtomicBool>,
    stats: Stats,
    exit: bool,
}

pub fn run(config: HostConfig, app: Box<dyn App>) -> Result<(), String> {
    let conn = Connection::connect_to_env().map_err(|e| format!("wayland connect: {e}"))?;
    let (globals, queue) = registry_queue_init::<Host>(&conn).map_err(|e| e.to_string())?;
    let qh = queue.handle();
    let mut event_loop: EventLoop<'static, Host> = EventLoop::try_new().map_err(|e| e.to_string())?;
    let loop_handle = event_loop.handle();
    WaylandSource::new(conn.clone(), queue)
        .insert(loop_handle.clone())
        .map_err(|e| e.to_string())?;

    let compositor = CompositorState::bind(&globals, &qh).map_err(|e| e.to_string())?;
    let shm = Shm::bind(&globals, &qh).map_err(|e| e.to_string())?;
    let surface = compositor.create_surface(&qh);

    // Fractional scaling: the compositor tells us the preferred scale in 1/120ths, we render at
    // that density and tell it the logical size through a viewport.
    let viewporter: Option<WpViewporter> = globals.bind(&qh, 1..=1, NoEvents).ok();
    let frac_mgr: Option<WpFractionalScaleManagerV1> = globals.bind(&qh, 1..=1, NoEvents).ok();
    let viewport = viewporter.as_ref().map(|v| v.get_viewport(&surface, &qh, NoEvents));
    let has_fractional = match (&frac_mgr, &viewport) {
        (Some(m), Some(_)) => {
            m.get_fractional_scale(&surface, &qh, FractionalData);
            true
        }
        _ => false,
    };
    let text_input_manager: Option<ZwpTextInputManagerV3> = globals.bind(&qh, 1..=1, NoEvents).ok();

    let (mut window, mut layer, logical, transparent) = (None, None, (0, 0), config.base_color.components[3] < 1.0);
    let mut logical = logical;
    match &config.surface {
        SurfaceSpec::Toplevel { title, app_id, width, height } => {
            let xdg = XdgShell::bind(&globals, &qh).map_err(|e| e.to_string())?;
            let w = xdg.create_window(surface.clone(), WindowDecorations::RequestServer, &qh);
            w.set_title(title.clone());
            w.set_app_id(app_id.clone());
            w.set_min_size(Some((320, 240)));
            w.commit();
            logical = (*width, *height);
            window = Some(w);
            std::mem::forget(xdg);
        }
        SurfaceSpec::Panel { namespace, edge, thickness } => {
            let shell = LayerShell::bind(&globals, &qh).map_err(|e| format!("layer shell: {e}"))?;
            let l = shell.create_layer_surface(&qh, surface.clone(), Layer::Top, Some(namespace.clone()), None);
            let horizontal = edge.intersects(Anchor::TOP | Anchor::BOTTOM);
            let anchor = if horizontal { *edge | Anchor::LEFT | Anchor::RIGHT } else { *edge | Anchor::TOP | Anchor::BOTTOM };
            l.set_anchor(anchor);
            if horizontal { l.set_size(0, *thickness) } else { l.set_size(*thickness, 0) }
            l.set_exclusive_zone(*thickness as i32);
            l.set_keyboard_interactivity(KeyboardInteractivity::OnDemand);
            l.commit();
            logical = if horizontal { (0, *thickness) } else { (*thickness, 0) };
            layer = Some(l);
            std::mem::forget(shell);
        }
    }

    // Wake-up channel for async view tasks, external data changes and AT-SPI requests.
    let (sender, receiver) = channel::channel::<HostMsg>();
    let waker = Waker(Arc::new(Mutex::new(sender)));
    loop_handle
        .insert_source(receiver, |event, _, host: &mut Host| {
            if let ChannelEvent::Msg(msg) = event {
                host.on_host_msg(msg);
            }
        })
        .map_err(|e| e.to_string())?;

    let mut app = app;
    let root = app.build(waker.clone());
    let signals: Rc<RefCell<VecDeque<RenderRootSignal>>> = Default::default();
    let sink = signals.clone();
    let mut rr = RenderRoot::new(
        root,
        move |s| sink.borrow_mut().push_back(s),
        RenderRootOptions {
            default_properties: masonry::theme::default_property_set().into(),
            use_system_fonts: true,
            size_policy: WindowSizePolicy::User,
            size: PhysicalSize::new(logical.0.max(1), logical.1.max(1)),
            scale_factor: 1.0,
            test_font: None,
        },
    );
    // Keep the AccessKit tree on permanently: agents read it whether or not a screen reader runs.
    rr.handle_window_event(WindowEvent::EnableAccessTree);
    app.on_start(&mut rr);

    // Agent socket.
    let path = socket_path(&config.agent_name);
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).map_err(|e| format!("bind {}: {e}", path.display()))?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    loop_handle
        .insert_source(Generic::new(listener, Interest::READ, Mode::Level), |_, l, host: &mut Host| {
            while let Ok((stream, _)) = l.accept() {
                host.on_agent_connection(stream);
            }
            Ok(PostAction::Continue)
        })
        .map_err(|e| e.to_string())?;

    // Screen readers: AT-SPI adapter. Its callbacks run on its own thread; forward to the loop.
    let atspi_needs_full = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let atspi = if std::env::var_os("KIT_NO_ATSPI").is_none() {
        let w1 = waker.clone();
        let w2 = waker.clone();
        Some(accesskit_unix::Adapter::new(
            AtspiActivation(w1, atspi_needs_full.clone()),
            AtspiActions(w2),
            AtspiDeactivation,
        ))
    } else {
        None
    };

    let kind = RendererKind::from_env();
    let mut host = Host {
        conn: conn.clone(),
        qh: qh.clone(),
        loop_handle: loop_handle.clone(),
        registry_state: RegistryState::new(&globals),
        seat_state: SeatState::new(&globals, &qh),
        output_state: OutputState::new(&globals, &qh),
        compositor,
        shm,
        window,
        layer,
        surface,
        viewport,
        has_fractional,
        text_input_manager,
        text_input: None,
        keyboard: None,
        pointer: None,
        kind,
        transparent,
        backend: None,
        base_color: config.base_color,
        rr,
        signals,
        app,
        logical,
        scale: 1.0,
        configured: false,
        needs_redraw: true,
        frame_pending: None,
        last_anim: None,
        pointer_pos: PhysicalPosition::new(0.0, 0.0),
        buttons: PointerButtons::default(),
        mods: Default::default(),
        last_click: None,
        ime: ImeState::default(),
        tree: AccessTree::default(),
        pending_tree: Vec::new(),
        atspi,
        atspi_needs_full,
        stats: Stats::default(),
        exit: false,
    };
    eprintln!("kit: agent socket {}", path.display());

    while !host.exit {
        let timeout = host.next_timeout();
        event_loop
            .dispatch(timeout, &mut host)
            .map_err(|e| e.to_string())?;
        host.after_dispatch();
    }
    let _ = std::fs::remove_file(&path);
    Ok(())
}

impl Host {
    fn next_timeout(&self) -> Option<Duration> {
        let now = Instant::now();
        let mut t: Option<Duration> = self
            .rr
            .next_timer_deadline()
            .map(|d| d.saturating_duration_since(now));
        // A tree request waits for the next frame; do not wait forever if frames stall.
        if !self.pending_tree.is_empty() || self.frame_pending.is_some() {
            t = Some(t.map_or(Duration::from_millis(50), |x| x.min(Duration::from_millis(50))));
        }
        t
    }

    fn after_dispatch(&mut self) {
        if self.rr.next_timer_deadline().is_some_and(|d| d <= Instant::now()) {
            self.rr.handle_timers();
        }
        self.process_signals();
        // A frame callback that never comes (surface hidden, compositor stalled) must not
        // freeze the app forever.
        if let Some(since) = self.frame_pending
            && since.elapsed() > Duration::from_millis(250)
        {
            self.frame_pending = None;
        }
        if self.needs_redraw && self.configured && self.frame_pending.is_none() {
            self.draw();
            self.process_signals();
        }
        if !self.pending_tree.is_empty() && (!self.needs_redraw || !self.configured) {
            self.answer_tree_requests();
        }
    }

    fn process_signals(&mut self) {
        loop {
            let Some(signal) = self.signals.borrow_mut().pop_front() else { break };
            match signal {
                RenderRootSignal::Action(action, widget) => {
                    self.app.on_action(&mut self.rr, widget, action);
                }
                RenderRootSignal::RequestRedraw | RenderRootSignal::RequestAnimFrame => {
                    self.needs_redraw = true;
                }
                RenderRootSignal::StartIme => {
                    self.ime.allowed = true;
                    self.sync_text_input();
                }
                RenderRootSignal::EndIme => {
                    self.ime.allowed = false;
                    self.sync_text_input();
                }
                RenderRootSignal::ImeMoved(pos, size) => {
                    self.ime.cursor = Some(Rect::new(pos.x, pos.y, pos.x + size.width, pos.y + size.height));
                    self.sync_text_input();
                }
                RenderRootSignal::SetTitle(t) => {
                    if let Some(w) = &self.window {
                        w.set_title(t);
                    }
                }
                RenderRootSignal::Exit => self.exit = true,
                _ => {}
            }
        }
    }

    fn physical_size(&self) -> (u32, u32) {
        (
            (self.logical.0 as f64 * self.scale).round().max(1.0) as u32,
            (self.logical.1 as f64 * self.scale).round().max(1.0) as u32,
        )
    }

    fn resize(&mut self) {
        let (w, h) = self.physical_size();
        self.rr.handle_window_event(WindowEvent::Resize(PhysicalSize::new(w, h)));
        if let Some(vp) = &self.viewport {
            vp.set_destination(self.logical.0 as i32, self.logical.1 as i32);
        }
        self.needs_redraw = true;
    }

    fn set_scale(&mut self, scale: f64) {
        if (scale - self.scale).abs() < 1e-6 {
            return;
        }
        self.scale = scale;
        self.rr.handle_window_event(WindowEvent::Rescale(scale));
        if !self.has_fractional {
            self.surface.set_buffer_scale(scale.round() as i32);
        }
        self.resize();
    }

    fn ensure_backend(&mut self) -> bool {
        if self.backend.is_some() {
            return true;
        }
        let made: Result<Box<dyn Backend>, String> = match self.kind {
            RendererKind::Gpu => GpuBackend::new(&self.conn, &self.surface, self.transparent).map(|b| Box::new(b) as _),
            RendererKind::Cpu => CpuBackend::new(&self.shm, self.transparent).map(|b| Box::new(b) as _),
        };
        match made {
            Ok(b) => {
                eprintln!("kit: renderer {}", b.describe());
                self.backend = Some(b);
                true
            }
            Err(e) if self.kind == RendererKind::Gpu => {
                eprintln!("kit: GPU renderer unavailable ({e}); falling back to vello_cpu");
                self.kind = RendererKind::Cpu;
                self.ensure_backend()
            }
            Err(e) => {
                eprintln!("kit: no renderer: {e}");
                self.exit = true;
                false
            }
        }
    }

    fn draw(&mut self) {
        if !self.ensure_backend() {
            return;
        }
        let t0 = Instant::now();
        let elapsed = self.last_anim.map(|t| t0 - t).unwrap_or_default();
        self.rr.handle_window_event(WindowEvent::AnimFrame(elapsed));
        self.last_anim = self.rr.needs_anim().then_some(t0);
        self.process_signals_no_redraw();
        let (layers, tree_update) = self.rr.redraw();
        let t1 = Instant::now();

        let (w, h) = self.physical_size();
        let mut scene = imaging::record::Scene::new();
        {
            let mut painter = imaging::Painter::new(&mut scene);
            painter.fill_rect(Rect::new(0.0, 0.0, w as f64, h as f64), self.base_color);
            let scale = Affine::scale(self.scale);
            for layer in &layers.layers {
                if let masonry::app::VisualLayerKind::Scene(s) = &layer.kind {
                    imaging::record::replay_transformed(s, &mut scene, scale * layer.transform);
                }
            }
        }
        let t2 = Instant::now();
        self.surface.frame(&self.qh, FrameCallbackData(self.surface.clone()));
        let result = self.backend.as_mut().unwrap().present(&mut scene, w, h, &self.surface);
        let t3 = Instant::now();
        self.needs_redraw = false;
        self.frame_pending = Some(t3);
        match result {
            Ok(timing) => {
                let s = &mut self.stats;
                s.frames += 1;
                s.passes_ms += ms(t1 - t0);
                s.compose_ms += ms(t2 - t1);
                s.render_ms += timing.render_ms;
                s.finish_ms += timing.finish_ms;
                s.max_total_ms = s.max_total_ms.max(ms(t3 - t0));
                s.first.get_or_insert(t0);
                s.last = Some(t3);
            }
            Err(e) => {
                eprintln!("kit: present failed: {e}");
                self.needs_redraw = true;
            }
        }
        if let Some(update) = tree_update {
            self.apply_tree_update(update);
        }
        if self.rr.needs_anim() {
            self.needs_redraw = true;
        }
    }

    /// Signals raised during the animation pass, before painting.
    fn process_signals_no_redraw(&mut self) {
        let redraw = self.needs_redraw;
        self.process_signals();
        self.needs_redraw = redraw;
    }

    fn apply_tree_update(&mut self, update: TreeUpdate) {
        // A text input's id belongs on its editable node (the inner TextArea).
        let ids: HashMap<NodeId, String> = driver::author_ids()
            .into_iter()
            .map(|(k, v)| {
                let target = self
                    .rr
                    .get_widget(v)
                    .and_then(|w| w.downcast::<TextInput>().map(|t| t.inner().area_pod().id()))
                    .unwrap_or(v);
                (NodeId::from(target), k)
            })
            .collect();
        let fixed = self.tree.apply(&update, &ids);
        if let Some(adapter) = &mut self.atspi {
            let mut update = update;
            for (id, node) in fixed {
                if let Some(slot) = update.nodes.iter_mut().find(|(n, _)| *n == id) {
                    slot.1 = node;
                } else {
                    update.nodes.push((id, node));
                }
            }
            for (id, node) in update.nodes.iter_mut() {
                if let Some(a) = ids.get(id) {
                    node.set_author_id(a.clone());
                }
            }
            // Right after activation the adapter wants a complete tree, not an increment.
            if self.atspi_needs_full.swap(false, std::sync::atomic::Ordering::SeqCst) {
                if let Some(full) = self.tree.snapshot() {
                    adapter.update_if_active(|| full);
                }
            } else {
                adapter.update_if_active(|| update);
            }
        }
        self.answer_tree_requests();
    }

    fn answer_tree_requests(&mut self) {
        for (mut stream, compact) in std::mem::take(&mut self.pending_tree) {
            let tree = self.tree.to_json(self.scale, compact);
            let _ = writeln!(stream, "{}", json!({"ok": true, "tree": tree}));
        }
    }

    // --- Agent protocol: one JSON request per line, one JSON response per line.

    fn on_agent_connection(&mut self, stream: UnixStream) {
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
        let mut line = String::new();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        if reader.read_line(&mut line).is_err() {
            return;
        }
        let req: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        let mut stream = stream;
        let reply = self.handle_agent_request(&req, &stream);
        if let Some(reply) = reply {
            let _ = writeln!(stream, "{reply}");
        }
    }

    fn handle_agent_request(&mut self, req: &Value, stream: &UnixStream) -> Option<Value> {
        let cmd = req["cmd"].as_str().unwrap_or("");
        match cmd {
            "tree" => {
                // Answer after the next frame so the tree reflects every change made so far.
                let compact = !req["raw"].as_bool().unwrap_or(false);
                self.pending_tree.push((stream.try_clone().ok()?, compact));
                if !self.needs_redraw {
                    self.needs_redraw = true;
                }
                None
            }
            "ids" => Some(json!({"ok": true, "ids": driver::author_ids().keys().collect::<Vec<_>>()})),
            "do" => Some(self.agent_action(req)),
            "stats" => {
                let s = std::mem::take(&mut self.stats);
                let n = s.frames.max(1) as f64;
                let span = match (s.first, s.last) {
                    (Some(a), Some(b)) => (b - a).as_secs_f64(),
                    _ => 0.0,
                };
                Some(json!({
                    "ok": true,
                    "renderer": self.backend.as_ref().map(|b| b.describe()),
                    "size": self.physical_size(),
                    "scale": self.scale,
                    "frames": s.frames,
                    "fps": if span > 0.0 { (s.frames as f64 - 1.0) / span } else { 0.0 },
                    "avg_ms": {
                        "masonry_passes": s.passes_ms / n,
                        "compose": s.compose_ms / n,
                        "render": s.render_ms / n,
                        "finish": s.finish_ms / n,
                        "total": (s.passes_ms + s.compose_ms + s.render_ms + s.finish_ms) / n,
                    },
                    "max_total_ms": s.max_total_ms,
                }))
            }
            "redraw" => {
                // Force a full repaint (for timing the renderer on an otherwise idle window).
                self.rr.edit_main_subwindow(|mut w| w.ctx.request_paint_only());
                self.needs_redraw = true;
                Some(json!({"ok": true}))
            }
            _ => Some(json!({"ok": false, "error": format!("unknown cmd {cmd:?}")})),
        }
    }

    fn agent_action(&mut self, req: &Value) -> Value {
        let id = req["id"].as_str().unwrap_or("");
        let action = req["action"].as_str().unwrap_or("click");
        let Some(widget) = driver::author_ids().get(id).copied() else {
            return json!({"ok": false, "error": format!("no widget with id {id:?}")});
        };
        // Text inputs: the editable node is the inner TextArea.
        let text_area = self
            .rr
            .get_widget(widget)
            .and_then(|w| w.downcast::<TextInput>().map(|t| t.inner().area_pod().id()));
        let target = text_area.unwrap_or(widget);
        if action == "setValue" {
            let value = req["value"].as_str().unwrap_or("").to_string();
            if text_area.is_none() {
                return json!({"ok": false, "error": "setValue is only supported on text inputs"});
            }
            // Masonry's TextArea ignores AccessKit SetValue, so set the text on the widget
            // directly, then report the change the way typing would, so Xilem's view (and so
            // the app's state) sees it.
            self.rr.edit_widget(target, |mut w| {
                let mut area = w.downcast::<TextArea<true>>();
                TextArea::reset_text(&mut area, &value);
            });
            self.app
                .on_action(&mut self.rr, target, Box::new(TextAction::Changed(value)));
            self.needs_redraw = true;
            return json!({"ok": true});
        }
        let Some(act) = action_from_name(action) else {
            return json!({"ok": false, "error": format!("unknown action {action:?}")});
        };
        let data = req["value"].as_str().map(|v| ActionData::Value(v.into()));
        self.rr.handle_access_event(ActionRequest {
            action: act,
            target_tree: TreeId::ROOT,
            target_node: NodeId::from(target),
            data,
        });
        self.process_signals();
        json!({"ok": true})
    }

    fn on_host_msg(&mut self, msg: HostMsg) {
        match msg {
            HostMsg::Async(path, message) => self.app.on_async(&mut self.rr, path, message),
            HostMsg::External => self.app.on_external(&mut self.rr),
            HostMsg::Access(req) => {
                self.rr.handle_access_event(req);
            }
            HostMsg::AccessActivated => {
                if self.atspi_needs_full.swap(false, std::sync::atomic::Ordering::SeqCst)
                    && let (Some(adapter), Some(full)) = (&mut self.atspi, self.tree.snapshot())
                {
                    adapter.update_if_active(|| full);
                }
            }
        }
    }

    // --- text-input-v3

    fn sync_text_input(&mut self) {
        let Some(ti) = &self.text_input else { return };
        if !self.ime.entered {
            return;
        }
        if self.ime.allowed {
            ti.enable();
            ti.set_content_type(
                zwp_text_input_v3::ContentHint::None,
                zwp_text_input_v3::ContentPurpose::Normal,
            );
            if let Some(r) = self.ime.cursor {
                ti.set_cursor_rectangle(r.x0 as i32, r.y0 as i32, r.width() as i32, r.height() as i32);
            }
        } else {
            ti.disable();
        }
        ti.commit();
        self.ime.serial += 1;
    }

    fn text_event(&mut self, e: TextEvent) {
        self.rr.handle_text_event(e);
        self.process_signals();
    }

    // --- pointer

    fn pointer_state(&self) -> PointerState {
        PointerState {
            position: self.pointer_pos,
            buttons: self.buttons,
            modifiers: self.mods,
            count: self.last_click.map(|c| c.1).unwrap_or(0),
            ..Default::default()
        }
    }
}

fn pointer_info() -> PointerInfo {
    PointerInfo {
        pointer_id: Some(PointerId::PRIMARY),
        persistent_device_id: None,
        pointer_type: PointerType::Mouse,
    }
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

// ---------------------------------------------------------------------------------------------
// AT-SPI adapter callbacks (called on accesskit_unix's thread)

struct AtspiActivation(Waker, Arc<std::sync::atomic::AtomicBool>);
impl accesskit::ActivationHandler for AtspiActivation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        // Flag synchronously so that no incremental update is sent before the full one.
        self.1.store(true, std::sync::atomic::Ordering::SeqCst);
        let _ = self.0.send(HostMsg::AccessActivated);
        None
    }
}
struct AtspiActions(Waker);
impl accesskit::ActionHandler for AtspiActions {
    fn do_action(&mut self, request: ActionRequest) {
        let _ = self.0.send(HostMsg::Access(request));
    }
}
struct AtspiDeactivation;
impl accesskit::DeactivationHandler for AtspiDeactivation {
    fn deactivate_accessibility(&mut self) {}
}

// ---------------------------------------------------------------------------------------------
// Wayland handlers

/// User data for protocol objects whose events we ignore.
pub struct NoEvents;
impl<I: Proxy> smithay_client_toolkit::dispatch2::Dispatch2<I, Host> for NoEvents {
    fn event(&self, _: &mut Host, _: &I, _: I::Event, _: &Connection, _: &QueueHandle<Host>) {}
}

struct FractionalData;
impl smithay_client_toolkit::dispatch2::Dispatch2<WpFractionalScaleV1, Host> for FractionalData {
    fn event(
        &self,
        host: &mut Host,
        _: &WpFractionalScaleV1,
        event: wp_fractional_scale_v1::Event,
        _: &Connection,
        _: &QueueHandle<Host>,
    ) {
        if let wp_fractional_scale_v1::Event::PreferredScale { scale } = event {
            host.set_scale(scale as f64 / 120.0);
        }
    }
}

struct TextInputData;
impl smithay_client_toolkit::dispatch2::Dispatch2<ZwpTextInputV3, Host> for TextInputData {
    fn event(
        &self,
        host: &mut Host,
        _: &ZwpTextInputV3,
        event: zwp_text_input_v3::Event,
        _: &Connection,
        _: &QueueHandle<Host>,
    ) {
        use zwp_text_input_v3::Event as E;
        match event {
            E::Enter { surface } if surface == host.surface => {
                host.ime.entered = true;
                host.text_event(TextEvent::Ime(Ime::Enabled));
                host.sync_text_input();
            }
            E::Leave { .. } => {
                host.ime.entered = false;
                if let Some(ti) = &host.text_input {
                    ti.disable();
                    ti.commit();
                }
                host.text_event(TextEvent::Ime(Ime::Disabled));
            }
            E::PreeditString { text, cursor_begin, cursor_end } => {
                host.ime.preedit = Some((text.unwrap_or_default(), cursor_begin, cursor_end));
            }
            E::CommitString { text } => host.ime.commit = Some(text.unwrap_or_default()),
            E::DeleteSurroundingText { .. } => {
                eprintln!("kit: IME asked to delete surrounding text (not supported by Masonry)");
            }
            E::Done { .. } => {
                // Apply in the order text-input-v3 specifies: clear preedit, commit, new preedit.
                let preedit = host.ime.preedit.take();
                if let Some(text) = host.ime.commit.take() {
                    host.text_event(TextEvent::Ime(Ime::Preedit(String::new(), None)));
                    host.text_event(TextEvent::Ime(Ime::Commit(text)));
                }
                let (text, b, e) = preedit.unwrap_or_default();
                let cursor = (b >= 0 && e >= 0).then_some((b as usize, e as usize));
                host.text_event(TextEvent::Ime(Ime::Preedit(text, cursor)));
            }
            _ => {}
        }
    }
}

impl CompositorHandler for Host {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, factor: i32) {
        if !self.has_fractional {
            self.set_scale(factor as f64);
        }
    }
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: wl_output::Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {
        self.frame_pending = None;
    }
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
}

impl OutputHandler for Host {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
}

impl WindowHandler for Host {
    fn request_close(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &Window) {
        self.exit = true;
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &Window, configure: WindowConfigure, _: u32) {
        let w = configure.new_size.0.map(|v| v.get()).unwrap_or(self.logical.0);
        let h = configure.new_size.1.map(|v| v.get()).unwrap_or(self.logical.1);
        self.logical = (w, h);
        self.configured = true;
        self.resize();
    }
}

impl LayerShellHandler for Host {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) {
        self.exit = true;
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface, configure: LayerSurfaceConfigure, _: u32) {
        let (w, h) = configure.new_size;
        if w > 0 {
            self.logical.0 = w;
        }
        if h > 0 {
            self.logical.1 = h;
        }
        self.configured = true;
        self.resize();
    }
}

impl SeatHandler for Host {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }
    fn new_seat(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: wl_seat::WlSeat) {
        if self.text_input.is_none()
            && let Some(m) = &self.text_input_manager
        {
            self.text_input = Some(m.get_text_input(&seat, qh, TextInputData));
        }
    }
    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: wl_seat::WlSeat, capability: Capability) {
        if self.text_input.is_none()
            && let Some(m) = &self.text_input_manager
        {
            self.text_input = Some(m.get_text_input(&seat, qh, TextInputData));
        }
        if capability == Capability::Keyboard && self.keyboard.is_none() {
            let kb = self.seat_state.get_keyboard_with_repeat(
                qh,
                &seat,
                None,
                self.loop_handle.clone(),
                Box::new(|host: &mut Host, _, event| {
                    let e = keys::key_event(&event, KeyState::Down, host.mods, true);
                    host.text_event(TextEvent::Keyboard(e));
                }),
            );
            self.keyboard = kb.ok();
        }
        if capability == Capability::Pointer && self.pointer.is_none() {
            self.pointer = self.seat_state.get_pointer(qh, &seat).ok();
        }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat, capability: Capability) {
        if capability == Capability::Keyboard {
            if let Some(k) = self.keyboard.take() {
                k.release();
            }
        }
        if capability == Capability::Pointer {
            if let Some(p) = self.pointer.take() {
                p.release();
            }
        }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl KeyboardHandler for Host {
    fn enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, surface: &wl_surface::WlSurface, _: u32, _: &[u32], _: &[Keysym]) {
        if *surface == self.surface {
            self.text_event(TextEvent::WindowFocusChange(true));
            if let Some(a) = &mut self.atspi {
                a.update_window_focus_state(true);
            }
        }
    }
    fn leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, surface: &wl_surface::WlSurface, _: u32) {
        if *surface == self.surface {
            self.text_event(TextEvent::WindowFocusChange(false));
            if let Some(a) = &mut self.atspi {
                a.update_window_focus_state(false);
            }
        }
    }
    fn press_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, event: KeyEvent) {
        let e = keys::key_event(&event, KeyState::Down, self.mods, false);
        self.text_event(TextEvent::Keyboard(e));
    }
    fn repeat_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, event: KeyEvent) {
        let e = keys::key_event(&event, KeyState::Down, self.mods, true);
        self.text_event(TextEvent::Keyboard(e));
    }
    fn release_key(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, event: KeyEvent) {
        let e = keys::key_event(&event, KeyState::Up, self.mods, false);
        self.text_event(TextEvent::Keyboard(e));
    }
    fn update_modifiers(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_keyboard::WlKeyboard, _: u32, modifiers: Modifiers, _: RawModifiers, _: u32) {
        self.mods = keys::modifiers(&modifiers);
    }
}

impl PointerHandler for Host {
    fn pointer_frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_pointer::WlPointer, events: &[SctkPointerEvent]) {
        for event in events {
            if event.surface != self.surface {
                continue;
            }
            self.pointer_pos = PhysicalPosition::new(event.position.0 * self.scale, event.position.1 * self.scale);
            let pe = match event.kind {
                PointerEventKind::Enter { .. } => PointerEvent::Enter(pointer_info()),
                PointerEventKind::Leave { .. } => PointerEvent::Leave(pointer_info()),
                PointerEventKind::Motion { .. } => PointerEvent::Move(PointerUpdate {
                    pointer: pointer_info(),
                    current: self.pointer_state(),
                    coalesced: vec![],
                    predicted: vec![],
                }),
                PointerEventKind::Press { button, .. } | PointerEventKind::Release { button, .. } => {
                    let b = match button {
                        0x110 => PointerButton::Primary,
                        0x111 => PointerButton::Secondary,
                        0x112 => PointerButton::Auxiliary,
                        _ => PointerButton::Primary,
                    };
                    let down = matches!(event.kind, PointerEventKind::Press { .. });
                    if down {
                        self.buttons.insert(b);
                        let now = Instant::now();
                        let count = match self.last_click {
                            Some((t, c)) if now - t < Duration::from_millis(400) => c.saturating_add(1),
                            _ => 1,
                        };
                        self.last_click = Some((now, count));
                    } else {
                        self.buttons.remove(b);
                    }
                    let ev = PointerButtonEvent { button: Some(b), pointer: pointer_info(), state: self.pointer_state() };
                    if down { PointerEvent::Down(ev) } else { PointerEvent::Up(ev) }
                }
                PointerEventKind::Axis { horizontal, vertical, .. } => PointerEvent::Scroll(PointerScrollEvent {
                    pointer: pointer_info(),
                    delta: ScrollDelta::PixelDelta(PhysicalPosition::new(
                        -horizontal.absolute * self.scale,
                        -vertical.absolute * self.scale,
                    )),
                    state: self.pointer_state(),
                }),
            };
            self.rr.handle_pointer_event(pe);
            self.process_signals();
        }
    }
}

impl ShmHandler for Host {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

delegate_registry!(Host);
impl ProvidesRegistryState for Host {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState, SeatState];
}
delegate_dispatch2!(Host);
