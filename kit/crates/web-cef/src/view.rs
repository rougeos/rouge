//! One web view: a windowless browser whose frames go to a surface, and the surface's input
//! sent back to it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use cef::*;
use kit_core::surface::{self as ks, Alpha, Frame as Picture, FrameHandle, Input, Layer, SurfaceClient, SurfaceHold, SurfaceSize};
use kit_web::line::within;
use kit_web::{Events, ViewOptions, WebEvent, WebView};

use crate::{BROWSERS, CefEngine, IS_LOADED, keys, mark};

/// The platform's cursor handle in `on_cursor_change` (unused: we map the cursor type).
#[cfg(target_os = "macos")]
type NativeCursor = *mut u8;
#[cfg(not(target_os = "macos"))]
type NativeCursor = std::os::raw::c_ulong;

/// Composed text goes where the caret is. With no range at all the Embedded Framework drops the text.
const AT_THE_CARET: Range = Range { from: u32::MAX, to: u32::MAX };

pub struct CefView {
    id: u32,
    engine: Arc<CefEngine>,
    hold: OnceLock<Arc<dyn SurfaceHold>>,
    events: Events,
    created: Instant,
    first: AtomicBool,
    size: Mutex<SurfaceSize>,
    /// Mouse buttons held, as the framework's event flags (moves carry them).
    buttons: Mutex<u32>,
}

impl CefView {
    pub(crate) fn new(id: u32, engine: Arc<CefEngine>, size: Option<SurfaceSize>, events: Events) -> Self {
        // One without a side when there is none yet.
        let size = within(size.unwrap_or_default());
        CefView { id, engine, hold: OnceLock::new(), events, created: Instant::now(), first: AtomicBool::new(false), size: Mutex::new(size), buttons: Mutex::new(0) }
    }

    /// Where it draws: a surface gives its hold only to a view that is there already.
    pub(crate) fn draws_on(&self, hold: Arc<dyn SurfaceHold>) {
        let _ = self.hold.set(hold);
    }

    fn surface(&self, f: impl FnOnce(&dyn SurfaceHold)) {
        if let Some(hold) = self.hold.get() {
            f(&**hold)
        }
    }

    fn browser(&self) -> Option<Browser> {
        BROWSERS.with(|b| b.borrow().get(&self.id).cloned())
    }

    /// Runs `f` with the browser on the UI thread: now if this is it, else posted. A surface may tell
    /// its size before the engine has started.
    fn with(self: &Arc<Self>, f: impl FnOnce(&Browser) + Send + 'static) {
        if IS_LOADED.load(Ordering::Acquire) && currently_on(ThreadId::UI) == 1 {
            if let Some(b) = self.browser() {
                f(&b)
            }
        } else {
            let me = self.clone();
            self.engine.post(move || {
                if let Some(b) = me.browser() {
                    f(&b)
                }
            });
        }
    }

    /// On the UI thread, with the engine started.
    pub(crate) fn open(self: &Arc<Self>, o: &ViewOptions) {
        mark("view-open");
        let info = WindowInfo { windowless_rendering_enabled: 1, shared_texture_enabled: 1, runtime_style: RuntimeStyle::ALLOY, ..Default::default() };
        let settings = BrowserSettings {
            windowless_frame_rate: if o.frame_rate == 0 { 60 } else { o.frame_rate as i32 },
            background_color: if o.transparent { 0 } else { 0xFFFF_FFFF },
            ..Default::default()
        };
        let mut client = KitClient::new(
            KitRender::new(self.clone()),
            KitDisplay::new(self.clone()),
            KitLoad::new(self.clone()),
            KitFocus::new(self.clone()),
            KitLife::new(self.clone()),
            KitRequest::new(self.clone()),
        );
        let url = CefString::from(o.url.as_str());
        match browser_host_create_browser_sync(Some(&info), Some(&mut client), Some(&url), Some(&settings), None, None) {
            Some(b) => {
                BROWSERS.with(|m| m.borrow_mut().insert(self.id, b));
            }
            None => eprintln!("kit: web: the browser was not created"),
        }
    }

