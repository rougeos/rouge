//! One page: a windowless browser whose pictures go to the app, and the app's input sent back to it.
//! All of it on Chromium's own thread.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use cef::*;
use kit_core::surface::{self as ks, Alpha, Caret, CursorPicture, Frame as Picture, FrameHandle, Input, Layer, SurfaceSize};
use kit_web::ViewOptions;
use kit_web::focus::{Ask, Focus};
use kit_web::line::message::{ADDRESS, Cause, Command as Do, Editing, Ended, Profile, ToApp, written};
use kit_web::line::within;
use kit_web::press::{PAGE_ANSWER, Presses, Sent as Pressed};
use kit_web::pace::{PageCursor, Shape, Tell};

use crate::{Sent, keys, offered_view, on, on_ui_later, page, paint, say, say_offered, string, stroke};

/// The platform's cursor handle in `on_cursor_change` (unused: we map the cursor type).
#[cfg(target_os = "macos")]
type NativeCursor = *mut u8;
#[cfg(not(target_os = "macos"))]
type NativeCursor = std::os::raw::c_ulong;

/// The platform's key event in `on_key_event` (unused: ours is enough).
#[cfg(target_os = "macos")]
type NativeKey<'a> = *mut u8;
#[cfg(not(target_os = "macos"))]
type NativeKey<'a> = Option<&'a mut cef::sys::XEvent>;

/// What a page does.
pub enum Event {
    /// The address shown for the page changed.
    Address(String),
    Title(String),
    Loading { loading: bool, can_back: bool, can_forward: bool },
    LoadFailed { address: String, reason: String },
    /// Whether the engine's own page about the last failure is what the page shows.
    ErrorPage(bool),
    /// The page's own process is gone; a reload brings it back.
    Crashed(Ended),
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

/// The developer tools' message that ends the script a page is running. Its number is none that stroke.rs sends.
const END_SCRIPT: &[u8] = br#"{"id":2000000000,"method":"Runtime.terminateExecution"}"#;

/// The app writes and reads the clipboard, at the person's press: a page's script has none of its own,
/// whether the app opened the page or another page did.
const NO_CLIPBOARD: State = State::DISABLED;

pub struct CefView {
    surface: Sent,
    events: Events,
    size: Mutex<SurfaceSize>,
    /// Mouse buttons held, as the framework's event flags (moves carry them).
    buttons: Mutex<u32>,
    /// Held over what it says to the surface, so that the words go in their order.
    pointer: Mutex<PageCursor>,
    /// Where text goes in the page, and what the app was told of it.
    focus: Mutex<(Focus, Option<Caret>)>,
    /// A load that failed, until it is known whether the engine shows a page about it.
    failing: Mutex<Option<(String, String)>>,
    /// The frame that was asked what it has selected, and for which ticket, until it says.
    copying: Mutex<Option<(String, u64)>>,
    /// The same of a cut, until the app has the text and asks for it to be removed, with that text.
    cutting: Mutex<Option<(String, u64, String)>>,
    /// A page that another opened, until the app takes it. The app is told its state only, so the rest is
    /// held here or not said: whether it is one still, whether a press asked for it, the number of its
    /// opener, its address, and a load that failed meanwhile.
    offer: Option<Offer>,
    /// What it is to be: until its browser is there, the newest address asked for.
    options: Mutex<ViewOptions>,
    /// Fixed for its life.
    profile: Profile,
    /// No browser yet, as its profile's store is not ready.
    is_waiting: AtomicBool,
    has_focus: AtomicBool,
    /// The key presses that may come back unused, and whether the page's process answers.
    presses: Mutex<Presses>,
    /// Asked for of it, also while there is no browser yet.
    is_hidden: AtomicBool,
    is_watched: AtomicBool,
}

struct Offer {
    is_open: AtomicBool,
    opener: u32,
    address: String,
    from_press: bool,
    is_nested: bool,
    failed: Mutex<Option<(String, String)>>,
}

impl CefView {
    pub fn new(surface: Sent, size: SurfaceSize, events: Events, options: ViewOptions) -> CefView {
        let profile = options.profile.clone();
        CefView { surface, events, size: Mutex::new(within(size)), buttons: Mutex::new(0), pointer: Mutex::default(), focus: Mutex::default(), copying: Mutex::default(), cutting: Mutex::default(), failing: Mutex::default(), offer: None, options: Mutex::new(options), profile, is_waiting: AtomicBool::new(true), has_focus: AtomicBool::new(false), presses: Mutex::default(), is_hidden: AtomicBool::new(false), is_watched: AtomicBool::new(false) }
    }

    pub fn address(&self) -> String {
        self.options.lock().unwrap().url.clone()
    }

