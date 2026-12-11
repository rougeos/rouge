//! Command-line client for the compositor's control channel.

use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
};

use serde_json::{Value, json};

fn usage() -> ! {
    eprintln!(
        "usage: spikectl [--control PATH] [--human] COMMAND\n\
         commands:\n\
         \x20 info | list | stats | lock | unlock | quit | tint on|off\n\
         \x20 screenshot PATH [WINDOW_ID]\n\
         \x20 move X Y | click X Y [left|right|middle] | scroll DY [DX]\n\
         \x20 key COMBO (e.g. ctrl+shift+c) | type TEXT\n\
         \x20 focus ID | close ID | spawn COMMAND...\n\
         \x20 record DIR FRAMES | subscribe [--png] [COUNT]\n\
         \x20 raw JSON\n\
         The control socket defaults to $SPIKE_CONTROL, else $XDG_RUNTIME_DIR/$WAYLAND_DISPLAY.ctl"
    );
    std::process::exit(2)
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut control: Option<PathBuf> = std::env::var_os("SPIKE_CONTROL").map(PathBuf::from);
    let mut source = "agent";
    loop {
        match args.first().map(|s| s.as_str()) {
            Some("--control") if args.len() > 1 => {
                control = Some(PathBuf::from(args[1].clone()));
                args.drain(..2);
            }
            Some("--human") => {
                source = "human";
                args.remove(0);
            }
            _ => break,
        }
    }
    let control = control.unwrap_or_else(|| {
        let rt = std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_else(|| usage());
        let wd = std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| usage());
        PathBuf::from(rt).join(format!("{wd}.ctl"))
    });
    if args.is_empty() {
        usage();
    }
    let a = |i: usize| args.get(i).cloned().unwrap_or_else(|| usage());
    let num = |i: usize| a(i).parse::<f64>().unwrap_or_else(|_| usage());
    let abs = |p: String| {
        let p = PathBuf::from(p);
        if p.is_absolute() { p } else { std::env::current_dir().unwrap().join(p) }.to_string_lossy().into_owned()
    };
    let req = match args[0].as_str() {
        c @ ("info" | "list" | "stats" | "lock" | "unlock" | "quit") => json!({"cmd": c}),
        "screenshot" => {
            // The PNG comes back inline and is written here, so this works
            // across mount namespaces (for example into a container).
            let mut r = json!({"cmd": "screenshot"});
            if let Some(w) = args.get(2) {
                r["window"] = json!(w.parse::<u64>().unwrap_or_else(|_| usage()));
            }
            let mut resp = request(&control, &r);
            if let Some(b) = resp.get("png_base64").and_then(|b| b.as_str()) {
                use base64::Engine;
                let bytes = base64::engine::general_purpose::STANDARD.decode(b).expect("base64");
                let path = abs(a(1));
                std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("{path}: {e}"));
                resp.as_object_mut().unwrap().remove("png_base64");
                resp["path"] = json!(path);
            }
            println!("{}", serde_json::to_string_pretty(&resp).unwrap());
            if resp.get("ok") != Some(&Value::Bool(true)) {
                std::process::exit(1);
            }
            return;
        }
        "tint" => json!({"cmd": "debug_tint", "on": a(1) == "on"}),
        "move" => json!({"cmd": "pointer_move", "x": num(1), "y": num(2), "source": source}),
        "click" => json!({"cmd": "click", "x": num(1), "y": num(2), "button": args.get(3), "source": source}),
        "scroll" => json!({"cmd": "scroll", "dy": num(1), "dx": args.get(2).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0), "source": source}),
        "key" => json!({"cmd": "key", "keys": a(1), "source": source}),
        "type" => json!({"cmd": "type", "text": args[1..].join(" "), "source": source}),
        "focus" => json!({"cmd": "focus", "id": num(1) as u64}),
        "close" => json!({"cmd": "close", "id": num(1) as u64}),
        "spawn" => json!({"cmd": "spawn", "command": args[1..].join(" ")}),
        "record" => json!({"cmd": "record", "dir": abs(a(1)), "frames": num(2) as u32}),
        "subscribe" => {
            let png = args.iter().any(|x| x == "--png");
            let count = args.iter().skip(1).find_map(|x| x.parse::<u64>().ok());
            return subscribe(&control, png, count);
        }
        "raw" => serde_json::from_str(&a(1)).unwrap_or_else(|_| usage()),
        _ => usage(),
    };
    let resp = request(&control, &req);
    println!("{}", serde_json::to_string_pretty(&resp).unwrap());
    if resp.get("ok") != Some(&Value::Bool(true)) {
        std::process::exit(1);
    }
}

fn connect(control: &PathBuf) -> UnixStream {
    UnixStream::connect(control).unwrap_or_else(|e| {
        eprintln!("cannot connect to {}: {e}", control.display());
        std::process::exit(1)
    })
}

fn request(control: &PathBuf, req: &Value) -> Value {
    let mut s = connect(control);
    writeln!(s, "{req}").unwrap();
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line).unwrap();
    serde_json::from_str(&line).unwrap_or_else(|_| json!({"ok": false, "error": "bad response"}))
}

fn subscribe(control: &PathBuf, png: bool, count: Option<u64>) {
    let mut s = connect(control);
    writeln!(s, "{}", json!({"cmd": "subscribe", "png": png})).unwrap();
    let mut r = BufReader::new(s);
    let mut n = 0;
    let mut line = String::new();
    while r.read_line(&mut line).unwrap_or(0) > 0 {
        let mut v: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        if let Some(b) = v.get("png_base64").and_then(|b| b.as_str()) {
            let len = b.len();
            v["png_base64"] = json!(format!("<{len} base64 chars>"));
        }
        println!("{v}");
        line.clear();
        if v.get("event").is_some() {
            n += 1;
            if count.is_some_and(|c| n >= c) {
                break;
            }
        }
    }
}
