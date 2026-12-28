//! The command-line client. Passwords come from the environment, as with
//! homectl: PASSWORD (the current one) and NEWPASSWORD (a new one), so they
//! never appear on a command line.
//!
//! `rouge-accounts pam` is the PAM side of sign-in (spec 26 section 9), run
//! by pam_exec from the image's PAM service rouge-signin: for "auth" it reads
//! the password pam_exec writes on its standard input and asks the service
//! to sign the user in (which opens the folder, or checks the password if it
//! is open); for "account" it lets PAM go on only when the account's folder
//! is open and not closing.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;

const USAGE: &str = "usage: rouge-accounts COMMAND [ARGS]

  list                         every account, its state and whether it is an administrator
  status USER                  one account: its record, state, mounts, lock
  create USER [--real-name NAME] [--admin] [--size SIZE] [--recovery-key]
                               new account; password from $NEWPASSWORD; prints its recovery
                               key (always made; the homed variant only with --recovery-key)
  signin USER                  open the folder; password from $PASSWORD
  signout USER                 end the user's programs and close the folder
  signout-all [stop]           sign every signed-in user out; `stop` (the unit's stop):
                               the service opens nothing more until it ends
  passwd USER                  change password from $PASSWORD to $NEWPASSWORD (the homed
                               variant also needs the recovery key in $RECOVERYKEY)
  repair USER                  an account in NeedsRepair: new password from $NEWPASSWORD,
                               with the recovery key in $RECOVERYKEY
  update USER --real-name NAME change the display name (the homed variant needs $PASSWORD
                               for a signed-out folder)
  admin USER on|off            mark or unmark an administrator
  wipe USER                    remove the account and all its data (D128)
  space                        the partition, its reserve, and per open folder: its size, free
                               space, what the service could still add, and its level (D155)
  room BYTES                   (root) take back from the open folders until BYTES of the partition
                               are free, and hold that while the caller keeps its connection open;
                               this command closes it at once, so it only shows the answer (an
                               update holds it through rouge-update; task T262)
  reconcile                    finish interrupted changes, lock signed-in folders, take folders back in
  computer-state               new, not-new (there is an account) or no-account (neither), for the screen rules
  ping                         check that the service answers
  pam                          for pam_exec: PAM_TYPE auth (password on standard input) or account

Prints the service's JSON answer; exits 0 when it says ok.";

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

fn build(args: &[String]) -> Result<Value, String> {
    let cmd = args.first().ok_or(USAGE)?.as_str();
    let user = || args.get(1).cloned().ok_or_else(|| format!("{cmd}: USER missing\n\n{USAGE}"));
    let opt = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1).cloned());
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let pw = || env("PASSWORD").ok_or("PASSWORD is not set".to_string());
    let newpw = || env("NEWPASSWORD").ok_or("NEWPASSWORD is not set".to_string());
    Ok(match cmd {
        "list" | "reconcile" | "ping" | "space" | "computer-state" => json!({"op": cmd}),
        "signout-all" => json!({"op": cmd, "stop": args.get(1).is_some_and(|a| a == "stop")}),
        "status" | "signout" | "wipe" => json!({"op": cmd, "user": user()?}),
        "room" => {
            let b = args.get(1).ok_or_else(|| format!("room: BYTES missing\n\n{USAGE}"))?;
            json!({"op": "room", "bytes": b.parse::<u64>().map_err(|_| format!("room: not a number of bytes: {b:?}"))?})
        }
        "signin" => json!({"op": "signin", "user": user()?, "password": pw()?}),
        "passwd" => {
            let mut v = json!({"op": "passwd", "user": user()?, "password": pw()?, "new_password": newpw()?});
            if let Some(rk) = env("RECOVERYKEY") {
                v["recovery_key"] = json!(rk);
            }
            v
        }
        "repair" => json!({"op": "repair", "user": user()?, "new_password": newpw()?,
                           "recovery_key": env("RECOVERYKEY").ok_or("RECOVERYKEY is not set")?}),
        "create" => {
            let mut v = json!({"op": "create", "user": user()?, "password": newpw()?,
                               "admin": has("--admin"), "recovery_key": has("--recovery-key")});
            if let Some(n) = opt("--real-name") {
                v["real_name"] = json!(n);
            }
            if let Some(sz) = opt("--size") {
                v["size"] = json!(sz);
            }
            v
        }
        "update" => {
            let mut v = json!({"op": "update", "user": user()?,
                               "real_name": opt("--real-name").ok_or("update: --real-name missing")?});
            if let Some(p) = env("PASSWORD") {
                v["password"] = json!(p);
            }
            v
        }
        "admin" => {
            let on = match args.get(2).map(String::as_str) {
                Some("on") => true,
                Some("off") => false,
                _ => return Err(format!("admin USER on|off\n\n{USAGE}")),
            };
            let mut v = json!({"op": "admin", "user": user()?, "admin": on});
            if let Some(p) = env("PASSWORD") {
                v["password"] = json!(p);
            }
            v
        }
        "help" | "--help" | "-h" => return Err(USAGE.to_string()),
        _ => return Err(format!("unknown command {cmd:?}\n\n{USAGE}")),
    })
}

