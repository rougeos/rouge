//! Each call is answered in a process of its own: this program again, with
//! `--answer`. Flatpak's library cannot be stopped while a source is silent
//! (it looks at its cancellable only when bytes come; a minute a try, six
//! tries), and a process can. What the library does wrong, or keeps in
//! memory, is that one call's.

use crate::apps::Apps;
use crate::failure::{is_offline, of_network};
use crate::wire::{Call, Reason};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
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
        let limits = if matches!(call, Call::Refresh { .. }) { self.refresh } else { self.one };
        self.run(call, limits, on_percent).unwrap_or_else(|e| {
            eprintln!("rouge-apps: {call:?}: {e}");
            Said::Failed(Reason::Failed)
        })
    }

    fn run(&self, call: &Call, limits: Limits, on_percent: &dyn Fn(u32)) -> Result<Said, String> {
        let text = |e: std::io::Error| e.to_string();
        let work = serde_json::to_string(&(&self.apps, call)).map_err(|e| e.to_string())?;
        let mut child = Command::new(&self.program).arg("--answer").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(text)?;
        // Not as an argument: those are open to every account of the machine.
        // It fits in the pipe, and closing it is the end of it. One that
        // cannot be written ends the worker, which is seen below.
        let _ = child.stdin.take().map(|mut i| i.write_all(work.as_bytes()));
        let out = child.stdout.take();
        let (say, heard) = mpsc::channel();
        let end = Instant::now() + limits.total;
        let said = std::thread::scope(|s| {
            s.spawn(move || {
                for line in out.into_iter().flat_map(|o| BufReader::new(o).lines()).map_while(Result::ok) {
                    if say.send(serde_json::from_str::<Said>(&line)).is_err() {
                        return;
                    }
                }
            });
            let said = loop {
                let left = limits.silence.min(end.saturating_duration_since(Instant::now()));
                match heard.recv_timeout(left) {
                    Ok(Ok(Said::Fetched(percent))) => on_percent(percent),
                    Ok(Ok(last)) => break Ok(last),
                    Ok(Err(e)) => break Err(format!("the worker's word is not one: {e}")),
                    Err(RecvTimeoutError::Disconnected) => break Err("the worker ended without an answer".into()),
                    Err(RecvTimeoutError::Timeout) => {
                        eprintln!("rouge-apps: {call:?}: stopped, too slow");
                        break Ok(Said::Failed(if call.asks_a_source() { of_network(is_offline) } else { Reason::Failed }));
                    }
                }
            };
            // It has nothing more to do, whatever it was at. A refresh cut
            // here is as one cut by a power failure: the old catalogue stays.
            let _ = child.kill();
            let _ = child.wait();
            said
        });
        said
    }
}

/// The worker itself: one call on its standard input, what it says of it on
/// its standard output.
pub fn work() -> Result<(), String> {
    let (apps, call): (Apps, Call) = serde_json::from_reader(std::io::stdin()).map_err(|e| e.to_string())?;
    let say = |said: &Said| {
        let mut line = serde_json::to_vec(said).map_err(|e| e.to_string())?;
        line.push(b'\n');
        std::io::stdout().write_all(&line).map_err(|e| e.to_string())
    };
    say(&match &call {
        Call::List => said(apps.list()),
        Call::Look { id, source } => said(apps.look(id, source)),
        Call::Access { id } => said(apps.access(id)),
        // A word that cannot be said has nobody to hear it.
        Call::Refresh { source, .. } => match apps.refresh(source, &|percent| drop(say(&Said::Fetched(percent)))) {
            Ok(changed) => Said::Done(changed),
            Err(reason) => Said::Failed(reason),
        },
    })
}

fn said<T: Serialize>(result: Result<T, Reason>) -> Said {
    match result {
        Ok(answer) => Said::Answer(String::from_utf8_lossy(&crate::wire::answer(&answer, false)).into_owned()),
        Err(reason) => Said::Failed(reason),
    }
}
