//! Step 7: a layer-shell panel. Dioxus Native's window layer is winit, which has
//! no layer-shell support, so this is a small custom host: smithay-client-toolkit
//! for the Wayland side (layer surface, pointer, shared-memory buffers), and the
//! Blitz pieces directly: a `DioxusDocument` (vdom plus DOM, style and layout),
//! `blitz_paint::paint_scene`, and vello_cpu to draw into the buffer.
//!
//! What a production host would add: keyboard and IME, the accessibility adapter,
//! frame callbacks for animation, the GPU path, multiple outputs.

use std::sync::Arc;
use std::task::{Wake, Waker};
use std::time::{Duration, Instant};

use anyrender::ImageRenderer;
use anyrender_vello_cpu::VelloCpuImageRenderer;
use blitz_dom::{Document, DocumentConfig};
use blitz_traits::events::{
    BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords, PointerDetails, UiEvent,
    UiEventData,
};
use blitz_traits::shell::{ColorScheme, Viewport};
use blitz_traits::time::Timestamp;
use dioxus_native::prelude::*;
use dioxus_native_dom::DioxusDocument;
use smithay_client_toolkit::reexports::calloop::{self, EventLoop, channel};
use smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource;
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState, FrameCallbackData},
    delegate_registry,
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        Capability, SeatHandler, SeatState,
        pointer::{PointerEvent, PointerEventKind, PointerHandler},
    },
    shell::{
        WaylandSurface,
        wlr_layer::{Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure},
    },
    shm::{Shm, ShmHandler, slot::SlotPool},
};
use wayland_client::{
    Connection, QueueHandle,
    globals::registry_queue_init,
    protocol::{wl_output, wl_pointer, wl_seat, wl_shm, wl_surface},
};

const HEIGHT: u32 = 48;

fn panel() -> Element {
    let mut active = use_signal(|| 1usize);
    let mut now = use_signal(clock_text);
    use_hook(|| {
        spawn(async move {
            loop {
                livedb::sleep(Duration::from_secs(1)).await;
                now.set(clock_text());
            }
        })
    });
    rsx! {
        style { {PANEL_CSS} }
        div { class: "bar",
            div { class: "left",
                span { class: "logo", "◆ Rouge" }
                for i in 1..=4usize {
                    button {
                        key: "{i}",
                        id: "workspace-{i}",
                        class: if active() == i { "ws active" } else { "ws" },
                        onclick: move |_| active.set(i),
                        "{i}"
                    }
                }
            }
            div { class: "center", id: "clock", "{now}" }
            div { class: "right",
                span { class: "pill", "Workspace {active}" }
                span { class: "pill", "🔋 87%" }
            }
        }
    }
}

fn clock_text() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    format!("{:02}:{:02}:{:02} UTC", secs / 3600 % 24, secs / 60 % 60, secs % 60)
}

