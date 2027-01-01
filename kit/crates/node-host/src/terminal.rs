//! The terminal control for JavaScript (docs/terminal.md): a terminal is shown in a terminal
//! element (`<terminal source=NAME>`), and these calls drive it (kit_core::terminal). The bytes it
//! is written are parsed on a thread of its own.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use kit_core::terminal::{self, Call, News, Size, Terminal, Took};
use napi::bindgen_prelude::*;
use napi::threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode};
use napi_derive::napi;

/// What a terminal tells JavaScript: `is` is `taken`, `input`, `resize`, `title`, `copy`, `bell`,
/// `measured`, `link`, `selection`, `confirmPaste` ([`terminal_paste_answered`]), `pasteDropped`, `refused` or `left` ([`terminal_shown`]), and the rest is what that kind has. `reset` is the number of the reset it was made
/// after ([`terminal_reset`]).
#[napi(object)]
#[derive(Default)]
pub struct TerminalNews {
    pub is: String,
    pub reset: f64,
    pub ticket: Option<f64>,
    pub bytes: Option<Buffer>,
    pub columns: Option<u32>,
    pub rows: Option<u32>,
    pub lines: Option<u32>,
    pub text: Option<String>,
    pub is_selected: Option<bool>,
}

fn news(news: News) -> TerminalNews {
    let of = |is: &str| TerminalNews { is: is.to_owned(), ..TerminalNews::default() };
    match news {
        News::Taken(ticket) => TerminalNews { ticket: Some(ticket as f64), ..of("taken") },
        News::Call { ticket, call: Call::Input(bytes) } => TerminalNews { ticket: Some(ticket as f64), bytes: Some(bytes.into()), ..of("input") },
        News::Call { ticket, call: Call::Resize(size) } => TerminalNews { ticket: Some(ticket as f64), columns: Some(size.columns.into()), rows: Some(size.rows.into()), ..of("resize") },
        News::Title(text) => TerminalNews { text: Some(text), ..of("title") },
        News::Copy(text) => TerminalNews { text: Some(text), ..of("copy") },
        News::Bell => of("bell"),
        News::Measured(size) => TerminalNews { columns: Some(size.columns.into()), rows: Some(size.rows.into()), ..of("measured") },
        News::Refused => of("refused"),
        News::Link(address) => TerminalNews { text: Some(address), ..of("link") },
        News::ConfirmPaste { ticket, lines } => TerminalNews { ticket: Some(ticket as f64), lines: Some(lines.try_into().unwrap_or(u32::MAX)), ..of("confirmPaste") },
        News::Selection(is_selected) => TerminalNews { is_selected: Some(is_selected), ..of("selection") },
        News::PasteDropped(ticket) => TerminalNews { ticket: Some(ticket as f64), ..of("pasteDropped") },
    }
}

/// What JavaScript knows by a number: the terminal's name, the terminal and the way to tell of it.
type Opened = (String, Arc<Terminal>, Arc<ThreadsafeFunction<TerminalNews, (), TerminalNews, Status, false>>);

static OPEN: Mutex<BTreeMap<u32, Opened>> = Mutex::new(BTreeMap::new());
static NEXT: AtomicU32 = AtomicU32::new(1);

/// Nothing for one that was closed: every call on it does nothing.
fn open(id: u32) -> Option<Arc<Terminal>> {
    OPEN.lock().unwrap().get(&id).map(|(_, t, _)| t.clone())
}

#[napi]
pub fn terminal_open(source: String, on_news: Function<TerminalNews, ()>) -> Result<u32> {
    let tell = Arc::new(on_news.build_threadsafe_function().callee_handled::<false>().build()?);
    let told = tell.clone();
    kit_backend_rune::choose_terminal_engine();
    let terminal = terminal::open(
        &source,
        Arc::new(move |reset, n| {
            told.call(TerminalNews { reset: reset as f64, ..news(n) }, ThreadsafeFunctionCallMode::NonBlocking);
        }),
    );
    // No view until one is said (`terminal_shown`).
    terminal.set_view(false);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    OPEN.lock().unwrap().insert(id, (source, terminal, tell));
    Ok(id)
}

/// Whether a view shows the terminal (`Terminal::set_view`, whose number this gives). When one
/// goes, `left` is told after everything that was said to it.
#[napi]
pub fn terminal_shown(id: u32, is_shown: bool) -> f64 {
    let of = OPEN.lock().unwrap().get(&id).map(|(source, t, tell)| (source.clone(), t.clone(), tell.clone()));
    let Some((source, terminal, tell)) = of else { return 0.0 };
    let latest = terminal.set_view(is_shown);
    if is_shown {
        // The element may have been laid out before the terminal was there: built again, it
        // tells the terminal its size.
        kit_backend_rune::terminal_shown(&source);
    } else {
        tell.call(TerminalNews { is: "left".to_owned(), reset: terminal.resets() as f64, ..TerminalNews::default() }, ThreadsafeFunctionCallMode::NonBlocking);
    }
    latest as f64
}

#[napi]
pub fn terminal_write(id: u32, bytes: Uint8Array) -> Option<f64> {
    open(id)?.write(bytes.to_vec()).map(|ticket| ticket as f64)
}

#[napi]
pub fn terminal_reset(id: u32) -> f64 {
    open(id).map_or(0.0, |t| t.reset() as f64)
}

#[napi]
pub fn terminal_go_live(id: u32) {
    if let Some(t) = open(id) {
        t.go_live();
    }
}

#[napi]
pub fn terminal_set_size(id: u32, columns: u32, rows: u32) {
    if let Some(t) = open(id) {
        t.set_size(Size { columns: columns.min(1000) as u16, rows: rows.min(1000) as u16 });
    }
}

#[napi]
pub fn terminal_answered(id: u32, ticket: f64, took: String) {
    let took = match took.as_str() {
        "written" => Took::Written,
        "full" => Took::Full,
        _ => Took::Over,
    };
    if let Some(t) = open(id) {
        t.answered(ticket as u64, took);
    }
}

/// The app's word on a paste it was asked about (`confirmPaste`).
#[napi]
pub fn terminal_paste_answered(id: u32, ticket: f64, is_pasted: bool) {
    if let Some(t) = open(id) {
        t.answer_paste(ticket as u64, is_pasted);
    }
}

/// `copy`, `paste`, `selectAll` or `clearHistory`, as the app's menus ask.
#[napi]
pub fn terminal_act(id: u32, action: String) {
    let of = OPEN.lock().unwrap().get(&id).map(|(source, t, _)| (source.clone(), t.clone()));
    if let Some((source, terminal)) = of {
        kit_backend_rune::terminal_act(&source, &terminal, &action);
    }
}

#[napi]
pub fn terminal_close(id: u32) {
    let closed = OPEN.lock().unwrap().remove(&id);
    if let Some((source, t, _)) = closed {
        terminal::close(&source, &t);
    }
}
