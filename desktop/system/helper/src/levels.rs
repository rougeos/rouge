//! The sources `sound.levels.N`: what the computer plays as N numbers from 0 to 1, low to high,
//! for a visualizer (kit/docs/proposals/live-visualizer.md). The sound server's recording tool
//! reads the default output's monitor while one of them is watched; the numbers are all that
//! leaves this process, and no sound is kept.
//!
//! The capture is passive: it never keeps an output running, so with nothing playing the tool
//! writes nothing and every thread here sleeps. The data drives the readings, not a clock. The
//! one timer says that the data has stopped, which is told once as a line of zeros.
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde_json::{Value as Json, json};

use crate::lines;

/// The server's own rate, so that it resamples nothing.
const RATE: usize = 48_000;
/// Samples in one window: 43 ms, 23 Hz a bin.
const WINDOW: usize = 2048;
/// Samples from one reading to the next: 25 readings a second.
const HOP: usize = RATE / 25;
/// No two readings closer than this, however fast the data comes.
const LEAST_APART: Duration = Duration::from_millis(25);
/// Nothing from the tool for this long is silence.
const SILENT_AFTER: Duration = Duration::from_millis(200);
/// The most a tool may write in a second before it is ended: four seconds of sound.
const MOST_BYTES: usize = 4 * RATE * 4;
/// The most bands one source may have.
pub const MOST_BANDS: usize = 8;
/// The lowest and the highest frequency read.
const LOWEST: f32 = 40.0;
const HIGHEST: f32 = 12_000.0;
/// Added for each octave a band's middle is above 1 kHz, where music has less power.
const TILT_DB: f32 = 3.0;
/// The reference falls this much a second, and never below this.
const REFERENCE_FALL_DB: f32 = 2.0;
const LEAST_REFERENCE_DB: f32 = -40.0;
/// A band below this is silent, whatever the reference.
const SILENCE_DB: f32 = -70.0;
/// A level falls at most this much a second, so from full to nothing in 0.4 s.
const FALL: f32 = 2.5;
/// How lively the lines are (T2911).
#[derive(Clone, Copy)]
struct Tuning {
    /// From the reference down to a level of 0: the wider, the less a bar moves for the same sound.
    range_db: f32,
    /// A line for this many readings, each band at the highest of them, so that no beat falls
    /// between two lines.
    readings_a_line: usize,
    /// A band that rises this far over the last line is told at once, so that a beat is not late.
    at_once: f32,
}
const TUNING: Tuning = Tuning { range_db: 36.0, readings_a_line: 2, at_once: 0.3 };
const FIRST_PAUSE: Duration = Duration::from_secs(1);
const LAST_PAUSE: Duration = Duration::from_secs(60);

enum Message {
    /// The band counts watched now.
    Watch(Vec<usize>),
    /// The server has a default output where it had none.
    Output,
    /// Bytes of the tool's, from its run of this number.
    Data(u64, Vec<u8>),
    Ended(u64),
    Quit,
}

/// The handle of the thread that captures, started at the first watch.
#[derive(Default)]
pub struct Levels {
    thread: Option<(SyncSender<Message>, JoinHandle<()>)>,
}

impl Levels {
    /// Takes the names watched, each `sound.levels.N`; others are passed over.
    pub fn watch(&mut self, names: &[Json]) {
        let mut counts: Vec<usize> = names.iter().filter_map(|n| band_count(n.as_str()?)).collect();
        counts.sort_unstable();
        counts.dedup();
        if self.thread.is_none() && !counts.is_empty() {
            // A few lumps at most wait; past that the tool waits on its pipe.
            let (tx, rx) = mpsc::sync_channel(4);
            let own = tx.clone();
            let handle = std::thread::Builder::new()
                .name("kit-system-levels".into())
                .spawn(move || Capture::new(own).run(rx))
                .expect("a thread for the levels");
            self.thread = Some((tx, handle));
        }
        if let Some((tx, _)) = &self.thread {
            let _ = tx.send(Message::Watch(counts));
        }
    }

    pub fn output_appeared(&self) {
        if let Some((tx, _)) = &self.thread {
            let _ = tx.send(Message::Output);
        }
    }