    fn mouse(&self, x: f32, y: f32, mods: ks::Mods) -> MouseEvent {
        MouseEvent { x: x.round() as i32, y: y.round() as i32, modifiers: keys::flags(mods) | *self.buttons.lock().unwrap() }
    }

    fn present(&self, layer: Layer, info: &AcceleratedPaintInfo) {
        let (w, h) = (info.extra.coded_size.width.max(0) as u32, info.extra.coded_size.height.max(0) as u32);
        #[cfg(target_os = "macos")]
        let handle = FrameHandle::IoSurface(info.shared_texture_io_surface);
        // Untested: no Linux machine with a GPU was available (docs/web-view.md).
        #[cfg(target_os = "linux")]
        let planes: Vec<ks::DmabufPlane> = info.planes[..info.plane_count.clamp(0, 4) as usize].iter().map(|p| ks::DmabufPlane { fd: p.fd, offset: p.offset as u32, stride: p.stride }).collect();
        #[cfg(target_os = "linux")]
        let handle = FrameHandle::Dmabuf {
            // DRM_FORMAT_ARGB8888 ('AR24') is BGRA in memory; DRM_FORMAT_ABGR8888 ('AB24') is RGBA.
            fourcc: if info.format == ColorType::RGBA_8888 { 0x3432_4241 } else { 0x3432_5241 },
            modifier: info.modifier,
            planes: &planes,
        };
        self.surface(|s| s.present(layer, Picture { handle, width: w, height: h, alpha: Alpha::Premultiplied }, None));
        self.first_frame();
    }

    fn first_frame(&self) {
        if !self.first.swap(true, Ordering::Relaxed) {
            mark("first-frame");
            (self.events)(WebEvent::FirstFrame { ms: self.created.elapsed().as_secs_f64() * 1000.0 })
        }
    }
}

fn text(s: Option<&CefString>) -> String {
    s.map(|s| s.to_string()).unwrap_or_default()
}

// ---------------------------------------------------------------------------------------------
// The framework's handlers

wrap_client! {
    struct KitClient {
        render: RenderHandler,
        display: DisplayHandler,
        load: LoadHandler,
        focus: FocusHandler,
        life: LifeSpanHandler,
        request: RequestHandler,
    }
    impl Client {
        fn render_handler(&self) -> Option<RenderHandler> { Some(self.render.clone()) }
        fn display_handler(&self) -> Option<DisplayHandler> { Some(self.display.clone()) }
        fn load_handler(&self) -> Option<LoadHandler> { Some(self.load.clone()) }
        fn focus_handler(&self) -> Option<FocusHandler> { Some(self.focus.clone()) }
        fn life_span_handler(&self) -> Option<LifeSpanHandler> { Some(self.life.clone()) }
        fn request_handler(&self) -> Option<RequestHandler> { Some(self.request.clone()) }
    }
}

