//! The volume keys where nobody is signed in and the reader is on (T2675): at the sign-in screen, in the setup
//! of a new computer and on the installer's stick, where no piece of the shell has the keys. Each press sets the
//! default output with the session manager's tool and has the new figure said (voice.rs). In a person's session,
//! at its lock and with the reader off the keys go where they went before (state.rs).
//!
//! - **With the screen reader there** (a setup) the figure waits for nothing and cuts nothing off: it
//!   has the voice's lowest priority, so it is heard only where nothing else is being said.
//! - **A figure is a position** of a slider, as everywhere (the helper's loudness.rs, included by its
//!   path): macOS's curve, so the tool's own figure (the cube root of the gain) is not it (T2922). What
//!   the output is, is asked of the tool (`inspect`): Bluetooth keeps the tool's figure (the headset's
//!   step), a sound card gives its range, and anything else the range of a Mac.
//! - **Never silent:** not below `FLOOR`, and the mute key does not mute. A muted output is unmuted by any of
//!   the three keys.
//! - **Nothing waits for it.** The tool runs on a thread of its own, one at a time. Of the keys that come while
//!   it runs the newest is kept, so a held key starts no more runs than the tool can end.
//! - **The tool** is `TOOL`, with an argument vector of which only the figure is made here, and an environment
//!   of its server's folder alone (voice.rs, `sound_environment`). It has `LIMIT`, then it is killed.
//! - **On the stick** the sound server is there only while a connection to the voice is held, which is the
//!   voice's thread's. Without one the tool fails.
//! - **A tool that fails** is one line in the log until it works again, and no figure.

use std::{
    ffi::OsString,
    io::{self, Read},
    os::{fd::AsRawFd, unix::process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Condvar, Mutex, PoisonError},
    thread,
    time::{Duration, Instant},
};

use smithay::reexports::calloop::channel::{Event, Sender, channel};

use crate::{
    feed::SystemKey,
    loudness::{self, Curve},
    state::Comp,
    test_hooks::{self, Hook},
};

const TOOL: &str = "/usr/bin/wpctl";
const SINK: &str = "@DEFAULT_AUDIO_SINK@";
/// The quietest that the keys set, in percent. To be chosen by ear on a real computer: it has to be heard.
const FLOOR: u32 = 30;
const MOST: u32 = 100;
const STEP: u32 = 5;
/// How long one run of the tool may take. It takes milliseconds against a server that answers.
const LIMIT: Duration = Duration::from_secs(1);
/// The longest answer that is read, of a figure and of all that is known of the output.
const ANSWER_MOST: usize = 128;
const INSPECT_MOST: usize = 32 * 1024;

/// What the keys set last on a curve that is not the tool's, as (the tool's figure, the position), both in percent: the
/// tool's two decimals do not say which position it was.
type Last = Option<(u32, u32)>;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Wish {
    Up,
    Down,
    /// The mute key: to be heard, at the figure it is.
    Heard,
}

impl Wish {
    fn of(key: SystemKey) -> Option<Self> {
        match key {
            SystemKey::VolumeUp => Some(Self::Up),
            SystemKey::VolumeDown => Some(Self::Down),
            SystemKey::Mute => Some(Self::Heard),
            _ => None,
        }
    }

    /// The figure to set where it is `now`, both in percent. None: nothing to set.
    fn target(self, now: u32) -> Option<u32> {
        match self {
            Self::Up => Some((now + STEP).clamp(FLOOR, MOST)),
            Self::Down => Some(now.saturating_sub(STEP).clamp(FLOOR, MOST)),
            Self::Heard => None,
        }
    }
}

/// The newest wish that the thread has not taken.
#[derive(Default)]
struct Mail {
    wish: Mutex<Option<Wish>>,
    wake: Condvar,
}

impl Mail {
    fn next(&self) -> Wish {
        let mut wish = self.wish.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            match wish.take() {
                Some(next) => return next,
                None => wish = self.wake.wait(wish).unwrap_or_else(PoisonError::into_inner),
            }
        }
    }
}

/// The compositor's side. None until a key is first pressed.
#[derive(Default)]
pub struct Volume(Option<Arc<Mail>>);

