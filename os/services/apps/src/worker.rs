//! Each call is answered in a process of its own: this program again, with
//! `--answer`. Flatpak's library cannot be stopped while a source is silent
//! (it looks at its cancellable only when bytes come; a minute a try, six
//! tries), and a process can. What the library does wrong, or keeps in
//! memory, is that one call's.
//!
//! The caller is checked and the call is parsed before the process is made.
//! It is a new start of the program, not a copy of this one with its
//! threads. It gets the parsed call and where the apps are, on its standard
//! input, and has no way to the caller: the connections and the socket are
//! closed to it.

use crate::apps::Apps;
use crate::failure::{is_offline, of_network};
use crate::kinds;
use crate::wire::{Call, Reason};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The longest time without a word.
    pub silence: Duration,
    pub total: Duration,
}

/// What a worker says, a line each.
#[derive(Debug, Serialize, Deserialize)]
pub enum Said {
    /// Something came: a refresh is this far.
    Fetched(u32),
    /// The end: a whole answer, as it goes to the caller.
    Answer(String),
    /// The end of a refresh: whether the catalogue is another one.
    Done(bool),
    Failed(Reason),
    /// A change may be asked for: the source that it is about.
    May(String),
    /// Every source was asked: the apps that have something newer, each with
    /// its source, and whether what they share has.
    Newer { apps: Vec<(String, String)>, shared: Vec<String> },
    /// Every app of the account and of the image.
    Installed(BTreeSet<String>),
    /// The languages that Flatpak fetches because the service asked for them.
    Speaks(Vec<String>),
    /// The build of each installed app, for `FileKinds`.
    Builds(Vec<kinds::AppBuild>),
}

/// The words of a process, a line each, as they come. Not waited for: a
/// process that left the group may keep the output open for as long as it
/// lives, and only this thread waits with it.
pub fn words<T: DeserializeOwned + Send + 'static>(from: impl Read + Send + 'static) -> Receiver<Result<T, String>> {
    let (say, heard) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(from).lines().map_while(Result::ok) {
            if say.send(serde_json::from_str(&line).map_err(|e| e.to_string())).is_err() {
                return;
            }
        }
    });
    heard
}

/// The next word, within `silence` and before `end`. Without time left, a word
/// that waits already is not taken: one that never stops talking would have no
/// end.
pub fn next<T>(heard: &Receiver<T>, silence: Duration, end: Instant) -> Result<T, RecvTimeoutError> {
    let left = silence.min(end.saturating_duration_since(Instant::now()));
    if left.is_zero() {
        return Err(RecvTimeoutError::Timeout);
    }
    heard.recv_timeout(left)
}

pub struct Worker {
    /// This program.
    pub program: PathBuf,
    pub apps: Apps,
    /// For a call that is answered in one go, and for a refresh.
    pub one: Limits,
    pub refresh: Limits,
}

impl Worker {
    /// Has a call answered: its last word. `on_percent` gets the others.
    pub fn answer(&self, call: &Call, on_percent: &dyn Fn(u32)) -> Said {
        let limits = if matches!(call, Call::Refresh { .. } | Call::Newer) { self.refresh } else { self.one };
        self.run(call, limits, on_percent).unwrap_or_else(|e| {
            rouge_peer::log!("rouge-apps: {call:?}: {e}");
            Said::Failed(Reason::Failed)
        })
    }

