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
use kit_core::surface::SurfaceHost;
use kit_web::ViewOptions;
use kit_web::engine::View;
use kit_web::line::message::Profile;
use napi::bindgen_prelude::*;
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi_derive::napi;
use serde_json::{Value, json};

use crate::backend;

struct Shown {
    /// The name of its surface.
    source: String,
    page: View,
}

/// By the number that JavaScript knows it by.
static VIEWS: Mutex<BTreeMap<u32, Arc<Shown>>> = Mutex::new(BTreeMap::new());
static NEXT: AtomicU32 = AtomicU32::new(1);

fn shown(id: u32) -> Result<Arc<Shown>> {
    VIEWS.lock().unwrap().get(&id).cloned().ok_or_else(|| Error::from_reason("no such web view"))
}

/// Where the engine keeps its files: in the app's own data, as a named profile holds what the person has
/// there. None where the app has no folders (docs/web-view.md, "Where the engine keeps its files").
///
/// The variables that say so are read here, on JavaScript's thread, which may write them later. What this gives
/// back looks at the folder each time, on any thread.
fn folder() -> impl Fn() -> Option<String> {
    let named = std::env::var("KIT_WEB_DATA").ok();
    let data = std::env::var("KIT_APP_ID").ok().and_then(|id| kit_core::app_data::data(&id));
    move || named.clone().or_else(|| kit_web::folder::kept(data.as_ref()?))
}

/// The engine in a program of its own.
mod engine {
    use std::sync::OnceLock;

    use kit_web::engine::{Engine, Event, Standing, Wake};
    use kit_web::line::message::Answer;

    use super::*;

    /// One an app. A package will say where the program is (T1662); without one a page has stopped.
    fn engine() -> &'static Engine {
        static ENGINE: OnceLock<Engine> = OnceLock::new();
        ENGINE.get_or_init(|| Engine::new(std::env::var_os("KIT_WEB_ENGINE").unwrap_or_default().into(), Box::new(folder())))
    }

    pub fn open(host: Arc<dyn SurfaceHost>, options: ViewOptions, wake: Wake) -> View {
        engine().open(host, options, wake)
    }

    pub fn take(offer: u64, host: Arc<dyn SurfaceHost>, wake: Wake) -> Option<View> {
        engine().take(offer, host, wake)
    }

    pub fn refuse(offer: u64) {
        engine().refuse(offer);
    }

    pub fn hear(page: &View, downloads: bool) -> Vec<Value> {
        page.hear().into_iter().filter_map(|event| said(page, event, downloads)).collect()
    }

    pub fn save(download: u64, path: String, finished: impl FnOnce(bool) + Send + 'static) {
        engine().save(download, path, finished);
    }

    pub fn cancel(download: u64) {
        engine().cancel(download);
    }

    fn said(page: &View, event: Event, downloads: bool) -> Option<Value> {
        match event {
            Event::State(s) => {
                let life = match s.standing {
                    Standing::Live => "live",
                    Standing::Silent => "silent",
                    Standing::Stopped => "stopped",
                    // A state replaces one earlier in the queue. Only the final event comes after
                    // the downloads and child pages that the app must hear first.
                    Standing::Closed => return None,
                };
                let state = json!({ "url": s.address, "title": s.title, "isLoading": s.is_loading, "canGoBack": s.can_go_back, "canGoForward": s.can_go_forward, "error": s.error.map(|e| json!({ "address": e.address, "reason": e.reason })) });
                Some(json!({ "is": "state", "life": life, "state": state }))
            }
            Event::FirstPicture { ms } => Some(json!({ "is": "first-frame", "ms": ms })),
            Event::LoadFailed { address, reason } => Some(json!({ "is": "error", "url": address, "message": reason })),
            // An app cannot be asked yet, so the answer is no.
            Event::Question { question, .. } => {
                page.answer(question, Answer::Refuse);
                None
            }
            Event::Offered { offer, address, from_press } => Some(json!({ "is": "offered", "offer": offer, "url": address, "isFromPress": from_press })),
            Event::Download { download, address, name } if downloads => Some(json!({ "is": "download", "download": download, "url": address, "name": name })),
            Event::Download { download, .. } => {
                cancel(download);
                None
            }
            Event::Closed => Some(json!({ "is": "state", "life": "closed" })),
            Event::Visit { .. } => None,
        }
    }
}