    /// Ends the tool and reaps it.
    pub fn stop(&mut self) {
        if let Some((tx, handle)) = self.thread.take() {
            let _ = tx.send(Message::Quit);
            let _ = handle.join();
        }
    }
}

fn band_count(name: &str) -> Option<usize> {
    name.strip_prefix("sound.levels.")?.parse().ok().filter(|n| (1..=MOST_BANDS).contains(n))
}

/// One watched source.
struct Source {
    meter: Meter,
    last: String,
}

impl Source {
    fn name(&self) -> String {
        format!("sound.levels.{}", self.meter.levels.len())
    }

    /// Writes the levels, where they differ from the last line.
    fn send(&mut self) {
        let bands: Vec<f64> = self.meter.line.iter().map(|&v| (f64::from(v) * 100.0).round() / 100.0).collect();
        let line = json!({ "source": self.name(), "state": "value", "value": { "bands": bands } });
        let text = line.to_string();
        if text != self.last {
            lines::send(&line);
            self.last = text;
        }
    }
}

struct Capture {
    tx: SyncSender<Message>,
    sources: Vec<Source>,
    child: Option<Child>,
    run: u64,
    /// False once the tool was not there to start.
    is_installed: bool,
    pause: Duration,
    restart_at: Option<Instant>,
    silent_at: Option<Instant>,
    signal: Signal,
    read_at: Option<Instant>,
    /// Bytes of the tool's since this moment.
    counted: (Instant, usize),
}

impl Capture {
    fn new(tx: SyncSender<Message>) -> Self {
        Capture {
            tx,
            sources: Vec::new(),
            child: None,
            run: 0,
            is_installed: true,
            pause: FIRST_PAUSE,
            restart_at: None,
            silent_at: None,
            signal: Signal::default(),
            read_at: None,
            counted: (Instant::now(), 0),
        }
    }

    fn run(mut self, rx: mpsc::Receiver<Message>) {
        loop {
            let next = [self.restart_at, self.silent_at].into_iter().flatten().min();
            let message = match next {
                Some(at) => match rx.recv_timeout(at.saturating_duration_since(Instant::now())) {
                    Ok(m) => Some(m),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => break,
                },
                None => match rx.recv() {
                    Ok(m) => Some(m),
                    Err(_) => break,
                },
            };
            match message {
                Some(Message::Watch(counts)) => self.watch(&counts),
                Some(Message::Output) => {
                    if self.restart_at.is_some() {
                        self.pause = FIRST_PAUSE;
                        self.start();
                    }
                }
                Some(Message::Data(run, bytes)) if run == self.run && self.child.is_some() => self.take(&bytes),
                Some(Message::Ended(run)) if run == self.run && self.child.is_some() => self.ended(),
                // Of a tool that was ended.
                Some(Message::Data(..) | Message::Ended(_)) => {}
                Some(Message::Quit) => break,
                None => {}
            }
            // Looked at after every message, so that data that never stops cannot hold them back.
            let now = Instant::now();
            if self.silent_at.is_some_and(|at| at <= now) {
                self.silence();
            }
            if self.restart_at.is_some_and(|at| at <= now) {
                self.start();
            }
        }
        self.end();
    }

    fn watch(&mut self, counts: &[usize]) {
        self.sources.retain(|s| counts.contains(&s.meter.levels.len()));
        let held = self.sources.len();
        for &n in counts {
            if !self.sources.iter().any(|s| s.meter.levels.len() == n) {
                self.sources.push(Source { meter: Meter::new(n, TUNING), last: String::new() });
            }
        }
        if self.sources.is_empty() {
            self.end();
            self.restart_at = None;
            self.silent_at = None;
            self.pause = FIRST_PAUSE;
            return;
        }
        let was_installed = self.is_installed;
        if self.child.is_none() && self.restart_at.is_none() && self.is_installed {
            self.start();
        }
        // The new ones' first line. A tool found to be missing just now has said so to all.
        for source in self.sources.iter_mut().skip(held) {
            if self.is_installed {
                source.send();
            } else if !was_installed {
                lines::send(&json!({ "source": source.name(), "state": "noService" }));
            }
        }
    }