impl Comp {
    /// Whether `key` is for here and not for a piece of the shell.
    pub fn volume_takes(&self, key: SystemKey) -> bool {
        Wish::of(key).is_some() && self.reader_switch.is_on() && self.reader_switch.is_nobodys() && self.voice_speaks_here()
    }

    pub fn volume_key(&mut self, key: SystemKey) {
        let Some(wish) = Wish::of(key) else { return };
        if self.volume.0.is_none() {
            self.volume.0 = self.volume_start().inspect_err(|e| tracing::warn!("the volume is not set: no thread ({e})")).ok();
        }
        if let Some(mail) = &self.volume.0 {
            *mail.wish.lock().unwrap_or_else(PoisonError::into_inner) = Some(wish);
            mail.wake.notify_one();
        }
    }

    fn volume_start(&mut self) -> io::Result<Arc<Mail>> {
        let (tell, told) = channel::<u32>();
        self.handle
            .insert_source(told, |event, _, state: &mut Comp| {
                if let Event::Msg(figure) = event {
                    let lang = state.voice_own_language();
                    state.voice_figure(figure, &lang);
                }
            })
            .map_err(|e| io::Error::other(e.to_string()))?;
        let tool = test_hooks::var_os(Hook::VolumeTool).map_or_else(|| PathBuf::from(TOOL), PathBuf::from);
        let environment = self.voice.sound_environment();
        let mail = Arc::new(Mail::default());
        let served = mail.clone();
        thread::Builder::new().name("volume".into()).spawn(move || serve(&served, &tool, &environment, &tell))?;
        Ok(mail)
    }
}

fn serve(mail: &Mail, tool: &Path, environment: &[(&str, OsString)], tell: &Sender<u32>) {
    let mut is_told = false;
    let mut last = None;
    loop {
        // (The lock is given back before the tool runs: the compositor's loop takes it at every key.)
        let wish = mail.next();
        match turn(wish, &mut last, curve_of_sink, |args| run(tool, args, environment)) {
            Ok(figure) => {
                is_told = false;
                if tell.send(figure).is_err() {
                    return;
                }
            }
            Err(why) => {
                if !std::mem::replace(&mut is_told, true) {
                    tracing::warn!("the volume is not set: {why}");
                }
            }
        }
    }
}

/// One wish done with the tool: the position that it is now, in percent.
fn turn<R: FnMut(&[&str]) -> Result<Vec<u8>, String>>(
    wish: Wish,
    last: &mut Last,
    curve: impl FnOnce(&mut R) -> Curve,
    mut run: R,
) -> Result<u32, String> {
    let (now, is_muted) = reading(&run(&["get-volume", SINK])?).ok_or("the tool's answer is no volume")?;
    let curve = curve(&mut run);
    let position = match curve {
        Curve::Cube => now,
        Curve::Mac(_) => last.filter(|&(figure, _)| figure == now).map_or_else(
            || (curve.position((f64::from(now) / 100.0).powi(3)) * 100.0).round() as u32,
            |(_, position)| position,
        ),
    };
    let figure = match wish.target(position) {
        Some(target) => {
            let asked = match curve {
                Curve::Cube => format!("{target}%"),
                Curve::Mac(_) => {
                    let root = curve.gain(f64::from(target) / 100.0).cbrt();
                    *last = Some(((root * 100.0).round() as u32, target));
                    format!("{root:.6}")
                }
            };
            run(&["set-volume", SINK, &asked])?;
            target
        }
        None => position,
    };
    if is_muted {
        run(&["set-mute", SINK, "0"])?;
    }
    Ok(figure)
}

/// The default output's curve.
fn curve_of_sink<R: FnMut(&[&str]) -> Result<Vec<u8>, String>>(run: &mut R) -> Curve {
    run(&["inspect", SINK]).map_or_else(|_| Curve::default(), |answer| curve_of(&answer))
}

