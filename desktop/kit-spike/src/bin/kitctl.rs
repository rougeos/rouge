//! Agent CLI for kit apps.
//!
//!   kitctl [--app NAME] tree [--raw]          print the window's accessibility tree as JSON
//!   kitctl [--app NAME] ids                   list author ids
//!   kitctl [--app NAME] click ID              invoke the Click action on a widget
//!   kitctl [--app NAME] focus ID
//!   kitctl [--app NAME] set ID VALUE          set a text field's value
//!   kitctl [--app NAME] do ID ACTION [VALUE]  any AccessKit action (scrollDown, increment, ...)
//!   kitctl [--app NAME] stats                 frame statistics since the last call
//!   kitctl [--app NAME] redraw                force a full repaint

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;

use serde_json::{Value, json};

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut app = "demo".to_string();
    if args.first().map(String::as_str) == Some("--app") && args.len() > 1 {
        app = args[1].clone();
        args.drain(..2);
    }
    let a = |i: usize| args.get(i).cloned().unwrap_or_default();
    let req = match a(0).as_str() {
        "tree" => json!({"cmd": "tree", "raw": a(1) == "--raw"}),
        "ids" => json!({"cmd": "ids"}),
        "click" => json!({"cmd": "do", "id": a(1), "action": "click"}),
        "focus" => json!({"cmd": "do", "id": a(1), "action": "focus"}),
        "set" => json!({"cmd": "do", "id": a(1), "action": "setValue", "value": a(2)}),
        "do" => {
            let mut r = json!({"cmd": "do", "id": a(1), "action": a(2)});
            if args.len() > 3 {
                r["value"] = json!(a(3));
            }
            r
        }
        "stats" => json!({"cmd": "stats"}),
        "redraw" => json!({"cmd": "redraw"}),
        _ => {
            eprintln!("usage: kitctl [--app NAME] tree|ids|click|focus|set|do|stats|redraw ...");
            std::process::exit(2);
        }
    };
    let path = kit_spike::host::socket_path(&app);
    let mut stream = UnixStream::connect(&path).unwrap_or_else(|e| {
        eprintln!("kitctl: cannot connect to {}: {e}", path.display());
        std::process::exit(1);
    });
    writeln!(stream, "{req}").unwrap();
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).unwrap();
    let v: Value = serde_json::from_str(&line).unwrap_or(json!({"ok": false, "error": "bad reply"}));
    println!("{}", serde_json::to_string_pretty(&v).unwrap());
    if v["ok"] != json!(true) {
        std::process::exit(1);
    }
}
