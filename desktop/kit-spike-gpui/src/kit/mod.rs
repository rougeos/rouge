//! The few widgets GPUI does not provide, written for this spike.
pub mod text_field;

use std::rc::Rc;

use gpui::{App, Div, Role, SharedString, Stateful, Window, div, prelude::*, rgb};

use crate::agent;

pub use text_field::TextField;

/// A button: a styled `div` with a role, an author id, an accessible name and a click
/// handler. The same handler serves pointer clicks, AccessKit's Click action (screen
/// readers, AT-SPI) and the agent endpoint.
pub fn button(window: &Window, cx: &mut App, id: impl Into<SharedString>, label: impl Into<SharedString>, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Stateful<Div> {
    styled_button(window, cx, id, label, on_click, false)
}

/// A secondary (quiet) button.
pub fn quiet_button(window: &Window, cx: &mut App, id: impl Into<SharedString>, label: impl Into<SharedString>, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Stateful<Div> {
    styled_button(window, cx, id, label, on_click, true)
}

// Note: GPUI panics ("hover style already set") if `.hover()` is called twice on one
// element, so variants cannot be made by restyling a finished button.
fn styled_button(window: &Window, cx: &mut App, id: impl Into<SharedString>, label: impl Into<SharedString>, on_click: impl Fn(&mut Window, &mut App) + 'static, quiet: bool) -> Stateful<Div> {
    let (bg, hover, active, fg) = if quiet { (0xe4e4e7, 0xd4d4d8, 0xa1a1aa, 0x18181b) } else { (0x2563eb, 0x1d4ed8, 0x1e40af, 0xffffff) };
    let id: SharedString = id.into();
    let label: SharedString = label.into();
    let handler: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(on_click);
    agent::register_click(window, cx, id.clone(), handler.clone());
    div()
        .id(id.clone())
        .accessibility_id(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .focusable()
        .tab_stop(true)
        .px_4()
        .py_2()
        .rounded_lg()
        .bg(rgb(bg))
        .text_color(rgb(fg))
        .cursor_pointer()
        .hover(move |s| s.bg(rgb(hover)))
        .active(move |s| s.bg(rgb(active)))
        .child(label)
        .on_click(move |_, window, cx| handler(window, cx))
}