/// The curve of what `inspect` says of a node: lines like `alsa.card = "1"`, with `* ` before some.
/// The tool does not say a route, so Bluetooth is taken to have the headset's own volume.
fn curve_of(answer: &[u8]) -> Curve {
    let answer = String::from_utf8_lossy(answer);
    let value = |name: &str| {
        answer.lines().find_map(|line| {
            let line = line.trim_start().trim_start_matches("* ");
            Some(line.strip_prefix(name)?.strip_prefix(" = ")?.trim().trim_matches('"'))
        })
    };
    if value("device.api") == Some("bluez5") {
        return Curve::Cube;
    }
    let card = value("alsa.card").or_else(|| value("api.alsa.pcm.card")).and_then(|v| v.parse().ok());
    card.map_or_else(Curve::default, loudness::curve_of_card)
}

/// `Volume: 0.30` or `Volume: 0.30 [MUTED]`: the figure in percent, and whether it is muted.
fn reading(answer: &[u8]) -> Option<(u32, bool)> {
    let line = std::str::from_utf8(answer).ok()?.strip_suffix('\n')?.strip_prefix("Volume: ")?;
    let (figure, is_muted) = match line.strip_suffix(" [MUTED]") {
        Some(figure) => (figure, true),
        None => (line, false),
    };
    if !figure.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return None;
    }
    let figure: f64 = figure.parse().ok()?;
    (0.0..=10.0).contains(&figure).then(|| ((figure * 100.0).round() as u32, is_muted))
}

/// The tool run once, to its end or `LIMIT`: what it wrote, if it ended well. Started as the other programs
/// are (chosen.rs, engine.rs): no signal blocked, the descriptors' limit as we got it, gone with us.
fn run(tool: &Path, args: &[&str], environment: &[(&str, OsString)]) -> Result<Vec<u8>, String> {
    let mut cmd = Command::new(tool);
    cmd.args(args).env_clear().stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    cmd.envs(environment.iter().map(|(name, value)| (name, value)));
    crate::session::unblock_signals_in_child(&mut cmd);
    crate::clients::limit_in_child(&mut cmd);
    // SAFETY: only an async-signal-safe call between fork and exec. (The thread that starts it lives as long
    // as the compositor.)
    unsafe {
        cmd.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            Ok(())
        });
    }
    let mut child = cmd.spawn().map_err(|e| format!("the tool does not start: {}", e.kind()))?;
    let until = Instant::now() + LIMIT;
    let most = if args.first() == Some(&"inspect") { INSPECT_MOST } else { ANSWER_MOST };
    let answer = child.stdout.take().ok_or_else(|| "the tool has no output".to_owned()).and_then(|from| read(from, until, most));
    let status = loop {
        match child.try_wait() {
            Ok(None) if answer.is_ok() && Instant::now() < until => thread::sleep(Duration::from_millis(2)),
            Ok(None) | Err(_) => {
                _ = child.kill();
                _ = child.wait();
                break None;
            }
            Ok(Some(status)) => break Some(status),
        }
    };
    let answer = answer?;
    match status {
        Some(status) if status.success() => Ok(answer),
        Some(_) => Err("the tool failed".into()),
        None => Err("the tool did not end in time".into()),
    }
}