/// A number for a new private profile. One count for the app, whatever threads its JavaScript runs on.
#[napi]
pub fn web_private_profile() -> u32 {
    static PRIVATE: AtomicU32 = AtomicU32::new(0);
    PRIVATE.fetch_add(1, Ordering::Relaxed)
}

/// What a view draws on and how it says that it has something to say.
fn draws(source: &str, on_said: Function<(), ()>) -> Result<(Arc<dyn SurfaceHost>, Arc<dyn Fn() + Send + Sync>)> {
    let tell: ThreadsafeFunction<(), (), (), Status, false> = on_said.build_threadsafe_function().callee_handled::<false>().build()?;
    let host = backend().surface(source).map_err(Error::from_reason)?;
    let wake = Arc::new(move || {
        tell.call((), ThreadsafeFunctionCallMode::NonBlocking);
    });
    Ok((host, wake))
}

fn keep(source: String, page: View) -> u32 {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    VIEWS.lock().unwrap().insert(id, Arc::new(Shown { source, page }));
    id
}

/// Opens a web view drawing into the surface `source`. `on_said` is called when it has something to say.
/// `profile`: a profile's name, or `:` and a number for a private one.
#[napi]
pub fn web_open(source: String, url: String, transparent: bool, profile: String, on_said: Function<(), ()>) -> Result<u32> {
    let profile = Profile::parse(&profile).ok_or_else(|| Error::from_reason("no such web profile"))?;
    let (host, wake) = draws(&source, on_said)?;
    let page = engine::open(host, ViewOptions { url, profile, transparent, frame_rate: 0 }, wake);
    Ok(keep(source, page))
}

/// Takes a page that a view said was offered, as `web_open` opens one. 0 when it is not on offer any more:
/// it has closed meanwhile.
#[napi]
pub fn web_take(offer: f64, source: String, on_said: Function<(), ()>) -> Result<u32> {
    let (host, wake) = draws(&source, on_said)?;
    Ok(match engine::take(offer as u64, host, wake) {
        Some(page) => keep(source, page),
        None => {
            backend().drop_surface(&source);
            0
        }
    })
}

#[napi]
pub fn web_refuse(offer: f64) {
    engine::refuse(offer as u64);
}

/// Whether the sideways strokes that the page has no use for are for what is around the view.
#[napi]
pub fn web_free_strokes(id: u32, is_wanted: bool) -> Result<()> {
    shown(id)?.page.set_free_strokes(is_wanted);
    Ok(())
}

/// What the view has said since the last call, a list as JSON. Nothing for one that was closed.
#[napi]
pub fn web_hear(id: u32, downloads: Option<bool>) -> String {
    Value::Array(shown(id).map(|v| engine::hear(&v.page, downloads.unwrap_or(false))).unwrap_or_default()).to_string()
}

/// An offered page may have closed before it was taken and still have events to deliver.
#[napi]
pub fn web_has_closed(id: u32) -> bool {
    shown(id).is_ok_and(|v| v.page.state().is_some_and(|s| s.standing == kit_web::engine::Standing::Closed))
}

#[napi]
pub fn web_save(download: f64, path: String, finished: Function<bool, ()>) -> Result<()> {
    let tell: ThreadsafeFunction<bool, (), bool, Status, false> = finished.build_threadsafe_function().callee_handled::<false>().build()?;
    engine::save(download as u64, path, move |saved| {
        tell.call(saved, ThreadsafeFunctionCallMode::NonBlocking);
    });
    Ok(())
}

#[napi]
pub fn web_cancel(download: f64) {
    engine::cancel(download as u64);
}

#[napi]
pub fn web_navigate(id: u32, url: String) -> Result<()> {
    shown(id)?.page.go(&url);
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

/// Whether an element shows the view's page now.
#[napi]
pub fn web_show(id: u32, on: bool) -> Result<()> {
    shown(id)?.page.show(on);
    Ok(())
}

#[napi]
pub fn web_eval(id: u32, script: String) -> Result<()> {
    if shown(id)?.page.script(&script) { Ok(()) } else { Err(Error::from_reason("the script is too long")) }
}

#[napi]
pub fn web_close(id: u32) {
    let closed = VIEWS.lock().unwrap().remove(&id);
    if let Some(closed) = closed {
        closed.page.close();
        backend().drop_surface(&closed.source);
    }
}