pub fn run(args: &[String]) -> i32 {
    if args.first().map(String::as_str) == Some("pam") {
        return pam();
    }
    let mut req = match build(args) {
        Ok(r) => r,
        Err(e) => {
            rouge_peer::log!("{e}");
            return 2;
        }
    };
    let (ok, mut line) = send(&req);
    crate::util::scrub(&mut req);
    if crate::util::stdout_is_journal() {
        // A recovery key is never printed where it would be kept in the log.
        if let Ok(mut v) = serde_json::from_str::<Value>(line.trim()) {
            if v.get("recovery_key").is_some_and(|k| !k.is_null()) {
                crate::util::scrub(&mut v);
                v["recovery_key"] = json!("(not printed: standard output is the journal)");
                crate::util::zero(&mut line);
                line = format!("{v}\n");
            }
        }
    }
    _ = std::io::Write::write_all(&mut std::io::stdout(), line.as_bytes());
    // Succeeded, but data may have been lost (a sign-out of a folder held by
    // another user's processes: spec 26 section 6.6): said on standard
    // error, and a distinct exit status.
    let lost = ok && serde_json::from_str::<Value>(line.trim()).is_ok_and(|v| v["data_may_be_lost"] == json!(true));
    if lost {
        let w = serde_json::from_str::<Value>(line.trim()).ok().and_then(|v| v["warning"].as_str().map(String::from));
        rouge_peer::log!("warning: {}", w.unwrap_or_else(|| "data may be lost".into()));
    }
    crate::util::zero(&mut line);
    if lost { 3 } else if ok { 0 } else { 1 }
}

/// Send one request; returns whether the service said ok, and its answer.
fn send(req: &Value) -> (bool, String) {
    // The service restarts within a second or two if it stops (Restart= in
    // its unit); a client started meanwhile waits for it, up to 20 s.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut stream = loop {
        match UnixStream::connect(crate::util::SOCKET) {
            Ok(s) => break s,
            Err(e) if std::time::Instant::now() < deadline
                && matches!(e.kind(), std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound) =>
            {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Err(e) => {
                return (false, format!("{}\n", json!({"ok": false, "error": format!("cannot reach the account service: {e}")})));
            }
        }
    };
    let mut text = format!("{req}\n");
    let sent = stream.write_all(text.as_bytes());
    crate::util::zero(&mut text);
    if sent.is_err() {
        return (false, format!("{}\n", json!({"ok": false, "error": "cannot send the request"})));
    }
    let mut line = String::new();
    if BufReader::new(stream).read_line(&mut line).is_err() || line.trim().is_empty() {
        return (false, format!("{}\n", json!({"ok": false, "error": "the service closed the connection without an answer"})));
    }
    let ok = matches!(serde_json::from_str::<Value>(line.trim()), Ok(v) if v["ok"] == json!(true));
    (ok, line)
}

/// pam_exec's side: exit 0 to let PAM go on, 1 to refuse.
fn pam() -> i32 {
    use std::io::Read;
    // This process holds the password: no core dump, no ptrace by others
    // (security re-review finding 9).
    // SAFETY: prctl with integer arguments.
    unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) };
    let (Some(user), Some(ty)) = (env("PAM_USER"), env("PAM_TYPE")) else {
        rouge_peer::log!("rouge-accounts pam: PAM_USER and PAM_TYPE are set by pam_exec");
        return 1;
    };
    let mut req = match ty.as_str() {
        "auth" => {
            let mut buf = Vec::with_capacity(4096);
            if std::io::stdin().take(4096).read_to_end(&mut buf).is_err() {
                crate::util::zero_bytes(&mut buf);
                return 1;
            }
            // pam_exec ends the password with a NUL byte.
            while buf.last() == Some(&0) {
                buf.pop();
            }
            let pw = match String::from_utf8(buf) {
                Ok(pw) => pw,
                Err(e) => {
                    crate::util::zero_bytes(&mut e.into_bytes());
                    return 1;
                }
            };
            // Moved into the request, not copied; the request is zeroed
            // once sent.
            let mut req = json!({"op": "signin", "user": user});
            req["password"] = Value::String(pw);
            req
        }
        "account" => json!({"op": "status", "user": user}),
        "open_session" | "close_session" => return 0,
        _ => return 1,
    };
    let (mut ok, line) = send(&req);
    crate::util::scrub(&mut req);
    let mut refused = None;
    // A session begins only in a folder that is open and staying open: not
    // one that a sign-out is closing (task T1317).
    if ok && ty == "account" && serde_json::from_str::<Value>(line.trim()).map(|v| v["state"] != json!("active")).unwrap_or(true) {
        ok = false;
        refused = Some("the folder is not open".to_string());
    }
    if !ok {
        let err = refused.or_else(|| serde_json::from_str::<Value>(line.trim()).ok().and_then(|v| v["error"].as_str().map(String::from)));
        rouge_peer::log!("rouge-accounts pam {ty} {user}: {}", err.unwrap_or_default());
    }
    if ok { 0 } else { 1 }
}
