//! The accent the person chose, as the desktop says it through its settings portal, for the colors
//! the core makes from it ([`kit_core::accent`], design/accent.md).
//!
//! The renderer's one worker follows it with light and dark, so the first frame has it as it has
//! those, and an answer that is late or never comes leaves ours. When another is chosen while the
//! app runs, each window and shell surface is built again, once and at once. The app is told, for
//! what it draws in code (`accent`, docs/protocol.md; the React client's `useAccent`).
//!
//! Linux: on macOS our apps keep our own accent.

use std::sync::{Mutex, OnceLock};

use rune::DesktopSettingWatch;

use kit_core::accent;
use kit_core::protocol::Event;
use kit_core::style::Color;

use crate::host::Host;

/// Stands in for the desktop's word (inspect `accent`).
static STAND_IN: Mutex<Option<Color>> = Mutex::new(None);

/// The accent in light when a view of the program first ran.
static FIRST: OnceLock<Color> = OnceLock::new();

fn chosen() -> Option<Color> {
    let stand_in = *STAND_IN.lock().unwrap();
    stand_in.or_else(of_the_desktop)
}

/// Takes the accent as it is now.
pub(crate) fn read() {
    if accent::choose(chosen()) {
        crate::emit(Event::Accent);
    }
}

/// Any thread: the accent in light, for what an app draws in code. Its first render comes before the
/// first view has taken the accent, and is what the first frame shows: until then the desktop is asked
/// here. That waits no longer than the window does, which asks the same worker for light and dark.
pub fn now() -> Color {
    let asked = if FIRST.get().is_none() { chosen() } else { None };
    accent::within(asked, accent::now)
}

#[cfg(target_os = "linux")]
fn of_the_desktop() -> Option<Color> {
    let accent = rune::system_accent();
    // The renderer's own blue is its word for a desktop that gave none.
    let c = (accent != rune::SystemAccent::DEFAULT).then(|| accent.accent(false))?;
    Some(accent::from_linear([c.r, c.g, c.b]))
}

#[cfg(not(target_os = "linux"))]
fn of_the_desktop() -> Option<Color> {
    None
}

/// The view of `h` is about to run.
pub(crate) fn before_view(h: &Host) {
    read();
    FIRST.get_or_init(accent::now);
    h.accent.set(accent::key());
}

/// For the inspect interface: what the program's first frame was drawn in.
pub(crate) fn of_first_frame() -> Option<Color> {
    FIRST.get().copied()
}

/// Calls `then` on a thread of its own at each word of the desktop's on the accent, while the watch
/// lives.
pub(crate) fn follow(then: impl Fn() + Send + 'static) -> DesktopSettingWatch {
    // The value is the renderer's to read: it has stored it before it says so here.
    rune::desktop_setting("org.freedesktop.appearance", "accent-color", move |_| then())
}

/// Another accent may have been chosen: what was drawn in the last one is drawn again.
pub(crate) fn changed() {
    let Some(handle) = crate::HANDLE.get() else { return read() };
    // On the drawing thread, so that no view has two accents.
    handle.update_each(|h, tx| {
        read();
        let is_old = h.accent.get() != accent::key();
        if is_old {
            // Lands at once, as light and dark do (docs/protocol.md, "Motion").
            tx.instant();
        }
        is_old
    });
}

pub(crate) fn stand_in(chosen: Option<Color>) {
    *STAND_IN.lock().unwrap() = chosen;
    changed();
}
