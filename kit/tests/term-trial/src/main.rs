mod check;
mod engine;

#[cfg(feature = "alacritty")]
mod e_alacritty;
#[cfg(feature = "ghostty")]
mod e_ghostty;
#[cfg(feature = "rio")]
mod e_rio;
#[cfg(feature = "wezterm")]
mod e_wezterm;
#[cfg(not(any(feature = "alacritty", feature = "ghostty", feature = "rio", feature = "wezterm")))]
mod e_null;

#[cfg(feature = "alacritty")]
type Used = e_alacritty::Alacritty;
#[cfg(feature = "ghostty")]
type Used = e_ghostty::Ghostty;
#[cfg(feature = "rio")]
type Used = e_rio::Rio;
#[cfg(feature = "wezterm")]
type Used = e_wezterm::Wezterm;
#[cfg(not(any(feature = "alacritty", feature = "ghostty", feature = "rio", feature = "wezterm")))]
type Used = e_null::Null;

use std::io::Write;
use std::time::Instant;

use engine::Engine;

const COLS: usize = 120;
const ROWS: usize = 40;

/// The same bytes for every engine: a fixed seed.
struct Rng(u64);
impl Rng {
    fn n(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

const WORDS: [&str; 12] = ["the", "build", "error:", "warning", "compiling", "src/main.rs", "ok", "0x7f3a", "-->", "finished", "a", "running"];
const UNI: [&str; 12] = ["\u{6f22}\u{5b57}", "\u{30c6}\u{30b9}\u{30c8}", "\u{d55c}\u{ae00}", "e\u{301}te\u{301}", "\u{1f600}", "\u{1f44d}\u{1f3fd}", "na\u{ef}ve", "\u{3b1}\u{3b2}\u{3b3}", "\u{2500}\u{2500}\u{2502}", "\u{43c}\u{438}\u{440}", "\u{2764}\u{fe0f}", "ok"];

fn line(r: &mut Rng, kind: &str, out: &mut Vec<u8>) {
    let mut width = 0;
    let target = 30 + r.n(85) as usize;
    while width < target {
        match kind {
            "plain" => {
                let w = WORDS[r.n(12) as usize];
                out.extend_from_slice(w.as_bytes());
                width += w.len() + 1;
            }
            "color" => {
                let w = WORDS[r.n(12) as usize];
                match r.n(4) {
                    0 => write!(out, "\x1b[38;2;{};{};{}m", r.n(256), r.n(256), r.n(256)).unwrap(),
                    1 => write!(out, "\x1b[38;5;{};48;5;{}m", r.n(256), r.n(256)).unwrap(),
                    2 => write!(out, "\x1b[1;3{}m", r.n(8)).unwrap(),
                    _ => out.extend_from_slice(b"\x1b[0;4m"),
                }
                out.extend_from_slice(w.as_bytes());
                out.extend_from_slice(b"\x1b[0m");
                width += w.len() + 1;
            }
            _ => {
                let w = UNI[r.n(12) as usize];
                out.extend_from_slice(w.as_bytes());
                width += w.chars().count() * 2 + 1;
            }
        }
        out.push(b' ');
    }
    out.extend_from_slice(b"\r\n");
}

fn corpus(kind: &str, bytes: usize) -> Vec<u8> {
    let mut r = Rng(0x2545F4914F6CDD1D);
    let mut out = Vec::with_capacity(bytes + 4096);
    while out.len() < bytes {
        let k = if kind == "mixed" { ["plain", "color", "color", "unicode"][r.n(4) as usize] } else { kind };
        line(&mut r, k, &mut out);
    }
    out
}

fn median(mut v: Vec<f64>) -> (f64, f64, f64) {
    v.sort_by(f64::total_cmp);
    (v[v.len() / 2], v[0], v[v.len() - 1])
}

fn throughput(mb: usize, runs: usize) {
    for kind in ["plain", "color", "unicode"] {
        let data = corpus(kind, mb << 20);
        for read in [false, true] {
            let mut rates = Vec::new();
            for _ in 0..runs {
                let mut e = Used::new(COLS, ROWS, 10_000);
                let t = Instant::now();
                let mut cells = 0;
                for chunk in data.chunks(65536) {
                    e.feed(chunk);
                    if read {
                        cells += e.frame();
                    }
                }
                std::hint::black_box((e.cursor(), cells));
                rates.push(data.len() as f64 / 1048576.0 / t.elapsed().as_secs_f64());
            }
            let (m, lo, hi) = median(rates);
            let how = if read { "parse+frame" } else { "parse" };
            println!("THROUGHPUT {} | {kind} | {how} | {m:.1} MiB/s (min {lo:.1}, max {hi:.1}, {runs} runs of {mb} MiB)", Used::NAME);
        }
    }
}

fn rss_kb() -> usize {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines().find_map(|l| l.strip_prefix("VmRSS:")).and_then(|v| v.trim().trim_end_matches(" kB").parse().ok()).unwrap_or(0)
}

/// Run alone in its process.
fn memory(lines: usize, kind: &str) {
    let mut r = Rng(0x9E3779B97F4A7C15);
    let mut buf = Vec::with_capacity(8192);
    let before = rss_kb();
    let mut e = Used::new(COLS, ROWS, lines);
    let mut fed = 0;
    // Until the history is full, or clearly never will be.
    while fed < lines + ROWS * 2 {
        buf.clear();
        line(&mut r, kind, &mut buf);
        e.feed(&buf);
        fed += 1;
    }
    let after = rss_kb();
    let kept = e.history();
    println!("MEMORY {} | {kind} | limit {lines} | kept {kept} | {:.1} MiB | {:.0} bytes a kept line", Used::NAME, (after - before) as f64 / 1024.0, (after - before) as f64 * 1024.0 / kept.max(1) as f64);
    if e.compress() {
        unsafe { libc::malloc_trim(0) };
        println!("MEMORY {} | {kind} | limit {lines} | packed while idle | {:.1} MiB", Used::NAME, rss_kb().saturating_sub(before) as f64 / 1024.0);
    }
}

fn history() {
    for mb in [5usize, 50] {
        let data = corpus("mixed", mb << 20);
        let mut whole = Vec::new();
        let mut worst = Vec::new();
        for _ in 0..5 {
            let mut e = Used::new(COLS, ROWS, 100_000);
            let t = Instant::now();
            e.feed(&data);
            e.frame();
            whole.push(t.elapsed().as_secs_f64() * 1000.0);
            let mut e = Used::new(COLS, ROWS, 100_000);
            let mut w: f64 = 0.0;
            for chunk in data.chunks(65536) {
                let t = Instant::now();
                e.feed(chunk);
                w = w.max(t.elapsed().as_secs_f64() * 1000.0);
            }
            worst.push(w);
        }
        let (a, b, c) = median(whole);
        let (d, f, g) = median(worst);
        println!("HISTORY {} | {mb} MiB in one call | {a:.0} ms (min {b:.0}, max {c:.0}) | slowest 64 KiB piece {d:.1} ms (min {f:.1}, max {g:.1})", Used::NAME);
    }
}

fn reflow() {
    let mut narrow = Vec::new();
    let mut wide = Vec::new();
    let mut kept = 0;
    for _ in 0..5 {
        let mut r = Rng(7);
        let mut buf = Vec::new();
        let mut e = Used::new(COLS, ROWS, 100_000);
        for _ in 0..100_100 {
            buf.clear();
            line(&mut r, "plain", &mut buf);
            e.feed(&buf);
        }
        kept = e.history();
        let t = Instant::now();
        e.resize(80, ROWS);
        e.frame();
        narrow.push(t.elapsed().as_secs_f64() * 1000.0);
        let t = Instant::now();
        e.resize(COLS, ROWS);
        e.frame();
        wide.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let (a, b, c) = median(narrow);
    let (d, f, g) = median(wide);
    println!("REFLOW {} | {kept} rows | 120 to 80: {a:.1} ms (min {b:.1}, max {c:.1}) | back: {d:.1} ms (min {f:.1}, max {g:.1})", Used::NAME);
}

/// As the first program of a small virtual machine: everything, then off.
fn init() {
    unsafe {
        libc::mkdir(c"/proc".as_ptr(), 0o755);
        libc::mount(c"proc".as_ptr(), c"/proc".as_ptr(), c"proc".as_ptr(), 0, std::ptr::null());
        println!("\nPAGESIZE {}", libc::sysconf(libc::_SC_PAGESIZE));
    }
    check::run::<Used>();
    for lines in [10_000, 100_000] {
        memory(lines, "color");
    }
    reflow_small();
    println!("VM-DONE {}", Used::NAME);
    std::io::stdout().flush().unwrap();
    unsafe {
        libc::sync();
        libc::reboot(libc::RB_POWER_OFF);
    }
}

fn reflow_small() {
    let data = corpus("mixed", 4 << 20);
    let mut e = Used::new(COLS, ROWS, 10_000);
    for c in data.chunks(65536) {
        e.feed(c);
        e.frame();
    }
    for cols in [80, 200, 7, 120] {
        e.resize(cols, ROWS);
        e.frame();
    }
    println!("STRESS {} | 4 MiB and four resizes done, {} rows of history", Used::NAME, e.history());
}

fn main() {
    if std::process::id() == 1 {
        init();
        return;
    }
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        Some("check") => check::run::<Used>(),
        Some("tiny") => check::tiny::<Used>(),
        Some("throughput") => throughput(a[1].parse().unwrap(), a[2].parse().unwrap()),
        Some("memory") => memory(a[1].parse().unwrap(), &a[2]),
        Some("history") => history(),
        Some("reflow") => reflow(),
        Some("name") => println!("{}", Used::NAME),
        _ => eprintln!("check | throughput MIB RUNS | memory LINES KIND | history | reflow"),
    }
}
