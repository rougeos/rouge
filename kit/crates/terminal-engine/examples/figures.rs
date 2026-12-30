//! Figures of the control over the built engine: a large output, and the memory of a long
//! history. `cargo run --release -p kit-terminal-engine --features linked --example figures`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kit_core::terminal::screen::Screen;
use kit_core::terminal::{News, Size, Terminal};

const SIZE: Size = Size { columns: 200, rows: 50 };
const MB: usize = 1 << 20;

fn resident() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    status.lines().find_map(|l| l.strip_prefix("VmRSS:")).and_then(|v| v.split_whitespace().next()?.parse::<usize>().ok()).unwrap_or(0) / 1024
}

/// Lines of `bytes` in all; `colored`: every word in another color.
fn output(bytes: usize, colored: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes + 1024);
    let mut n = 0;
    while out.len() < bytes {
        for w in 0..12 {
            if colored {
                out.extend_from_slice(format!("\x1b[38;5;{}m", (n + w) % 200 + 20).as_bytes());
            }
            out.extend_from_slice(format!("w{n}-{w} ").as_bytes());
        }
        out.extend_from_slice(b"\x1b[0m\r\n");
        n += 1;
    }
    out
}

/// Writes it all as an app does, waiting when told to, while another thread draws 60 times a
/// second. Gives the time, the frames drawn and the longest one.
fn flood(data: &[u8]) -> (Duration, usize, Duration) {
    let (taken, waits) = channel();
    let taken = Mutex::new(taken);
    let t = Arc::new(Terminal::new(
        kit_terminal_engine::engine(SIZE),
        Arc::new(move |_, n| {
            if let News::Taken(ticket) = n {
                _ = taken.lock().unwrap().send(ticket);
            }
        }),
    ));
    t.go_live();
    let is_done = Arc::new(AtomicBool::new(false));
    let drawing = {
        let (t, is_done) = (t.clone(), is_done.clone());
        std::thread::spawn(move || {
            let mut screen = Screen::default();
            let (mut frames, mut longest) = (0, Duration::ZERO);
            while !is_done.load(Ordering::Acquire) {
                let began = Instant::now();
                screen.draw(&t, 0, |r, _| r.line());
                longest = longest.max(began.elapsed());
                frames += 1;
                std::thread::sleep(Duration::from_millis(16));
            }
            (frames, longest)
        })
    };
    let began = Instant::now();
    for piece in data.chunks(64 << 10) {
        if let Some(ticket) = t.write(piece.to_vec()) {
            while waits.recv().expect("the terminal") != ticket {}
        }
    }
    t.write(b"END".to_vec());
    while !t.screen_text().ends_with("END") {
        std::thread::sleep(Duration::from_millis(1));
    }
    let took = began.elapsed();
    is_done.store(true, Ordering::Release);
    let (frames, longest) = drawing.join().unwrap();
    (took, frames, longest)
}

fn main() {
    for colored in [false, true] {
        let data = output(50 * MB, colored);
        let (took, frames, longest) = flood(&data);
        let what = if colored { "colored" } else { "plain" };
        println!("FIGURE 50 MB {what}: {took:?}, {:.0} MB/s, {frames} frames drawn meanwhile, the longest {longest:?}", data.len() as f64 / MB as f64 / took.as_secs_f64());
    }
    for (colored, lines) in [(false, 10_000), (true, 10_000), (true, 100_000)] {
        let data = output(if colored { 260 * lines * 3 / 2 } else { 90 * lines * 3 / 2 }, colored);
        let before = resident();
        let mut e = kit_terminal_engine::engine(SIZE);
        e.set_history_limit(lines);
        e.feed(&data, kit_core::terminal::engine::Source::Live);
        println!("FIGURE memory, history limit {lines}, {}: {} lines kept, {} MiB", if colored { "colored" } else { "plain" }, e.history_length(), resident().saturating_sub(before));
    }
}
