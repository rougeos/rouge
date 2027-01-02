//! The web view's engine: what the framework asks of whatever draws web pages, and both ends of the line
//! to it.
//!
//! A web view is a surface element (`kit_core::surface`) whose producer is a web engine, a program of its
//! own. The framework talks to it only in the messages of `line`, so the engine can change: today an adapter
//! over the Chromium Embedded Framework's off-screen mode (`kit-web-cef`), later our own embedding of
//! Chromium. Nothing here names either. `docs/web-view.md` has the design.

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod engine;
pub mod focus;
#[cfg(unix)]
pub mod folder;
pub mod line;
pub mod pace;
pub mod physical;
pub mod press;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod program;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod serve;

/// How to open a view.
#[derive(Clone, Debug, Default)]
pub struct ViewOptions {
    pub url: String,
    /// Where the page keeps cookies and site data.
    pub profile: line::message::Profile,
    /// The page's background where it draws none: transparent shows what is under the element.
    pub transparent: bool,
    /// Frames a second the engine may draw at most; 0 for the display's rate (60 if unknown).
    pub frame_rate: u32,
}