    pub fn profile(&self) -> &Profile {
        &self.profile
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

    /// The framework's handlers for one page.
    fn client(self: &Arc<Self>) -> Client {
        KitClient::new(
            KitRender::new(self.clone()),
            KitDisplay::new(self.clone()),
            KitLoad::new(self.clone()),
            KitFocus::new(self.clone()),
            KitLife::new(self.clone()),
            KitRequest::new(self.clone()),
            self.clone(),
        )
    }

    /// Whether there is a page now, in the store of `context`.
    pub fn open(self: &Arc<Self>, context: &mut RequestContext) -> bool {
        self.is_waiting.store(false, Ordering::Relaxed);
        let o = self.options.lock().unwrap().clone();
        let info = window();
        let settings = BrowserSettings {
            windowless_frame_rate: if o.frame_rate == 0 { 60 } else { o.frame_rate as i32 },
            background_color: if o.transparent { 0 } else { 0xFFFF_FFFF },
            javascript_access_clipboard: NO_CLIPBOARD,
            javascript_dom_paste: NO_CLIPBOARD,
            ..Default::default()
        };
        let mut client = self.client();
        let url = CefString::from(o.url.as_str());
        match browser_host_create_browser_sync(Some(&info), Some(&mut client), Some(&url), Some(&settings), None, Some(context)) {
            Some(b) => {
                BROWSERS.with(|m| m.borrow_mut().insert(self.surface.page, b));
                if self.has_focus.load(Ordering::Relaxed) {
                    self.with_host(|h| h.set_focus(1));
                }
                if self.is_hidden.load(Ordering::Relaxed) {
                    self.with_host(|h| h.was_hidden(1));
                }
                if self.is_watched.load(Ordering::Relaxed) {
                    self.watch();
                }
                true
            }
            None => {
                eprintln!("kit-web-engine: the browser was not created");
                false
            }
        }
    }

    /// Something is known of where text goes, or may have changed: the app is told, and a page's process asked.
    fn update_focus(&self, browser: &Browser, change: impl FnOnce(&mut Focus) -> Option<Ask>) {
        let size = *self.size.lock().unwrap();
        let focused = browser.focused_frame().map(|f| string(&f.identifier())).unwrap_or_default();
        let (ask, news) = {
            let mut focus = self.focus.lock().unwrap();
            let ask = change(&mut focus.0);
            let caret = focus.0.caret(size, &focused);
            (ask, (std::mem::replace(&mut focus.1, caret) != caret).then_some(caret))
        };
        if let Some(caret) = news {
            self.surface.caret(caret);
        }
        let frame = |id: &str| browser.frame_by_identifier(Some(&id.into()));
        match ask {
            Some(Ask::Element { frame: id, focus }) => _ = frame(&id).map(|f| page::send(&f, ProcessId::RENDERER, "element", focus, |_| {})),
            Some(Ask::Frames { of, focus }) => {
                _ = frame(&of).and_then(|f| f.parent()).map(|f| page::send(&f, ProcessId::RENDERER, "frames", focus, |list| _ = list.set_string(1, Some(&of.as_str().into()))));
            }
            None => {}
        }
    }

    /// What a page's process says (page.rs).
    fn hears(&self, browser: &Browser, frame: &Frame, message: &ProcessMessage) {
        let Some(said) = message.argument_list() else { return };
        let (id, focus) = (string(&frame.identifier()), said.int(0) as u32);
        if string(&message.name()) == "pong" {
            return self.answers(self.presses.lock().unwrap().answered());
        }
        if string(&message.name()) == "selected" {
            let ticket = page::ticket(&said);
            // Only the frame that was asked, once: another's process may be a hostile page's.
            let was_asked = self.copying.lock().unwrap().take_if(|(f, t)| *f == id && *t == ticket).is_some();
            if was_asked
                && !self.focus.lock().unwrap().0.is_secret(&id)
                && let Some(text) = page::selected(&said)
            {
                if let Some(cut) = self.cutting.lock().unwrap().as_mut().filter(|c| c.0 == id && c.1 == ticket) {
                    cut.2.clone_from(&text);
                }
                self.surface.copied(ticket, &text);
            }
            return;
        }
        self.update_focus(browser, |f| match string(&message.name()).as_str() {
            "takes" => f.takes(&id, page::element(&said)?),
            "is" => f.is(&id, focus, page::element(&said)),
            "holds" => {
                let (of, within, frames) = page::holds(&said);
                let held = browser.frame_by_identifier(Some(&of.as_str().into()))?;
                // Only the document that holds it can say where it is.
                (string(&held.parent()?.identifier()) == id).then(|| f.holds(&of, focus, &string(&held.url()), &frames, within))?
            }
            _ => {
                f.leaves(&id);
                None
            }
        });
    }

    fn mouse(&self, x: f32, y: f32, mods: ks::Mods) -> MouseEvent {
        MouseEvent { x: x.round() as i32, y: y.round() as i32, modifiers: keys::flags(mods) | *self.buttons.lock().unwrap() }
    }

    fn is_beside(&self, x: f32, y: f32) -> bool {
        let size = *self.size.lock().unwrap();
        x < 0.0 || y < 0.0 || x >= size.width || y >= size.height
    }

    fn cursor_said(&self, said: Shape) {
        let mut pointer = self.pointer.lock().unwrap();
        let tell = pointer.engine_says(said, Instant::now());
        self.tell_pointer(tell);
    }

    /// Tells the app; a picture no more often than [`PageCursor`] lets it.
    fn tell_pointer(&self, tell: Option<Tell>) {
        match tell {
            Some(Tell::Named(cursor)) => self.surface.cursor(cursor),
            Some(Tell::Picture(picture)) => self.surface.cursor_picture(&picture),
            Some(Tell::Later(wait)) => {
                let page = self.surface.page;
                on_ui_later(wait, Box::new(move || _ = on(page).map(|view| view.say_waiting())));
            }
            None => {}
        }
    }

    pub fn say_waiting(&self) {
        let mut pointer = self.pointer.lock().unwrap();
        let tell = pointer.due(Instant::now());
        self.tell_pointer(tell);
    }

    /// The document that gave a shape is not there, or not seen.
    fn drop_picture(&self) {
        let mut pointer = self.pointer.lock().unwrap();
        let tell = pointer.drop_shape();
        self.tell_pointer(Some(tell));
    }

    fn set_beside(&self, is_beside: bool) {
        let mut pointer = self.pointer.lock().unwrap();
        let tell = pointer.set_beside(is_beside, Instant::now());
        self.tell_pointer(tell);
    }

    /// The pointer is on the page no more: its shape is not kept, or it would show for a moment where the
    /// pointer comes back, over something else. The engine says it again when the pointer does. With a
    /// button held the shape is the drag's and stays.
    fn forget_cursor(&self) {
        if *self.buttons.lock().unwrap() == 0 {
            let mut pointer = self.pointer.lock().unwrap();
            pointer.forget();
            self.surface.cursor(ks::Cursor::Default);
        }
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
        self.surface.present(layer, Picture { handle, width: w, height: h, alpha: Alpha::Premultiplied, form: Default::default() });
    }
}

fn window() -> WindowInfo {
    WindowInfo { windowless_rendering_enabled: 1, shared_texture_enabled: i32::from(!crate::SERVED.get().is_some_and(|served| served.is_software())), runtime_style: RuntimeStyle::ALLOY, ..Default::default() }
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
        view: Arc<CefView>,
    }
    impl Client {
        fn render_handler(&self) -> Option<RenderHandler> { Some(self.render.clone()) }
        fn display_handler(&self) -> Option<DisplayHandler> { Some(self.display.clone()) }
        fn load_handler(&self) -> Option<LoadHandler> { Some(self.load.clone()) }
        fn focus_handler(&self) -> Option<FocusHandler> { Some(self.focus.clone()) }
        fn life_span_handler(&self) -> Option<LifeSpanHandler> { Some(self.life.clone()) }
        fn request_handler(&self) -> Option<RequestHandler> { Some(self.request.clone()) }
        fn keyboard_handler(&self) -> Option<KeyboardHandler> { Some(KitKeys::new(self.view.clone())) }
        fn download_handler(&self) -> Option<DownloadHandler> { Some(crate::download::Handler::new(self.view.page())) }
        fn frame_handler(&self) -> Option<FrameHandler> { Some(KitFrames::new(self.view.clone())) }
        fn on_process_message_received(&self, browser: Option<&mut Browser>, frame: Option<&mut Frame>, _source: ProcessId, message: Option<&mut ProcessMessage>) -> ::std::os::raw::c_int {
            let (Some(browser), Some(frame), Some(message)) = (browser, frame, message) else { return 0 };
            self.view.hears(browser, frame, message);
            1
        }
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
            if paint::waiting(self.view.page()) {
                return;
            }
            let Some(info) = info else { return };
            let layer = if type_ == PaintElementType::POPUP { Layer::Popup } else { Layer::Main };
            self.view.present(layer, info);
        }
        fn on_paint(&self, _browser: Option<&mut Browser>, type_: PaintElementType, _dirty: Option<&[Rect]>, buffer: *const u8, width: ::std::os::raw::c_int, height: ::std::os::raw::c_int) {
            // The software path, when the engine has no GPU (or shared textures are off).
            if buffer.is_null() || width <= 0 || height <= 0 || paint::waiting(self.view.page()) {
                return;
            }
            let len = width as usize * height as usize * 4;
            // SAFETY: the framework lends `width * height * 4` bytes for this call.
            let data = unsafe { std::slice::from_raw_parts(buffer, len) };
            let layer = if type_ == PaintElementType::POPUP { Layer::Popup } else { Layer::Main };
            let picture = Picture { handle: FrameHandle::Bgra { data, stride: width as u32 * 4 }, width: width as u32, height: height as u32, alpha: Alpha::Premultiplied, form: Default::default() };
            self.view.surface.present(layer, picture);
        }
        fn on_ime_composition_range_changed(&self, browser: Option<&mut Browser>, _range: Option<&Range>, bounds: Option<&[Rect]>) {
            let (Some(browser), Some(r)) = (browser, bounds.and_then(|b| b.last())) else { return };
            self.view.update_focus(browser, |f| {
                f.word([(r.x + r.width) as f32, r.y as f32, 1.0, r.height as f32]);
                None
            });
        }

