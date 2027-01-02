//! The framework's core: what both developer interfaces build and what every renderer backend
//! draws. It holds the retained tree of elements, the protocol that changes it (operations in,
//! events out), our style properties, ids, roles and labels, and the state of text inputs.
//!
//! Nothing here names or depends on a renderer (specs/13-app-framework.md, section 2). A backend
//! implements [`backend::Backend`] and turns the [`tree::Tree`] into its own elements; tests and
//! agent tools reach a running app through [`inspect`], never through a renderer's own tools.
//!
//! The wire format of the protocol is documented in `docs/protocol.md`; what a backend must
//! provide is in `docs/backend.md`.

/// A line goes to the log in one write (lines.rs).
macro_rules! eprintln {
    ($($part:tt)*) => { crate::lines::say(::std::format_args!($($part)*)) };
}

pub mod accent;
pub mod app_data;
pub mod app_folders;
pub mod app_kinds;
pub mod apps;
pub mod backend;
pub mod bindings;
pub mod clipboard;
#[cfg(target_os = "linux")]
pub mod copies;
pub mod describe;
pub mod document;
pub mod drag;
pub mod drive_hold;
pub mod entries;
pub mod file_requests;
pub mod filters;
pub mod folder_choice;
#[cfg(unix)]
pub mod fs;
pub mod globs;
pub mod icon_fit;
pub mod image;
pub mod inspect;
pub mod launch;
pub mod lines;
pub mod liquid;
pub mod menu_export;
pub mod motion;
pub mod opens;
pub mod overlay;
pub mod overrides;
pub mod painter;
pub mod paragraph;
pub mod password_calls;
pub mod picture;
pub mod props;
pub mod protocol;
pub mod recovery_keys;
pub mod record;
pub mod reorder;
pub mod review;
pub mod role;
pub mod row_keys;
pub mod scroll_fade;
pub mod edge_fade;
pub mod shell;
pub mod show_requests;
pub mod stuck;
pub mod style;
pub mod styles;
pub mod surface;
pub mod system_menu;
pub mod terminal;
pub mod template;
pub mod theme;
pub mod tree;
#[cfg(target_os = "linux")]
pub mod turns;
pub mod unread;
pub mod zoom_view;

/// A node's id, chosen by the client that creates it and never reused. `0` is the root.
pub type NodeId = u32;

/// The root of the tree: the window's content. It is not a node; children inserted into it are
/// the window's top-level elements.
pub const ROOT: NodeId = 0;
/// What a window draws that is not there now: no node ([`tree::Tree::drawn_in`]).
pub const NOWHERE: NodeId = NodeId::MAX;
