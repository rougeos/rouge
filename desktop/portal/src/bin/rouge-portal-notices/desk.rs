//! The socket on which the desktop's program fetches the notices: `com.rougeos.AppNotices`, one call a
//! connection (docs/notifications.md, section 2).
//!
//! - `Take(run, stored)` lets go of what the desktop has stored, and is answered once there is something:
//!   `run`, and `entries`, each with a `number`, an `app`, the app's `id` for it, and its `notice`, or
//!   none where the app took it back.
//! - Any program of the person's outside a sandbox may call. It is not told apart from the desktop's.
use std::os::fd::AsFd;
use std::sync::Arc;
use std::time::Duration;

use rouge_peer::Caller;
use serde::Deserialize;
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{Semaphore, mpsc, oneshot};
use tokio::time::timeout;

use rouge_portal::wire;

use crate::{Event, say};

/// One waits for notices. The others are being read, or refused.
const CONNECTIONS: usize = 4;
/// `stored` and `run` and little else.
const LONGEST_CALL: usize = 4096;
/// For a call to arrive, and for its answer to be read.
const PATIENCE: Duration = Duration::from_secs(10);
/// When the system has no descriptor left.
const PAUSE: Duration = Duration::from_millis(100);

/// The desktop's program is there and waits.
#[derive(Debug)]
pub struct Take {
    /// What it has stored: of which run of this program, and up to which number.
    pub stored: Option<(String, u64)>,
    pub answer: oneshot::Sender<Vec<u8>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotAllowed,
    BadRequest,
    /// Another call waits already.
    Busy,
    MethodNotFound,
}

impl Refusal {
    pub fn message(self) -> Vec<u8> {
        let interface = if self == Self::MethodNotFound { "org.varlink.service" } else { "com.rougeos.AppNotices" };
        format!(r#"{{"error":"{interface}.{self:?}","parameters":{{}}}}"#).into_bytes()
    }
}

/// Returns only when nobody can call any more, and says why.
pub async fn listen(listener: UnixListener, tell: mpsc::Sender<Event>) -> String {
    let places = Arc::new(Semaphore::new(CONNECTIONS));
    let mut refused = 0_u64;
    loop {
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            // The caller went, or the system is short of something for a moment.
            Err(error) if error.raw_os_error().is_some() => {
                tokio::time::sleep(PAUSE).await;
                continue;
            }
            Err(error) => return format!("nobody can connect: {error}"),
        };
        // Before anything of the caller's is read. What does not fit into the socket at once is not sent.
        let caller = rouge_peer::caller(stream.as_fd());
        if !is_let_in(&caller) {
            // The first, then one in a hundred, as our other services say it.
            if refused.is_multiple_of(100) {
                let who = caller.map_or_else(|refused| refused.to_string(), |caller| format!("caller refused: {}, uid {}", caller.class(), caller.uid()));
                say(format_args!("{who} ({refused} before)"));
            }
            refused = refused.saturating_add(1);
            let _ = stream.try_write(&[Refusal::NotAllowed.message(), vec![0]].concat());
            continue;
        }
        let Ok(place) = places.clone().try_acquire_owned() else { continue };
        let tell = tell.clone();
        tokio::spawn(async move {
            serve(&stream, &tell).await;
            drop(place);
        });
    }
}

/// The person's own programs outside a sandbox.
#[cfg(not(feature = "any-caller"))]
fn is_let_in(caller: &Result<Caller, rouge_peer::Refused>) -> bool {
    caller.as_ref().is_ok_and(|caller| caller.is_user_unsandboxed() && caller.uid() == rustix::process::getuid().as_raw())
}

/// For checks on machines whose programs are in no login session. The system's build is without it.
#[cfg(feature = "any-caller")]
fn is_let_in(_: &Result<Caller, rouge_peer::Refused>) -> bool {
    true
}

async fn serve(stream: &UnixStream, tell: &mpsc::Sender<Event>) {
    let Ok(Ok(call)) = timeout(PATIENCE, wire::read(stream, LONGEST_CALL)).await else { return };
    let message = match read(&call) {
        Ok(stored) => {
            let (answer, mut answered) = oneshot::channel();
            if tell.send(Event::Desk(Take { stored, answer })).await.is_err() {
                return;
            }
            let mut over = std::pin::pin!(wire::is_over(stream));
            let either = std::future::poll_fn(|context| {
                if let std::task::Poll::Ready(answer) = std::pin::Pin::new(&mut answered).poll(context) {
                    return std::task::Poll::Ready(answer.ok());
                }
                over.as_mut().poll(context).map(|()| None)
            });
            // It went. Its call is over with it, so the next one is not kept out.
            let Some(message) = either.await else { return };
            message
        }
        Err(refusal) => refusal.message(),
    };
    let _ = timeout(PATIENCE, wire::write(stream, &message)).await;
}

#[derive(Deserialize)]
struct Call {
    method: String,
    #[serde(default)]
    parameters: Parameters,
}

#[derive(Deserialize, Default)]
struct Parameters {
    run: Option<String>,
    stored: Option<u64>,
}

fn read(call: &[u8]) -> Result<Option<(String, u64)>, Refusal> {
    let call: Call = serde_json::from_slice(call).map_err(|_| Refusal::BadRequest)?;
    if call.method != "com.rougeos.AppNotices.Take" {
        return Err(Refusal::MethodNotFound);
    }
    match (call.parameters.run, call.parameters.stored) {
        (Some(run), Some(stored)) => Ok(Some((run, stored))),
        (None, None) => Ok(None),
        _ => Err(Refusal::BadRequest),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_says_both_or_nothing() {
        let take = |parameters: &str| read(format!(r#"{{"method":"com.rougeos.AppNotices.Take"{parameters}}}"#).as_bytes());
        assert_eq!(take(""), Ok(None));
        assert_eq!(take(r#","parameters":{}"#), Ok(None));
        assert_eq!(take(r#","parameters":{"run":"a","stored":3,"later":[]}"#), Ok(Some(("a".into(), 3))));
        for bad in [r#","parameters":{"run":"a"}"#, r#","parameters":{"stored":3}"#, r#","parameters":{"run":"a","stored":-1}"#, r#","parameters":{"run":1,"stored":1}"#, ","] {
            assert_eq!(take(bad), Err(Refusal::BadRequest), "{bad}");
        }
        assert_eq!(read(br#"{"method":"com.rougeos.AppNotices.Give"}"#), Err(Refusal::MethodNotFound));
        assert_eq!(read(b""), Err(Refusal::BadRequest));
    }
}