wrap_render_handler! {
    struct KitRender { view: Arc<CefView> }
    impl RenderHandler {
        fn view_rect(&self, _browser: Option<&mut Browser>, rect: Option<&mut Rect>) {
            if let Some(r) = rect {
                let s = *self.view.size.lock().unwrap();
                crate::debug(|| format!("view_rect {s:?}"));
                r.x = 0;
                r.y = 0;
                r.width = (s.width.round() as i32).max(1);
                r.height = (s.height.round() as i32).max(1);
            }
        }
        fn screen_info(&self, _browser: Option<&mut Browser>, info: Option<&mut ScreenInfo>) -> ::std::os::raw::c_int {
            let Some(i) = info else { return 0 };
            i.device_scale_factor = self.view.size.lock().unwrap().scale;
            // The page's screen is its view, so the engine places a list of the page's inside it by itself.
            let mut view = Rect::default();
            self.view_rect(None, Some(&mut view));
            (i.rect, i.available_rect) = (view.clone(), view);
            1
        }
        fn on_popup_show(&self, _browser: Option<&mut Browser>, show: ::std::os::raw::c_int) {
            if show == 0 {
                self.view.surface(|s| s.popup(None))
            }
        }
        fn on_popup_size(&self, _browser: Option<&mut Browser>, rect: Option<&Rect>) {
            if let Some(r) = rect {
                self.view.surface(|s| s.popup(Some([r.x as f32, r.y as f32, r.width as f32, r.height as f32])))
            }
        }
        fn on_accelerated_paint(&self, _browser: Option<&mut Browser>, type_: PaintElementType, _dirty: Option<&[Rect]>, info: Option<&AcceleratedPaintInfo>) {
            let Some(info) = info else { return };
            crate::debug(|| format!("accelerated paint {:?} {}x{}", type_, info.extra.coded_size.width, info.extra.coded_size.height));
            let layer = if type_ == PaintElementType::POPUP { Layer::Popup } else { Layer::Main };
            self.view.present(layer, info);
        }
        fn on_paint(&self, _browser: Option<&mut Browser>, type_: PaintElementType, _dirty: Option<&[Rect]>, buffer: *const u8, width: ::std::os::raw::c_int, height: ::std::os::raw::c_int) {
            // The software path, when the engine has no GPU (or shared textures are off).
            crate::debug(|| format!("paint {width}x{height}"));
            if buffer.is_null() || width <= 0 || height <= 0 {
                return;
            }
            let len = width as usize * height as usize * 4;
            // SAFETY: the framework lends `width * height * 4` bytes for this call.
            let data = unsafe { std::slice::from_raw_parts(buffer, len) };
            let layer = if type_ == PaintElementType::POPUP { Layer::Popup } else { Layer::Main };
            let picture = Picture { handle: FrameHandle::Bgra { data, stride: width as u32 * 4 }, width: width as u32, height: height as u32, alpha: Alpha::Premultiplied };
            self.view.surface(|s| s.present(layer, picture, None));
            self.view.first_frame();
        }
        fn on_ime_composition_range_changed(&self, _browser: Option<&mut Browser>, _range: Option<&Range>, bounds: Option<&[Rect]>) {
            if let Some(r) = bounds.and_then(|b| b.last()) {
                self.view.surface(|s| s.caret(Some([(r.x + r.width) as f32, r.y as f32, 1.0, r.height as f32])))
            }
        }
    }
}

wrap_display_handler! {
    struct KitDisplay { view: Arc<CefView> }
    impl DisplayHandler {
        fn on_address_change(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, url: Option<&CefString>) {
            if frame.is_some_and(|f| f.is_main() == 1) {
                (self.view.events)(WebEvent::Url(text(url)))
            }
        }
        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            (self.view.events)(WebEvent::Title(text(title)))
        }
        fn on_cursor_change(&self, _browser: Option<&mut Browser>, _cursor: NativeCursor, type_: CursorType, _custom: Option<&CursorInfo>) -> ::std::os::raw::c_int {
            self.view.surface(|s| s.cursor(cursor(type_)));
            1
        }
    }
}

wrap_load_handler! {
    struct KitLoad { view: Arc<CefView> }
    impl LoadHandler {
        fn on_loading_state_change(&self, _browser: Option<&mut Browser>, loading: ::std::os::raw::c_int, back: ::std::os::raw::c_int, forward: ::std::os::raw::c_int) {
            crate::debug(|| format!("loading {loading}"));
            (self.view.events)(WebEvent::Loading { loading: loading != 0, can_back: back != 0, can_forward: forward != 0 })
        }
        fn on_load_error(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, _code: Errorcode, message: Option<&CefString>, url: Option<&CefString>) {
            if frame.is_some_and(|f| f.is_main() == 1) {
                (self.view.events)(WebEvent::LoadError { url: text(url), message: text(message) })
            }
        }
    }
}

