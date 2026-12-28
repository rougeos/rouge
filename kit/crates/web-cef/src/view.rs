//! One page: a windowless browser whose pictures go to the app, and the app's input sent back to it.
//! All of it on Chromium's own thread.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use cef::*;
use kit_core::surface::{self as ks, Alpha, Frame as Picture, FrameHandle, Input, Layer, SurfaceSize};
use kit_web::ViewOptions;
use kit_web::line::message::Command as Do;
use kit_web::line::within;

use crate::{Sent, keys};

/// The platform's cursor handle in `on_cursor_change` (unused: we map the cursor type).
#[cfg(target_os = "macos")]
type NativeCursor = *mut u8;
#[cfg(not(target_os = "macos"))]
type NativeCursor = std::os::raw::c_ulong;

/// What a page does.
pub enum Event {
    /// The address shown for the page changed.
    Address(String),
    Title(String),
    Loading { loading: bool, can_back: bool, can_forward: bool },
    LoadFailed { address: String, reason: String },
    /// The page's own process is gone; a reload brings it back.
    Crashed,
    /// The page is gone, whoever closed it. The last event.
    Closed,
}

pub type Events = Box<dyn Fn(Event) + Send + Sync>;

thread_local! {
    /// By the number of their page. Never borrowed during a call into Chromium, which may call back.
    static BROWSERS: RefCell<HashMap<u32, Browser>> = RefCell::default();
}

/// Composed text goes where the caret is. With no range at all the Embedded Framework drops the text.
const AT_THE_CARET: Range = Range { from: u32::MAX, to: u32::MAX };

pub struct CefView {
    surface: Sent,
    events: Events,
    size: Mutex<SurfaceSize>,
    /// Mouse buttons held, as the framework's event flags (moves carry them).
    buttons: Mutex<u32>,
}

impl CefView {
    pub fn new(surface: Sent, size: SurfaceSize, events: Events) -> CefView {
        CefView { surface, events, size: Mutex::new(within(size)), buttons: Mutex::new(0) }
    }

    fn with(&self, f: impl FnOnce(&Browser)) {
        if let Some(browser) = BROWSERS.with(|b| b.borrow().get(&self.surface.page).cloned()) {
            f(&browser)
        }
    }

    fn with_host(&self, f: impl FnOnce(&BrowserHost)) {
        self.with(|b| {
            if let Some(host) = b.host() {
                f(&host)
            }
        });
    }

