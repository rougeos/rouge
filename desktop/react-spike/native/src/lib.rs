//! A Node-API addon that hosts a Blitz document (HTML elements + CSS, laid out with Taffy,
//! text by Parley, drawn by Vello) in a Wayland window on its own thread, and lets a
//! JavaScript React renderer drive it with batched mutations.
//!
//! Threads:
//! - The JS thread (Node's main thread) runs React. Each React commit becomes one batch of
//!   mutation ops (JSON) handed to `apply()`, which queues it and wakes the UI thread.
//! - The UI thread runs winit + Blitz: it applies batches, resolves style and layout, paints,
//!   and handles input natively (hover, focus, text editing, scrolling). DOM events that a JS
//!   listener cares about are posted back to JS through a thread-safe function.
//!
//! Nothing here is specific to Node: the boundary is "JSON batch in, JSON event out", plus two
//! synchronous request/reply calls (accessibility tree, actions). See `core` for that boundary.

pub mod core;
#[cfg(feature = "node")]
mod node;
