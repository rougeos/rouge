//! The Node-API module Node loads (napi-rs): the protocol's calls over the core and a backend.
//!
//! Process model (specs/13-app-framework.md, section 4): the launcher calls `run` on Node's
//! main thread, where the backend's drawing loop blocks until the window closes, and the app's
//! JavaScript runs in a worker thread that calls `connect` and then `apply` once per commit.
//! On Linux, with the backend built against the patched renderer, `runOnThread` starts the
//! drawing loop on a thread of the backend's own instead, so the app's JavaScript can stay on
//! the main thread and the process has one JavaScript context, not two.
//!
//! Batches and requests are decoded here, on the JavaScript thread, so the drawing thread never
//! parses JSON; events are encoded on the drawing thread and handed to JavaScript through a
//! thread-safe function.
//!
//! Environment: `KIT_INSPECT=PATH` serves the inspect interface (kit_core::inspect) on PATH;
//! `KIT_FONT_INTERFACE` and `KIT_FONT_CODE` name the font files (kit_core::backend::Fonts).

use std::sync::Arc;
use std::time::Duration;

use kit_core::backend::{Backend, Fonts, PlatformBehaviour, WindowSpec};
use kit_core::protocol::{Event, Request, decode_batch};
use napi::bindgen_prelude::*;
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi_derive::napi;

#[cfg(feature = "web")]
mod web;

/// The backend this module is built with: the one place that chooses it.
fn backend() -> &'static impl Backend {
    &kit_backend_rune::BACKEND
}

fn window(title: String, width: f64, height: f64, args: Vec<String>) -> WindowSpec {
    WindowSpec {
        title,
        width: width as f32,
        height: height as f32,
        inspect: std::env::var("KIT_INSPECT").ok().filter(|s| !s.is_empty()),
        fonts: Fonts::from_env(),
        backend_args: args,
        platform: PlatformBehaviour::from_env(),
    }
}

/// Main thread: open the window and run the drawing loop until it closes. Blocks.
/// `args` are backend flags, passed through unchanged (diagnostics only).
#[napi]
pub fn run(title: String, width: f64, height: f64, args: Vec<String>) -> Result<()> {
    backend().run(window(title, width, height, args));
    Ok(())
}

/// Linux only, with the backend built against the patched renderer: start the drawing loop on
/// a thread of its own and return at once. Elsewhere, an error.
#[napi]
pub fn run_on_thread(title: String, width: f64, height: f64, args: Vec<String>) -> Result<()> {
    backend().run_detached(window(title, width, height, args)).map_err(Error::from_reason)
}

type EventFn = ThreadsafeFunction<String, (), String, Status, false>;

/// JavaScript thread: register the event callback and wait (up to 10 s) for the window.
#[napi]
pub fn connect(on_event: Function<String, ()>) -> Result<()> {
    let tsfn: Arc<EventFn> = Arc::new(on_event.build_threadsafe_function().callee_handled::<false>().build()?);
    backend().set_sink(Arc::new(move |e: Event| {
        tsfn.call(e.encode(), ThreadsafeFunctionCallMode::NonBlocking);
    }));
    backend().wait_ready(Duration::from_secs(10)).map_err(Error::from_reason)
}

/// JavaScript thread: one commit. Decoded here, applied before the next frame. Returns the
/// number of ops.
#[napi]
pub fn apply(batch: String) -> Result<u32> {
    let b = decode_batch(&batch).map_err(Error::from_reason)?;
    let n = b.ops.len() as u32;
    backend().submit(b).map_err(Error::from_reason)?;
    Ok(n)
}

/// Any thread, synchronous: values the drawing thread publishes (docs/protocol.md, requests).
#[napi]
pub fn request(json: String) -> Result<String> {
    let r = Request::decode(&json).map_err(Error::from_reason)?;
    backend().request(r).map(|v| v.to_string()).map_err(Error::from_reason)
}

/// Close the window (the launcher then exits the process).
#[napi]
pub fn quit() {
    backend().quit()
}
