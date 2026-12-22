//! rouge-touchpad-trace: synthetic traces made, and any trace read and
//! summed up.
//!
//!   rouge-touchpad-trace synth NAME     the named script's trace, on stdout
//!   rouge-touchpad-trace names          the scripts' names
//!   rouge-touchpad-trace check FILE     read and check a trace ("-": stdin);
//!                                       one line of JSON: what it holds, or
//!                                       the line it was refused at (exit 1)

use std::{
    io::{self, BufReader, Write},
    process::ExitCode,
};

use rouge_touchpad_trace::{Line, read, synth};
use serde_json::json;

const USAGE: &str = "usage: rouge-touchpad-trace synth NAME | names | check FILE";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["synth", name] => match synth::named(name) {
            Some(steps) => {
                let t = synth::generate(&synth::Pad::invented(), 1_000_000, &steps);
                let mut out = io::stdout().lock();
                if out.write_all(t.to_text().as_bytes()).and_then(|()| out.flush()).is_err() {
                    return ExitCode::FAILURE;
                }
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("no script named {name}: {}", synth::NAMES.join(", "));
                ExitCode::from(2)
            }
        },
        ["names"] => {
            println!("{}", synth::NAMES.join("\n"));
            ExitCode::SUCCESS
        }
        ["check", file] => {
            let got = if *file == "-" {
                read(io::stdin().lock())
            } else {
                match std::fs::File::open(file) {
                    Ok(f) => read(BufReader::new(f)),
                    Err(e) => {
                        eprintln!("{file}: {e}");
                        return ExitCode::from(2);
                    }
                }
            };
            match got {
                Ok(t) => {
                    let count = |f: fn(&Line) -> bool| t.lines.iter().filter(|l| f(l)).count();
                    let times: Vec<u64> = t.lines.iter().filter_map(Line::time).collect();
                    println!(
                        "{}",
                        json!({
                            "ok": true,
                            "v": t.header.v,
                            "origin": t.header.origin,
                            "invented": t.header.invented,
                            "frames": count(|l| matches!(l, Line::F(_))),
                            "lib": count(|l| matches!(l, Line::Lib(_))),
                            "marks": count(|l| matches!(l, Line::Mark { .. })),
                            "drops": count(|l| matches!(l, Line::Drop { .. })),
                            "first_us": times.iter().min(),
                            "last_us": times.iter().max(),
                        })
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    println!("{}", json!({"ok": false, "line": e.line, "error": e.what}));
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