    fn start(&mut self) {
        self.restart_at = None;
        self.signal = Signal::default();
        self.read_at = None;
        self.counted = (Instant::now(), 0);
        self.run += 1;
        let path = crate::sound::tool("pw-record");
        // `--latency` is what the tool asks of the server's cycle, which follows the shortest one
        // asked. A long one, so that the capture never makes the server wake more often than the
        // players themselves ask (20 ms made it wake four times as often).
        let spawned = Command::new(&path)
            .args(["--raw", "--rate", "48000", "--channels", "1", "--format", "f32", "--latency", "1s", "-P"])
            .args(["{ stream.capture.sink = true node.passive = true node.name = rouge-levels }", "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let mut child = match spawned {
            Ok(c) => c,
            Err(e) => {
                eprintln!("kit-system: sound: the recording tool {} cannot be started: {e}", path.display());
                if e.kind() == std::io::ErrorKind::NotFound {
                    self.is_installed = false;
                    for s in &mut self.sources {
                        s.last.clear();
                        lines::send(&json!({ "source": s.name(), "state": "noService" }));
                    }
                } else {
                    self.later();
                }
                return;
            }
        };
        let mut stdout = child.stdout.take().expect("a piped output");
        self.child = Some(child);
        let (tx, run) = (self.tx.clone(), self.run);
        std::thread::Builder::new()
            .name("kit-system-record".into())
            .spawn(move || {
                let mut buf = vec![0u8; 16 * 1024];
                loop {
                    match stdout.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            if tx.send(Message::Data(run, buf[..n].to_vec())).is_err() {
                                return;
                            }
                        }
                    }
                }
                let _ = tx.send(Message::Ended(run));
            })
            .expect("a thread for the recording tool");
    }

    fn take(&mut self, bytes: &[u8]) {
        let now = Instant::now();
        if now.duration_since(self.counted.0) >= Duration::from_secs(1) {
            self.counted = (now, 0);
        }
        self.counted.1 += bytes.len();
        if self.counted.1 > MOST_BYTES {
            eprintln!("kit-system: sound: the recording tool writes far faster than sound; ended");
            self.ended();
            return;
        }
        self.pause = FIRST_PAUSE;
        self.silent_at = Some(now + SILENT_AFTER);
        self.signal.feed(bytes);
        if self.signal.fresh < HOP || self.read_at.is_some_and(|at| now.duration_since(at) < LEAST_APART) {
            return;
        }
        let (power, seconds) = self.signal.read();
        self.read_at = Some(now);
        for s in &mut self.sources {
            if s.meter.take(&power, seconds) {
                s.send();
            }
        }
    }

    fn silence(&mut self) {
        self.silent_at = None;
        self.signal = Signal::default();
        for s in &mut self.sources {
            s.meter.rest();
            s.send();
        }
    }

    /// The tool ended, or is to be: nothing plays as far as anyone knows, and it is started again
    /// after a pause.
    fn ended(&mut self) {
        self.end();
        self.silence();
        eprintln!("kit-system: sound: the recording tool ended; started again in {} s", self.pause.as_secs());
        self.later();
    }

    fn later(&mut self) {
        self.restart_at = Some(Instant::now() + self.pause);
        self.pause = (self.pause * 2).min(LAST_PAUSE);
    }

    fn end(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

/// The last window of samples.
struct Signal {
    /// A ring; `at` is the oldest.
    samples: Vec<f32>,
    at: usize,
    /// The bytes of a sample cut by the read.
    rest: Vec<u8>,
    /// Samples toward the next reading, and samples since the last.
    fresh: usize,
    since: usize,
}

impl Default for Signal {
    fn default() -> Self {
        Signal { samples: vec![0.0; WINDOW], at: 0, rest: Vec::with_capacity(4), fresh: 0, since: 0 }
    }
}

impl Signal {
    fn feed(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.rest.push(b);
            let Ok(four) = <[u8; 4]>::try_from(self.rest.as_slice()) else { continue };
            self.rest.clear();
            // Another program's bytes: nothing that is not a number, and nothing huge.
            let v = f32::from_le_bytes(four);
            self.samples[self.at] = if v.is_finite() { v.clamp(-4.0, 4.0) } else { 0.0 };
            self.at = (self.at + 1) % WINDOW;
            self.fresh += 1;
            self.since += 1;
        }
    }

    /// The window's power in each bin, a full-scale sine's bins summing to 1, and the seconds of
    /// sound since the last reading.
    fn read(&mut self) -> (Vec<f32>, f32) {
        // What is over is kept toward the next, so that 25 a second holds whatever the lumps.
        self.fresh -= HOP;
        if self.fresh >= HOP {
            self.fresh %= HOP;
        }
        let seconds = self.since as f32 / RATE as f32;
        self.since = 0;
        // A Hann window.
        let mut re: Vec<f32> = (0..WINDOW)
            .map(|i| {
                let hann = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / WINDOW as f32).cos();
                self.samples[(self.at + i) % WINDOW] * hann
            })
            .collect();
        let mut im = vec![0.0; WINDOW];
        fft(&mut re, &mut im);
        // A full-scale sine under this window sums to 3 N² / 32 over its three bins.
        let full = 3.0 * (WINDOW * WINDOW) as f32 / 32.0;
        let power = (0..WINDOW / 2).map(|k| (re[k] * re[k] + im[k] * im[k]) / full).collect();
        (power, seconds)
    }
}

