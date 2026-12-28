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
        let c = r.parameters;
        // As documented: a count from 1, a person's or root's class (the
        // only ones Count() serves), root's only for uid 0, and a MAC of 64
        // lower-case hex digits. (The MAC itself is the service's to check.)
        let class_ok = match c.class.as_str() {
            "user" => c.uid != 0,
            "root" => c.uid == 0,
            _ => false,
        };
        let mac_ok = c.mac.len() == 64 && c.mac.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        if c.count == 0 || !class_ok || !mac_ok {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "a Count() reply with values out of its format"));
        }
        return Ok(c);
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
    _ = std::io::Write::write_fmt(&mut std::io::stdout(), format_args!("rouge-example-user: count {} for uid {}\n", c.count, c.uid));
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        rouge_peer::log!("rouge-example-user: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Astra C6, Neon C7: only a whole reply is taken.
    #[test]
    fn only_a_whole_reply_is_taken() {
        let mac = "0123456789abcdef".repeat(4);
        let good = format!(r#"{{"parameters":{{"uid":1000,"count":3,"class":"user","mac":"{mac}"}}}}"#);
        assert_eq!(decode(good.as_bytes()).unwrap(), Counted { uid: 1000, count: 3, class: "user".into(), mac: mac.clone() });
        let root = format!(r#"{{"parameters":{{"uid":0,"count":1,"class":"root","mac":"{mac}"}}}}"#);
        assert!(decode(root.as_bytes()).is_ok());
        // Astra F14: the values as documented, not only their types.
        for bad in [
            r#"{"parameters":{"uid":1000,"count":3,"class":"user","mac":"ab"}}"#.to_string(),
            good.replace(&mac, &mac.to_uppercase()),
            good.replace(&mac, &format!("{}g", &mac[..63])),
            good.replace("\"user\"", "\"system\""),
            good.replace("\"user\"", "\"sandbox\""),
            good.replace("\"count\":3", "\"count\":0"),
            root.replace("\"uid\":0", "\"uid\":5"),
        ] {
            assert!(decode(bad.as_bytes()).is_err(), "{bad}");
        }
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