    fn run(&self, call: &Call, limits: Limits, on_percent: &dyn Fn(u32)) -> Result<Said, String> {
        let text = |e: std::io::Error| e.to_string();
        let work = serde_json::to_string(&(&self.apps, call)).map_err(|e| e.to_string())?;
        let mut child = Command::new(&self.program).arg("--answer").stdin(Stdio::piped()).stdout(Stdio::piped()).process_group(0).spawn().map_err(text)?;
        // Not as an argument: those are open to every account of the machine.
        // It fits in the pipe, and closing it is the end of it. One that
        // cannot be written ends the worker, which is seen below.
        let _ = child.stdin.take().map(|mut i| i.write_all(work.as_bytes()));
        let heard = words::<Said>(child.stdout.take().ok_or("it has no output")?);
        let end = Instant::now() + limits.total;
        let said = loop {
            match next(&heard, limits.silence, end) {
                Ok(Ok(Said::Fetched(percent))) => on_percent(percent),
                Ok(Ok(last)) => break Ok(last),
                Ok(Err(e)) => break Err(format!("the worker's word is not one: {e}")),
                Err(RecvTimeoutError::Disconnected) => break Err("the worker ended without an answer".into()),
                Err(RecvTimeoutError::Timeout) => {
                    rouge_peer::log!("rouge-apps: {call:?}: stopped, too slow");
                    break Ok(Said::Failed(if call.asks_a_source() { of_network(is_offline) } else { Reason::Failed }));
                }
            }
        };
        // It has nothing more to do, whatever it was at, nor has what the
        // library started from it (gpg, or our reader of names): the whole
        // group ends. A refresh cut here is as one cut by a power failure: a
        // whole catalogue is there, the old one or, when the library had
        // just put it in place, the new one.
        // SAFETY: a number and a signal. The group is the child's, whose
        // number is not free before the wait below.
        unsafe { libc::killpg(child.id() as i32, libc::SIGKILL) };
        let _ = child.wait();
        said
    }
}

/// The worker itself: one call on its standard input, what it says of it on
/// its standard output.
pub fn work() -> Result<(), String> {
    // It ends with the service, even one that was killed. When the unit
    // stops, systemd ends all of its processes besides. The signal comes at
    // the end of the THREAD that started this process, not of the service:
    // that is right only while the same thread waits for it, as run() does.
    // SAFETY: a signal's number, for this process.
    unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) };
    crate::flatpak::print_to_the_journal();
    let (apps, call): (Apps, Call) = serde_json::from_reader(std::io::stdin()).map_err(|e| e.to_string())?;
    let say = |said: &Said| {
        let mut line = serde_json::to_vec(said).map_err(|e| e.to_string())?;
        line.push(b'\n');
        std::io::stdout().write_all(&line).map_err(|e| e.to_string())
    };
    say(&match &call {
        Call::List => said(apps.list()),
        Call::Look { id, source } => said(apps.look(id, source)),
        Call::Access { id, is_bare } => said(apps.access(id, *is_bare)),
        Call::About { id } => said(apps.about(id)),
        Call::Read { id } => said(apps.read(id)),
        Call::Links { scheme } => said(apps.links(scheme)),
        Call::SettingsPages => said(apps.settings_pages()),
        // The service reads them, and keeps what it read (kinds.rs).
        Call::FileKinds { .. } => apps.builds().map_or_else(Said::Failed, Said::Builds),
        // A word that cannot be said has nobody to hear it.
        Call::Refresh { source, .. } => match apps.refresh(source, &|percent| drop(say(&Said::Fetched(percent)))) {
            Ok(changed) => Said::Done(changed),
            Err(reason) => Said::Failed(reason),
        },
        Call::Change(ask) => apps.may(ask).map_or_else(Said::Failed, Said::May),
        Call::Newer => apps.ask_all(&|| drop(say(&Said::Fetched(0)))).map_or_else(Said::Failed, |(apps, shared)| Said::Newer { apps, shared }),
        Call::Installed => apps.ids().map_or_else(Said::Failed, Said::Installed),
        Call::Speak { before, now } => apps.speak(before, now).map_or_else(Said::Failed, Said::Speaks),
        // Answered by the service itself.
        Call::Cancel { .. } | Call::Watch { .. } | Call::Settings | Call::SetUpdates { .. } | Call::Text(_) | Call::Art { .. } => Said::Failed(Reason::Failed),
    })
}

