//! The engine as a program of its own. The framework starts it and speaks to it over its standard
//! input (`kit_web::line`); nothing of the app is in it, and nothing of Chromium in the app.
//!
//! The views are the ones of the engine in the app's process (view.rs). Here their surface is the
//! line: what Chromium draws, says and asks for is sent, and what comes is done on Chromium's own
//! thread, which is this program's first.
//!
//! Its files (the library, the resources, `locales`) lie beside the program. Chromium's other
//! processes are this program too, started again with switches that say which.
//!
//! **Chromium takes a picture's buffer back when its callback returns**, whether or not the app still
//! reads it, so a picture may change while it is shown. Preventing it would cost a copy of each. The app's
//! `picture-done` therefore only limits how many are on their way.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::File;
use std::os::fd::{BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::fs::FileExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use cef::*;
use kit_core::surface::{Cursor, Frame as Picture, FrameHandle, Layer, Lent, SurfaceClient, SurfaceHost, SurfaceSize, UiTask};
use kit_web::line::message::{ADDRESS, Command as Do, Life, ToApp, ToEngine, WORDS};
use kit_web::line::{self, HANDLES, Pixels, Plane};
use kit_web::serve::{Lender, Served, serve};
use kit_web::{EngineConfig, Events, ViewOptions, WebEvent, WebView};

use crate::view::{CefView, VIEWS};
use crate::{BROWSERS, CefEngine, KitApp};

struct Page {
    view: Arc<CefView>,
    surface: Arc<Sent>,
}

thread_local! {
    /// On Chromium's thread only. Never borrowed during a call into Chromium, which may call back.
    static PAGES: RefCell<HashMap<u32, Page>> = RefCell::default();
}

static SERVED: OnceLock<Arc<Served>> = OnceLock::new();
/// A task that hears what came is posted and has not begun.
static IS_POSTED: AtomicBool = AtomicBool::new(false);
static IS_ENDING: AtomicBool = AtomicBool::new(false);

pub fn main() {
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);
    let args = args::Args::new();
    let code = execute_process(Some(args.as_main_args()), None::<&mut App>, std::ptr::null_mut());
    if code >= 0 {
        std::process::exit(code);
    }
    let beside = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.to_string_lossy().into_owned())).unwrap_or_default();
    let (served, folder) = match serve(vec![], wake) {
        Ok(served) => served,
        Err(e) => {
            eprintln!("kit-web-engine: {e}");
            std::process::exit(1);
        }
    };
    let _ = SERVED.set(served);
    let engine = crate::engine(EngineConfig { post_ui: Arc::new(|task| _ = on_ui(task)), data_dir: folder.clone() });
    let settings = Settings {
        no_sandbox: 1,
        windowless_rendering_enabled: 1,
        resources_dir_path: CefString::from(beside.as_str()),
        locales_dir_path: CefString::from(format!("{beside}/locales").as_str()),
        root_cache_path: CefString::from(folder.as_str()),
        // Its lines hold addresses and what pages write to their console.
        log_severity: LogSeverity::DISABLE,
        ..Default::default()
    };
    if initialize(Some(args.as_main_args()), Some(&settings), Some(&mut KitApp::new()), std::ptr::null_mut()) != 1 {
        eprintln!("kit-web-engine: the Embedded Framework did not start");
        std::process::exit(1);
    }
    ENGINE.with(|e| *e.borrow_mut() = Some(engine));
    // What came before there was a thread to hear it.
    IS_POSTED.store(false, Ordering::Release);
    wake();
    run_message_loop();
    ENGINE.with(|e| e.borrow_mut().take());
    shutdown();
}

thread_local! {
    static ENGINE: RefCell<Option<Arc<CefEngine>>> = RefCell::default();
}

wrap_task! {
    struct Run { task: Arc<Mutex<Option<UiTask>>> }
    impl Task {
        fn execute(&self) {
            let task = self.task.lock().unwrap().take();
            if let Some(task) = task {
                task()
            }
        }
    }
}

/// Whether it will run: not before Chromium has started.
fn on_ui(task: UiTask) -> bool {
    post_task(ThreadId::UI, Some(&mut Run::new(Arc::new(Mutex::new(Some(task)))))) == 1
}

/// Something came over the line. Any thread.
fn wake() {
    if !IS_POSTED.swap(true, Ordering::AcqRel) && !on_ui(Box::new(hear)) {
        IS_POSTED.store(false, Ordering::Release);
    }
}