    /// Whether there is a page now.
    pub fn open(self: &Arc<Self>, o: &ViewOptions) -> bool {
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
                BROWSERS.with(|m| m.borrow_mut().insert(self.surface.page, b));
                true
            }
            None => {
                eprintln!("kit-web-engine: the browser was not created");
                false
            }
        }
    }

    fn mouse(&self, x: f32, y: f32, mods: ks::Mods) -> MouseEvent {
        MouseEvent { x: x.round() as i32, y: y.round() as i32, modifiers: keys::flags(mods) | *self.buttons.lock().unwrap() }
    }

    fn present(&self, layer: Layer, info: &AcceleratedPaintInfo) {
        let (w, h) = (info.extra.coded_size.width.max(0) as u32, info.extra.coded_size.height.max(0) as u32);
        #[cfg(target_os = "macos")]
        let handle = FrameHandle::IoSurface(info.shared_texture_io_surface);
        #[cfg(target_os = "linux")]
        let planes: Vec<ks::DmabufPlane> = info.planes[..info.plane_count.clamp(0, 4) as usize].iter().map(|p| ks::DmabufPlane { fd: p.fd, offset: p.offset as u32, stride: p.stride }).collect();
        #[cfg(target_os = "linux")]
        let handle = FrameHandle::Dmabuf {
            // DRM_FORMAT_ARGB8888 ('AR24') is BGRA in memory; DRM_FORMAT_ABGR8888 ('AB24') is RGBA.
            fourcc: if info.format == ColorType::RGBA_8888 { 0x3432_4241 } else { 0x3432_5241 },
            modifier: info.modifier,
            planes: &planes,
        };
        self.surface.present(layer, Picture { handle, width: w, height: h, alpha: Alpha::Premultiplied });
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
                self.view.surface.popup(None)
            }
        }
        fn on_popup_size(&self, _browser: Option<&mut Browser>, rect: Option<&Rect>) {
            if let Some(r) = rect {
                self.view.surface.popup(Some([r.x as f32, r.y as f32, r.width as f32, r.height as f32]))
            }
        }
        fn on_accelerated_paint(&self, _browser: Option<&mut Browser>, type_: PaintElementType, _dirty: Option<&[Rect]>, info: Option<&AcceleratedPaintInfo>) {
            let Some(info) = info else { return };
            let layer = if type_ == PaintElementType::POPUP { Layer::Popup } else { Layer::Main };
            self.view.present(layer, info);
        }
        fn on_paint(&self, _browser: Option<&mut Browser>, type_: PaintElementType, _dirty: Option<&[Rect]>, buffer: *const u8, width: ::std::os::raw::c_int, height: ::std::os::raw::c_int) {
            // The software path, when the engine has no GPU (or shared textures are off).
            if buffer.is_null() || width <= 0 || height <= 0 {
                return;
            }
            let len = width as usize * height as usize * 4;
            // SAFETY: the framework lends `width * height * 4` bytes for this call.
            let data = unsafe { std::slice::from_raw_parts(buffer, len) };
            let layer = if type_ == PaintElementType::POPUP { Layer::Popup } else { Layer::Main };
            let picture = Picture { handle: FrameHandle::Bgra { data, stride: width as u32 * 4 }, width: width as u32, height: height as u32, alpha: Alpha::Premultiplied };
            self.view.surface.present(layer, picture);
        }
        fn on_ime_composition_range_changed(&self, _browser: Option<&mut Browser>, _range: Option<&Range>, bounds: Option<&[Rect]>) {
            if let Some(r) = bounds.and_then(|b| b.last()) {
                self.view.surface.caret(Some([(r.x + r.width) as f32, r.y as f32, 1.0, r.height as f32]))
            }
        }
    }
}

wrap_display_handler! {
    struct KitDisplay { view: Arc<CefView> }
    impl DisplayHandler {
        fn on_address_change(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, url: Option<&CefString>) {
            if frame.is_some_and(|f| f.is_main() == 1) {
                (self.view.events)(Event::Address(text(url)))
            }
        }
        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            (self.view.events)(Event::Title(text(title)))
        }
        fn on_cursor_change(&self, _browser: Option<&mut Browser>, _cursor: NativeCursor, type_: CursorType, _custom: Option<&CursorInfo>) -> ::std::os::raw::c_int {
            self.view.surface.cursor(cursor(type_));
            1
        }
    }
}

wrap_load_handler! {
    struct KitLoad { view: Arc<CefView> }
    impl LoadHandler {
        fn on_loading_state_change(&self, _browser: Option<&mut Browser>, loading: ::std::os::raw::c_int, back: ::std::os::raw::c_int, forward: ::std::os::raw::c_int) {
            (self.view.events)(Event::Loading { loading: loading != 0, can_back: back != 0, can_forward: forward != 0 })
        }
        fn on_load_error(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, _code: Errorcode, message: Option<&CefString>, url: Option<&CefString>) {
            if frame.is_some_and(|f| f.is_main() == 1) {
                (self.view.events)(Event::LoadFailed { address: text(url), reason: text(message) })
            }
        }
    }
}

wrap_focus_handler! {
    struct KitFocus { view: Arc<CefView> }
    impl FocusHandler {
        fn on_take_focus(&self, _browser: Option<&mut Browser>, next: ::std::os::raw::c_int) {
            self.view.surface.focus_next(next != 0)
        }
    }
}