fn said<T: Serialize>(result: Result<T, Reason>) -> Said {
    match result.and_then(|answer| crate::wire::answer(&answer, false)) {
        Ok(answer) => Said::Answer(String::from_utf8_lossy(&answer).into_owned()),
        Err(reason) => Said::Failed(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether a process is there and not only waiting to be counted.
    fn is_alive(pid: &str) -> bool {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        stat.rsplit(") ").next().is_some_and(|s| !s.is_empty() && !s.starts_with('Z'))
    }

    /// Has List answered, with a second to do it in, by a script that notes
    /// the process it starts. What was said, that process, and the time.
    fn by(name: &str, script: &str) -> (Said, String, Duration) {
        let dir = std::env::temp_dir().join(format!("rouge-apps-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("worker");
        crate::tests::program(&program, script);
        let s = Duration::from_secs(1);
        let limits = Limits { silence: s, total: s };
        let worker = Worker { program: program.clone(), apps: Apps::of_account(dir.clone(), &dir), one: limits, refresh: limits };
        let start = Instant::now();
        // Who hears it takes a while over each word, so that words wait.
        let said = worker.answer(&Call::List, &|_| std::thread::sleep(Duration::from_millis(20)));
        let took = start.elapsed();
        let pid = std::fs::read_to_string(program.with_extension("pid")).unwrap().trim().to_string();
        std::fs::remove_dir_all(&dir).unwrap();
        (said, pid, took)
    }

    const ANSWERS: &str = "echo '{\"Answer\":\"x\"}'";

    // A worker that starts another process: both end, when the time is up
    // and when the worker has answered.
    #[test]
    fn what_a_worker_started_ends_with_it() {
        for (last, is_answer) in [("sleep 300", false), (ANSWERS, true)] {
            let (said, pid, _) = by("group", &format!("sleep 300 & echo $! > \"$0.pid\"\n{last}"));
            assert_eq!(matches!(said, Said::Answer(_)), is_answer, "{said:?}");
            let end = Instant::now() + Duration::from_secs(5);
            while is_alive(&pid) {
                assert!(Instant::now() < end, "{last}: what it started is still there");
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }

    // A worker whose words are always waiting ends with its time all the
    // same: here it has said all of them, and its answer, long before.
    #[test]
    fn a_worker_that_talks_ends_on_time() {
        let (said, _, took) = by("talks", &format!("echo $$ > \"$0.pid\"; for i in {{1..300}}; do echo '{{\"Fetched\":1}}'; done; {ANSWERS}"));
        assert!(matches!(said, Said::Failed(Reason::Failed)), "{said:?}");
        assert!(took < Duration::from_secs(3), "{took:?}");
    }

    // A process that left the group (`set -m` gives each job its own) lives
    // on with the worker's output open. The call ends on time all the same.
    #[test]
    fn what_left_the_group_does_not_hold_the_call() {
        for (last, is_answer) in [("wait", false), (ANSWERS, true)] {
            let (said, pid, took) = by("left", &format!("set -m; sleep 300 & echo $! > \"$0.pid\"\n{last}"));
            assert!(is_alive(&pid), "{last}: it did not leave the group, so this shows nothing");
            // SAFETY: a number and a signal; the process was there just now.
            unsafe { libc::kill(pid.parse().unwrap(), libc::SIGKILL) };
            assert_eq!(matches!(said, Said::Answer(_)), is_answer, "{said:?}");
            assert!(took < Duration::from_secs(3), "{last}: {took:?}");
        }
    }

    /// Run by the test below, in a process of its own.
    #[test]
    #[ignore = "not a test"]
    fn a_worker_whose_library_prints() {
        crate::flatpak::print_to_the_journal();
        _ = std::io::Write::write_fmt(&mut std::io::stdout(), format_args!("{{\"Fetched\":1}}\n"));
        crate::flatpak::print_as_the_library("Pruning repo failed");
        _ = std::io::Write::write_fmt(&mut std::io::stdout(), format_args!("{{\"Done\":true}}\n"));
    }

    #[test]
    fn what_the_library_prints_is_no_answer() {
        let this = std::env::current_exe().unwrap();
        let out = Command::new(this).args(["--ignored", "--exact", "--nocapture", "worker::tests::a_worker_whose_library_prints"]).output().unwrap();
        let (said, journal) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(said.contains("{\"Fetched\":1}\n{\"Done\":true}\n"), "{said}");
        assert!(journal.contains("Pruning repo failed") && !said.contains("Pruning"), "{journal}");
    }
}
