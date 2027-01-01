//! A storm of resizes on a real shell in the real holder (T2916). Three engines read it: `live`
//! as the app's control does (resized when the window is, and again as each size is echoed),
//! `told` (resized only where the holder says), and `replay` (a second attach). It fails where
//! the replay is not what was shown live, wrap marks included. How to run it: run.sh.
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::time::{Duration, Instant};

use kit_core::terminal::engine::{Engine, Size, Source};

const INPUT: u8 = 0;
const OUTPUT: u8 = 1;
const SIZE: u8 = 2;
const IN_FORCE: u8 = 5;
const REPLAYED: u8 = 6;
const ATTACH_SIZED: u8 = 10;

fn put(s: &mut UnixStream, kind: u8, payload: &[u8]) {
    let mut out = vec![kind];
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
    s.write_all(&out).unwrap();
}

fn grid(size: Size) -> [u8; 4] {
    let [a, b] = size.rows.to_le_bytes();
    let [c, d] = size.columns.to_le_bytes();
    [a, b, c, d]
}

struct Window {
    stream: UnixStream,
    held: Vec<u8>,
}

impl Window {
    fn new(path: &str, size: Size) -> Window {
        let mut stream = loop {
            match UnixStream::connect(path) {
                Ok(s) => break s,
                Err(_) => std::thread::sleep(Duration::from_millis(10)),
            }
        };
        put(&mut stream, ATTACH_SIZED, &grid(size));
        stream.set_read_timeout(Some(Duration::from_millis(1))).unwrap();
        Window { stream, held: Vec::new() }
    }

    fn frames(&mut self) -> Vec<(u8, Vec<u8>)> {
        let mut bytes = [0; 65536];
        while let Ok(n) = self.stream.read(&mut bytes) {
            if n == 0 {
                break;
            }
            self.held.extend_from_slice(&bytes[..n]);
        }
        let mut frames = Vec::new();
        while self.held.len() >= 5 {
            let length = u32::from_le_bytes(self.held[1..5].try_into().unwrap()) as usize;
            if self.held.len() < 5 + length {
                break;
            }
            frames.push((self.held[0], self.held[5..5 + length].to_vec()));
            self.held.drain(..5 + length);
        }
        frames
    }
}

fn read_size(p: &[u8]) -> Size {
    Size { rows: u16::from_le_bytes([p[0], p[1]]), columns: u16::from_le_bytes([p[2], p[3]]) }
}

struct Live {
    window: Window,
    live: Box<dyn Engine>,
    told: Box<dyn Engine>,
    sizes: usize,
    log: Vec<u8>,
}