wrap_focus_handler! {
    struct KitFocus { view: Arc<CefView> }
    impl FocusHandler {
        fn on_take_focus(&self, _browser: Option<&mut Browser>, next: ::std::os::raw::c_int) {
            crate::debug(|| format!("take focus next={next}"));
            self.view.surface(|s| s.focus_next(next != 0))
        }
    }
}

wrap_request_handler! {
    struct KitRequest { view: Arc<CefView> }
    impl RequestHandler {
        fn on_render_process_terminated(&self, _browser: Option<&mut Browser>, _status: TerminationStatus, _code: ::std::os::raw::c_int, _error: Option<&CefString>) {
            (self.view.events)(WebEvent::Crashed)
        }
    }
}

wrap_life_span_handler! {
    struct KitLife { view: Arc<CefView> }
    impl LifeSpanHandler {
        fn on_before_close(&self, _browser: Option<&mut Browser>) {
            // Here already for a view that we closed; still there for a page that closed itself.
            BROWSERS.with(|b| b.borrow_mut().remove(&self.view.id));
            (self.view.events)(WebEvent::Closed)
        }
        #[allow(clippy::too_many_arguments)]
        fn on_before_popup(
            &self,
            browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _popup_id: ::std::os::raw::c_int,
            target_url: Option<&CefString>,
            _target_frame_name: Option<&CefString>,
            _disposition: WindowOpenDisposition,
            user_gesture: ::std::os::raw::c_int,
            _features: Option<&PopupFeatures>,
            _window_info: Option<&mut WindowInfo>,
            _client: Option<&mut Option<Client>>,
            _settings: Option<&mut BrowserSettings>,
            _extra: Option<&mut Option<DictionaryValue>>,
            _no_js: Option<&mut ::std::os::raw::c_int>,
        ) -> ::std::os::raw::c_int {
            // New windows open in this view (a browser would open a tab), for a person's press and a site only.
            let _ = &self.view;
            let address = text(target_url);
            let is_site = ["http://", "https://"].iter().any(|scheme| address.starts_with(scheme));
            if user_gesture == 1 && is_site && let Some(f) = browser.and_then(|b| b.main_frame()) {
                f.load_url(target_url);
            }
            1
        }
    }
}

fn cursor(t: CursorType) -> ks::Cursor {
    use ks::Cursor as C;
    match t {
        CursorType::HAND => C::Pointer,
        CursorType::IBEAM => C::Text,
        CursorType::VERTICALTEXT => C::VerticalText,
        CursorType::WAIT => C::Wait,
        CursorType::PROGRESS => C::Progress,
        CursorType::HELP => C::Help,
        CursorType::CROSS => C::Crosshair,
        CursorType::MOVE => C::Move,
        CursorType::GRAB => C::Grab,
        CursorType::GRABBING => C::Grabbing,
        CursorType::NOTALLOWED | CursorType::NODROP => C::NotAllowed,
        CursorType::COLUMNRESIZE => C::ColResize,
        CursorType::ROWRESIZE => C::RowResize,
        CursorType::EASTRESIZE | CursorType::WESTRESIZE | CursorType::EASTWESTRESIZE => C::EwResize,
        CursorType::NORTHRESIZE | CursorType::SOUTHRESIZE | CursorType::NORTHSOUTHRESIZE => C::NsResize,
        CursorType::NORTHEASTRESIZE | CursorType::SOUTHWESTRESIZE | CursorType::NORTHEASTSOUTHWESTRESIZE => C::NeswResize,
        CursorType::NORTHWESTRESIZE | CursorType::SOUTHEASTRESIZE | CursorType::NORTHWESTSOUTHEASTRESIZE => C::NwseResize,
        CursorType::ZOOMIN => C::ZoomIn,
        CursorType::ZOOMOUT => C::ZoomOut,
        CursorType::COPY => C::Copy,
        CursorType::ALIAS => C::Alias,
        CursorType::CELL => C::Cell,
        CursorType::CONTEXTMENU => C::ContextMenu,
        CursorType::NONE => C::None,
        _ => C::Default,
    }
}