fn say(message: ToApp) {
    if let Some(served) = SERVED.get() {
        served.line.send(message, vec![]).ok();
    }
}

fn hear() {
    IS_POSTED.store(false, Ordering::Release);
    let Some(served) = SERVED.get() else { return };
    for message in served.hear() {
        take(message);
    }
}

fn take(message: ToEngine) {
    let on = |page: u32| PAGES.with(|p| p.borrow().get(&page).map(|p| (p.view.clone(), p.surface.clone())));
    match message {
        ToEngine::NewPage { page, address, transparent, rate, size } => open(page, size, &ViewOptions { url: address, transparent, frame_rate: rate }),
        ToEngine::StillThere { mark } => say(ToApp::Here { mark }),
        ToEngine::End => end(),
        ToEngine::Go { page, address } => _ = on(page).map(|(v, _)| v.navigate(&address)),
        ToEngine::Script { page, script } => _ = on(page).map(|(v, _)| v.eval(&script)),
        ToEngine::Input { page, input } => _ = on(page).map(|(v, _)| v.input(input)),
        ToEngine::Close { page } => _ = on(page).map(|(v, _)| v.close()),
        ToEngine::Resize { page, size } => {
            if let Some((view, surface)) = on(page) {
                *surface.size.lock().unwrap() = size;
                view.resized(size);
            }
        }
        ToEngine::Do { page, what } => {
            if let Some((view, _)) = on(page) {
                match what {
                    Do::Back => view.back(),
                    Do::Forward => view.forward(),
                    Do::Reload => view.reload(),
                    Do::Stop => view.stop(),
                }
            }
        }
        ToEngine::PictureDone { page, picture } => {
            // Chromium drew while all of them were lent: it is asked for the picture as it is now.
            if let Some(layer) = on(page).and_then(|(_, s)| s.done(picture))
                && let Some(host) = BROWSERS.with(|b| b.borrow().get(&page).cloned()).and_then(|b| b.host())
            {
                host.invalidate(if layer == Layer::Popup { PaintElementType::POPUP } else { PaintElementType::VIEW });
            }
        }
        // It asks no questions and offers no pages yet.
        ToEngine::Hello { .. } | ToEngine::Adopt { .. } | ToEngine::Answer { .. } | ToEngine::Unknown => {}
    }
}

fn open(page: u32, size: SurfaceSize, options: &ViewOptions) {
    let Some(engine) = ENGINE.with(|e| e.borrow().clone()) else { return };
    let surface = Arc::new(Sent { page, size: Mutex::new(size), lender: Mutex::default(), blocks: Mutex::default() });
    let view = Arc::new(CefView::new(page, engine, surface.clone(), events(page, options.url.clone())));
    VIEWS.add(&view);
    PAGES.with(|p| p.borrow_mut().insert(page, Page { view: view.clone(), surface }));
    view.open(options);
    if !BROWSERS.with(|b| b.borrow().contains_key(&page)) {
        closed(page);
    }
}

fn closed(page: u32) {
    let was_there = PAGES.with(|p| p.borrow_mut().remove(&page)).is_some();
    if was_there {
        say(ToApp::Closed { page });
    }
    if IS_ENDING.load(Ordering::Acquire) && PAGES.with(|p| p.borrow().is_empty()) {
        quit_message_loop();
    }
}

fn end() {
    if IS_ENDING.swap(true, Ordering::AcqRel) {
        return;
    }
    let views: Vec<_> = PAGES.with(|p| p.borrow().values().map(|p| p.view.clone()).collect());
    if views.is_empty() {
        quit_message_loop();
    }
    views.iter().for_each(|v| v.close());
}

/// What a page does, as its state whole each time.
fn events(page: u32, asked: String) -> Events {
    struct Now {
        life: Life,
        address: String,
        title: String,
        loading: [bool; 3],
    }
    let now = Mutex::new(Now { life: Life::Live, address: cut(asked, ADDRESS), title: String::new(), loading: [true, false, false] });
    Arc::new(move |event| {
        let mut n = now.lock().unwrap();
        match event {
            WebEvent::Url(url) => n.address = cut(url, ADDRESS),
            WebEvent::Title(title) => n.title = cut(title, WORDS),
            WebEvent::Loading { loading, can_back, can_forward } => {
                n.loading = [loading, can_back, can_forward];
                if loading {
                    n.life = Life::Live;
                }
            }
            WebEvent::Crashed => n.life = Life::Crashed,
            WebEvent::LoadError { url, message } => return say(ToApp::LoadFailed { page, address: cut(url, ADDRESS), reason: cut(message, WORDS) }),
            WebEvent::Closed => return closed(page),
            // The app counts the pictures itself.
            WebEvent::FirstFrame { .. } => return,
        }
        let [loading, can_back, can_forward] = n.loading;
        say(ToApp::State { page, life: n.life, address: n.address.clone(), title: n.title.clone(), loading, can_back, can_forward });
    })
}