impl Live {
    fn pump(&mut self, for_ms: u64) {
        let until = Instant::now() + Duration::from_millis(for_ms);
        loop {
            for (kind, payload) in self.window.frames() {
                match kind {
                    IN_FORCE => {
                        let size = read_size(&payload);
                        self.sizes += 1;
                        self.live.resize(size);
                        self.told.resize(size);
                        self.log.extend_from_slice(format!("\n<{}x{}>", size.columns, size.rows).as_bytes());
                    }
                    OUTPUT => {
                        self.live.feed(&payload, Source::Live);
                        self.told.feed(&payload, Source::Live);
                        self.log.extend_from_slice(&payload);
                    }
                    _ => {}
                }
            }
            if Instant::now() >= until {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// The window's size changed: the view has it at once, the program after.
    fn holds(&mut self, size: Size) {
        if size != self.live.size() {
            self.live.resize(size);
            put(&mut self.window.stream, SIZE, &grid(size));
        }
    }

    fn line(&mut self, text: &str) {
        put(&mut self.window.stream, INPUT, format!("{text}\r").as_bytes());
        self.pump(300);
    }
}

fn lines(engine: &dyn Engine) -> Vec<String> {
    let all = engine.history_length() + usize::from(engine.size().rows);
    let mut out: Vec<String> = (0..all)
        .map(|i| {
            let (text, wraps) = engine.line(i);
            format!("{}{}", text.trim_end(), if wraps { "\u{21b5}" } else { "" })
        })
        .collect();
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    out
}

fn differ(name: &str, a: &[String], b: &[String], verbose: bool) -> usize {
    let n = a.len().max(b.len());
    let at: Vec<usize> = (0..n).filter(|&i| a.get(i) != b.get(i)).collect();
    println!("{name}: {} lines against {}, {} differ", a.len(), b.len(), at.len());
    if verbose {
        for &i in at.iter().take(12) {
            println!("  {i}: {:?}\n  {i}: {:?}", a.get(i), b.get(i));
        }
    }
    at.len()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str, default: &str| {
        args.iter().position(|a| a == name).map_or(default.to_owned(), |i| args[i + 1].clone())
    };
    let drags: usize = arg("--drags", "28").parse().unwrap();
    let step: u64 = arg("--step", "30").parse().unwrap();
    let verbose = args.iter().any(|a| a == "-v");
    let dir = std::env::temp_dir().join(format!("t2916-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let socket = dir.join("s").display().to_string();
    let mut holder = Command::new(std::env::current_exe().unwrap().with_file_name("rouge-session"));
    holder.args(["--socket", &socket, "--rows", "24", "--columns", "80", "--", "bash", "--norc", "--noprofile"]);
    holder.env_clear().env("PATH", "/usr/bin:/bin").env("HOME", &dir).env("TERM", arg("--term", "xterm-256color")).env("LANG", "C.UTF-8");
    holder.env("PS1", arg("--ps1", "-bash-5.3# ")).env("HISTFILE", "/dev/null");
    // As an image with no terminfo, like the installed trial's.
    holder.env("TERMINFO", "/nonexistent").env("TERMINFO_DIRS", "/nonexistent");
    let mut holder = holder.spawn().unwrap();
    // The drive's window sizes, in cells of about 7.5 by 15 points.
    let cells = |w: usize, h: usize| Size { columns: ((w - 18) * 2 / 15) as u16, rows: ((h - 58) / 15) as u16 };
    let mut px = (560.0f64, 420.0f64);
    let first = cells(560, 420);
    let mut s = Live {
        window: Window::new(&socket, first),
        live: kit_terminal_engine::engine(first),
        told: kit_terminal_engine::engine(first),
        sizes: 0,
        log: Vec::new(),
    };
    s.pump(500);
    s.line("set +m");
    s.line("for ((i=1;i<=40;i++)); do printf 'row-%03d\\n' $i; done");
    let widths = [520, 760, 600, 820, 480, 700, 640, 560];
    let heights = [380, 470, 420, 500, 360, 450, 400];
    for i in 0..drags {
        let (w, h) = if i == drags - 1 { (560, 420) } else { (widths[i % 8] + i % 5 * 7, heights[i % 7]) };
        let from = px;
        for k in 1..=4 {
            let at = |a: f64, b: usize| a + (b as f64 - a) * k as f64 / 4.0;
            px = (at(from.0, w), at(from.1, h));
            s.holds(cells(px.0 as usize, px.1 as usize));
            s.pump(step);
        }
        s.pump(600);
        if i % 4 == 3 {
            s.line(&format!("echo at-{}", i + 1));
        }
    }
    s.line("echo before-close");
    s.pump(500);
    let size = s.live.size();
    let Live { window, live, told, sizes, log } = s;
    drop(window);
    std::thread::sleep(Duration::from_millis(200));

    let mut window = Window::new(&socket, size);
    let mut replay = kit_terminal_engine::engine(size);
    let (mut marks, mut is_done) = (0, false);
    let started = Instant::now();
    while !is_done && started.elapsed() < Duration::from_secs(5) {
        for (kind, payload) in window.frames() {
            match kind {
                IN_FORCE => {
                    marks += 1;
                    replay.resize(read_size(&payload));
                }
                OUTPUT => {
                    replay.feed(&payload, Source::Replay);
                }
                REPLAYED => {
                    replay.resize(size);
                    is_done = true;
                }
                _ => {}
            }
        }
    }
    assert!(is_done, "no replay");
    holder.kill().ok();
    holder.wait().ok();
    if let Ok(path) = std::env::var("STORM_LOG") {
        std::fs::write(path, &log).unwrap();
    }
    let (live, told, replay) = (lines(live.as_ref()), lines(told.as_ref()), lines(replay.as_ref()));
    println!("TERM {}, drags {drags}: {sizes} sizes told live, {marks} in the replay", arg("--term", "xterm-256color"));
    let stray = |l: &[String]| l.iter().filter(|l| l.starts_with(' ')).count();
    println!("indented lines: live {}, told {}, replay {}", stray(&live), stray(&told), stray(&replay));
    let joined = |l: &[String]| {
        l.windows(2).filter(|w| w[0].ends_with('\u{21b5}') && (w[1].trim_start().starts_with("-bash") || w[1].trim_start().starts_with("at-") || w[1].trim_start().starts_with("before"))).count()
    };
    println!("rows that a copy joins to another command or its output: live {}, replay {}", joined(&live), joined(&replay));
    let wrong = differ("live/replay", &live, &replay, verbose) + differ("told/replay", &told, &replay, verbose);
    differ("live/told", &live, &told, false);
    if args.iter().any(|a| a == "--print") {
        for (name, l) in [("live", &live), ("replay", &replay)] {
            println!("== {name}");
            for line in l.iter().skip(40) {
                println!("|{line}");
            }
        }
    }
    std::fs::remove_dir_all(dir).ok();
    if wrong > 0 {
        std::process::exit(1);
    }
}