// ---------------------------------------------------------------------------------------------
// The surface's side: size and input

impl SurfaceClient for CefView {
    fn resized(&self, size: SurfaceSize) {
        let size = within(size);
        let scale_changed = {
            let mut s = self.size.lock().unwrap();
            let changed = s.scale != size.scale;
            *s = size;
            changed
        };
        let me = self.self_arc();
        me.with(move |b| {
            if let Some(h) = b.host() {
                if scale_changed {
                    h.notify_screen_info_changed()
                }
                h.was_resized()
            }
        });
    }

    fn input(&self, input: Input) {
        let me = self.self_arc();
        match input {
            Input::PointerMove { x, y, mods } => {
                let e = self.mouse(x, y, mods);
                me.with(move |b| b.host().into_iter().for_each(|h| h.send_mouse_move_event(Some(&e), 0)));
            }
            Input::PointerLeave => {
                let e = self.mouse(-1.0, -1.0, ks::Mods::default());
                me.with(move |b| b.host().into_iter().for_each(|h| h.send_mouse_move_event(Some(&e), 1)));
            }
            Input::Button { x, y, button, down, clicks, mods } => {
                let (t, flag) = match button {
                    ks::Button::Secondary => (MouseButtonType::RIGHT, 64),
                    ks::Button::Middle => (MouseButtonType::MIDDLE, 32),
                    _ => (MouseButtonType::LEFT, 16),
                };
                let e = self.mouse(x, y, mods);
                {
                    let mut b = self.buttons.lock().unwrap();
                    if down { *b |= flag } else { *b &= !flag }
                }
                me.with(move |b| b.host().into_iter().for_each(|h| h.send_mouse_click_event(Some(&e), t, (!down) as i32, clicks as i32)));
            }
            Input::Wheel { x, y, dx, dy, precise, phase, mods } => {
                let ph = |p: ks::WheelPhase| match p {
                    ks::WheelPhase::Began => WheelEventPhase::BEGAN,
                    ks::WheelPhase::Moved => WheelEventPhase::CHANGED,
                    ks::WheelPhase::Ended => WheelEventPhase::ENDED,
                    ks::WheelPhase::Momentum => WheelEventPhase::CHANGED,
                };
                let momentum = phase == ks::WheelPhase::Momentum;
                let e = WheelInputEvent {
                    modifiers: keys::flags(mods),
                    x,
                    y,
                    delta_x: dx,
                    delta_y: dy,
                    delta_units: if precise { GestureScrollUnits::PRECISE_PIXEL } else { GestureScrollUnits::PIXEL },
                    phase: if precise && !momentum { ph(phase) } else { WheelEventPhase::NONE },
                    momentum_phase: if momentum { WheelEventPhase::CHANGED } else { WheelEventPhase::NONE },
                    ..Default::default()
                };
                me.with(move |b| b.host().into_iter().for_each(|h| h.send_wheel_event(Some(&e))));
            }
            Input::Key { key, down, mods, text, .. } => {
                // Editing shortcuts are menu commands on macOS; a windowless browser has no
                // menu, so they go to the frame directly.
                if down
                    && mods.meta
                    && cfg!(target_os = "macos")
                    && let ks::Key::Text(t) = &key
                {
                    let t = t.to_lowercase();
                    me.with(move |b| {
                        if let Some(f) = b.focused_frame() {
                            match t.as_str() {
                                "a" => f.select_all(),
                                "c" => f.copy(),
                                "v" => f.paste(),
                                "x" => f.cut(),
                                "z" => f.undo(),
                                _ => {}
                            }
                        }
                    });
                    return;
                }
                let (native, win, ch) = keys::codes(&key);
                let flags = keys::flags(mods);
                let ev = |t: KeyEventType, c: u16| KeyEvent { type_: t, modifiers: flags, windows_key_code: win, native_key_code: native, character: c, unmodified_character: c, ..Default::default() };
                let mut events = Vec::new();
                if down {
                    events.push(ev(KeyEventType::RAWKEYDOWN, ch));
                    if let Some(t) = text.filter(|t| !t.is_empty()) {
                        for c in t.encode_utf16() {
                            events.push(ev(KeyEventType::CHAR, c));
                        }
                    }
                } else {
                    events.push(ev(KeyEventType::KEYUP, ch));
                }
                me.with(move |b| {
                    if let Some(h) = b.host() {
                        for e in &events {
                            h.send_key_event(Some(e))
                        }
                    }
                });
            }
            Input::Commit { text } => {
                me.with(move |b| b.host().into_iter().for_each(|h| h.ime_commit_text(Some(&CefString::from(text.as_str())), Some(&AT_THE_CARET), 0)));
            }
            Input::Compose { text, cursor } => {
                me.with(move |b| {
                    if let Some(h) = b.host() {
                        if text.is_empty() {
                            h.ime_cancel_composition()
                        } else {
                            let sel = Range { from: cursor as u32, to: cursor as u32 };
                            h.ime_set_composition(Some(&CefString::from(text.as_str())), None, Some(&AT_THE_CARET), Some(&sel))
                        }
                    }
                });
            }
            Input::Focus { on } => me.with(move |b| b.host().into_iter().for_each(|h| h.set_focus(on as i32))),
        }
    }
}

