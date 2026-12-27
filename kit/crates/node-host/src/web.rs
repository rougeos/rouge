//! Web views for JavaScript (docs/web-view.md): a web view draws into a surface element
//! (`<surface source=NAME>`), and these calls drive the engine behind it. Built with the `web`
//! feature only.
//!
//! JavaScript is only told that a view has something to say, and asks for it when it gets to it
//! (`web_hear`): so what an app that is busy has not heard is not counted as heard.
//!
//! The engine is chosen here (`engine`), as the backend is in lib.rs; nothing else in this module or in
//! JavaScript names it.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use kit_core::backend::Backend;
use kit_web::{ViewOptions, WebView};
use napi::bindgen_prelude::*;
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi_derive::napi;
use serde_json::{Value, json};

use crate::backend;

struct Shown {
    /// The name of its surface.
    source: String,
    page: engine::Page,
}

/// By the number that JavaScript knows it by.
static VIEWS: Mutex<BTreeMap<u32, Arc<Shown>>> = Mutex::new(BTreeMap::new());
static NEXT: AtomicU32 = AtomicU32::new(1);

fn shown(id: u32) -> Result<Arc<Shown>> {
    VIEWS.lock().unwrap().get(&id).cloned().ok_or_else(|| Error::from_reason("no such web view"))
}

/// Where the engine keeps its files: in the app's own cache, as nothing that a page keeps lasts yet. None
/// where the app has no folders (docs/web-view.md, "Where the engine keeps its files").
///
/// The variables that say so are read here, on JavaScript's thread, which may write them later. What this gives
/// back looks at the folder each time, on any thread.
fn folder() -> impl Fn() -> Option<String> {
    let named = std::env::var("KIT_WEB_DATA").ok();
    let cache = std::env::var("KIT_APP_ID").ok().and_then(|id| kit_core::app_data::cache(&id));
    move || named.clone().or_else(|| kit_web::folder::kept(cache.as_ref()?))
}

/// The engine in a program of its own.
#[cfg(target_os = "linux")]
mod engine {
    use std::sync::OnceLock;

    use kit_core::surface::SurfaceHost;
    use kit_web::engine::{Engine, Event, Standing, View, Wake};
    use kit_web::line::message::Answer;

    use super::*;

    pub type Page = View;

    /// One an app. A package will say where the program is (T1662); without one a page has stopped.
    fn engine() -> &'static Engine {
        static ENGINE: OnceLock<Engine> = OnceLock::new();
        ENGINE.get_or_init(|| Engine::new(std::env::var_os("KIT_WEB_ENGINE").unwrap_or_default().into(), Box::new(folder())))
    }

    pub fn open(host: Arc<dyn SurfaceHost>, options: ViewOptions, wake: Wake) -> Result<Page> {
        Ok(engine().open(host, options, wake))
    }

    pub fn hear(page: &Page) -> Vec<Value> {
        page.hear().into_iter().filter_map(|event| said(page, event)).collect()
    }

    fn said(page: &Page, event: Event) -> Option<Value> {
        match event {
            Event::State(s) => {
                let life = match s.standing {
                    Standing::Live => "live",
                    Standing::Silent => "silent",
                    Standing::Stopped => "stopped",
                    Standing::Closed => "closed",
                };
                let state = json!({ "url": s.address, "title": s.title, "isLoading": s.is_loading, "canGoBack": s.can_go_back, "canGoForward": s.can_go_forward });
                Some(json!({ "is": "state", "life": life, "state": state }))
            }
            Event::FirstPicture { ms } => Some(json!({ "is": "first-frame", "ms": ms })),
            Event::LoadFailed { address, reason } => Some(json!({ "is": "error", "url": address, "message": reason })),
            // An app cannot be asked yet, so the answer is no.
            Event::Question { question, .. } => {
                page.answer(question, Answer::Refuse);
                None
            }
            Event::Offered { offer, .. } => {
                engine().refuse(offer);
                None
            }
            Event::Visit { .. } | Event::Download { .. } | Event::Closed => None,
        }
    }
}

/// The engine in this process, until its program is there too (T2054).
#[cfg(not(target_os = "linux"))]
mod engine {
    use std::sync::OnceLock;

    use kit_core::surface::SurfaceHost;
    use kit_web::{EngineConfig, WebEngine, WebEvent};

    use super::*;

    pub struct Page {
        view: Arc<dyn WebView>,
        waiting: Arc<Mutex<Vec<Value>>>,
    }

