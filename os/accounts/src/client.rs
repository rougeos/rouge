//! The command-line client. Passwords come from the environment, as with
//! homectl: PASSWORD (the current one) and NEWPASSWORD (a new one), so they
//! never appear on a command line.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;

const USAGE: &str = "usage: rouge-accounts COMMAND [ARGS]

  list                         every account, its state and whether it is an administrator
  status USER                  one account: homed's state, mounts, lock
  create USER [--real-name NAME] [--admin] [--size SIZE] [--recovery-key]
                               new account; password from $NEWPASSWORD
  signin USER                  open the folder; password from $PASSWORD
  signout USER                 end the user's programs and close the folder
  signout-all                  sign every signed-in user out (the service's stop)
  passwd USER                  change password from $PASSWORD to $NEWPASSWORD; homed also
                               needs the recovery key ($RECOVERYKEY) if the account has one
  update USER --real-name NAME change the record (signed-out folders need $PASSWORD)
  admin USER on|off            mark or unmark an administrator
  wipe USER                    remove the account and all its data (D128)
  reconcile                    lock every signed-in folder, take in folders homed does not know
  ping                         check that the service answers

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
        "list" | "reconcile" | "ping" | "signout-all" => json!({"op": cmd}),
        "status" | "signout" | "wipe" => json!({"op": cmd, "user": user()?}),
        "signin" => json!({"op": "signin", "user": user()?, "password": pw()?}),
        "passwd" => {
            let mut v = json!({"op": "passwd", "user": user()?, "password": pw()?, "new_password": newpw()?});
            if let Some(rk) = env("RECOVERYKEY") {
                v["recovery_key"] = json!(rk);
            }
            v
        }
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
    let req = match build(args) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    // The service restarts within a second or two if it stops (Restart= in
    // its unit); a client started meanwhile waits for it, up to 20 s.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut stream = loop {
        match UnixStream::connect(crate::server::SOCKET) {
            Ok(s) => break s,
            Err(e) if std::time::Instant::now() < deadline
                && matches!(e.kind(), std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound) =>
            {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Err(e) => {
                println!("{}", json!({"ok": false, "error": format!("cannot reach the account service: {e}")}));
                return 1;
            }
        }
    };
    if writeln!(stream, "{req}").is_err() {
        println!("{}", json!({"ok": false, "error": "cannot send the request"}));
        return 1;
    }
    let mut line = String::new();
    if BufReader::new(stream).read_line(&mut line).is_err() || line.trim().is_empty() {
        println!("{}", json!({"ok": false, "error": "the service closed the connection without an answer"}));
        return 1;
    }
    print!("{line}");
    match serde_json::from_str::<Value>(line.trim()) {
        Ok(v) if v["ok"] == json!(true) => 0,
        _ => 1,
    }
}