const PANEL_CSS: &str = r#"
html, body { margin: 0; background: transparent; font-family: "Noto Sans", sans-serif; font-size: 14px; }
.bar {
  height: 40px; margin: 4px 8px; padding: 0 12px;
  display: flex; align-items: center; justify-content: space-between;
  border-radius: 14px; color: #eef0ff;
  background: rgba(24, 26, 40, 0.86);
  box-shadow: 0 2px 6px rgba(0,0,0,.35);
}
.left, .right { display: flex; align-items: center; gap: 6px; flex: 1; }
.right { justify-content: flex-end; }
.center { font-weight: 600; font-variant-numeric: tabular-nums; }
.logo { font-weight: 700; margin-right: 8px; color: #b9b9ff; }
.ws { font: inherit; width: 28px; height: 28px; border-radius: 8px; border: none; color: #cfd3ff;
      background: rgba(255,255,255,.08); transition: background-color 200ms ease; }
.ws.active { background: #5b5bf0; color: white; }
.pill { padding: 4px 10px; border-radius: 999px; background: rgba(255,255,255,.1); }
"#;

struct NotifyWaker(channel::Sender<()>);
impl Wake for NotifyWaker {
    fn wake(self: Arc<Self>) {
        let _ = self.0.send(());
    }
}

struct App {
    registry_state: RegistryState,
    seat_state: SeatState,
    output_state: OutputState,
    shm: Shm,
    layer: LayerSurface,
    pool: SlotPool,
    pointer: Option<wl_pointer::WlPointer>,
    width: u32,
    height: u32,
    scale: i32,
    configured: bool,
    dirty: bool,
    exit: bool,
    doc: DioxusDocument,
    renderer: VelloCpuImageRenderer,
    rgba: Vec<u8>,
    waker: Waker,
    clock: Instant,
    buttons: MouseEventButtons,
    frames: u64,
    shot: Option<String>,
}

impl App {
    fn now(&self) -> Timestamp {
        Timestamp::from_duration(self.clock.elapsed())
    }

    fn pointer_event(&self, x: f64, y: f64, button: MouseEventButton) -> BlitzPointerEvent {
        let (x, y) = (x as f32, y as f32);
        BlitzPointerEvent {
            id: BlitzPointerId::MOUSE,
            is_primary: true,
            coords: PointerCoords { page_x: x, page_y: y, screen_x: x, screen_y: y, client_x: x, client_y: y },
            button,
            buttons: self.buttons,
            mods: Default::default(),
            details: PointerDetails::default(),
            element: Default::default(),
            active_pointers: Default::default(),
        }
    }

    fn poll(&mut self) {
        let cx = std::task::Context::from_waker(&self.waker);
        if self.doc.poll(Some(cx)) {
            self.dirty = true;
        }
    }

    fn draw(&mut self, qh: &QueueHandle<Self>) {
        if !self.configured || self.width == 0 {
            return;
        }
        let start = Instant::now();
        let (w, h) = (self.width * self.scale as u32, self.height * self.scale as u32);
        {
            let mut inner = self.doc.inner_mut();
            inner.viewport_mut().window_size = (w, h);
            inner.viewport_mut().hidpi_scale = self.scale as f32;
        }
        let now = self.now();
        self.doc.resolve_and_settle(now, Some(&self.waker));
        self.rgba.resize((w * h * 4) as usize, 0);
        self.renderer.resize(w, h);
        {
            let mut inner = self.doc.inner_mut();
            let scale = self.scale as f64;
            self.renderer.render(
                |scene| blitz_paint::paint_scene(scene, &mut inner, scale, w, h, 0, 0),
                &mut self.rgba,
            );
        }
        let stride = w as i32 * 4;
        let (buffer, canvas) = self
            .pool
            .create_buffer(w as i32, h as i32, stride, wl_shm::Format::Argb8888)
            .expect("create buffer");
        // vello_cpu writes premultiplied RGBA; wl_shm ARGB8888 is premultiplied BGRA in memory.
        for (dst, src) in canvas.chunks_exact_mut(4).zip(self.rgba.chunks_exact(4)) {
            dst[0] = src[2];
            dst[1] = src[1];
            dst[2] = src[0];
            dst[3] = src[3];
        }
        if let Some(path) = self.shot.take() {
            write_ppm_rgba(&path, w, h, &self.rgba);
        }
        let surface = self.layer.wl_surface();
        surface.set_buffer_scale(self.scale);
        surface.damage_buffer(0, 0, w as i32, h as i32);
        buffer.attach_to(surface).expect("attach");
        let animating = self.doc.inner().is_animating();
        if animating {
            surface.frame(qh, FrameCallbackData(surface.clone()));
        }
        self.layer.commit();
        self.dirty = false;
        self.frames += 1;
        if std::env::var_os("PANEL_LOG_FRAMES").is_some() {
            eprintln!("panel frame {} {}x{} in {:?}", self.frames, w, h, start.elapsed());
        }
    }
}

/// Debug aid: dump the panel's own pixels (premultiplied RGBA) as PPM over black.
fn write_ppm_rgba(path: &str, w: u32, h: u32, rgba: &[u8]) {
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    for px in rgba.chunks_exact(4) {
        out.extend_from_slice(&px[..3]);
    }
    let _ = std::fs::write(path, out);
}

fn main() {
    let conn = Connection::connect_to_env().expect("connect to Wayland");
    let (globals, event_queue) = registry_queue_init(&conn).expect("registry");
    let qh = event_queue.handle();
    let mut event_loop: EventLoop<App> = EventLoop::try_new().expect("event loop");
    WaylandSource::new(conn.clone(), event_queue)
        .insert(event_loop.handle())
        .expect("wayland source");

    let compositor = CompositorState::bind(&globals, &qh).expect("wl_compositor");
    let layer_shell = LayerShell::bind(&globals, &qh).expect("zwlr_layer_shell_v1 (layer shell) not available");
    let shm = Shm::bind(&globals, &qh).expect("wl_shm");

    let surface = compositor.create_surface(&qh);
    let layer = layer_shell.create_layer_surface(&qh, surface, Layer::Top, Some("rouge-panel"), None);
    layer.set_anchor(Anchor::TOP | Anchor::LEFT | Anchor::RIGHT);
    layer.set_size(0, HEIGHT);
    layer.set_exclusive_zone(HEIGHT as i32);
    layer.set_keyboard_interactivity(KeyboardInteractivity::None);
    layer.commit();

    // Wake the loop whenever the vdom has work (timers, signals set from tasks).
    let (wake_tx, wake_rx) = channel::channel::<()>();
    event_loop
        .handle()
        .insert_source(wake_rx, |_, _, app: &mut App| {
            app.poll();
        })
        .expect("waker source");
    let waker = Waker::from(Arc::new(NotifyWaker(wake_tx)));

    let vdom = VirtualDom::new(panel);
    let mut doc = DioxusDocument::new(
        vdom,
        DocumentConfig {
            viewport: Some(Viewport::new(1, 1, 1.0, ColorScheme::Dark)),
            ..Default::default()
        },
    );
    doc.initial_build();

    let pool = SlotPool::new(1920 * 2 * HEIGHT as usize * 2 * 4, &shm).expect("pool");
    let mut app = App {
        registry_state: RegistryState::new(&globals),
        seat_state: SeatState::new(&globals, &qh),
        output_state: OutputState::new(&globals, &qh),
        shm,
        layer,
        pool,
        pointer: None,
        width: 0,
        height: HEIGHT,
        scale: 1,
        configured: false,
        dirty: true,
        exit: false,
        doc,
        renderer: VelloCpuImageRenderer::new(1, 1),
        rgba: Vec::new(),
        waker,
        clock: Instant::now(),
        buttons: MouseEventButtons::None,
        frames: 0,
        shot: std::env::var("PANEL_SHOT").ok(),
    };
    app.poll();

    while !app.exit {
        event_loop.dispatch(Duration::from_millis(1000), &mut app).expect("dispatch");
        if app.dirty {
            app.draw(&qh);
        }
    }
    let _: &calloop::LoopHandle<App> = &event_loop.handle();
}

impl CompositorHandler for App {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, factor: i32) {
        self.scale = factor.max(1);
        self.dirty = true;
    }
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: wl_output::Transform) {}
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {
        // An animation is running: draw the next frame.
        self.dirty = true;
    }
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
}

