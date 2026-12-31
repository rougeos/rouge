//! The holder of one session, run as it is run, with a shell at a real terminal.

#[path = "../src/frame.rs"]
#[allow(dead_code)]
mod frame;

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Held {
    holder: Child,
    socket: PathBuf,
}

impl Held {
    fn new(name: &str, script: &str) -> Held {
        Held::start(name, script, false)
    }

    /// `leader`: as a session of its own, which `podman exec --detach` makes it.
    fn start(name: &str, script: &str, leader: bool) -> Held {
        Held::with(name, script, leader, &[])
    }

    fn with(name: &str, script: &str, leader: bool, env: &[(&str, &Path)]) -> Held {
        let socket = std::env::temp_dir().join(format!("rs-{}-{name}.sock", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let mut command = Command::new(env!("CARGO_BIN_EXE_rouge-session"));
        if leader {
            // SAFETY: a call that may be made between fork and exec.
            unsafe {
                command.pre_exec(|| {
                    unsafe extern "C" {
                        fn setsid() -> i32;
                    }
                    if setsid() < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    Ok(())
                })
            };
        }
        let holder = command
            .arg("--socket")
            .arg(&socket)
            .args(["--rows", "24", "--columns", "80", "--name", "work", "--", "/bin/sh", "-c", script])
            .envs(env.iter().copied())
            .stdin(Stdio::null())
            .spawn()
            .expect("the holder");
        Held { holder, socket }
    }

    fn connect(&self) -> Window {
        let began = Instant::now();
        loop {
            if let Ok(stream) = UnixStream::connect(&self.socket) {
                stream.set_read_timeout(Some(Duration::from_millis(50))).unwrap();
                return Window { stream, reader: Default::default(), heard: Vec::new() };
            }
            assert!(began.elapsed() < Duration::from_secs(5), "no socket");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn attach(&self, rows: u16, columns: u16) -> Window {
        let mut window = self.connect();
        window.send(frame::ATTACH, &frame::size(rows, columns));
        window
    }

    fn ends(&mut self) -> bool {
        let began = Instant::now();
        while began.elapsed() < Duration::from_secs(15) {
            if self.holder.try_wait().unwrap().is_some() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    }

    /// The windows the holder says it has: a question of its own each time.
    fn windows(&self) -> u64 {
        let mut info = self.connect();
        info.send(frame::INFO, &[]);
        assert!(info.until(|w| w.heard.iter().any(|f| f.0 == frame::INFO)), "no answer");
        let said = String::from_utf8_lossy(&info.heard[0].1).into_owned();
        said.split("\"windows\":").nth(1).unwrap().split([',', '}']).next().unwrap().parse().unwrap()
    }

    /// The program's own process.
    fn program(&self) -> String {
        let holder = self.holder.id();
        std::fs::read_to_string(format!("/proc/{holder}/task/{holder}/children")).unwrap().trim().to_owned()
    }

    fn resident(&self) -> usize {
        let status = std::fs::read_to_string(format!("/proc/{}/status", self.holder.id())).unwrap();
        let line = status.lines().find(|l| l.starts_with("VmRSS:")).unwrap();
        line.split_whitespace().nth(1).unwrap().parse::<usize>().unwrap() * 1024
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.holder.kill();
        let _ = self.holder.wait();
        let _ = std::fs::remove_file(&self.socket);
    }
}

/// A file of one test's program.
fn marker(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("rs-{}-{name}.mark", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
}

/// The shell's own `kill`: a build sandbox has no program of that name.
fn kill(signal: &str, pid: &str) {
    let done = Command::new("/bin/sh").args(["-c", &format!("kill {signal} {pid}")]).status().unwrap();
    assert!(done.success());
}

struct Window {
    stream: UnixStream,
    reader: frame::Reader,
    heard: Vec<(u8, Vec<u8>)>,
}

impl Window {
    fn send(&mut self, kind: u8, payload: &[u8]) {
        let mut bytes = Vec::new();
        frame::put(&mut bytes, kind, payload);
        self.stream.write_all(&bytes).unwrap();
    }

    fn output(&self) -> String {
        let bytes: Vec<u8> = self.heard.iter().filter(|f| f.0 == frame::OUTPUT).flat_map(|f| f.1.clone()).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Reads until `done`, or the stream ends, or 10 s are over.
    fn until(&mut self, done: impl Fn(&Window) -> bool) -> bool {
        let began = Instant::now();
        let mut bytes = [0; 65536];
        while !done(self) {
            if began.elapsed() > Duration::from_secs(10) {
                return false;
            }
            match self.stream.read(&mut bytes) {
                Ok(0) => return done(self),
                Ok(n) => {
                    self.reader.push(&bytes[..n]);
                    while let Some(frame) = self.reader.next().unwrap() {
                        self.heard.push(frame);
                    }
                }
                Err(_) => {}
            }
        }
        true
    }

    fn sees(&mut self, text: &str) -> bool {
        self.until(|w| w.output().contains(text))
    }

    /// Reads and throws away until the holder closes, for 15 s at most.
    fn closed(&mut self) -> bool {
        let began = Instant::now();
        let mut bytes = [0; 65536];
        while began.elapsed() < Duration::from_secs(15) {
            match self.stream.read(&mut bytes) {
                Ok(0) => return true,
                Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => return true,
                _ => {}
            }
        }
        false
    }
}

/// Waits for what a test's program makes.
fn made(mark: &Path) {
    let began = Instant::now();
    while !mark.exists() {
        assert!(began.elapsed() < Duration::from_secs(30), "no {}", mark.display());
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Whether a process still runs: one that waits to be reaped does not.
fn runs(pid: &str) -> bool {
    std::fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|words| !words.is_empty())
}

#[test]
fn a_second_window_gets_the_same_bytes_that_the_first_was_shown() {
    let held = Held::new("again", "printf '\\033[1;31mred\\033[0m 漢字\\n'; seq 1 3000; echo typed?; read a; echo got $a; sleep 60");
    let mut first = held.attach(24, 80);
    assert!(first.sees("typed?"));
    first.send(frame::INPUT, b"hello\r");
    assert!(first.sees("got hello\r\n"));
    let shown = first.output();
    first.send(frame::DETACH, &[]);
    assert!(first.until(|_| false) || true);
    let mut second = held.attach(24, 80);
    assert!(second.until(|w| w.heard.iter().any(|f| f.0 == frame::REPLAYED)));
    assert_eq!(second.output(), shown);
    assert_eq!(second.heard[0], (frame::IN_FORCE, frame::size(24, 80).to_vec()));
}

#[test]
fn the_program_has_the_size_of_the_window_that_is_typed_in() {
    let held = Held::new("size", "trap 'stty size' WINCH; echo ready; while :; do sleep 0.1; done");
    let mut one = held.attach(24, 80);
    let mut two = held.attach(40, 120);
    assert!(one.sees("ready") && two.sees("ready"));
    two.send(frame::INPUT, b" ");
    assert!(two.sees("40 120"), "{}", two.output());
    assert!(one.until(|w| w.heard.contains(&(frame::IN_FORCE, frame::size(40, 120).to_vec()))));
}

#[test]
fn output_without_end_and_without_a_window_takes_bounded_memory_and_goes_on() {
    let held = Held::new("flood", "while :; do seq 1 100000; echo round; echo x >>\"$0.count\"; done");
    std::thread::sleep(Duration::from_secs(3));
    let early = held.resident();
    std::thread::sleep(Duration::from_secs(3));
    let late = held.resident();
    assert!(late < 40 << 20 && late < early + (8 << 20), "{early} {late}");
    // A window that comes now gets the latest, and what keeps coming.
    let mut window = held.attach(24, 80);
    assert!(window.until(|w| w.heard.iter().any(|f| f.0 == frame::REPLAYED)));
    let replayed = window.heard.len();
    assert!(window.until(|w| w.heard.len() > replayed + 50), "the program was stopped");
}

#[test]
fn a_window_that_stops_reading_stops_nothing() {
    let held = Held::new("deaf", "while :; do seq 1 100000; done");
    let _deaf = held.attach(24, 80);
    let mut hears = held.attach(24, 80);
    let mut bytes = [0; 65536];
    let mut read = |most: usize| {
        let began = Instant::now();
        let mut total = 0;
        while total < most && began.elapsed() < Duration::from_millis(500) {
            total += hears.stream.read(&mut bytes).unwrap_or(0);
        }
        total
    };
    // Until the deaf one is dropped. The limit is only there to end a test that
    // would hang: a busy machine takes what it takes.
    let began = Instant::now();
    while {
        read(1 << 20);
        held.windows() != 1
    } {
        assert!(began.elapsed() < Duration::from_secs(120), "the deaf window is kept");
    }
    // And the one that hears is given what comes after.
    let mut after = 0;
    while after < 16 << 20 {
        after += read(1 << 20);
        assert!(began.elapsed() < Duration::from_secs(240), "the program was stopped: {after}");
    }
    assert!(held.resident() < 60 << 20, "{}", held.resident());
    let mut info = held.connect();
    info.send(frame::INFO, &[]);
    assert!(info.until(|w| w.heard.iter().any(|f| f.0 == frame::INFO)));
    let said = String::from_utf8_lossy(&info.heard[0].1).into_owned();
    assert!(said.contains("\"name\":\"work\""), "{said}");
}

#[test]
fn a_program_that_ends_says_so_and_the_holder_goes() {
    let mut held = Held::new("exit", "read a; exit 3");
    let mut window = held.attach(24, 80);
    window.send(frame::INPUT, b"\r");
    assert!(window.until(|w| w.heard.iter().any(|f| f.0 == frame::ENDED)));
    assert_eq!(window.heard.last().unwrap(), &(frame::ENDED, (3u32 << 8).to_le_bytes().to_vec()));
    assert!(held.ends());
    assert!(!held.socket.exists());
}

#[test]
fn a_session_that_is_ended_ends_with_what_it_started_even_what_takes_no_hangup() {
    let mut held = Held::new("end", "trap '' HUP TERM; sleep 300 & echo child $!; wait");
    let mut window = held.attach(24, 80);
    assert!(window.sees("\r\n"));
    let child: u32 = window.output().split_whitespace().nth(1).unwrap().parse().unwrap();
    held.connect().send(frame::END, &[]);
    assert!(window.until(|w| w.heard.iter().any(|f| f.0 == frame::ENDED)));
    assert!(held.ends());
    assert!(!PathBuf::from(format!("/proc/{child}/cwd")).exists(), "the child runs on");
}

#[test]
fn a_hangup_and_a_term_leave_the_holder_to_its_program() {
    // What a sign-out and a stop of the environment send to every process.
    let mut held = Held::new("term", "trap 'echo saved; exit 0' TERM; echo ready; while :; do sleep 0.1; done");
    let mut window = held.attach(24, 80);
    assert!(window.sees("ready"));
    let holder = held.holder.id().to_string();
    for signal in ["-HUP", "-TERM"] {
        kill(signal, &holder);
    }
    std::thread::sleep(Duration::from_millis(300));
    assert!(held.holder.try_wait().unwrap().is_none());
    kill("-TERM", &held.program());
    assert!(window.sees("saved"));
    assert!(held.ends());
}

#[test]
fn a_window_that_reads_slower_than_the_program_writes_misses_nothing() {
    let held = Held::new("slow", "seq 1 3000000; sleep 30");
    let mut window = held.attach(24, 80);
    let mut bytes = [0; 65536];
    let began = Instant::now();
    let mut tail = String::new();
    while !tail.contains("\n3000000\r") && began.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(30));
        match window.stream.read(&mut bytes) {
            Ok(0) => panic!("dropped"),
            Ok(n) => window.reader.push(&bytes[..n]),
            Err(_) => continue,
        }
        while let Some((kind, payload)) = window.reader.next().unwrap() {
            if kind == frame::OUTPUT {
                tail.push_str(&String::from_utf8_lossy(&payload));
                tail.drain(..tail.len().saturating_sub(100));
            }
        }
    }
    assert!(tail.contains("\n3000000\r"), "{tail}");
}

#[test]
fn a_holder_that_leads_a_session_of_its_own_starts_its_program_all_the_same() {
    let held = Held::start("leader", "echo ran; sleep 30", true);
    assert!(held.attach(24, 80).sees("ran"));
}

#[test]
fn a_window_that_only_trickles_holds_nobody_back_for_long() {
    let full = marker("trickle");
    let held = Held::new("trickle", &format!("seq 1 800000; : >{}; while :; do seq 1 1000; done", full.display()));
    let began = Instant::now();
    while !full.exists() {
        assert!(began.elapsed() < Duration::from_secs(60), "no history");
        std::thread::sleep(Duration::from_millis(50));
    }
    // Takes some, again and again, and far less than waits for it: by this
    // rate it is behind for over a minute.
    let mut trickle = held.attach(24, 80);
    let taking = std::thread::spawn(move || {
        let mut bytes = [0; 32768];
        loop {
            std::thread::sleep(Duration::from_millis(500));
            if matches!(trickle.stream.read(&mut bytes), Ok(0)) {
                break;
            }
        }
    });
    std::thread::sleep(Duration::from_secs(1));
    let began = Instant::now();
    while held.windows() != 0 {
        assert!(began.elapsed() < Duration::from_secs(40), "it is kept");
        std::thread::sleep(Duration::from_millis(500));
    }
    drop(held);
    let _ = taking.join();
    let _ = std::fs::remove_file(full);
}

#[test]
fn input_that_nobody_reads_is_not_gathered_from_windows_that_come_and_go() {
    let held = Held::new("input", "stty raw -echo; echo ready; exec sleep 600");
    assert!(held.attach(24, 80).sees("ready"));
    let early = held.resident();
    for _ in 0..200 {
        let mut window = held.attach(24, 80);
        window.stream.set_write_timeout(Some(Duration::from_millis(100))).unwrap();
        let mut bytes = Vec::new();
        frame::put(&mut bytes, frame::INPUT, &[b'x'; 60_000]);
        for _ in 0..2 {
            let _ = window.stream.write_all(&bytes);
        }
    }
    // Time for all of them to be looked at.
    std::thread::sleep(Duration::from_secs(2));
    let late = held.resident();
    assert!(late < early + (12 << 20), "{early} {late}");
}

#[test]
fn a_session_is_asked_and_ended_whatever_its_input_and_however_many_say_nothing() {
    let mut held = Held::new("heard", "stty raw -echo; echo ready; exec sleep 600");
    let mut window = held.attach(24, 80);
    assert!(window.sees("ready"));
    window.stream.set_write_timeout(Some(Duration::from_millis(500))).unwrap();
    let mut bytes = Vec::new();
    frame::put(&mut bytes, frame::INPUT, &[b'x'; 60_000]);
    for _ in 0..40 {
        if window.stream.write_all(&bytes).is_err() {
            break;
        }
    }
    let _silent: Vec<Window> = (0..24).map(|_| held.connect()).collect();
    assert_eq!(held.windows(), 1);
    held.connect().send(frame::END, &[]);
    assert!(held.ends(), "it is not ended");
}

#[test]
fn a_program_that_saves_at_a_hangup_has_its_time_though_the_shell_goes_first() {
    let saved = marker("saved-end");
    // In a group of its own, as a job of a shell is.
    let script = format!(
        "set -m; (trap 'sleep 1; echo saved >{}; exit 0' HUP; echo armed; while :; do sleep 0.1; done) & wait",
        saved.display()
    );
    let mut held = Held::new("job", &script);
    let mut window = held.attach(24, 80);
    assert!(window.sees("armed"));
    held.connect().send(frame::END, &[]);
    assert!(held.ends());
    assert_eq!(std::fs::read_to_string(&saved).unwrap_or_default(), "saved\n");
    let _ = std::fs::remove_file(saved);
}

#[test]
fn a_shell_ended_by_a_signal_leaves_its_programs_the_terminal_while_they_save() {
    let saved = marker("saved-signal");
    let script = format!(
        "(trap 'sleep 1; echo still here && echo saved >{}; exit 0' HUP; echo armed; while :; do sleep 0.1; done) & wait",
        saved.display()
    );
    let mut held = Held::new("signal", &script);
    let mut window = held.attach(24, 80);
    assert!(window.sees("armed"));
    kill("-HUP", &held.program());
    assert!(window.until(|w| w.heard.iter().any(|f| f.0 == frame::ENDED)));
    assert!(window.output().contains("still here"), "{}", window.output());
    assert!(held.ends());
    assert_eq!(std::fs::read_to_string(&saved).unwrap_or_default(), "saved\n");
    let _ = std::fs::remove_file(saved);
}

#[test]
fn a_window_that_is_slow_when_the_program_ends_still_hears_it() {
    let written = marker("last");
    // More than a socket takes by itself, and so far below 1 MiB that the head
    // of each frame, one for each read, cannot take it past that.
    let mut held = Held::new("last", &format!("read a; seq -f %0100g 1 4000; : >{}; exit 3", written.display()));
    let mut window = held.attach(24, 80);
    window.send(frame::INPUT, b"\r");
    let began = Instant::now();
    // Not read meanwhile: with more than 1 MiB waiting, frames' heads counted,
    // the program would be held back and the window dropped.
    while !written.exists() {
        assert!(began.elapsed() < Duration::from_secs(30), "not written");
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_secs(4));
    assert!(window.until(|w| w.heard.iter().any(|f| f.0 == frame::ENDED)), "{}", window.output().len());
    assert_eq!(window.heard.last().unwrap(), &(frame::ENDED, (3u32 << 8).to_le_bytes().to_vec()));
    assert!(window.output().contains("004000\r\n"));
    assert!(held.ends());
    let _ = std::fs::remove_file(written);
}

#[test]
fn an_input_with_nothing_in_it_types_nothing() {
    let held = Held::new("empty", "echo ready; sleep 60");
    let mut one = held.attach(24, 80);
    let mut two = held.attach(40, 120);
    assert!(one.sees("ready") && two.sees("ready"));
    two.send(frame::INPUT, b"");
    let began = Instant::now();
    let other = (frame::IN_FORCE, frame::size(40, 120).to_vec());
    one.until(|w| w.heard.contains(&other) || began.elapsed() > Duration::from_secs(1));
    assert!(!one.heard.contains(&other), "it sets the size");
}

#[test]
fn a_window_is_not_answered_as_one_that_asks() {
    let held = Held::new("asks", "echo ready; sleep 60");
    let mut window = held.attach(24, 80);
    assert!(window.sees("ready"));
    window.send(frame::INFO, &[]);
    window.until(|w| w.heard.iter().any(|f| f.0 == frame::INFO));
    assert!(!window.heard.iter().any(|f| f.0 == frame::INFO), "an answer among the output");
}

#[test]
fn a_holder_that_cannot_make_its_socket_starts_no_program() {
    let ran = marker("ran");
    let socket = std::env::temp_dir().join(format!("rs-{}-taken.sock", std::process::id()));
    let _ = std::fs::remove_dir_all(&socket);
    std::fs::create_dir_all(socket.join("in-the-way")).unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_rouge-session"))
        .arg("--socket")
        .arg(&socket)
        .args(["--", "/bin/sh", "-c", &format!("trap '' HUP; : >{}", ran.display())])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(!done.success());
    std::thread::sleep(Duration::from_secs(1));
    assert!(!ran.exists(), "the program ran");
    assert!(!socket.with_extension("new").exists(), "a socket is left");
    let _ = std::fs::remove_dir_all(socket);
}

/// `accept` that takes 3 s while the file named by `SLOW` is there: a round of
/// the holder that lasts longer than what is left until a deadline.
const SLOW: &str = "#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdlib.h>
#include <sys/socket.h>
#include <unistd.h>
int accept4(int s, struct sockaddr *a, socklen_t *l, int f) {
    int (*real)(int, struct sockaddr *, socklen_t *, int) = dlsym(RTLD_NEXT, \"accept4\");
    if (getenv(\"SLOW\") && access(getenv(\"SLOW\"), F_OK) == 0) sleep(3);
    return real(s, a, l, f);
}
";

#[test]
fn a_program_that_takes_no_hangup_is_killed_though_the_time_runs_out_in_a_busy_round() {
    let (source, library, slow, hung_up) = (marker("slow.c"), marker("slow.so"), marker("slow"), marker("hup"));
    std::fs::write(&source, SLOW).unwrap();
    let built = Command::new("cc").args(["-shared", "-fPIC", "-o"]).arg(&library).args(["-x", "c"]).arg(&source).arg("-ldl").status();
    assert!(built.unwrap().success());
    let script = format!("trap '' TERM; trap ': >{}' HUP; echo ready; while :; do sleep 300 & wait $!; done", hung_up.display());
    let mut held = Held::with("late", &script, false, &[("LD_PRELOAD", &library), ("SLOW", &slow)]);
    let mut window = held.attach(24, 80);
    assert!(window.sees("ready"));
    held.connect().send(frame::END, &[]);
    made(&hung_up);
    std::thread::sleep(Duration::from_millis(300));
    std::fs::write(&slow, "").unwrap();
    let _busy = held.connect();
    assert!(held.ends(), "it was never killed");
    for file in [source, library, slow, hung_up] {
        let _ = std::fs::remove_file(file);
    }
}

#[test]
fn a_program_that_saves_at_a_term_is_not_held_by_a_window_that_reads_nothing() {
    let saved = marker("saved-held");
    let script = format!(
        "trap 'kill $!; seq 1 40000; : >{}; exec sleep 60' TERM; seq 1 100000000 & wait",
        saved.display()
    );
    let held = Held::new("held", &script);
    let attached = Instant::now();
    let _deaf = held.attach(24, 80);
    // Time for it to be behind.
    std::thread::sleep(Duration::from_secs(2));
    // What a sign-out sends to every process.
    for pid in [held.holder.id().to_string(), held.program()] {
        kill("-TERM", &pid);
    }
    made(&saved);
    // Saved while the window was still there, not only once it was dropped. So
    // slow a machine that the window's 10 s are over anyway cannot tell.
    let windows = held.windows();
    assert!(windows == 1 || attached.elapsed() >= Duration::from_secs(10), "{windows}");
    let _ = std::fs::remove_file(saved);
}

#[test]
fn a_shell_that_exits_after_a_term_leaves_the_terminal_to_what_still_saves() {
    let (go, saved) = (marker("go"), marker("saved-exit"));
    let script = format!(
        "trap 'exit 0' TERM; (trap '' HUP TERM; echo armed; while [ ! -e {} ]; do sleep 0.05; done; \
         echo still here && : >{}) & wait",
        go.display(),
        saved.display()
    );
    let mut held = Held::new("after", &script);
    let mut window = held.attach(24, 80);
    assert!(window.sees("armed"));
    let shell = held.program();
    for pid in [held.holder.id().to_string(), shell.clone()] {
        kill("-TERM", &pid);
    }
    let began = Instant::now();
    while runs(&shell) && began.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(Duration::from_millis(300));
    std::fs::write(&go, "").unwrap();
    assert!(window.until(|w| w.heard.iter().any(|f| f.0 == frame::ENDED)));
    assert!(window.output().contains("still here"), "{}", window.output());
    assert!(held.ends());
    assert!(saved.exists());
    for file in [go, saved] {
        let _ = std::fs::remove_file(file);
    }
}

#[test]
fn input_from_what_is_no_window_closes_it_however_much_waits() {
    let held = Held::new("noinput", "stty raw -echo; echo ready; exec sleep 600");
    let mut window = held.attach(24, 80);
    assert!(window.sees("ready"));
    window.stream.set_write_timeout(Some(Duration::from_millis(500))).unwrap();
    let mut bytes = Vec::new();
    frame::put(&mut bytes, frame::INPUT, &[b'x'; 60_000]);
    for _ in 0..40 {
        if window.stream.write_all(&bytes).is_err() {
            break;
        }
    }
    let mut other = held.connect();
    other.send(frame::INPUT, b"x");
    assert!(other.closed(), "it is kept, and what it sends with it");
}

#[test]
fn a_window_that_reads_just_enough_to_be_under_the_limit_is_dropped_all_the_same() {
    let held = Held::new("sip", "read a; while :; do seq 1 100000; done");
    let mut sip = held.attach(24, 80);
    sip.send(frame::INPUT, b"\r");
    let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let over = done.clone();
    let taking = std::thread::spawn(move || {
        let mut bytes = vec![0; 128 << 10];
        while !over.load(std::sync::atomic::Ordering::Relaxed) {
            // 32 KiB a second: half a MiB takes it 16 s, more than it has.
            std::thread::sleep(Duration::from_secs(4));
            let mut taken = 0;
            while taken < bytes.len() {
                match sip.stream.read(&mut bytes[taken..]) {
                    Ok(n) if n > 0 => taken += n,
                    _ => break,
                }
            }
        }
    });
    std::thread::sleep(Duration::from_secs(1));
    let began = Instant::now();
    while held.windows() != 0 {
        assert!(began.elapsed() < Duration::from_secs(60), "it is kept");
        std::thread::sleep(Duration::from_millis(500));
    }
    done.store(true, std::sync::atomic::Ordering::Relaxed);
    drop(held);
    let _ = taking.join();
}

#[test]
fn one_that_asked_for_the_end_hears_of_it_only_at_the_end() {
    let mut held = Held::new("asked", "trap '' HUP TERM; echo ready; exec sleep 300");
    let mut window = held.attach(24, 80);
    assert!(window.sees("ready"));
    let program = held.program();
    let mut first = held.connect();
    first.send(frame::END, &[]);
    std::thread::sleep(Duration::from_millis(100));
    let _more: Vec<Window> = (0..12)
        .map(|_| {
            let mut asker = held.connect();
            asker.send(frame::END, &[]);
            asker
        })
        .collect();
    assert!(first.closed());
    assert!(!runs(&program), "told of an end while the program runs");
    assert!(held.ends());
}

#[test]
fn one_that_is_owed_an_answer_is_not_made_a_window() {
    let held = Held::new("owed", "echo ready; sleep 60");
    let mut both = held.connect();
    let mut bytes = Vec::new();
    frame::put(&mut bytes, frame::INFO, &[]);
    frame::put(&mut bytes, frame::ATTACH, &frame::size(24, 80));
    both.stream.write_all(&bytes).unwrap();
    assert!(both.closed(), "it is a window");
}

#[test]
fn a_program_whose_name_is_no_utf8_is_ended_with_its_session() {
    let mut held = Held::new(
        "named",
        "(trap '' HUP TERM; printf '\\377\\376' >/proc/self/comm; echo renamed; while :; do sleep 0.1; done) & \
         echo child $!; wait",
    );
    let mut window = held.attach(24, 80);
    assert!(window.until(|w| w.output().contains("renamed\r\n") && w.output().contains("child ")));
    let child = window.output().split("child ").nth(1).unwrap().split_whitespace().next().unwrap().to_owned();
    held.connect().send(frame::END, &[]);
    assert!(held.ends());
    let began = Instant::now();
    while runs(&child) && began.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
    let left = runs(&child);
    if left {
        kill("-KILL", &child);
    }
    assert!(!left, "it runs on");
}

#[test]
fn what_asked_for_the_end_is_not_read_on_and_on() {
    let held = Held::new("more", "trap '' HUP TERM; echo ready; exec sleep 300");
    let mut window = held.attach(24, 80);
    assert!(window.sees("ready"));
    let mut asker = held.connect();
    asker.stream.set_write_timeout(Some(Duration::from_millis(100))).unwrap();
    let mut bytes = Vec::new();
    for _ in 0..13_000 {
        frame::put(&mut bytes, frame::END, &[]);
    }
    let (began, mut taken) = (Instant::now(), 0);
    while began.elapsed() < Duration::from_secs(1) {
        taken += asker.stream.write(&bytes).unwrap_or(0);
    }
    // What a socket holds by itself, and a read or two.
    assert!(taken < 2 << 20, "{taken}");
}

#[test]
fn a_linked_apps_command_is_not_ended_by_what_the_program_sends_its_group() {
    // A group of its own, so that the signals reach no test.
    let status = Command::new(env!("CARGO_BIN_EXE_rouge-session"))
        .args(["--run", "sh", "-c", "trap '' ABRT ALRM; kill -ABRT 0; kill -ALRM 0; exit 7"])
        .process_group(0)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(7));
    // And the program has them as any program does.
    let status = Command::new(env!("CARGO_BIN_EXE_rouge-session"))
        .args(["--run", "sh", "-c", "kill -TERM $$; exit 3"])
        .process_group(0)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(128 + 15));
}

/// The output of a window in stretches, each with the size told before it.
fn stretches(frames: &[(u8, Vec<u8>)]) -> Vec<((u16, u16), Vec<u8>)> {
    let mut all: Vec<((u16, u16), Vec<u8>)> = Vec::new();
    for (kind, payload) in frames {
        match *kind {
            frame::IN_FORCE => all.push((frame::read_size(payload).unwrap(), Vec::new())),
            frame::OUTPUT => all.last_mut().expect("a size first").1.extend_from_slice(payload),
            _ => {}
        }
    }
    all
}

#[test]
fn a_window_that_asks_gets_a_shells_output_at_the_widths_it_was_written_at() {
    // T2916: at 110 columns a redraw, a prompt and a size line; at 87 the same
    // redraw eight times and more. With 109 spaces the first tells a replay at
    // one width of 87 from one at the widths as they were.
    for pad in [86, 109] {
        let off = marker(&format!("sized{pad}"));
        let script = format!(
            "stty -echo; : > {off}; read a; printf '\\r%{pad}s\\r@prompt$ size\\n30 110\\n' ''; read a; \
             for i in 1 2 3 4 5 6 7 8; do printf '\\r%86s\\r' ''; done; printf '#prompt$ size\\n22 87\\n'; sleep 60",
            off = off.display(),
        );
        let held = Held::new(&format!("sized{pad}"), &script);
        made(&off);
        let mut live = held.attach(30, 110);
        assert!(live.until(|w| w.heard.iter().any(|f| f.0 == frame::REPLAYED)));
        live.send(frame::INPUT, b"\r");
        assert!(live.sees("30 110\r\n"));
        live.send(frame::SIZE, &frame::size(22, 87));
        assert!(live.until(|w| w.heard.contains(&(frame::IN_FORCE, frame::size(22, 87).to_vec()))));
        live.send(frame::INPUT, b"\r");
        assert!(live.sees("22 87\r\n"));
        live.send(frame::DETACH, &[]);
        assert!(live.closed());

        let mut again = held.connect();
        again.send(frame::ATTACH_SIZED, &frame::size(24, 80));
        assert!(again.until(|w| w.heard.iter().any(|f| f.0 == frame::REPLAYED)));
        let mut expected = stretches(&live.heard);
        assert_eq!(expected.iter().map(|s| s.0).collect::<Vec<_>>(), [(30, 110), (22, 87)]);
        assert!(expected[0].1.starts_with(format!("\r{}\r@prompt", " ".repeat(pad)).as_bytes()));
        // Then the size that this window, alone, has set.
        expected.push(((24, 80), Vec::new()));
        assert_eq!(stretches(&again.heard), expected);
        assert_eq!(again.heard.last().unwrap(), &(frame::REPLAYED, Vec::new()));

        // Without asking: one size, and the same bytes.
        let mut plain = held.attach(24, 80);
        assert!(plain.until(|w| w.heard.iter().any(|f| f.0 == frame::REPLAYED)));
        let bytes: Vec<u8> = expected.iter().flat_map(|s| s.1.clone()).collect();
        assert_eq!(stretches(&plain.heard), [((24, 80), bytes)]);
        let _ = std::fs::remove_file(off);
    }
}
