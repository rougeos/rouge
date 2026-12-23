//! A trial, removed with the next commit: a program started held, a scope asked for it of the
//! user manager over the bus client we have, then let go.
//!
//!   start_trial ID PROGRAM [ARGUMENT...]
#[cfg(target_os = "linux")]
#[path = "../src/start.rs"]
#[allow(dead_code)]
mod start;

#[cfg(target_os = "linux")]
fn main() {
    use rune_dbus::{Connection, ObjectPath, Signature, Value};
    use std::ffi::CString;
    use std::os::unix::ffi::OsStringExt;
    use std::time::{Duration, Instant};

    let mut words = std::env::args_os().skip(1).map(|w| CString::new(w.into_vec()).expect("no NUL"));
    let id = words.next().expect("an id").into_string().expect("text");
    let args: Vec<CString> = words.collect();
    let program = start::Program { path: args[0].clone(), args, env: vec![c"PATH=/usr/bin".into(), c"TRIAL=1".into()], dir: c"/".into() };
    let conn = Connection::session_timeout(Duration::from_secs(2)).expect("a session bus");
    let began = Instant::now();
    let got = start::start(&program, |pid| {
        println!("held {pid} after {} us", began.elapsed().as_micros());
        let scope = format!("app-{id}-{pid}.scope");
        let properties: Vec<(String, Value)> = vec![
            ("PIDs".into(), Value::Array(Signature::new("u").expect("a signature"), vec![Value::U32(pid)])),
            ("Slice".into(), Value::Str("app.slice".into())),
            ("CollectMode".into(), Value::Str("inactive-or-failed".into())),
        ];
        let auxiliary: Vec<(String, Vec<(String, Value)>)> = Vec::new();
        let job: Result<ObjectPath, _> = conn.call(
            Some("org.freedesktop.systemd1"),
            "/org/freedesktop/systemd1",
            Some("org.freedesktop.systemd1.Manager"),
            "StartTransientUnit",
            &(scope.as_str(), "fail", properties, auxiliary),
            Duration::from_secs(2),
        );
        println!("asked for {scope}: {job:?}");
        let end = Instant::now() + Duration::from_secs(2);
        while job.is_ok() && Instant::now() < end {
            let group = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).unwrap_or_default();
            if group.trim_end().ends_with(&scope) {
                println!("in its scope after {} us: {group}", began.elapsed().as_micros());
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        if std::env::var_os("TRIAL_REFUSE").is_some() { Err("refused by the trial") } else { Ok(()) }
    });
    println!("{got:?} after {} us", began.elapsed().as_micros());
}

#[cfg(not(target_os = "linux"))]
fn main() {}
