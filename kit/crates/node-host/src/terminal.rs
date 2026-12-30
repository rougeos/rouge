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
/// `link` or `refused`, and the rest is what that kind has. `reset` is the number of the reset it was made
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
    pub text: Option<String>,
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
        News::Refused => of("refused"),
        News::Link(address) => TerminalNews { text: Some(address), ..of("link") },
    }
}

/// By the number that JavaScript knows it by, with its name.
static OPEN: Mutex<BTreeMap<u32, (String, Arc<Terminal>)>> = Mutex::new(BTreeMap::new());
static NEXT: AtomicU32 = AtomicU32::new(1);

/// Nothing for one that was closed: every call on it does nothing.
fn open(id: u32) -> Option<Arc<Terminal>> {
    OPEN.lock().unwrap().get(&id).map(|(_, t)| t.clone())
}

#[napi]
pub fn terminal_open(source: String, on_news: Function<TerminalNews, ()>) -> Result<u32> {
    let tell: ThreadsafeFunction<TerminalNews, (), TerminalNews, Status, false> = on_news.build_threadsafe_function().callee_handled::<false>().build()?;
    kit_backend_rune::choose_terminal_engine();
    let terminal = terminal::open(
        &source,
        Arc::new(move |reset, n| {
            tell.call(TerminalNews { reset: reset as f64, ..news(n) }, ThreadsafeFunctionCallMode::NonBlocking);
        }),
    );
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    OPEN.lock().unwrap().insert(id, (source, terminal));
    Ok(id)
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

/// `copy`, `paste`, `selectAll` or `clearHistory`, as the app's menus ask.
#[napi]
pub fn terminal_act(id: u32, action: String) {
    let of = OPEN.lock().unwrap().get(&id).map(|(source, t)| (source.clone(), t.clone()));
    if let Some((source, terminal)) = of {
        kit_backend_rune::terminal_act(&source, &terminal, &action);
    }
}

#[napi]
pub fn terminal_close(id: u32) {
    let closed = OPEN.lock().unwrap().remove(&id);
    if let Some((source, t)) = closed {
        terminal::close(&source, &t);
    }
}