fn read(mut from: std::process::ChildStdout, until: Instant, most: usize) -> Result<Vec<u8>, String> {
    let mut answer = Vec::new();
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err("the tool did not end in time".into());
        }
        let mut fd = libc::pollfd { fd: from.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one pollfd of ours, and its count.
        if unsafe { libc::poll(&mut fd, 1, left.as_millis() as libc::c_int + 1) } <= 0 {
            // (Time, or a signal: the clock says which.)
            continue;
        }
        let mut part = [0; 64];
        match from.read(&mut part) {
            Ok(0) => return Ok(answer),
            Ok(n) if answer.len() + n <= most => answer.extend_from_slice(&part[..n]),
            Ok(_) => return Err("the tool says too much".into()),
            Err(e) => return Err(format!("the tool is not read: {}", e.kind())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tools_answer_is_read() {
        assert_eq!(reading(b"Volume: 0.30\n"), Some((30, false)));
        assert_eq!(reading(b"Volume: 0.30 [MUTED]\n"), Some((30, true)));
        assert_eq!(reading(b"Volume: 1.00\n"), Some((100, false)));
        assert_eq!(reading(b"Volume: 0.00\n"), Some((0, false)));
        // (0.57 * 100 is a hair under 57.)
        assert_eq!(reading(b"Volume: 0.57\n"), Some((57, false)));
        for wrong in [
            "", "Volume: \n", "Volume: 0.30", "Volume: loud\n", "Volume: -0.30\n", "Volume: NaN\n", "Volume: inf\n", "Volume: 1e3\n",
            "Volume: 99.0\n", "Volume: 3e-1\n", "Volume: +0.30\n", "Volume: 0.30 [muted]\n", "Volume: 0.30\nVolume: 0.60\n", "volume: 0.30\n",
        ] {
            assert_eq!(reading(wrong.as_bytes()), None, "{wrong:?}");
        }
        assert_eq!(reading(b"Volume: 0.3\xff\n"), None);
    }

    #[test]
    fn a_key_steps_between_the_floor_and_the_whole() {
        for (wish, now, target) in [
            (Wish::Up, 60, 65), (Wish::Up, 98, 100), (Wish::Up, 100, 100), (Wish::Up, 150, 100), (Wish::Up, 0, 30),
            (Wish::Down, 60, 55), (Wish::Down, 33, 30), (Wish::Down, 30, 30), (Wish::Down, 3, 30), (Wish::Down, 0, 30),
        ] {
            assert_eq!(wish.target(now), Some(target), "{wish:?} at {now}");
        }
        assert_eq!(Wish::Heard.target(10), None);
    }

    #[test]
    fn a_muted_output_is_unmuted_and_never_muted() {
        for (wish, answer, figure, asked) in [
            (Wish::Heard, "Volume: 0.60\n", 60, vec!["get-volume"]),
            (Wish::Heard, "Volume: 0.60 [MUTED]\n", 60, vec!["get-volume", "set-mute 0"]),
            (Wish::Down, "Volume: 0.60 [MUTED]\n", 55, vec!["get-volume", "set-volume 55%", "set-mute 0"]),
        ] {
            let mut said = Vec::new();
            let done = turn(wish, &mut None, |_| Curve::Cube, |args| {
                said.push([&args[..1], &args[2..]].concat().join(" "));
                Ok(answer.into())
            });
            assert_eq!((done, said), (Ok(figure), asked.iter().map(|a| a.to_string()).collect()), "{wish:?}, {answer:?}");
        }
    }

    #[test]
    fn a_step_is_a_step_of_the_position_on_a_short_range() {
        let curve = Curve::Mac(45.0);
        let mut figure = "Volume: 0.42\n".to_owned();
        let mut last = None;
        // 25 % on this curve is 0.42 of the tool's (dB = -22.5).
        for (wish, want) in [(Wish::Up, 30), (Wish::Up, 35), (Wish::Up, 40), (Wish::Down, 35), (Wish::Down, 30), (Wish::Down, 30)] {
            let mut set = None;
            let done = turn(wish, &mut last, |_| curve, |args| {
                if args[0] == "set-volume" {
                    set = Some(args[2].parse::<f64>().unwrap());
                }
                Ok(figure.clone().into_bytes())
            });
            let asked = set.unwrap();
            assert_eq!(done, Ok(want), "{wish:?}");
            assert!((curve.position(asked.powi(3)) - f64::from(want) / 100.0).abs() < 0.0005, "{wish:?}: {asked}");
            figure = format!("Volume: {asked:.2}\n");
        }
        // Set by another program: what the figure means on the curve is said.
        let done = turn(Wish::Heard, &mut last, |_| curve, |_| Ok(b"Volume: 0.60\n".to_vec()));
        assert_eq!(done, Ok((curve.position(0.6f64.powi(3)) * 100.0).round() as u32));
    }

    #[test]
    fn the_curve_is_read_of_all_that_is_known() {
        // (A card that is not there has the range that is not known.)
        let card = b"id 53, type PipeWire:Interface:Node\n    alsa.card = \"99\"\n  * node.name = \"out\"\n";
        assert_eq!(curve_of(card), Curve::default());
        assert_eq!(curve_of(b"  * device.api = \"bluez5\"\n"), Curve::Cube);
        assert_eq!(curve_of(b""), Curve::default());
    }
}
