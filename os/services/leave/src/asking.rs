//! An administrator's yes to a restart or a shutdown with others signed in (D422),
//! asked of the account service (com.rougeos.Question). The desktop puts the
//! question and the account service checks the password: here it is a call and a
//! reply. The yes gives this service no right that it had not.

use crate::messages::{Answer, How, Reason, Why};
use rouge_peer::screen::{Moment, Written};
use serde::Deserialize;
use serde_json::{json, Value};

/// The longest reply; a real one is under 100 bytes.
pub const REPLY_MAX: usize = 4096;

/// Asked for the program of `uid`, with `people` signed in beside them.
pub fn call(how: How, uid: u32, people: &[u32]) -> Vec<u8> {
    let what = match how {
        How::Restart => "restart",
        How::ShutDown => "shut_down",
    };
    json!({"method": "com.rougeos.Question.Ask", "parameters": {"what": what, "uid": uid, "people": people}}).to_string().into_bytes()
}

/// Is `reply` the yes? Else what the caller hears: `needed` where nobody can be asked.
pub fn read(reply: &[u8], needed: Answer) -> Result<(), Answer> {
    let reply: Value = serde_json::from_slice(reply).unwrap_or_default();
    if reply == json!({"parameters": {}}) {
        return Ok(());
    }
    let word = |field: &str| &reply["parameters"][field];
    Err(match (reply["error"].as_str(), word("reason").as_str(), Why::deserialize(word("how"))) {
        (Some("com.rougeos.Question.Declined"), _, Ok(how)) => Answer::Declined { how },
        (Some("com.rougeos.Question.NotAsked"), Some("screen" | "no_administrator"), _) => needed,
        (Some("com.rougeos.Question.NotAsked"), Some("busy"), _) => Answer::Failed { reason: Reason::Busy },
        (error, ..) => {
            rouge_peer::log!("rouge-leave: an administrator could not be asked: {}", crate::rule::clean(error.unwrap_or("no reply that can be read")));
            Answer::Failed { reason: Reason::Unknown }
        }
    })
}

/// It lives in the connection that it was asked for, and nowhere else.
pub struct Yes {
    /// Everybody else who was signed in when it was asked: it is for them alone.
    pub people: Vec<u32>,
    /// The seat's file and the session's, from before the question on. A lock that is
    /// over again ends the yes too.
    pub written: Written,
    /// From before the question too.
    pub begun: Moment,
}

impl Yes {
    /// Not good any more: the screen was locked or left, or the computer slept.
    pub fn is_over(&self, now: Moment) -> bool {
        self.written.is_written() || now.has_slept_since(&self.begun)
    }
}
