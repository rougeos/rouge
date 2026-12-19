//! rouge-example-user: the per-user half of the skeleton (os/docs/service.md).
//! A user unit: it keeps a secret of the user's in its state folder inside
//! the user's encrypted folder (~/config/xdg/state/rouge-example), calls
//! the system half's Count(), checks that the reply is a whole one, and
//! writes it there with a second MAC, made with the user's secret. Then it
//! exits.

#[path = "../common.rs"]
mod common;

use common::*;
use rouge_peer::state;
use std::io;
use std::os::unix::net::UnixStream;
use std::time::Duration;

const LAST_MAX: usize = 4096;

/// The reply to Count(): a whole CountReply, or the service's error, or
/// nothing this client takes.
fn decode(reply: &[u8]) -> io::Result<Counted> {
    if let Ok(r) = serde_json::from_slice::<CountReply>(reply) {
        return Ok(r.parameters);
    }
    if let Ok(e) = serde_json::from_slice::<ErrorReply>(reply) {
        return Err(io::Error::other(format!("refused: {}", e.error)));
    }
    Err(io::Error::new(io::ErrorKind::InvalidData, "a reply that is not Count()'s"))
}

fn run() -> io::Result<()> {
    let dir = state::state_dir()?;
    let key = state::secret(&dir, "secret", SECRET_LEN)?;
    let mut s = UnixStream::connect(SOCKET)?;
    let call = format!(r#"{{"method":"{INTERFACE}.Count","parameters":{{}}}}"#);
    rouge_peer::write_message(&mut s, call.as_bytes(), Duration::from_secs(5))?;
    let reply = rouge_peer::read_message(&mut s, MESSAGE_MAX, Duration::from_secs(10)).map_err(|e| io::Error::other(format!("no reply: {e:?}")))?;
    let c = decode(&reply)?;
    let user_mac = mac(&key, &mac_text(c.uid, c.count));
    let out = serde_json::json!({ "reply": c, "user_mac": user_mac });
    state::save(&dir, "last.json", out.to_string().as_bytes(), LAST_MAX).map_err(io::Error::other)?;
    println!("rouge-example-user: count {} for uid {}", c.count, c.uid);
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("rouge-example-user: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Astra C6, Neon C7: only a whole reply is taken.
    #[test]
    fn only_a_whole_reply_is_taken() {
        let good = br#"{"parameters":{"uid":1000,"count":3,"class":"user","mac":"ab"}}"#;
        assert_eq!(decode(good).unwrap(), Counted { uid: 1000, count: 3, class: "user".into(), mac: "ab".into() });
        for bad in [
            &br#"{"parameters":{"count":3}}"#[..],
            br#"{}"#,
            br#"{"parameters":{"uid":"1000","count":3,"class":"user","mac":"ab"}}"#,
            br#"{"parameters":{"uid":1000,"count":3,"class":"user","mac":"ab","x":1}}"#,
            b"",
        ] {
            assert!(decode(bad).is_err(), "{}", String::from_utf8_lossy(bad));
        }
        let e = decode(br#"{"error":"org.rouge.Example.NotAllowed","parameters":{}}"#).unwrap_err();
        assert_eq!(e.to_string(), "refused: org.rouge.Example.NotAllowed");
    }
}
