//! who-holds: ask rouge-who who holds a thing, or who a process is.
//!
//!   who-holds [--json] [--socket S] PATH             a file, folder or mount point
//!   who-holds [--json] [--socket S] --lock PATH      the locks on a file
//!   who-holds [--json] [--socket S] --device PATH|MAJ:MIN [--block]
//!   who-holds [--json] [--socket S] --port N [--tcp|--udp] [--address A]
//!   who-holds [--json] [--socket S] --inhibitor sleep|shutdown|idle
//!   who-holds [--json] [--socket S] --pid PID        who a process is
//!
//! Exit status: 0 an answer (holders or none), 1 refused, failed, or a
//! reply that could not be read ("could not tell"), 2 usage.

use rouge_who::client::{self, Target};
use rouge_who::subject::{Protocol, Subject};
use serde_json::json;

fn usage() -> ! {
    eprintln!("usage: who-holds [--json] [--socket S] PATH | --lock PATH | --device PATH|MAJ:MIN [--block] | --port N [--tcp|--udp] [--address A] | --inhibitor WHAT | --pid PID");
    std::process::exit(2)
}

fn line(s: &Subject) -> String {
    let id = s.id.as_deref().map(|i| format!(" ({i})")).unwrap_or_default();
    let detail = if s.detail.is_empty() { String::new() } else { format!(" [{}]", s.detail) };
    format!("{}{id}, {}{detail}", s.name, s.kind.as_str())
}

fn main() {
    let mut a = std::env::args().skip(1);
    let (mut json_out, mut socket) = (false, client::SOCKET.to_string());
    let (mut target, mut pid): (Option<Target>, Option<i32>) = (None, None);
    let (mut proto, mut address, mut block) = (None, None, false);
    while let Some(x) = a.next() {
        let mut val = || a.next().unwrap_or_else(|| usage());
        match x.as_str() {
            "--json" => json_out = true,
            "--socket" => socket = val(),
            "--lock" => target = Some(Target::Lock(val().into())),
            "--device" => {
                let d = val();
                target = Some(match d.split_once(':') {
                    Some((ma, mi)) if !d.starts_with('/') => Target::DeviceNumber { major: ma.parse().unwrap_or_else(|_| usage()), minor: mi.parse().unwrap_or_else(|_| usage()), block: false },
                    _ => Target::Device(d.into()),
                })
            }
            "--block" => block = true,
            "--port" => target = Some(Target::Port { port: val().parse().unwrap_or_else(|_| usage()), protocol: None, address: None }),
            "--tcp" => proto = Some(Protocol::Tcp),
            "--udp" => proto = Some(Protocol::Udp),
            "--address" => address = Some(val().parse().unwrap_or_else(|_| usage())),
            "--inhibitor" => target = Some(Target::Inhibitor(val())),
            "--pid" => pid = Some(val().parse().unwrap_or_else(|_| usage())),
            s if s.starts_with("--") => usage(),
            p => target = Some(Target::Path(p.into())),
        }
    }
    if let Some(Target::Port { protocol, address: ad, .. }) = target.as_mut() {
        *protocol = proto;
        *ad = address;
    }
    if let Some(Target::DeviceNumber { block: b, .. }) = target.as_mut() {
        *b = block;
    }
    if let Some(pid) = pid {
        match client::call_at(&socket, "io.rouge.Who.Identify", json!({"pid": pid}), vec![]) {
            Ok(v) => match v.get("subject").and_then(Subject::from_json) {
                Some(s) if json_out => println!("{}", json!({"subject": s.to_json()})),
                Some(s) => println!("{}", line(&s)),
                None => {
                    if json_out {
                        println!("{}", json!({"error": "io", "reason": "a reply without a subject"}));
                    }
                    eprintln!("who-holds: could not tell who it is: a reply without a subject");
                    std::process::exit(1);
                }
            },
            Err(e) => {
                if json_out {
                    println!("{}", json!({"error": e.name, "reason": e.reason}));
                }
                eprintln!("who-holds: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    let Some(t) = target else { usage() };
    match client::holders_at(&socket, &t) {
        Ok(h) => {
            if json_out {
                println!("{}", json!({"holders": h.iter().map(|x| x.to_json()).collect::<Vec<_>>()}));
            } else if h.is_empty() {
                println!("nothing holds it");
            } else {
                for x in h {
                    let pids = if x.pids.is_empty() { String::new() } else { format!("; PIDs {:?}", x.pids) };
                    println!("{}: {}{pids}", x.how, line(&x.subject));
                }
            }
        }
        Err(e) => {
            if json_out {
                println!("{}", json!({"error": e.name, "reason": e.reason}));
            }
            eprintln!("who-holds: could not tell who holds it: {e}");
            std::process::exit(1);
        }
    }
}
