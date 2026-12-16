//! What a renderer backend provides to a host (the Node-API module now, the Rust interface's
//! runtime later). `docs/backend.md` describes the whole contract; this trait is the part a host
//! calls. One backend exists, so the trait marks the line rather than generalising over many.

use std::sync::Arc;
use std::time::Duration;

use crate::protocol::{Batch, Event, Request};

/// Where a backend sends events. Called on the backend's drawing thread; must not block.
pub type EventSink = Arc<dyn Fn(Event) + Send + Sync>;

/// The window to open.
#[derive(Clone, Debug, Default)]
pub struct WindowSpec {
    pub title: String,
    /// Logical size in points.
    pub width: f32,
    pub height: f32,
    /// Serve the inspect interface ([`crate::inspect`]) on this Unix socket path.
    pub inspect: Option<String>,
    /// The fonts to draw with, when the app or the platform chooses them.
    pub fonts: Fonts,
    /// Backend-specific flags, passed through unchanged (diagnostics only; nothing in the
    /// framework or its tests depends on them).
    pub backend_args: Vec<String>,
}

/// The two font roles of the design language (kit/design/tokens.md, "Type"): the interface
/// font, for all text, and the code font, for monospace text (code, key caps, figures). Each
/// is a list of font files (TrueType, OpenType or collections; variable fonts included),
/// registered in order; the first family they declare takes the role. Empty: the backend's
/// default for that role. Monospace text is drawn with ligatures off.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fonts {
    pub interface: Vec<String>,
    pub code: Vec<String>,
}

impl Fonts {
    /// From the environment: `KIT_FONT_INTERFACE` and `KIT_FONT_CODE`, each a list of font
    /// file paths separated by `:`.
    pub fn from_env() -> Fonts {
        let list = |k: &str| std::env::var(k).ok().map(|v| v.split(':').filter(|s| !s.is_empty()).map(str::to_string).collect()).unwrap_or_default();
        Fonts { interface: list("KIT_FONT_INTERFACE"), code: list("KIT_FONT_CODE") }
    }
}

pub trait Backend: Sync {
    /// Opens the window and runs the drawing loop on the calling thread until the window
    /// closes. On macOS this must be the process's main thread.
    fn run(&'static self, window: WindowSpec);

    /// Starts the drawing loop on a thread of the backend's own and returns at once, so the
    /// caller's thread stays free (one JavaScript context instead of two). Not every backend or
    /// platform allows it: an error says why.
    fn run_detached(&'static self, window: WindowSpec) -> Result<(), String>;

    /// Where events go from now on.
    fn set_sink(&self, sink: EventSink);

    /// Waits until the window exists and batches can be submitted.
    fn wait_ready(&self, timeout: Duration) -> Result<(), String>;

    /// One commit. Decoded by the caller; applied on the drawing thread before its next frame.
    fn submit(&self, batch: Batch) -> Result<(), String>;

    /// A synchronous read of what the drawing thread publishes. Answered on the calling thread.
    fn request(&self, request: Request) -> Result<serde_json::Value, String>;

    /// Closes the window.
    fn quit(&self);
}
