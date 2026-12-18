//! rouge-who: the service (rouge-who.service, started by rouge-who.socket).
//!
//!   rouge-who serve [--socket PATH]
//!
//! With systemd's socket, it serves that and ends after a minute with no
//! connection. With --socket (for tests) it binds PATH and never ends.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["serve"] => std::process::exit(rouge_who::server::run(None)),
        ["serve", "--socket", p] => std::process::exit(rouge_who::server::run(Some(p))),
        _ => {
            eprintln!("usage: rouge-who serve [--socket PATH]");
            std::process::exit(2);
        }
    }
}