wrap_request_handler! {
    struct KitRequest { view: Arc<CefView> }
    impl RequestHandler {
        fn on_render_process_terminated(&self, _browser: Option<&mut Browser>, _status: TerminationStatus, _code: ::std::os::raw::c_int, _error: Option<&CefString>) {
            (self.view.events)(Event::Crashed)
        }
    }
}

wrap_life_span_handler! {
    struct KitLife { view: Arc<CefView> }
    impl LifeSpanHandler {
        fn on_before_close(&self, _browser: Option<&mut Browser>) {
            // Here already for a view that we closed; still there for a page that closed itself.
            BROWSERS.with(|b| b.borrow_mut().remove(&self.view.surface.page));
            (self.view.events)(Event::Closed)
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
// What the app asks for: size, input and commands

impl CefView {
    pub fn resized(&self, size: SurfaceSize) {
        let size = within(size);
        let scale_changed = {
            let mut s = self.size.lock().unwrap();
            let changed = s.scale != size.scale;
            *s = size;
            changed
        };
        self.with_host(|h| {
            if scale_changed {
                h.notify_screen_info_changed()
            }
            h.was_resized()
        });
    }

    pub fn input(&self, input: Input) {
        match input {
            Input::PointerMove { x, y, mods } => {
                let e = self.mouse(x, y, mods);
                self.with_host(|h| h.send_mouse_move_event(Some(&e), 0));
            }
            Input::PointerLeave => {
                let e = self.mouse(-1.0, -1.0, ks::Mods::default());
                self.with_host(|h| h.send_mouse_move_event(Some(&e), 1));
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
                self.with_host(|h| h.send_mouse_click_event(Some(&e), t, (!down) as i32, clicks as i32));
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
                self.with_host(|h| h.send_wheel_event(Some(&e)));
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
                    self.with(|b| {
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
                self.with_host(|h| events.iter().for_each(|e| h.send_key_event(Some(e))));
            }
            Input::Commit { text } => self.with_host(|h| h.ime_commit_text(Some(&CefString::from(text.as_str())), Some(&AT_THE_CARET), 0)),
            Input::Compose { text, .. } if text.is_empty() => self.with_host(|h| h.ime_cancel_composition()),
            Input::Compose { text, cursor } => {
                let sel = Range { from: cursor as u32, to: cursor as u32 };
                self.with_host(|h| h.ime_set_composition(Some(&CefString::from(text.as_str())), None, Some(&AT_THE_CARET), Some(&sel)));
            }
            Input::Focus { on } => self.with_host(|h| h.set_focus(on as i32)),
        }
    }

    pub fn go(&self, address: &str) {
        self.with(|b| b.main_frame().iter().for_each(|f| f.load_url(Some(&CefString::from(address)))));
    }

    pub fn script(&self, script: &str) {
        self.with(|b| b.main_frame().iter().for_each(|f| f.execute_java_script(Some(&CefString::from(script)), None, 0)));
    }

    pub fn command(&self, what: Do) {
        self.with(|b| match what {
            Do::Back => b.go_back(),
            Do::Forward => b.go_forward(),
            Do::Reload => b.reload(),
            Do::Stop => b.stop_load(),
        });
    }

    /// The app is done with a picture.
    pub fn done(&self, picture: u64) {
        // Chromium drew while all of them were lent: it is asked for the picture as it is now.
        if let Some(layer) = self.surface.done(picture) {
            self.with_host(|h| h.invalidate(if layer == Layer::Popup { PaintElementType::POPUP } else { PaintElementType::VIEW }));
        }
    }

    pub fn close(&self) {
        let browser = BROWSERS.with(|b| b.borrow_mut().remove(&self.surface.page));
        if let Some(host) = browser.and_then(|b| b.host()) {
            host.close_browser(1)
        }
    }
}