        fn on_text_selection_changed(&self, browser: Option<&mut Browser>, _text: Option<&CefString>, _range: Option<&Range>) {
            browser.iter().for_each(|b| self.view.update_focus(b, Focus::ask));
        }

        fn on_virtual_keyboard_requested(&self, browser: Option<&mut Browser>, _mode: TextInputMode) {
            browser.iter().for_each(|b| self.view.update_focus(b, Focus::ask));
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
        fn on_cursor_change(&self, _browser: Option<&mut Browser>, _cursor: NativeCursor, type_: CursorType, custom: Option<&CursorInfo>) -> ::std::os::raw::c_int {
            // A picture that we do not take shows our arrow, which is what `cursor` makes of `CUSTOM`.
            let picture = custom.filter(|_| type_ == CursorType::CUSTOM).and_then(picture_of);
            self.view.cursor_said(picture.map_or_else(|| Shape::Named(cursor(type_)), |p| Shape::Picture(Arc::new(p))));
            1
        }
    }
}

wrap_load_handler! {
    struct KitLoad { view: Arc<CefView> }
    impl LoadHandler {
        fn on_loading_state_change(&self, _browser: Option<&mut Browser>, loading: ::std::os::raw::c_int, back: ::std::os::raw::c_int, forward: ::std::os::raw::c_int) {
            // A failure that no page of the engine's followed: the document stays what it was.
            if loading == 0 {
                self.view.ended(None);
            }
            (self.view.events)(Event::Loading { loading: loading != 0, can_back: back != 0, can_forward: forward != 0 })
        }
        fn on_load_start(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, _transition: TransitionType) {
            // A document is there. Not said of the engine's own page about a failure.
            if frame.is_some_and(|f| f.is_main() == 1) {
                self.view.drop_picture();
                self.view.arrived();
            }
        }
        fn on_load_end(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, _status: ::std::os::raw::c_int) {
            if let Some(frame) = frame.filter(|f| f.is_main() == 1) {
                self.view.ended(Some(&string(&frame.url())));
            }
        }
        fn on_load_error(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, code: Errorcode, message: Option<&CefString>, url: Option<&CefString>) {
            // A load that was given up, by `stop` or for another address, did not fail.
            if code != Errorcode::ABORTED && frame.is_some_and(|f| f.is_main() == 1) {
                self.view.drop_picture();
                self.view.failed(text(url), text(message))
            }
        }
    }
}

wrap_keyboard_handler! {
    struct KitKeys { view: Arc<CefView> }
    impl KeyboardHandler {
        // Only what nothing in the page used comes here.
        fn on_key_event(&self, _browser: Option<&mut Browser>, event: Option<&KeyEvent>, _os: NativeKey<'_>) -> ::std::os::raw::c_int {
            if let Some(event) = event {
                self.view.came_back(event);
            }
            0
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
        fn on_document_available_in_main_frame(&self, browser: Option<&mut Browser>) {
            self.view.starts_over();
            paint::document(self.view.page(), browser.as_deref());
        }
        fn on_render_process_terminated(&self, browser: Option<&mut Browser>, status: TerminationStatus, code: ::std::os::raw::c_int, _error: Option<&CefString>) {
            if let Some(browser) = browser {
                self.view.update_focus(browser, |f| {
                    f.ends();
                    None
                });
            }
            self.view.drop_picture();
            self.view.starts_over();
            (self.view.events)(Event::Crashed(Ended { cause: cause(status), code }))
        }
    }
}

wrap_frame_handler! {
    struct KitFrames { view: Arc<CefView> }
    impl FrameHandler {
        // Its process says nothing of it any more, also when the page goes to another address.
        fn on_frame_detached(&self, browser: Option<&mut Browser>, frame: Option<&mut Frame>) {
            let (Some(browser), Some(frame)) = (browser, frame) else { return };
            self.view.update_focus(browser, |f| {
                f.leaves(&string(&frame.identifier()));
                None
            });
        }
    }
}

wrap_life_span_handler! {
    struct KitLife { view: Arc<CefView> }
    impl LifeSpanHandler {
        fn on_after_created(&self, browser: Option<&mut Browser>) {
            let Some(browser) = browser else { return };
            paint::opened(self.view.page(), browser);
            // One that we asked for is known already, by what the call gave back.
            let Some(offer) = &self.view.offer else { return };
            let page = self.view.surface.page;
            BROWSERS.with(|b| b.borrow_mut().insert(page, browser.clone()));
            if let Some(host) = browser.host() {
                host.was_hidden(1);
            }
            let context = browser.host().and_then(|host| host.request_context());
            if !say_offered(self.view.clone(), context, offer.opener, &offer.address, offer.from_press) {
                self.view.close();
            }
        }
        fn do_close(&self, browser: Option<&mut Browser>) -> ::std::os::raw::c_int {
            // In a windowless browser destroying this object also stops the download callbacks.
            // Let the app release the page now. The last transfer releases the browser.
            let page = self.view.page();
            if let Some(browser) = browser && crate::download::keep_for_save(page, browser) {
                self.view.surface.is_held.store(true, Ordering::Relaxed);
                if let Some(host) = browser.host() {
                    host.was_hidden(1);
                }
                crate::closed(page);
                return 1;
            }
            0
        }
        fn on_before_close(&self, _browser: Option<&mut Browser>) {
            // Here already for a view that we closed; still there for a page that closed itself.
            crate::download::closed(self.view.page());
            BROWSERS.with(|b| b.borrow_mut().remove(&self.view.surface.page));
            paint::closed(self.view.page());
            stroke::closed(self.view.surface.page);
            crate::opener_closed(self.view.surface.page);
            (self.view.events)(Event::Closed)
        }
        fn on_before_popup_aborted(&self, _browser: Option<&mut Browser>, popup_id: ::std::os::raw::c_int) {
            crate::will_not_come(self.view.surface.page, Some(popup_id));
        }
        #[allow(clippy::too_many_arguments)]
        fn on_before_popup(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            popup_id: ::std::os::raw::c_int,
            target_url: Option<&CefString>,
            _target_frame_name: Option<&CefString>,
            _disposition: WindowOpenDisposition,
            user_gesture: ::std::os::raw::c_int,
            _features: Option<&PopupFeatures>,
            window_info: Option<&mut WindowInfo>,
            client: Option<&mut Option<Client>>,
            settings: Option<&mut BrowserSettings>,
            _extra: Option<&mut Option<DictionaryValue>>,
            _no_js: Option<&mut ::std::os::raw::c_int>,
        ) -> ::std::os::raw::c_int {
            // One nested level may open before adoption. Its offer and any download wait together
            // at the app, so that accepting a tab after it closed still delivers both, in order.
            let address = text(target_url);
            let is_site = written(&address) <= ADDRESS && (address == "about:blank" || ["http://", "https://"].iter().any(|scheme| address.starts_with(scheme)));
            let (true, Some(info), Some(client), Some(settings)) = (is_site, window_info, client, settings) else { return 1 };
            if self.view.is_offered() && (!crate::SERVED.get().is_some_and(|s| s.takes_downloads())
                || self.view.offer.as_ref().is_some_and(|o| o.is_nested)) {
                return 1;
            }
            let opener = self.view.surface.page;
            if !crate::may_open(opener) {
                return 1;
            }
            *info = window();
            settings.windowless_frame_rate = 60;
            settings.background_color = 0xFFFF_FFFF;
            settings.javascript_access_clipboard = NO_CLIPBOARD;
            settings.javascript_dom_paste = NO_CLIPBOARD;
            let size = *self.view.size.lock().unwrap();
            let popup = offered_view(size, opener, self.view.profile.clone(), address, user_gesture == 1, self.view.is_offered());
            if !crate::is_coming(popup.page(), opener, popup_id, &self.view.profile) {
                return 1;
            }
            *client = Some(popup.client());
            0
        }
    }
}

fn cause(status: TerminationStatus) -> Cause {
    match status {
        TerminationStatus::PROCESS_CRASHED => Cause::Crashed,
        TerminationStatus::PROCESS_WAS_KILLED => Cause::Killed,
        TerminationStatus::PROCESS_OOM | TerminationStatus::EVICTED_FOR_MEMORY => Cause::OutOfMemory,
        TerminationStatus::LAUNCH_FAILED => Cause::DidNotStart,
        TerminationStatus::ABNORMAL_TERMINATION | TerminationStatus::INTEGRITY_FAILURE => Cause::Abnormal,
        _ => Cause::Unknown,
    }
}

/// The page's own pointer picture, when it is within bounds. The engine gives no length of a row: its pixels are
/// `width * height * 4` bytes, and the numbers are judged before one of them is read.
fn picture_of(info: &CursorInfo) -> Option<CursorPicture> {
    let (width, height) = (u32::try_from(info.size.width).ok()?, u32::try_from(info.size.height).ok()?);
    let bytes = CursorPicture::bytes(width, height, info.image_scale_factor)?;
    if info.buffer.is_null() {
        return None;
    }
    // SAFETY: the engine lends `size` pixels of four bytes for this call, and they are copied here.
    let bgra = unsafe { std::slice::from_raw_parts(info.buffer.cast::<u8>(), bytes) }.to_vec();
    CursorPicture::new(width, height, [info.hotspot.x.into(), info.hotspot.y.into()], info.image_scale_factor, bgra)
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
    /// A page that `opener` opened, which nobody has taken yet.
    pub fn offered(mut self, opener: u32, address: String, from_press: bool, is_nested: bool) -> CefView {
        self.offer = Some(Offer { is_open: AtomicBool::new(true), opener, address, from_press, is_nested, failed: Mutex::default() });
        self.surface.is_held.store(true, Ordering::Relaxed);
        // Chromium makes its browser: none of ours is waited for, and a close goes to it.
        self.is_waiting.store(false, Ordering::Relaxed);
        self
    }

    pub fn page(&self) -> u32 {
        self.surface.page
    }

    fn is_offered(&self) -> bool {
        self.offer.as_ref().is_some_and(|offer| offer.is_open.load(Ordering::Relaxed))
    }

    /// Whether this is one that `opener` opened and nobody has taken.
    pub fn waits_for(&self, opener: u32) -> bool {
        self.is_offered() && self.offer.as_ref().is_some_and(|offer| offer.opener == opener)
    }

    /// The app takes the page: it is drawn from now on, and what was held is said.
    pub fn adopt(&self, size: SurfaceSize) {
        let Some(offer) = self.offer.as_ref().filter(|offer| offer.is_open.swap(false, Ordering::Relaxed)) else { return };
        self.surface.is_held.store(false, Ordering::Relaxed);
        self.resized(size);
        self.show(true);
        let failed = offer.failed.lock().unwrap().take();
        if let Some((address, reason)) = failed {
            (self.events)(Event::LoadFailed { address, reason });
        }
    }

    fn failed(&self, address: String, reason: String) {
        // Said when it is known whether a page of the engine's comes to show it.
        let before = self.failing.lock().unwrap().replace((address, reason));
        if let Some((address, reason)) = before {
            self.fails(address, reason);
        }
    }

    /// A document is there, so what failed before is not shown.
    fn arrived(&self) {
        let failing = self.failing.lock().unwrap().take();
        if let Some((address, reason)) = failing {
            self.fails(address, reason);
        }
        (self.events)(Event::ErrorPage(false));
    }

    /// The main frame has ended loading `at`, or all loading has ended.
    fn ended(&self, at: Option<&str>) {
        let failing = self.failing.lock().unwrap().take_if(|(address, _)| at.is_none_or(|at| at == address));
        if let Some((address, reason)) = failing {
            self.fails(address, reason);
            // The engine's page about a failure has the address that failed.
            if at.is_some() {
                (self.events)(Event::ErrorPage(true));
            }
        }
    }

    fn fails(&self, address: String, reason: String) {
        match self.offer.as_ref().filter(|_| self.is_offered()) {
            Some(offer) => *offer.failed.lock().unwrap() = Some((address, reason)),
            None => (self.events)(Event::LoadFailed { address, reason }),
        }
    }

    /// A hidden page runs on and draws nothing.
    pub fn show(&self, is_shown: bool) {
        self.is_hidden.store(!is_shown, Ordering::Relaxed);
        self.drop_picture();
        self.with_host(|h| {
            h.was_hidden((!is_shown) as i32);
            if is_shown {
                h.invalidate(PaintElementType::VIEW);
            }
        });
    }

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

    /// A key's press that is to be answered if the page has no use for it.
    pub fn press(self: &Arc<Self>, press: u32, input: Input) {
        self.takes(input, Some(press));
        let question = self.presses.lock().unwrap().ask(press);
        let Some(question) = question else { return };
        self.with(|b| {
            if let Some(frame) = b.focused_frame().or_else(|| b.main_frame()) {
                page::send(&frame, ProcessId::RENDERER, "ping", question, |_| {});
            }
        });
        let page = self.surface.page;
        on_ui_later(PAGE_ANSWER, Box::new(move || {
            if let Some(since) = on(page).and_then(|view| view.presses.lock().unwrap().is_late(question)) {
                say(ToApp::Answering { page, answering: false, since });
            }
        }));
    }

    fn came_back(&self, event: &KeyEvent) {
        let sent = match event.type_ {
            KeyEventType::RAWKEYDOWN => Pressed::Down { native: event.native_key_code, windows: event.windows_key_code },
            KeyEventType::CHAR => Pressed::Char { native: event.native_key_code, character: event.character },
            _ => return,
        };
        let unused = self.presses.lock().unwrap().came_back(sent);
        if let Some(press) = unused {
            say(ToApp::Unused { page: self.surface.page, press });
        }
    }

    fn answers(&self, is_again: bool) {
        if is_again {
            say(ToApp::Answering { page: self.surface.page, answering: true, since: 0 });
        }
    }

    fn starts_over(&self) {
        let was_silent = self.presses.lock().unwrap().starts_over();
        self.answers(was_silent);
    }

    pub fn input(&self, input: Input) {
        self.takes(input, None);
    }

    fn takes(&self, input: Input, press: Option<u32>) {
        let writes = match &input {
            Input::Compose { text, .. } => Some(!text.is_empty()),
            Input::Key { down: true, .. } | Input::Commit { .. } => Some(false),
            _ => None,
        };
        self.give(input, press);
        if let Some(is_composing) = writes {
            // What the page does with it may change the field.
            self.with(|b| {
                self.update_focus(b, |f| {
                    f.composes(is_composing);
                    f.ask()
                })
            });
        }
    }

    /// Looks from now on at what the page has a use for (stroke.rs).
    pub fn watch(&self) {
        self.is_watched.store(true, Ordering::Relaxed);
        self.with_host(|h| stroke::watch(self.surface.page, h.clone()));
    }

    /// The first movement of a sideways stroke: given to the page as any wheel, and answered.
    pub fn stroke(&self, number: u32, input: Input) {
        if let Input::Wheel { x, y, dx, dy, .. } = input {
            stroke::ask(self.surface.page, number, [x, y], [dx, dy]);
        }
        self.input(input);
    }

    fn give(&self, input: Input, press: Option<u32>) {
        match input {
            Input::PointerMove { x, y, mods } => {
                self.set_beside(*self.buttons.lock().unwrap() != 0 && self.is_beside(x, y));
                let e = self.mouse(x, y, mods);
                self.with_host(|h| h.send_mouse_move_event(Some(&e), 0));
            }
            Input::PointerLeave => {
                let e = self.mouse(-1.0, -1.0, ks::Mods::default());
                self.with_host(|h| h.send_mouse_move_event(Some(&e), 1));
                if *self.buttons.lock().unwrap() != 0 {
                    self.set_beside(true);
                }
                self.forget_cursor();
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
                // Let go: the shape is the page's again, or, let go beside the page, nobody's.
                if !down && self.is_beside(x, y) {
                    self.pointer.lock().unwrap().lets_go_beside();
                    self.forget_cursor();
                } else if !down {
                    self.set_beside(false);
                }
            }
            Input::Wheel { x, y, dx, dy, precise, phase, mods } => {
                let ph = |p: ks::WheelPhase| match p {
                    ks::WheelPhase::Began => WheelEventPhase::BEGAN,
                    ks::WheelPhase::Moved => WheelEventPhase::CHANGED,
                    ks::WheelPhase::Ended => WheelEventPhase::ENDED,
                    ks::WheelPhase::MomentumBegan | ks::WheelPhase::Momentum | ks::WheelPhase::MomentumEnded => WheelEventPhase::NONE,
                };
                let momentum_phase = match phase {
                    ks::WheelPhase::MomentumBegan => WheelEventPhase::BEGAN,
                    ks::WheelPhase::Momentum => WheelEventPhase::CHANGED,
                    ks::WheelPhase::MomentumEnded => WheelEventPhase::ENDED,
                    ks::WheelPhase::Began | ks::WheelPhase::Moved | ks::WheelPhase::Ended => WheelEventPhase::NONE,
                };
                let e = WheelInputEvent {
                    modifiers: keys::flags(mods),
                    x,
                    y,
                    delta_x: dx,
                    delta_y: dy,
                    delta_units: if precise { GestureScrollUnits::PRECISE_PIXEL } else { GestureScrollUnits::PIXEL },
                    phase: if precise { ph(phase) } else { WheelEventPhase::NONE },
                    momentum_phase,
                    ..Default::default()
                };
                self.with_host(|h| h.send_wheel_event(Some(&e)));
            }
            Input::Key { key, down, mods, native: place, text, .. } => {
                // Editing shortcuts are menu commands on macOS; a windowless browser has no
                // menu, so they go to the frame directly. Copy, Cut and Paste are not among them: the
                // app does those (`edit`).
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
                                "z" => f.undo(),
                                _ => {}
                            }
                        }
                    });
                    return;
                }
                let (native, win, ch) = keys::codes(&key);
                // The codes above are a Mac's. On Linux the engine takes the key's place from its X keycode.
                let at = if cfg!(target_os = "linux") { kit_web::physical::physical(place, win) } else { kit_web::physical::Physical { native, windows: win, flags: 0 } };
                let (native, win) = (at.native, at.windows);
                let flags = keys::flags(mods) | at.flags;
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
                // Noted before they are given: one may come back during the call.
                if let Some(press) = press.filter(|_| down) {
                    let sent = events.iter().map(|e| match e.type_ {
                        KeyEventType::CHAR => Pressed::Char { native: e.native_key_code, character: e.character },
                        _ => Pressed::Down { native: e.native_key_code, windows: e.windows_key_code },
                    });
                    self.presses.lock().unwrap().sent(press, sent);
                }
                self.with_host(|h| events.iter().for_each(|e| h.send_key_event(Some(e))));
            }
            Input::Commit { text } => self.with_host(|h| h.ime_commit_text(Some(&CefString::from(text.as_str())), Some(&AT_THE_CARET), 0)),
            Input::Compose { text, .. } if text.is_empty() => self.with_host(|h| h.ime_cancel_composition()),
            Input::Compose { text, cursor, parts } => {
                // Chromium counts as a script does.
                let at = |characters: usize| text.chars().take(characters).map(|c| c.len_utf16() as u32).sum();
                let line = |p: &ks::Part| CompositionUnderline { range: Range { from: at(p.from), to: at(p.to) }, thick: p.is_chosen as i32, ..Default::default() };
                // Without a line it paints the text yellow.
                let whole = [ks::Part { from: 0, to: usize::MAX, is_chosen: false }];
                let parts = if parts.is_empty() { &whole[..] } else { &parts };
                let lines: Vec<_> = parts.iter().map(line).collect();
                let sel = Range { from: at(cursor), to: at(cursor) };
                self.with_host(|h| h.ime_set_composition(Some(&CefString::from(text.as_str())), Some(&lines), Some(&AT_THE_CARET), Some(&sel)));
            }
            Input::Focus { on } => {
                self.has_focus.store(on, Ordering::Relaxed);
                self.with_host(|h| h.set_focus(on as i32))
            }
        }
    }

    pub fn go(&self, address: &str) {
        if self.is_waiting.load(Ordering::Relaxed) {
            self.options.lock().unwrap().url = address.into();
        }
        self.with(|b| b.main_frame().iter().for_each(|f| f.load_url(Some(&CefString::from(address)))));
    }

    pub fn script(&self, script: &str) {
        self.with(|b| b.main_frame().iter().for_each(|f| f.execute_java_script(Some(&CefString::from(script)), None, 0)));
    }

    /// What the person asked of the page's text. Nothing here touches the clipboard: the app does.
    pub fn edit(&self, what: Editing) {
        self.with(|b| {
            let Some(frame) = b.focused_frame() else { return };
            let id = string(&frame.identifier());
            match what {
                Editing::Copy { ticket } | Editing::Cut { ticket } => {
                    let is_cut = matches!(what, Editing::Cut { .. });
                    *self.cutting.lock().unwrap() = is_cut.then(|| (id.clone(), ticket, String::new()));
                    *self.copying.lock().unwrap() = Some((id, ticket));
                    page::send(&frame, ProcessId::RENDERER, "selection", 0, |list| {
                        list.set_string(1, Some(&ticket.to_string().as_str().into()));
                        list.set_bool(2, is_cut as i32);
                    });
                }
                // From the frame that it was read in, wherever the keyboard is by now.
                // Its process removes it only while it is still what is selected there.
                Editing::Delete { ticket } => {
                    let cut = self.cutting.lock().unwrap().take_if(|c| c.1 == ticket);
                    if let Some((of, _, text)) = cut
                        && let Some(frame) = b.frame_by_identifier(Some(&of.as_str().into()))
                    {
                        page::send(&frame, ProcessId::RENDERER, "remove", 0, |list| _ = list.set_string(1, Some(&text.as_str().into())));
                    }
                }
                Editing::SelectAll => frame.select_all(),
                Editing::Undo => frame.undo(),
                Editing::Redo => frame.redo(),
                Editing::Unknown => {}
            }
        });
    }

    pub fn command(&self, what: Do) {
        // A page that does not answer takes no new document either while its script runs: the script is ended.
        if what != Do::Stop && self.presses.lock().unwrap().is_silent() {
            self.with_host(|h| _ = h.send_dev_tools_message(Some(END_SCRIPT)));
        }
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
        // With no browser yet there is none to say that it has closed.
        if self.is_waiting.swap(false, Ordering::Relaxed) {
            return (self.events)(Event::Closed);
        }
        let browser = BROWSERS.with(|b| b.borrow_mut().remove(&self.surface.page));
        stroke::closed(self.surface.page);
        if let Some(host) = browser.and_then(|b| b.host()) {
            host.close_browser(1)
        }
    }
}