/// The transform of Cooley and Tukey, radix 2, in place. The length is a power of two.
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        for k in 0..len / 2 {
            let (sin, cos) = (-std::f32::consts::TAU * k as f32 / len as f32).sin_cos();
            for start in (0..n).step_by(len) {
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * cos - im[b] * sin, re[b] * sin + im[b] * cos);
                (re[b], im[b]) = (re[a] - tr, im[a] - ti);
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// The levels of one band count, from each window's power.
struct Meter {
    tuning: Tuning,
    levels: Vec<f32>,
    /// The loudness in dB that reads as 1, the same for all bands.
    reference: f32,
    /// What the last line said, the highest since, and the readings since.
    line: Vec<f32>,
    highest: Vec<f32>,
    readings: usize,
}

impl Meter {
    fn new(bands: usize, tuning: Tuning) -> Self {
        let none = vec![0.0; bands];
        Meter { tuning, levels: none.clone(), reference: LEAST_REFERENCE_DB, line: none.clone(), highest: none, readings: 0 }
    }

    /// Everything at nothing, as after silence.
    fn rest(&mut self) {
        self.levels.fill(0.0);
        self.line.fill(0.0);
        self.highest.fill(0.0);
        self.readings = 0;
    }

    /// Takes a window's power; true when there is a new line.
    fn take(&mut self, power: &[f32], seconds: f32) -> bool {
        // The bands' edges, each the same number of octaves apart.
        let n = self.levels.len();
        let edge = |i: usize| LOWEST * (HIGHEST / LOWEST).powf(i as f32 / n as f32);
        let bin = |hz: f32| (hz * WINDOW as f32 / RATE as f32).ceil() as usize;
        let loudness: Vec<f32> = (0..n)
            .map(|i| {
                let sum: f32 = power[bin(edge(i))..bin(edge(i + 1))].iter().sum();
                let middle = (edge(i) * edge(i + 1)).sqrt();
                // No power at all is -inf, below any silence.
                10.0 * sum.log10() + TILT_DB * (middle / 1000.0).log2().max(0.0)
            })
            .collect();
        let loudest = loudness.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        self.reference = (self.reference - REFERENCE_FALL_DB * seconds).max(loudest).max(LEAST_REFERENCE_DB);
        for (level, db) in self.levels.iter_mut().zip(loudness) {
            let above = (db - self.reference) / self.tuning.range_db + 1.0;
            let now = if db < SILENCE_DB { 0.0 } else { above.clamp(0.0, 1.0) };
            // Up at once, down no faster than the fall.
            *level = now.max(*level - FALL * seconds);
        }
        for (highest, &level) in self.highest.iter_mut().zip(&self.levels) {
            *highest = highest.max(level);
        }
        self.readings += 1;
        let has_jumped = self.highest.iter().zip(&self.line).any(|(h, l)| h - l >= self.tuning.at_once);
        if self.readings < self.tuning.readings_a_line && !has_jumped {
            return false;
        }
        self.line.copy_from_slice(&self.highest);
        self.highest.fill(0.0);
        self.readings = 0;
        true
    }
}

/// The canvas's music (desktop/apps/shell-menubar/src/nowPlayingLevels.fixture.ts).
#[cfg(test)]
#[path = "levels_fixture.rs"]
mod fixture;
