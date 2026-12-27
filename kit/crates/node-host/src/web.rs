//! Web views for JavaScript (prototype; docs/web-view.md): a web view draws into a surface
//! element (`<surface source=NAME>`), and these calls drive the engine behind it. Built with
//! the `web` feature only, because the engine's binaries must be present to build it.
//!
//! The engine is chosen here, on one line, as the backend is in lib.rs; nothing else in this
//! module or in JavaScript names it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use kit_core::backend::Backend;
use kit_web::{EngineConfig, ViewOptions, WebEngine, WebEvent, WebView};
use napi::bindgen_prelude::*;
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi_derive::napi;

use crate::backend;

fn engine() -> Result<Arc<dyn WebEngine>> {
    let post = backend().post_ui().ok_or_else(|| Error::from_reason("this backend cannot host web views"))?;
    let data_dir = std::env::var("KIT_WEB_DATA").unwrap_or_else(|_| std::env::temp_dir().join("kit-web").to_string_lossy().into());
    Ok(kit_web_cef::engine(EngineConfig { post_ui: post, data_dir }))
}

static VIEWS: Mutex<Option<HashMap<u32, (String, Arc<dyn WebView>)>>> = Mutex::new(None);
static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

fn view(id: u32) -> Result<Arc<dyn WebView>> {
    VIEWS.lock().unwrap().as_ref().and_then(|m| m.get(&id)).map(|v| v.1.clone()).ok_or_else(|| Error::from_reason("no such web view"))
}

fn encode(e: &WebEvent) -> String {
    let s = |v: &str| serde_json::Value::String(v.into()).to_string();
    match e {
        WebEvent::Url(u) => format!(r#"{{"t":"url","url":{}}}"#, s(u)),
        WebEvent::Title(t) => format!(r#"{{"t":"title","title":{}}}"#, s(t)),
        WebEvent::Loading { loading, can_back, can_forward } => format!(r#"{{"t":"loading","loading":{loading},"back":{can_back},"forward":{can_forward}}}"#),
        WebEvent::FirstFrame { ms } => format!(r#"{{"t":"first-frame","ms":{ms}}}"#),
        WebEvent::Crashed => r#"{"t":"crashed"}"#.into(),
        WebEvent::Closed => r#"{"t":"closed"}"#.into(),
        WebEvent::LoadError { url, message } => format!(r#"{{"t":"error","url":{},"message":{}}}"#, s(url), s(message)),
    }
}

/// Opens a web view drawing into the surface `source`; events go to `on_event` as JSON.
#[napi]
pub fn web_open(source: String, url: String, transparent: bool, on_event: Function<String, ()>) -> Result<u32> {
    let tsfn: Arc<ThreadsafeFunction<String, (), String, Status, false>> = Arc::new(on_event.build_threadsafe_function().callee_handled::<false>().build()?);
    let host = backend().surface(&source).map_err(Error::from_reason)?;
    let events = Arc::new(move |e: WebEvent| {
        tsfn.call(encode(&e), ThreadsafeFunctionCallMode::NonBlocking);
    });
    let v = engine()?.create(host, ViewOptions { url, transparent, frame_rate: 0 }, events).map_err(Error::from_reason)?;
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    VIEWS.lock().unwrap().get_or_insert_default().insert(id, (source, v));
    Ok(id)
}

#[napi]
pub fn web_navigate(id: u32, url: String) -> Result<()> {
    view(id)?.navigate(&url);
    Ok(())
}

/// `back`, `forward`, `reload` or `stop`.
#[napi]
pub fn web_command(id: u32, command: String) -> Result<()> {
    let v = view(id)?;
    match command.as_str() {
        "back" => v.back(),
        "forward" => v.forward(),
        "reload" => v.reload(),
        "stop" => v.stop(),
        _ => return Err(Error::from_reason("unknown web view command")),
    }
    Ok(())
}

#[napi]
pub fn web_eval(id: u32, script: String) -> Result<()> {
    view(id)?.eval(&script);
    Ok(())
}

#[napi]
pub fn web_close(id: u32) {
    if let Some((source, v)) = VIEWS.lock().unwrap().as_mut().and_then(|m| m.remove(&id)) {
        v.close();
        backend().drop_surface(&source);
    }
}

/// Stops the engine (before the process exits).
#[napi]
pub fn web_shutdown() -> Result<()> {
    let views: Vec<_> = VIEWS.lock().unwrap().take().map(|m| m.into_values().collect()).unwrap_or_default();
    for (_, v) in views {
        v.close();
    }
    engine()?.shutdown();
    Ok(())
}
