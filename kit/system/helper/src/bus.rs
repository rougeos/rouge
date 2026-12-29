//! The start on a bus, for the families that read one. Each step has a limit, since a bus can take
//! a connection and never answer; and a start that fails is tried again after a pause, so that an
//! app started before the bus, or while it is restarted, finds it by itself.
use std::time::Duration;

use rouge_bus::Limits;
use zbus::Connection;

/// How long the bus has to answer each step.
const LIMIT: Duration = Duration::from_secs(3);
/// The pause after a try that failed, doubled at each to the last, as the sound family does.
const FIRST_PAUSE: Duration = Duration::from_secs(1);
const LAST_PAUSE: Duration = Duration::from_secs(60);

/// Room for a message's header beside the longest body that a family opens.
const HEADER: usize = 64 << 10;

/// What a family keeps of what comes on the session's bus, by the longest body it opens of an answer
/// and of any other message. A message that is past these comes without its body (`rouge_bus::is_cut`).
pub const fn limits(answer: usize, other: usize, queue: usize) -> Limits {
    Limits { answer: answer + HEADER, other: other + HEADER, queue }
}

/// Why a try failed, and what the source says meanwhile.
#[derive(Debug)]
pub struct Failure {
    pub state: &'static str,
    reason: String,
}

/// The connection to a bus, `name` in the reason. One that does not come is no service.
pub async fn connection(name: &str, connecting: impl Future<Output = zbus::Result<Connection>>) -> Result<Connection, Failure> {
    let failure = |why: String| Failure { state: "noService", reason: format!("no {name}: {why}") };
    match tokio::time::timeout(LIMIT, connecting).await {
        Ok(got) => got.map_err(|e| failure(e.to_string())),
        Err(_) => Err(failure("it does not answer".into())),
    }
}

/// The connection to the session's bus, which keeps nothing past `limits`.
pub async fn session(limits: Limits) -> Result<Connection, Failure> {
    connection("session bus", async move { rouge_bus::connect(limits, ()).await?.build().await }).await
}

/// A step after the connection, `what` in the reason. With a bus that refuses it, nothing is known.
pub async fn step<T>(what: &str, work: impl Future<Output = zbus::Result<T>>) -> Result<T, Failure> {
    let failure = |why: String| Failure { state: "unknown", reason: format!("cannot {what}: {why}") };
    match tokio::time::timeout(LIMIT, work).await {
        Ok(got) => got.map_err(|e| failure(e.to_string())),
        Err(_) => Err(failure("no answer".into())),
    }
}

/// It went before the start was done.
pub fn ended() -> Failure {
    Failure { state: "unknown", reason: "the bus ended".into() }
}

/// The tries of a family.
pub struct Tries {
    family: &'static str,
    pause: Duration,
    last_reason: String,
}

impl Tries {
    pub fn new(family: &'static str) -> Tries {
        Tries { family, pause: FIRST_PAUSE, last_reason: String::new() }
    }

    /// One failed: the pause before the next. A reason is said once, however many tries it lasts.
    pub fn failed(&mut self, failure: Failure) -> Duration {
        if failure.reason != self.last_reason {
            eprintln!("kit-system: {}: {}; tried again until it is there", self.family, failure.reason);
            self.last_reason = failure.reason;
        }
        let pause = self.pause;
        self.pause = (pause * 2).min(LAST_PAUSE);
        pause
    }

    /// One worked: the next that fails is a first one.
    pub fn worked(&mut self) {
        self.pause = FIRST_PAUSE;
        self.last_reason.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pause_doubles_to_its_most() {
        let mut tries = Tries::new("test");
        let mut failed = || tries.failed(Failure { state: "unknown", reason: "the same".into() }).as_secs();
        assert_eq!([failed(), failed(), failed(), failed(), failed(), failed(), failed(), failed()], [1, 2, 4, 8, 16, 32, 60, 60]);
        tries.worked();
        assert_eq!(tries.failed(Failure { state: "unknown", reason: "the same".into() }).as_secs(), 1);
    }
}
