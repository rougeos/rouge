//! A terminal inside an app (kit/docs/terminal.md): the control that draws one, without the engine
//! underneath and without the renderer. [`keys`] says what a key does.
//!
//! [`engine`] is what an engine is to us, [`control`] the control's own part, [`screen`] what a
//! drawing keeps, [`palette`] the colors. The one engine here so far is [`stand_in`], a scripted
//! one: it is no terminal emulator.

pub mod control;
pub mod engine;
pub mod keys;
pub mod palette;
pub mod screen;
pub mod stand_in;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub use control::{Call, News, Tell, Terminal, Took};
pub use engine::Size;

/// The size a terminal has until its window is laid out or a session says another.
pub const FIRST_SIZE: Size = Size {
    columns: 80,
    rows: 24,
};

/// How an engine is made.
pub type MakeEngine = fn(Size) -> Box<dyn engine::Engine>;

static ENGINE: OnceLock<MakeEngine> = OnceLock::new();

/// Gives the terminals that are opened from now on their engine; said once, by whoever has one
/// to give. Without it they have the stand-in.
pub fn set_engine(make: MakeEngine) {
    let _ = ENGINE.set(make);
}

fn new_engine(size: Size) -> Box<dyn engine::Engine> {
    match ENGINE.get() {
        Some(make) => make(size),
        None => Box::new(stand_in::StandIn::new(size)),
    }
}

fn open_ones() -> &'static Mutex<HashMap<String, Arc<Terminal>>> {
    static OPEN: OnceLock<Mutex<HashMap<String, Arc<Terminal>>>> = OnceLock::new();
    OPEN.get_or_init(Default::default)
}

/// Opens the terminal that the element with `source` shows. One of the same name is closed first.
pub fn open(source: &str, tell: Tell) -> Arc<Terminal> {
    let terminal = Arc::new(Terminal::new(new_engine(FIRST_SIZE), tell));
    let before = open_ones()
        .lock()
        .unwrap()
        .insert(source.to_owned(), terminal.clone());
    if let Some(before) = before {
        before.close();
    }
    terminal
}

pub fn get(source: &str) -> Option<Arc<Terminal>> {
    open_ones().lock().unwrap().get(source).cloned()
}

/// Closes and forgets `terminal`, if it is still the one of that name.
pub fn close(source: &str, terminal: &Arc<Terminal>) {
    let mut open = open_ones().lock().unwrap();
    if open.get(source).is_some_and(|t| Arc::ptr_eq(t, terminal)) {
        open.remove(source);
    }
    drop(open);
    terminal.close();
}
