//! rouge-file-index: the index of the names under a user's `~/user`, for
//! the quick launcher (spec 33, D174, D175).
//!
//!     rouge-file-index serve                 the user unit (rouge-file-index.service)
//!     rouge-file-index changes-helper        the root helper (rouge-file-changes.service)
//!     rouge-file-index query [--prepare] [--open ROW] [--limit N] [--socket P] TEXT...
//!     rouge-file-index status [--socket P]
//!     rouge-file-index changes-probe [--socket P] [--root DIR] SINCE
//!     rouge-file-index bench [--entries N] [--seed S] [--bound-ms B] [--per-kind N] [--compare] [--burst N]

mod bench;
mod btrfs;
mod client;
mod fold;
mod follow;
mod helper;
mod index;
mod peer;
mod proto;
mod rules;
mod serve;
mod store;
mod walk;

fn arg<T: std::str::FromStr>(a: &[String], name: &str, default: T) -> T {
    a.iter().position(|x| x == name).and_then(|i| a.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rest = &a[a.len().min(2)..];
    let code = match a.get(1).map(String::as_str) {
        Some("serve") => match serve::Config::from_env().and_then(serve::run) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("rouge-file-index: {e}");
                1
            }
        },
        Some("changes-helper") => match helper::run() {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("rouge-file-changes: {e}");
                1
            }
        },
        Some("query") => client::query(rest),
        Some("status") => client::status(rest),
        Some("changes-probe") => client::changes_probe(rest),
        Some("bench") => {
            let o = bench::Opts {
                entries: arg(rest, "--entries", 1_000_000),
                seed: arg(rest, "--seed", 1),
                bound_ms: arg(rest, "--bound-ms", 10.0),
                compare: rest.iter().any(|x| x == "--compare"),
                burst: arg(rest, "--burst", 0),
                per_kind: arg(rest, "--per-kind", 300),
                verbose: rest.iter().any(|x| x == "--verbose"),
            };
            match bench::run(&o) {
                Ok(true) => 0,
                Ok(false) => 1,
                Err(e) => {
                    eprintln!("rouge-file-index: {e}");
                    2
                }
            }
        }
        _ => {
            eprintln!("usage: rouge-file-index serve | changes-helper | query | status | changes-probe | bench");
            2
        }
    };
    std::process::exit(code);
}