impl OutputHandler for App {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
}

impl LayerShellHandler for App {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) {
        self.exit = true;
    }
    fn configure(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface, configure: LayerSurfaceConfigure, _: u32) {
        let (w, h) = configure.new_size;
        self.width = if w == 0 { 1920 } else { w };
        self.height = if h == 0 { HEIGHT } else { h };
        self.configured = true;
        self.dirty = true;
    }
}

impl SeatHandler for App {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, seat: wl_seat::WlSeat, capability: Capability) {
        if capability == Capability::Pointer && self.pointer.is_none() {
            self.pointer = Some(self.seat_state.get_pointer(qh, &seat).expect("pointer"));
        }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat, capability: Capability) {
        if capability == Capability::Pointer
            && let Some(p) = self.pointer.take()
        {
            p.release();
        }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl PointerHandler for App {
    fn pointer_frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_pointer::WlPointer, events: &[PointerEvent]) {
        for event in events {
            let (x, y) = event.position;
            let now = self.now();
            let data = match event.kind {
                PointerEventKind::Motion { .. } | PointerEventKind::Enter { .. } => {
                    UiEventData::PointerMove(self.pointer_event(x, y, MouseEventButton::Main))
                }
                PointerEventKind::Leave { .. } => UiEventData::PointerLeave(self.pointer_event(x, y, MouseEventButton::Main)),
                PointerEventKind::Press { .. } => {
                    self.buttons = MouseEventButtons::Primary;
                    UiEventData::PointerDown(self.pointer_event(x, y, MouseEventButton::Main))
                }
                PointerEventKind::Release { .. } => {
                    self.buttons = MouseEventButtons::None;
                    UiEventData::PointerUp(self.pointer_event(x, y, MouseEventButton::Main))
                }
                PointerEventKind::Axis { .. } => continue,
            };
            self.doc.handle_ui_event(UiEvent::new(data, now));
            self.poll();
            self.dirty = true;
        }
    }
}

impl ShmHandler for App {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for App {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState, SeatState];
}

delegate_registry!(App);
smithay_client_toolkit::delegate_dispatch2!(App);
