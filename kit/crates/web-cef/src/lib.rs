//! A web engine over the Chromium Embedded Framework's off-screen ("windowless") mode, with
//! shared textures: Chromium draws each page in its GPU process and hands us the frame as an
//! IOSurface (macOS) or dmabuf planes (Linux), which we present to the view's surface.
//!
//! This crate is a stand-in: our own embedding of Chromium will hand over the same kind of
//! texture, so it replaces this crate and nothing else (`docs/web-view.md`). Nothing of the
//! Embedded Framework appears outside it.
//!
//! Threads: the Embedded Framework's UI thread is the process's main thread on macOS, which is
//! also our drawing thread. We run its message loop from there (`external_message_pump`): it
//! asks for work with a delay, a timer thread waits, and the work is posted to the drawing
//! thread (`EngineConfig::post_ui`). Surface input arrives on the drawing thread and goes to the
//! browser directly. Calls from other threads (JavaScript's) are posted.
//!
//! Environment: `KIT_CEF_DIR` is the distribution's `Release` folder (holding the framework on
//! macOS, `libcef.so` and the resources on Linux); `KIT_WEB_HELPER` the helper executable that
//! runs Chromium's other processes (`kit-web-helper`, built from this crate); `KIT_WEB_FLAGS`
//! extra Chromium switches, space-separated.

mod keys;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "linux")]
pub mod program;
mod pump;
mod view;

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use cef::*;
use kit_core::surface::{SurfaceClient, SurfaceHost};
use kit_web::{EngineConfig, Events, ViewOptions, WebEngine, WebView};

pub use view::CefView;

/// The engine. One per process.
pub struct CefEngine {
    config: EngineConfig,
    started: Mutex<Option<Result<(), String>>>,
    next: AtomicU32,
}

static ENGINE: OnceLock<Arc<CefEngine>> = OnceLock::new();

/// Whether the framework can be called at all. On macOS its library is loaded by the start, and until
/// then every one of its functions is a null pointer.
pub(crate) static IS_LOADED: AtomicBool = AtomicBool::new(cfg!(not(target_os = "macos")));

/// Start-up marks, for measurements: when the engine was asked to start, when Chromium's
/// context was ready.
pub static MARKS: Mutex<Vec<(&'static str, Instant)>> = Mutex::new(Vec::new());

/// Prints a diagnostic line when `KIT_WEB_DEBUG` is set (the first 40 of each run).
pub(crate) fn debug(f: impl FnOnce() -> String) {
    static N: AtomicU32 = AtomicU32::new(0);
    if std::env::var_os("KIT_WEB_DEBUG").is_some() && N.fetch_add(1, Ordering::Relaxed) < 40 {
        eprintln!("kit-web: {}", f())
    }
}

pub(crate) fn mark(name: &'static str) {
    MARKS.lock().unwrap().push((name, Instant::now()))
}

thread_local! {
    /// The browsers by view id. Embedded Framework objects live on its UI thread only.
    pub(crate) static BROWSERS: RefCell<std::collections::HashMap<u32, Browser>> = RefCell::default();
}

/// The engine for this process, made on first use.
pub fn engine(config: EngineConfig) -> Arc<CefEngine> {
    ENGINE.get_or_init(|| Arc::new(CefEngine { config, started: Mutex::new(None), next: AtomicU32::new(1) })).clone()
}

impl CefEngine {
    /// Runs `f` on the framework's UI thread. On macOS, from the main run loop rather than from
    /// the window toolkit's event handler (mac.rs).
    pub(crate) fn post(&self, f: impl FnOnce() + Send + 'static) {
        #[cfg(target_os = "macos")]
        mac::main_async(f);
        #[cfg(not(target_os = "macos"))]
        (self.config.post_ui)(Box::new(f))
    }

    /// Starts the Embedded Framework. On the UI thread.
    fn start(&self) -> Result<(), String> {
        let mut g = self.started.lock().unwrap();
        if let Some(r) = &*g {
            return r.clone();
        }
        let r = start(&self.config);
        *g = Some(r.clone());
        r
    }
}

fn env(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|_| format!("{name} is not set (docs/web-view.md)"))
}