impl CefView {
    /// The view's own `Arc`, from the registry of views (the surface holds the client as an
    /// `Arc<dyn SurfaceClient>`, so `self` is always behind one).
    fn self_arc(&self) -> Arc<CefView> {
        VIEWS.with_id(self.id).expect("a live view")
    }
}

/// Live views by id, so a `&self` call can reach its `Arc`.
pub(crate) struct Views(Mutex<Vec<std::sync::Weak<CefView>>>);
pub(crate) static VIEWS: Views = Views(Mutex::new(Vec::new()));

impl Views {
    pub(crate) fn add(&self, v: &Arc<CefView>) {
        let mut g = self.0.lock().unwrap();
        g.retain(|w| w.strong_count() > 0);
        g.push(Arc::downgrade(v));
    }
    fn with_id(&self, id: u32) -> Option<Arc<CefView>> {
        self.0.lock().unwrap().iter().filter_map(|w| w.upgrade()).find(|v| v.id == id)
    }
}

impl WebView for CefView {
    fn navigate(&self, url: &str) {
        let url = url.to_string();
        self.self_arc().with(move |b| {
            if let Some(f) = b.main_frame() {
                f.load_url(Some(&CefString::from(url.as_str())))
            }
        });
    }
    fn back(&self) {
        self.self_arc().with(|b| b.go_back());
    }
    fn forward(&self) {
        self.self_arc().with(|b| b.go_forward());
    }
    fn reload(&self) {
        self.self_arc().with(|b| b.reload());
    }
    fn stop(&self) {
        self.self_arc().with(|b| b.stop_load());
    }
    fn eval(&self, script: &str) -> bool {
        let s = script.to_string();
        self.self_arc().with(move |b| {
            if let Some(f) = b.main_frame() {
                f.execute_java_script(Some(&CefString::from(s.as_str())), None, 0)
            }
        });
        true
    }
    fn close(&self) {
        let id = self.id;
        self.surface(|s| s.end());
        self.engine.post(move || {
            if let Some(b) = BROWSERS.with(|m| m.borrow_mut().remove(&id))
                && let Some(h) = b.host()
            {
                h.close_browser(1)
            }
        });
    }
}
