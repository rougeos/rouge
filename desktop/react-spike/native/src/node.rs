//! Node-API binding: `start`, `apply`, `request`. Loads under Node, Bun and Deno.

use crate::core;

use napi::bindgen_prelude::*;
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi_derive::napi;
use std::sync::OnceLock;

static UI: OnceLock<core::UiHandle> = OnceLock::new();

#[napi(object)]
pub struct StartOptions {
    pub title: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

type EventFn = ThreadsafeFunction<String, (), String, Status, false>;

/// Open the window on a new UI thread. `on_event` receives JSON strings: DOM events for
/// nodes with listeners, and `{"type":"__frame",...}` notifications after each paint.
#[napi]
pub fn start(opts: StartOptions, on_event: Function<String, ()>) -> Result<()> {
    if UI.get().is_some() {
        return Err(Error::from_reason("already started"));
    }
    let tsfn: EventFn = on_event
        .build_threadsafe_function()
        .callee_handled::<false>()
        .build()?;
    let sink: core::EventSink = Box::new(move |json: String| {
        tsfn.call(json, ThreadsafeFunctionCallMode::NonBlocking);
    });
    let handle = core::start_ui_thread(
        core::WindowOptions {
            title: opts.title.unwrap_or_else(|| "React on Blitz".into()),
            width: opts.width.unwrap_or(480),
            height: opts.height.unwrap_or(640),
        },
        sink,
    )
    .map_err(Error::from_reason)?;
    let _ = UI.set(handle);
    Ok(())
}

/// Queue one batch of mutation ops (a JSON array) for the UI thread. Returns at once.
#[napi]
pub fn apply(batch: String) -> Result<()> {
    let ui = UI.get().ok_or_else(|| Error::from_reason("not started"))?;
    ui.apply(batch);
    Ok(())
}

/// Synchronous request to the UI thread (blocks the JS thread until it answers).
/// `{"op":"tree"}` returns the accessibility tree; `{"op":"act","id":..,"action":..}` acts on a node.
#[napi]
pub fn request(json: String) -> Result<String> {
    let ui = UI.get().ok_or_else(|| Error::from_reason("not started"))?;
    ui.request(json).map_err(Error::from_reason)
}