wrap_app! {
    struct KitApp;
    impl App {
        fn on_before_command_line_processing(&self, _process_type: Option<&CefString>, command_line: Option<&mut CommandLine>) {
            let Some(cl) = command_line else { return };
            // The engine reads only the last `disable-features`, so there is one, with one value a system. On
            // Linux: a page has no window that could tell a scale, and with this feature on the engine asks one
            // anyway and draws at 1, whatever we answer (`screen_info` in view.rs).
            let off = if cfg!(target_os = "macos") { "disable-features=MacAppCodeSignClone" } else { "disable-features=WaylandFractionalScaleV1" };
            for s in ["no-startup-window", "noerrdialogs", "use-mock-keychain", off] {
                match s.split_once('=') {
                    Some((k, v)) => cl.append_switch_with_value(Some(&k.into()), Some(&v.into())),
                    None => cl.append_switch(Some(&s.into())),
                }
            }
            if let Ok(extra) = std::env::var("KIT_WEB_FLAGS") {
                for s in extra.split_whitespace() {
                    let s = s.trim_start_matches("--");
                    match s.split_once('=') {
                        Some((k, v)) => cl.append_switch_with_value(Some(&k.into()), Some(&v.into())),
                        None => cl.append_switch(Some(&s.into())),
                    }
                }
            }
        }
        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(KitProcess::new())
        }
    }
}

wrap_browser_process_handler! {
    struct KitProcess;
    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            mark("context-initialized");
        }
        fn on_schedule_message_pump_work(&self, delay_ms: i64) {
            pump::schedule(delay_ms);
        }
    }
}

fn start(config: &EngineConfig) -> Result<(), String> {
    mark("engine-start");
    let dir = env("KIT_CEF_DIR")?;
    let helper = env("KIT_WEB_HELPER")?;
    #[cfg(target_os = "macos")]
    {
        let lib = format!("{dir}/Chromium Embedded Framework.framework/Chromium Embedded Framework");
        let c = std::ffi::CString::new(lib.clone()).map_err(|e| e.to_string())?;
        // SAFETY: a NUL-terminated path.
        if unsafe { load_library(Some(&*c.as_ptr().cast())) } != 1 {
            return Err(format!("cannot load the Embedded Framework at {lib}"));
        }
        IS_LOADED.store(true, Ordering::Release);
        mac::install_app_protocol();
    }
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);
    // The app's own arguments are not Chromium's: it gets the program name only (its switches
    // come from `on_before_command_line_processing`).
    let program = std::ffi::CString::new(std::env::args().next().unwrap_or_default()).unwrap_or_default();
    let mut argv = [program.as_ptr().cast_mut(), std::ptr::null_mut()];
    let main_args = MainArgs { argc: 1, argv: argv.as_mut_ptr() };
    let mut app = KitApp::new();
    let settings = Settings {
        no_sandbox: 1,
        windowless_rendering_enabled: 1,
        external_message_pump: 1,
        browser_subprocess_path: CefString::from(helper.as_str()),
        #[cfg(target_os = "macos")]
        framework_dir_path: CefString::from(format!("{dir}/Chromium Embedded Framework.framework").as_str()),
        #[cfg(not(target_os = "macos"))]
        resources_dir_path: CefString::from(dir.as_str()),
        #[cfg(not(target_os = "macos"))]
        locales_dir_path: CefString::from(format!("{dir}/locales").as_str()),
        root_cache_path: CefString::from(config.data_dir.as_str()),
        log_severity: LogSeverity::WARNING,
        ..Default::default()
    };
    if initialize(Some(&main_args), Some(&settings), Some(&mut app), std::ptr::null_mut()) != 1 {
        return Err("the Embedded Framework did not start".into());
    }
    pump::start(config.post_ui.clone());
    Ok(())
}

impl WebEngine for CefEngine {
    fn create(&self, host: Arc<dyn SurfaceHost>, options: ViewOptions, events: Events) -> Result<Arc<dyn WebView>, String> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let me = ENGINE.get().cloned().ok_or("no engine")?;
        let view = Arc::new(CefView::new(id, me.clone(), host.size(), events));
        view::VIEWS.add(&view);
        view.draws_on(host.clone().attach(view.clone()));
        if let Some(size) = host.size() {
            view.resized(size);
        }
        let v = view.clone();
        self.post(move || {
            if let Err(e) = me.start() {
                eprintln!("kit: web: {e}");
                return;
            }
            v.open(&options);
        });
        Ok(view)
    }

    fn shutdown(&self) {
        let done = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
        let d = done.clone();
        self.post(move || {
            BROWSERS.with(|b| {
                for (_, br) in b.borrow_mut().drain() {
                    if let Some(h) = br.host() {
                        h.close_browser(1)
                    }
                }
            });
            pump::stop();
            for _ in 0..20 {
                do_message_loop_work();
            }
            shutdown();
            *d.0.lock().unwrap() = true;
            d.1.notify_all();
        });
        let (m, c) = &*done;
        let _ = c.wait_timeout_while(m.lock().unwrap(), std::time::Duration::from_secs(5), |d| !*d);
    }
}
