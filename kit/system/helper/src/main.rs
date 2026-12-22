//! `kit-system FAMILY`: the framework's helper for system values (kit/system/README.md, D228).
//!
//! The app's package (`@rouge-kit/system`) starts it at the first watch of a value of FAMILY and
//! reads its standard output as lines of JSON: first `{"protocol":1,"family":"…"}`, then a line
//! for a source each time what it holds changes. It ends when its standard input is closed (the
//! app ended, or watches nothing of the family any more), or when a write to its output fails.
//!
//! Nothing here polls: between changes every thread sleeps in a read.
mod lines;
mod power;

use std::io::BufRead;
use std::process::ExitCode;

/// The protocol's number, on the first line. The package refuses a helper of another number.
pub const PROTOCOL: u32 = 1;

fn main() -> ExitCode {
    let family = std::env::args().nth(1).unwrap_or_default();
    if family != "power" {
        eprintln!("kit-system: usage: kit-system power");
        return ExitCode::from(2);
    }
    lines::send(&serde_json::json!({ "protocol": PROTOCOL, "family": family }));

    // The app closes our input to end us; we read it on a thread of our own, which sleeps in the
    // read. (Writes, when a family takes them, come on the same lines.)
    std::thread::Builder::new()
        .name("kit-system-input".into())
        .spawn(|| {
            for line in std::io::stdin().lock().lines() {
                if line.is_err() {
                    break;
                }
            }
            std::process::exit(0);
        })
        .expect("a thread for the input");

    // One thread runs everything. The bus connection's start uses Tokio's pool for a blocking
    // call or two; its threads end as soon as they are done (by default one waits ten seconds and
    // then wakes to end), so that at rest the helper is this thread and the input's.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .thread_keep_alive(std::time::Duration::from_millis(1))
        .build()
        .expect("a runtime of one thread");
    runtime.block_on(power::run());
    ExitCode::SUCCESS
}