    fn engine() -> Result<Arc<dyn WebEngine>> {
        let post_ui = backend().post_ui().ok_or_else(|| Error::from_reason("this backend cannot host web views"))?;
        static FOLDER: OnceLock<Option<String>> = OnceLock::new();
        // Only the engine's own program removes a folder of one run. Here it is left to the system, which
        // clears the person's folder for files of the moment.
        let one_of_this_run = || Some(std::mem::ManuallyDrop::new(kit_web::folder::new(&std::env::temp_dir()).ok()?).path.clone());
        let data_dir = FOLDER.get_or_init(|| folder()().or_else(one_of_this_run)).clone().ok_or_else(|| Error::from_reason("no folder for the web engine"))?;
        Ok(kit_web_cef::engine(EngineConfig { post_ui, data_dir }))
    }

    pub fn open(host: Arc<dyn SurfaceHost>, options: ViewOptions, wake: Arc<dyn Fn() + Send + Sync>) -> Result<Page> {
        let waiting: Arc<Mutex<Vec<Value>>> = Arc::default();
        let said = waiting.clone();
        let events = Arc::new(move |event: WebEvent| {
            said.lock().unwrap().push(match event {
                WebEvent::Url(url) => json!({ "is": "state", "state": { "url": url } }),
                WebEvent::Title(title) => json!({ "is": "state", "state": { "title": title } }),
                WebEvent::Loading { loading, can_back, can_forward } => {
                    json!({ "is": "state", "life": "live", "state": { "isLoading": loading, "canGoBack": can_back, "canGoForward": can_forward } })
                }
                WebEvent::FirstFrame { ms } => json!({ "is": "first-frame", "ms": ms }),
                WebEvent::LoadError { url, message } => json!({ "is": "error", "url": url, "message": message }),
                WebEvent::Crashed => json!({ "is": "state", "life": "stopped", "state": {} }),
                WebEvent::Closed => return,
            });
            wake();
        });
        let view = engine()?.create(host, options, events).map_err(Error::from_reason)?;
        Ok(Page { view, waiting })
    }

    pub fn hear(page: &Page) -> Vec<Value> {
        std::mem::take(&mut page.waiting.lock().unwrap())
    }

    impl WebView for Page {
        fn navigate(&self, url: &str) {
            self.view.navigate(url);
        }
        fn back(&self) {
            self.view.back();
        }
        fn forward(&self) {
            self.view.forward();
        }
        fn reload(&self) {
            self.view.reload();
        }
        fn stop(&self) {
            self.view.stop();
        }
        fn eval(&self, script: &str) -> bool {
            self.view.eval(script)
        }
        fn close(&self) {
            self.view.close();
        }
    }
}

/// Opens a web view drawing into the surface `source`. `on_said` is called when it has something to say.
#[napi]
pub fn web_open(source: String, url: String, transparent: bool, on_said: Function<(), ()>) -> Result<u32> {
    let tell: ThreadsafeFunction<(), (), (), Status, false> = on_said.build_threadsafe_function().callee_handled::<false>().build()?;
    let host = backend().surface(&source).map_err(Error::from_reason)?;
    let wake = Arc::new(move || {
        tell.call((), ThreadsafeFunctionCallMode::NonBlocking);
    });
    let page = engine::open(host, ViewOptions { url, transparent, frame_rate: 0 }, wake)?;
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    VIEWS.lock().unwrap().insert(id, Arc::new(Shown { source, page }));
    Ok(id)
}

/// What the view has said since the last call, a list as JSON. Nothing for one that was closed.
#[napi]
pub fn web_hear(id: u32) -> String {
    Value::Array(shown(id).map(|v| engine::hear(&v.page)).unwrap_or_default()).to_string()
}

#[napi]
pub fn web_navigate(id: u32, url: String) -> Result<()> {
    shown(id)?.page.navigate(&url);
    Ok(())
}

/// `back`, `forward`, `reload` or `stop`.
#[napi]
pub fn web_command(id: u32, command: String) -> Result<()> {
    let page = &shown(id)?.page;
    match command.as_str() {
        "back" => page.back(),
        "forward" => page.forward(),
        "reload" => page.reload(),
        "stop" => page.stop(),
        _ => return Err(Error::from_reason("unknown web view command")),
    }
    Ok(())
}

#[napi]
pub fn web_eval(id: u32, script: String) -> Result<()> {
    if shown(id)?.page.eval(&script) { Ok(()) } else { Err(Error::from_reason("the script is too long")) }
}

#[napi]
pub fn web_close(id: u32) {
    let closed = VIEWS.lock().unwrap().remove(&id);
    if let Some(closed) = closed {
        closed.page.close();
        backend().drop_surface(&closed.source);
    }
}
