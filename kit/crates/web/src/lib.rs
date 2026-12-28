//! The web view's engine interface: what the framework asks of whatever draws web pages.
//!
//! A web view is a surface element (`kit_core::surface`) whose producer is a web engine. The
//! framework talks to the engine only through these traits, so the engine behind them can
//! change: today an adapter over the Chromium Embedded Framework's off-screen mode
//! (`kit-web-cef`), later our own embedding of Chromium. Nothing here names either.
//! `docs/web-view.md` has the design.

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod engine;
#[cfg(unix)]
pub mod folder;
pub mod line;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod program;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod serve;

use std::sync::Arc;

use kit_core::surface::{PostUi, SurfaceHost};

/// How to open a view.
#[derive(Clone, Debug, Default)]
pub struct ViewOptions {
    pub url: String,
    /// The page's background where it draws none: transparent shows what is under the element.
    pub transparent: bool,
    /// Frames a second the engine may draw at most; 0 for the display's rate (60 if unknown).
    pub frame_rate: u32,
}

/// What a view reports. Delivered on the engine's thread; must not block.
#[derive(Clone, Debug, PartialEq)]
pub enum WebEvent {
    /// The address shown for the page changed.
    Url(String),
    Title(String),
    Loading { loading: bool, can_back: bool, can_forward: bool },
    /// The first frame of this view was handed to its surface (milliseconds since `create`).
    FirstFrame { ms: f64 },
    /// A page load failed.
    LoadError { url: String, message: String },
    /// The page's own process is gone; a reload brings it back.
    Crashed,
    /// The page is gone, whoever closed it. The last event.
    Closed,
}

pub type Events = Arc<dyn Fn(WebEvent) + Send + Sync>;

/// One web view. Calls may come from any thread; the engine moves them to its own.
pub trait WebView: Send + Sync {
    fn navigate(&self, url: &str);
    fn back(&self);
    fn forward(&self);
    fn reload(&self);
    fn stop(&self);
    /// Runs a script in the page (tests, measurements). False for one that is longer than the engine takes.
    fn eval(&self, script: &str) -> bool;
    /// Closes the view; its surface shows nothing more.
    fn close(&self);
}

/// A web engine: one per process, shared by every view in it.
pub trait WebEngine: Send + Sync {
    /// Opens a view drawing into `host`. The view attaches itself to `host` as its client
    /// (size and input). `events` hears what the page does.
    fn create(&self, host: Arc<dyn SurfaceHost>, options: ViewOptions, events: Events) -> Result<Arc<dyn WebView>, String>;
    /// Stops the engine; views stop drawing. Called once, before the process exits.
    fn shutdown(&self);
}

/// What an engine needs from the host process to start.
#[derive(Clone)]
pub struct EngineConfig {
    /// Runs work on the drawing thread, where a platform ties the engine's UI thread to it
    /// (macOS).
    pub post_ui: PostUi,
    /// A folder for the engine's own files (profile, caches).
    pub data_dir: String,
}