/// A page may write what the line does not carry. The beginning of an address says whose it is.
fn cut(mut text: String, most: usize) -> String {
    text.truncate(text.floor_char_boundary(most));
    text
}

/// A view's surface: the app's, over the line.
struct Sent {
    page: u32,
    size: Mutex<SurfaceSize>,
    lender: Mutex<Lender>,
    /// Without a graphics card: the memory that pictures go in, and which picture is in it now.
    blocks: Mutex<Vec<Block>>,
}

struct Block {
    file: File,
    bytes: usize,
    picture: Option<u64>,
}

impl Sent {
    fn done(&self, picture: u64) -> Option<Layer> {
        if let Some(block) = self.blocks.lock().unwrap().iter_mut().find(|b| b.picture == Some(picture)) {
            block.picture = None;
        }
        self.lender.lock().unwrap().done(picture)
    }

    /// The rows in a block that the app has given back, or in a new one.
    fn in_memory(&self, data: &[u8], picture: u64) -> std::io::Result<OwnedFd> {
        let mut blocks = self.blocks.lock().unwrap();
        // Those of an older size are of no more use.
        blocks.retain(|b| b.picture.is_some() || b.bytes == data.len());
        let free = match blocks.iter().position(|b| b.picture.is_none()) {
            Some(free) => free,
            None => {
                // SAFETY: a name that ends in zero.
                let made = unsafe { libc::memfd_create(c"picture".as_ptr(), libc::MFD_CLOEXEC) };
                if made < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                // SAFETY: just made, and nothing else holds it.
                blocks.push(Block { file: unsafe { File::from_raw_fd(made) }, bytes: data.len(), picture: None });
                blocks.len() - 1
            }
        };
        let block = &mut blocks[free];
        block.file.write_all_at(data, 0)?;
        block.picture = Some(picture);
        Ok(block.file.try_clone()?.into())
    }
}

impl SurfaceHost for Sent {
    fn present(&self, layer: Layer, frame: Picture<'_>, _lent: Option<Lent>) {
        let (Some(served), Some(picture)) = (SERVED.get(), self.lender.lock().unwrap().lend(layer)) else { return };
        let (pixels, files) = match frame.handle {
            FrameHandle::Bgra { data, stride } => (Pixels::Memory { stride }, self.in_memory(data, picture).map(|f| vec![f])),
            FrameHandle::Dmabuf { fourcc, modifier, planes } => {
                let planes = &planes[..planes.len().min(HANDLES)];
                // SAFETY: descriptors that Chromium lends for this call.
                let copies = planes.iter().map(|p| unsafe { BorrowedFd::borrow_raw(p.fd) }.try_clone_to_owned());
                let planes = planes.iter().map(|p| Plane { offset: p.offset, stride: p.stride }).collect();
                (Pixels::Card { fourcc, modifier, planes }, copies.collect())
            }
            FrameHandle::IoSurface(_) => return,
        };
        let message = ToApp::Picture(line::Picture { page: self.page, layer, picture, width: frame.width, height: frame.height, pixels });
        if files.is_ok_and(|files| served.line.send(message, files).is_ok()) {
            return;
        }
        // It is not on its way, so nobody will give it back.
        self.done(picture);
    }

    fn popup(&self, place: Option<[f32; 4]>) {
        say(ToApp::Popup { page: self.page, place });
    }

    fn cursor(&self, cursor: Cursor) {
        say(ToApp::Cursor { page: self.page, cursor });
    }

    fn focus_next(&self, forward: bool) {
        say(ToApp::FocusLeaves { page: self.page, forward });
    }

    fn caret(&self, place: Option<[f32; 4]>) {
        say(ToApp::Caret { page: self.page, place });
    }

    /// Size and input come over the line, to the view itself.
    fn attach(&self, _client: Option<Arc<dyn SurfaceClient>>) {}

    fn size(&self) -> Option<SurfaceSize> {
        Some(*self.size.lock().unwrap())
    }
}
